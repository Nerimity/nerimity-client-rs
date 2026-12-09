use fast_websocket_client::{WebSocket, WebSocketBuilder, WebSocketClientError};
use rust_zstd::decompress;
use serde_json::{Value, json};
use std::sync::{Arc, OnceLock};
use tokio::{
    runtime::{Builder, Runtime},
    sync::{Mutex, mpsc},
};

fn runtime() -> &'static Runtime {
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

pub struct Socket {
    token: Option<String>,
    cmd_tx: Option<mpsc::UnboundedSender<OutgoingCmd>>,
}

impl Socket {
    pub fn new() -> Self {
        Self {
            token: None,
            cmd_tx: None,
        }
    }

    pub fn connect(&mut self, token: String) {
        self.token = Some(token.clone());
        let (cmd_tx, cmd_rx) = mpsc::unbounded_channel::<OutgoingCmd>();
        self.cmd_tx = Some(cmd_tx);

        runtime().spawn(async move {
            println!("Hello World!");
            if let Err(error) = run_client(token, cmd_rx).await {
                println!("WebSocket client failed: {error}");
            }
        });
    }

    pub fn send(&self, payload: String) {
        if let Some(tx) = &self.cmd_tx {
            let _ = tx.send(OutgoingCmd::SendText(payload));
        }
    }

    pub fn close(&self) {
        if let Some(tx) = &self.cmd_tx {
            let _ = tx.send(OutgoingCmd::Close);
        }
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
    mut cmd_rx: mpsc::UnboundedReceiver<OutgoingCmd>,
) -> Result<(), WebSocketClientError> {
    let (in_tx, mut in_rx) = mpsc::unbounded_channel::<Incoming>();
    let close_tx = in_tx.clone();

    let last_binary_event = Arc::new(Mutex::new(None));
    let binary_event = Arc::clone(&last_binary_event);

    let ws = WebSocketBuilder::new()
        .on_binary(move |b| {
            let last_binary_event = Arc::clone(&binary_event);
            async move {
                let original = decompress(&b).expect("valid zstd frame");

                match String::from_utf8(original) {
                    Ok(_text) => {
                        if let Some(event) = last_binary_event.lock().await.clone() {
                            println!("binary {event}");
                        }
                    }
                    Err(error) => println!("decompressed binary is not valid UTF-8: {error}"),
                }
            }
        })
        .on_message(move |text| {
            let in_tx = in_tx.clone();
            async move {
                let _ = in_tx.send(Incoming::Text(text));
            }
        })
        .on_close(move |_| {
            let close_tx = close_tx.clone();
            async move {
                println!("close");
                let _ = close_tx.send(Incoming::Closed);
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
                        } else if text.starts_with('0') {
                            ws.send("40").await?;
                        } else if text.starts_with("40") {
                            emit(&ws, "user:authenticate", json!({"token": token, "compression": "zstd", "partial": true})).await?;
                        } else if text.starts_with("451-") {
                            let raw: String = text.chars().skip(4).collect();
                            let payload: Value  = serde_json::from_str(&raw).unwrap();
                            *last_binary_event.lock().await = Some(payload[0].clone().to_string());
                        }
                        println!("text: {text}");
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
