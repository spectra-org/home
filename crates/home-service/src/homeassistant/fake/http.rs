//! The fake's front door: reads the request head, hands `/api/websocket`
//! to `ws` (with the head put back) and answers the login endpoints.

use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};

use serde_json::json;
use spectra_rt::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use spectra_rt::tcp::TcpStream;

use super::{FakeHa, REFRESH, ws};
use crate::homeassistant::login::form;

pub(super) async fn serve(mut stream: TcpStream, ha: FakeHa) {
    let Some((head, body_start)) = read_head(&mut stream).await else {
        return;
    };
    let text = String::from_utf8_lossy(&head[..body_start]).into_owned();
    let mut first = text.lines().next().unwrap_or_default().split(' ');
    let (method, path) = (
        first.next().unwrap_or_default(),
        first.next().unwrap_or_default(),
    );
    if path.ends_with("/api/websocket") {
        let stream = Rewind {
            pre: head,
            pos: 0,
            inner: stream,
        };
        if let Ok(socket) = async_tungstenite::accept_async(stream).await {
            ws::serve(socket, ha).await;
        }
        return;
    }
    let length = text
        .lines()
        .find_map(|l| {
            l.to_ascii_lowercase()
                .strip_prefix("content-length:")
                .map(|v| v.trim().to_string())
        })
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
    let mut body = head[body_start..].to_vec();
    while body.len() < length {
        let mut buf = [0u8; 1024];
        match stream.read(&mut buf).await {
            Ok(0) | Err(_) => return,
            Ok(n) => body.extend_from_slice(&buf[..n]),
        }
    }
    let pairs = form::parse(&String::from_utf8_lossy(&body));
    let (status, reply) = match (method, path) {
        ("POST", "/auth/token") => token(&ha, pairs),
        // Test connection.
        ("GET", "/manifest.json") => (
            "200 OK",
            json!({ "name": "Home Assistant", "short_name": "Assistant" }).to_string(),
        ),
        ("GET", "/api/config") => {
            let inner = ha.lock();
            let token = text.lines().find_map(|l| {
                let (k, v) = l.split_once(':')?;
                k.eq_ignore_ascii_case("authorization")
                    .then(|| v.trim().strip_prefix("Bearer ").map(str::to_string))?
            });
            if token.is_some_and(|t| inner.accepts(&t)) {
                ("200 OK", json!({ "version": inner.version }).to_string())
            } else {
                ("401 Unauthorized", "401: Unauthorized".into())
            }
        }
        ("POST", "/auth/revoke") => {
            let t = form::get(&pairs, "token").unwrap_or_default().to_string();
            ha.lock().revoked.push(t);
            ("200 OK", String::new())
        }
        _ => ("404 Not Found", String::new()),
    };
    let msg = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
        reply.len()
    );
    let _ = stream.write_all(msg.as_bytes()).await;
    let _ = stream.flush().await;
}

fn token(ha: &FakeHa, pairs: Vec<(String, String)>) -> (&'static str, String) {
    let mut inner = ha.lock();
    let ok = form::get(&pairs, "grant_type") == Some("authorization_code")
        && form::get(&pairs, "code") == Some(inner.code.as_str())
        && form::get(&pairs, "client_id").is_some();
    inner.token_forms.push(pairs);
    if !ok {
        return (
            "400 Bad Request",
            json!({ "error": "invalid_request" }).to_string(),
        );
    }
    let reply = json!({ "access_token": inner.token, "refresh_token": REFRESH,
                        "token_type": "Bearer", "expires_in": 1800 });
    ("200 OK", reply.to_string())
}

/// The head (and whatever came after it) and where the body starts.
async fn read_head(stream: &mut TcpStream) -> Option<(Vec<u8>, usize)> {
    let mut head = Vec::new();
    let mut buf = [0u8; 1024];
    loop {
        if let Some(i) = head.windows(4).position(|w| w == b"\r\n\r\n") {
            return Some((head, i + 4));
        }
        let n = stream.read(&mut buf).await.ok()?;
        if n == 0 || head.len() > 65536 {
            return None;
        }
        head.extend_from_slice(&buf[..n]);
    }
}

/// A stream that first gives back bytes already read.
pub(super) struct Rewind {
    pre: Vec<u8>,
    pos: usize,
    inner: TcpStream,
}

impl AsyncRead for Rewind {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut [u8],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        if this.pos < this.pre.len() {
            let n = buf.len().min(this.pre.len() - this.pos);
            buf[..n].copy_from_slice(&this.pre[this.pos..this.pos + n]);
            this.pos += n;
            return Poll::Ready(Ok(n));
        }
        Pin::new(&mut this.inner).poll_read(cx, buf)
    }
}

impl AsyncWrite for Rewind {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.get_mut().inner).poll_write(cx, buf)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.get_mut().inner).poll_flush(cx)
    }

    fn poll_close(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.get_mut().inner).poll_close(cx)
    }
}
