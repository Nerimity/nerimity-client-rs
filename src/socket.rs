use fast_websocket_client::{WebSocket, WebSocketClientError};
use tokio::time::{Duration, sleep};

pub struct Socket {
    token: Option<String>,
}

impl Socket {
    pub fn new() -> Self {
        Self { token: None }
    }
    pub fn connect(&mut self, token: String) {
        println!("hello");
        self.token = Some(token);
        tokio::spawn(async move {
            println!("world");
            let ws = WebSocket::new("wss://echo.websocket.org").await.unwrap();
        });
    }
}
