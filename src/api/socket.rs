use ewebsock::{WsEvent, WsMessage, WsSender};
use rust_zstd::decompress;
use serde::Deserialize;
use serde_json::{Value, json};
use std::ops::ControlFlow;
use tokio::sync::mpsc;

use nsh_core::prelude::*;

use crate::{
    api::api_types::{
        RawChannel, RawMessage, RawServer, RawServerMember, RawServerRole, RawUser, RawUserPresence,
    },
    stores::app_state::AppState,
};

const SOCKET_QUEUE_CAPACITY: usize = 128;

enum OutgoingCmd {
    SendText(String),
    Emit(&'static str, Value),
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
pub struct AuthPayload {
    pub servers: Vec<RawServer>,
    pub channels: Vec<RawChannel>,
    pub user: RawUser,
    pub server_members: Vec<RawServerMember>,
    pub server_roles: Vec<RawServerRole>,
    pub presences: Vec<RawUserPresence>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MessageCreatedPayload {
    message: RawMessage,
    socket_id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ServerMembersFetchedPayload {
    server_id: String,
    members: Vec<RawServerMember>,
}

impl Socket {
    pub fn new() -> Self {
        Self {
            token: None,
            cmd_tx: None,
        }
    }

    pub fn request_server_members(&self, server_id: &str) -> Result<(), SocketCommandError> {
        self.try_send_command(OutgoingCmd::Emit(
            "user:request_server_members",
            json!({ "serverId": server_id }),
        ))
    }

    fn handle_message_created(store: &AppState, payload: String) {
        match serde_json::from_str::<MessageCreatedPayload>(&payload) {
            Ok(payload) => {
                if let Some(socket_id) = payload.socket_id {
                    if socket_id == store.account.socket_id().get().unwrap_or_default() {
                        return;
                    }
                };

                let message = payload.message;
                let channel_id = message.channel_id.clone();
                store.messages.insert(&channel_id, message.into());
            }
            Err(error) => eprintln!("Could not parse message payload: {error}"),
        }
    }
    fn handle_server_members_fetched(store: &AppState, payload: String) {
        match serde_json::from_str::<ServerMembersFetchedPayload>(&payload) {
            Ok(payload) => {
                batch(|| {
                    for member in payload.members {
                        store.server_members.insert(member, store);
                    }
                    store.servers.by_id().update(|servers| {
                        if let Some(server) = servers.get_mut(&payload.server_id) {
                            server.lazy = false;
                        }
                    });
                });
            }
            Err(error) => eprintln!("Could not parse authenticated payload: {error}"),
        }
    }

    fn handle_user_authenticated(store: &AppState, payload: String) {
        match serde_json::from_str::<AuthPayload>(&payload) {
            Ok(payload) => {
                batch(|| {
                    for server in payload.servers.into_iter() {
                        store.servers.insert(server.into());
                    }
                    for channel in payload.channels.into_iter() {
                        store.channels.insert(channel.into());
                    }
                    for role in payload.server_roles.into_iter() {
                        store.server_roles.insert(role.into());
                    }
                    for member in payload.server_members.into_iter() {
                        store.server_members.insert(member, store);
                    }
                    for presence in payload.presences.into_iter() {
                        store.user_presences.insert(presence.into());
                    }

                    store.account.set_user(payload.user);
                });

                println!("Authenticated!");
            }
            Err(error) => eprintln!("Could not parse authenticated payload: {error}"),
        }
    }

    pub fn connect(&mut self, token: String, store: AppState) {
        self.token = Some(token.clone());
        let (cmd_tx, cmd_rx) = mpsc::channel::<OutgoingCmd>(SOCKET_QUEUE_CAPACITY);
        self.cmd_tx = Some(cmd_tx);

        let (event_tx, mut event_rx) = mpsc::channel::<(String, String)>(SOCKET_QUEUE_CAPACITY);
        let event_store = store.clone();

        nsh_core::prelude::spawn(async move {
            while let Some((event, payload)) = event_rx.recv().await {
                match event.as_str() {
                    "socket:connected" => {
                        if let Ok(payload) = serde_json::from_str::<Value>(&payload) {
                            let socket_id = payload
                                .get("socket_id")
                                .and_then(Value::as_str)
                                .map(str::to_owned);
                            event_store.account.set_socket_id(socket_id);
                        }
                    }
                    "user:authenticated" => {
                        Socket::handle_user_authenticated(&event_store, payload);
                    }
                    "message:created" => {
                        Socket::handle_message_created(&event_store, payload);
                    }
                    "server:members_fetched" => {
                        Socket::handle_server_members_fetched(&event_store, payload);
                    }
                    _ => println!("Unhandled Payload: {event}"),
                }
            }
        });

        let on_message = move |event: String, payload: String| {
            if let Err(error) = event_tx.try_send((event, payload)) {
                eprintln!("Could not queue socket event: {error}");
            }
        };

        nsh_core::prelude::spawn(async move {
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

fn emit(ws: &mut WsSender, event: &str, payload: Value) -> Result<(), String> {
    let value = json!([event, payload]);
    let s = serde_json::to_string(&value).map_err(|error| error.to_string())?;

    ws.send(WsMessage::Text(format!("42{s}")));
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
fn initialize_tls_provider() {
    static INITIALIZED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    INITIALIZED.get_or_init(|| {
        if rustls::crypto::CryptoProvider::get_default().is_none()
            && rustls::crypto::aws_lc_rs::default_provider()
                .install_default()
                .is_err()
            && rustls::crypto::CryptoProvider::get_default().is_none()
        {
            panic!("failed to install the Rustls crypto provider");
        }
    });
}

async fn run_client(
    token: String,
    mut cmd_rx: mpsc::Receiver<OutgoingCmd>,
    on_message: impl Fn(String, String) + Send + Sync + 'static,
) -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    initialize_tls_provider();

    let (event_tx, mut event_rx) = mpsc::channel::<WsEvent>(SOCKET_QUEUE_CAPACITY);
    let mut ws = ewebsock::ws_connect(
        "wss://nerimity.com/socket.io/?EIO=4&transport=websocket".to_owned(),
        ewebsock::Options::default(),
        Box::new(move |event| match event_tx.try_send(event) {
            Ok(()) => ControlFlow::Continue(()),
            Err(error) => {
                eprintln!("Could not queue incoming WebSocket event: {error}");
                ControlFlow::Continue(())
            }
        }),
    )?;
    let mut last_binary_event = None;

    loop {
        tokio::select! {
            Some(event) = event_rx.recv() => {
                match event {
                    WsEvent::Opened => {}
                    WsEvent::Closed => {
                        ws.close();
                        break;
                    }
                    WsEvent::Error(error) => {
                        eprintln!("WebSocket error: {error}");
                    }
                    WsEvent::Message(WsMessage::Text(text)) => {
                        if text == "2" {
                            ws.send(WsMessage::Text("3".to_owned()));
                        }
                        if text.starts_with('0') {
                            ws.send(WsMessage::Text("40".to_owned()));
                        }
                        if text.starts_with("40") {
                            let raw: String = text.chars().skip(2).collect();
                            let payload: Value  = serde_json::from_str(&raw).unwrap();
                            let socket_id = payload
                                .get("sid")
                                .and_then(Value::as_str)
                                .map(str::to_owned);
                            on_message(
                                "socket:connected".to_owned(),
                                json!({"socket_id": socket_id}).to_string(),
                            );
                            emit(&mut ws, "user:authenticate", json!({"token": token, "compression": "zstd", "partial": true}))?;
                        }
                        if text.starts_with("451-") {
                            let raw: String = text.chars().skip(4).collect();
                            let payload: Value  = serde_json::from_str(&raw).unwrap();
                            if let Some(event) = payload.get(0).and_then(Value::as_str) {
                                last_binary_event = Some(event.to_owned());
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
                    WsEvent::Message(WsMessage::Binary(binary)) => {
                        let original = decompress(&binary).expect("valid zstd frame");
                        match String::from_utf8(original) {
                            Ok(text) => {
                                if let Some(event) = last_binary_event.clone() {
                                    on_message(event, text);
                                }
                            }
                            Err(error) => println!("decompressed binary is not valid UTF-8: {error}"),
                        }
                    }
                    WsEvent::Message(WsMessage::Unknown(message)) => {
                        println!("Unhandled WebSocket message: {message}");
                    }
                    WsEvent::Message(WsMessage::Ping(_) | WsMessage::Pong(_)) => {}
                }
            }
            Some(cmd) = cmd_rx.recv() => {
                match cmd {
                    OutgoingCmd::SendText(msg) => {
                        ws.send(WsMessage::Text(msg));
                    }
                    OutgoingCmd::Emit(event, payload) => {
                        emit(&mut ws, event, payload)?;
                    },
                    OutgoingCmd::Close => {
                        ws.close();
                        break;
                    }
                }
            }
            else => break,
        }
    }

    Ok(())
}
