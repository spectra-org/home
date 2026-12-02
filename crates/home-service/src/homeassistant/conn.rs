//! One authenticated WebSocket to Home Assistant: open (TCP, TLS, upgrade,
//! `auth`), send and receive JSON messages, number requests. The token is
//! sent once and never kept or put in an error.

use async_tungstenite::WebSocketStream;
use async_tungstenite::tungstenite::Message;
use serde_json::{Value, json};
use spectra_rt::stream::StreamExt;
use spectra_rt::time::{Duration, timeout};

use super::endpoint::Endpoint;
use super::transport::{self, Stream};
use crate::provider::HomeError;

const SEND_TIMEOUT: Duration = Duration::from_secs(10);

pub(crate) struct Conn {
    ws: WebSocketStream<Stream>,
    next_id: u64,
}

/// Connects to `base` (`http(s)://host[:port][/prefix]`) and authenticates;
/// gives the connection and the server's `ha_version`.
pub(crate) async fn open(base: &str, token: &str) -> Result<(Conn, Option<String>), HomeError> {
    let ep = Endpoint::parse(base).map_err(HomeError::Protocol)?;
    let stream = transport::connect(&ep).await?;
    let (ws, _) = async_tungstenite::client_async(ep.ws_url(), stream)
        .await
        .map_err(|e| HomeError::Unreachable(format!("WebSocket: {e}")))?;
    let mut conn = Conn { ws, next_id: 1 };
    let hello = conn.recv().await?;
    if hello["type"] != "auth_required" {
        return Err(HomeError::Protocol(format!(
            "expected auth_required, got {}",
            hello["type"]
        )));
    }
    conn.send(json!({ "type": "auth", "access_token": token }))
        .await?;
    let reply = conn.recv().await?;
    match reply["type"].as_str() {
        Some("auth_ok") => {
            let version = reply["ha_version"]
                .as_str()
                .or(hello["ha_version"].as_str());
            Ok((conn, version.map(str::to_string)))
        }
        Some("auth_invalid") => Err(HomeError::Auth(
            reply["message"]
                .as_str()
                .unwrap_or("auth_invalid")
                .to_string(),
        )),
        _ => Err(HomeError::Protocol(format!(
            "expected auth_ok, got {}",
            reply["type"]
        ))),
    }
}

impl Conn {
    /// The id for the next request.
    pub fn id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub async fn send(&mut self, msg: Value) -> Result<(), HomeError> {
        match timeout(SEND_TIMEOUT, self.ws.send(Message::text(msg.to_string()))).await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(HomeError::Unreachable(format!("send: {e}"))),
            Err(_) => Err(HomeError::Unreachable("send timed out".into())),
        }
    }

    /// Sends `msg` with a new `id`; gives the id.
    pub async fn request(&mut self, mut msg: Value) -> Result<u64, HomeError> {
        let id = self.id();
        msg["id"] = json!(id);
        self.send(msg).await?;
        Ok(id)
    }

    /// The next JSON message (control frames skipped). Cancel-safe: nothing
    /// is awaited after a message is taken off the socket.
    pub async fn recv(&mut self) -> Result<Value, HomeError> {
        loop {
            let msg = match self.ws.next().await {
                Some(Ok(m)) => m,
                Some(Err(e)) => return Err(HomeError::Unreachable(format!("receive: {e}"))),
                None => return Err(HomeError::Unreachable("connection closed".into())),
            };
            match msg {
                Message::Text(t) => {
                    return serde_json::from_str(&t)
                        .map_err(|e| HomeError::Protocol(format!("bad JSON: {e}")));
                }
                Message::Close(_) => {
                    return Err(HomeError::Unreachable("connection closed".into()));
                }
                _ => continue,
            }
        }
    }

    /// Sends a request and waits for its `result` (other messages are
    /// dropped: only for short one-shot connections like the login).
    pub async fn call(&mut self, msg: Value) -> Result<Value, HomeError> {
        result(&self.reply(msg).await?)
    }

    /// `call`, but the whole `result` message (success or not), so the
    /// caller can read an error's `code`.
    pub async fn reply(&mut self, msg: Value) -> Result<Value, HomeError> {
        let id = self.request(msg).await?;
        loop {
            let reply = self.recv().await?;
            if reply["type"] == "result" && reply["id"] == json!(id) {
                return Ok(reply);
            }
        }
    }

    pub async fn close(mut self) {
        let _ = timeout(SEND_TIMEOUT, self.ws.close(None)).await;
    }
}

/// A `result` message's `result`, or its error message as `Protocol`.
pub(crate) fn result(reply: &Value) -> Result<Value, HomeError> {
    if reply["success"] == true {
        Ok(reply["result"].clone())
    } else {
        Err(HomeError::Protocol(error_text(reply)))
    }
}

pub(crate) fn error_text(reply: &Value) -> String {
    let e = &reply["error"];
    match (e["code"].as_str(), e["message"].as_str()) {
        (_, Some(m)) => m.to_string(),
        (Some(c), None) => c.to_string(),
        _ => "failed".to_string(),
    }
}
