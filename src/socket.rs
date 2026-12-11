use fast_websocket_client::{WebSocket, WebSocketBuilder, WebSocketClientError};
use rust_zstd::decompress;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{Arc, OnceLock};
use tokio::{
    runtime::{Builder, Runtime},
    sync::{Mutex, mpsc},
};

use crate::stores::{channels::Channel, servers::Server, store::Store};

const SOCKET_QUEUE_CAPACITY: usize = 128;

pub fn runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| {
        Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("failed to create Tokio runtime")
    })
}

enum OutgoingCmd {
    SendText(String),
    Close,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SocketCommandError {
    NotConnected,
    QueueFull,
    Disconnected,
}

impl std::fmt::Display for SocketCommandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotConnected => f.write_str("socket is not connected"),
            Self::QueueFull => f.write_str("socket command queue is full"),
            Self::Disconnected => f.write_str("socket command queue is closed"),
        }
    }
}

impl std::error::Error for SocketCommandError {}

pub struct Socket {
    token: Option<String>,
    cmd_tx: Option<mpsc::Sender<OutgoingCmd>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawServer {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub hex_color: String,
    pub created_at: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawChannel {
    pub id: String,
    pub name: Option<String>,
    pub server_id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthPayload {
    pub servers: Vec<RawServer>,
    pub channels: Vec<RawChannel>,
}

impl Socket {
    pub fn new() -> Self {
        Self {
            token: None,
            cmd_tx: None,
        }
    }

    pub fn connect(&mut self, token: String, store: Store) {
        self.token = Some(token.clone());
        let (_, cmd_rx) = mpsc::channel::<OutgoingCmd>(SOCKET_QUEUE_CAPACITY);

        let (auth_tx, mut auth_rx) = mpsc::channel::<AuthPayload>(16);
        let servers_store = store.servers;
        let channels_store = store.channels;

        nsh_core::prelude::spawn(async move {
            while let Some(payload) = auth_rx.recv().await {
                for server in payload.servers.into_iter().map(Server::from) {
                    servers_store.insert(server);
                }
                for channel in payload.channels.into_iter().map(Channel::from) {
                    channels_store.insert(channel);
                }
            }
        });

        let on_message = move |event: String, payload: String| {
            if event == "user:authenticated" {
                match serde_json::from_str::<AuthPayload>(&payload) {
                    Ok(payload) => {
                        if let Err(error) = auth_tx.try_send(payload) {
                            eprintln!("Could not queue authenticated payload: {error}");
                        }
                    }
                    Err(error) => eprintln!("Could not parse authenticated payload: {error}"),
                }
                println!("AUTHENTICATED!");
                return;
            }

            println!("Received: {event} {payload}");
        };

        runtime().spawn(async move {
            if let Err(error) = run_client(token, cmd_rx, on_message).await {
                println!("WebSocket client failed: {error}");
            }
        });
    }

    pub fn send(&self, payload: String) -> Result<(), SocketCommandError> {
        self.try_send_command(OutgoingCmd::SendText(payload))
    }

    pub fn close(&self) -> Result<(), SocketCommandError> {
        self.try_send_command(OutgoingCmd::Close)
    }

    fn try_send_command(&self, command: OutgoingCmd) -> Result<(), SocketCommandError> {
        let Some(tx) = &self.cmd_tx else {
            return Err(SocketCommandError::NotConnected);
        };

        tx.try_send(command).map_err(|error| match error {
            mpsc::error::TrySendError::Full(_) => SocketCommandError::QueueFull,
            mpsc::error::TrySendError::Closed(_) => SocketCommandError::Disconnected,
        })
    }
}

async fn emit(ws: &WebSocket, event: &str, payload: Value) -> Result<(), WebSocketClientError> {
    let value = json!([event, payload]);
    let s = serde_json::to_string(&value).unwrap();

    ws.send(&format!("42{s}")).await
}

enum Incoming {
    Text(String),
    Closed,
}

async fn run_client(
    token: String,
    mut cmd_rx: mpsc::Receiver<OutgoingCmd>,
    on_message: impl Fn(String, String) + Send + Sync + 'static,
) -> Result<(), WebSocketClientError> {
    let (in_tx, mut in_rx) = mpsc::channel::<Incoming>(SOCKET_QUEUE_CAPACITY);
    let close_tx = in_tx.clone();

    let last_binary_event = Arc::new(Mutex::new(None));
    let binary_event = Arc::clone(&last_binary_event);

    let on_message = Arc::new(on_message);
    let binary_on_message = Arc::clone(&on_message);

    let ws = WebSocketBuilder::new()
        .on_binary(move |b| {
            let last_binary_event = Arc::clone(&binary_event);
            let on_message = Arc::clone(&binary_on_message);

            async move {
                let original = decompress(&b).expect("valid zstd frame");

                match String::from_utf8(original) {
                    Ok(text) => {
                        if let Some(event) = last_binary_event.lock().await.clone() {
                            on_message(event, text);
                        }
                    }
                    Err(error) => println!("decompressed binary is not valid UTF-8: {error}"),
                }
            }
        })
        .on_message(move |text| {
            let in_tx = in_tx.clone();
            async move {
                if let Err(error) = in_tx.send(Incoming::Text(text)).await {
                    eprintln!("Could not queue incoming WebSocket message: {error}");
                }
            }
        })
        .on_close(move |_| {
            let close_tx = close_tx.clone();
            async move {
                println!("close");
                if let Err(error) = close_tx.send(Incoming::Closed).await {
                    eprintln!("Could not queue WebSocket close event: {error}");
                }
            }
        })
        .connect("wss://nerimity.com/socket.io/?EIO=4&transport=websocket")
        .await?;

    loop {
        tokio::select! {
            Some(incoming) = in_rx.recv() => {
                match incoming {
                    Incoming::Closed => {
                        ws.close().await;
                        break;
                    }
                    Incoming::Text(text) => {

                        if text == "2" {
                            ws.send("3").await?;
                        }
                         if text.starts_with('0') {
                            ws.send("40").await?;
                        }
                         if text.starts_with("40") {
                            emit(&ws, "user:authenticate", json!({"token": token, "compression": "zstd", "partial": true})).await?;
                        }
                        if text.starts_with("451-") {
                            let raw: String = text.chars().skip(4).collect();
                            let payload: Value  = serde_json::from_str(&raw).unwrap();
                            if let Some(event) = payload.get(0).and_then(Value::as_str) {
                                *last_binary_event.lock().await = Some(event.to_owned());
                            } else {
                                println!("Socket.IO binary packet has no string event name");
                            }
                        }
                        if text.starts_with("42") {
                            let raw: String = text.chars().skip(2).collect();
                            let payload: Value  = serde_json::from_str(&raw).unwrap();

                            if let Some(event) = payload.get(0).and_then(Value::as_str) {
                                let data = payload[1].to_string();
                                on_message(event.to_owned(), data);
                            } else {
                                println!("Socket.IO event packet has no string event name");
                            }
                        }

                    }
                }
            }
                Some(cmd) = cmd_rx.recv() => {
                match cmd {
                    OutgoingCmd::SendText(msg) => {
                        ws.send(&msg).await?;
                    }
                    OutgoingCmd::Close => {
                        ws.close().await;
                        break;
                    }
                }
            }
            else => break,
        }
    }

    let _ = ws.await_shutdown().await;
    Ok(())
}
