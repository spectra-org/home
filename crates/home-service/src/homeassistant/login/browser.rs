//! HA's OAuth in the browser: a loopback listener on 127.0.0.1:<random>
//! is both the client id (`http://127.0.0.1:<port>/`) and the redirect
//! (`…/cb`), so HA needs no client page; `state` is random.

use anyhow::{Context, anyhow, bail};
use spectra_rt::io::{AsyncReadExt, AsyncWriteExt};
use spectra_rt::tcp::{TcpListener, TcpStream};
use spectra_rt::time::{Duration, timeout};

use super::form::{self, encode};
use super::{Tokens, base_url, http};

const LOGIN_TIMEOUT: Duration = Duration::from_secs(5 * 60);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const DONE_PAGE: &str = "<!doctype html><meta charset=utf-8><title>Spectra</title>\
<p style=\"font-family:sans-serif\">Signed in to Home Assistant, you can close this tab.</p>";

fn client_id(port: u16) -> String {
    format!("http://127.0.0.1:{port}/")
}

/// The page to open: `<base>/auth/authorize?…`.
pub fn authorize_url(base: &str, port: u16, state: &str) -> String {
    let base = base_url(base).unwrap_or_else(|_| base.trim_end_matches('/').to_string());
    let id = client_id(port);
    format!(
        "{base}/auth/authorize?response_type=code&client_id={}&redirect_uri={}&state={}",
        encode(&id),
        encode(&format!("{id}cb")),
        encode(state)
    )
}

/// A browser login under way: the loopback listener waits for HA's
/// redirect back (the app shows `url` and waits on `finish`).
pub struct Pending {
    pub url: String,
    base: String,
    listener: TcpListener,
    port: u16,
    state: String,
}

/// Starts a browser login: the loopback listener and the page to open.
pub async fn start(base: &str) -> anyhow::Result<Pending> {
    let base = base_url(base)?;
    let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
    let port = listener.local_addr()?.port();
    let state = random_state()?;
    Ok(Pending {
        url: authorize_url(&base, port, &state),
        base,
        listener,
        port,
        state,
    })
}

impl Pending {
    /// Waits up to 5 minutes for HA's redirect back and swaps the code for
    /// tokens.
    pub async fn finish(self) -> anyhow::Result<Tokens> {
        let code = timeout(LOGIN_TIMEOUT, wait_for_code(&self.listener, &self.state))
            .await
            .map_err(|_| anyhow!("no login within 5 minutes"))??;
        drop(self.listener);
        http::exchange(&self.base, &code, &client_id(self.port)).await
    }
}

/// Opens the login in the browser (`open` gets the URL), waits up to 5
/// minutes for HA's redirect back and swaps the code for tokens.
pub async fn browser_login(
    base: &str,
    open: impl Fn(&str) -> std::io::Result<()>,
) -> anyhow::Result<Tokens> {
    let p = start(base).await?;
    open(&p.url).context("opening the browser")?;
    p.finish().await
}

fn random_state() -> anyhow::Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| anyhow!("random: {e}"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// Accepts until a `GET /cb` with our state comes: its code (or HA's error).
async fn wait_for_code(listener: &TcpListener, state: &str) -> anyhow::Result<String> {
    loop {
        let (mut stream, _) = listener.accept().await?;
        let Ok(Ok(target)) = timeout(REQUEST_TIMEOUT, read_target(&mut stream)).await else {
            continue;
        };
        let (path, query) = target.split_once('?').unwrap_or((&target, ""));
        let q = form::parse(query);
        if path != "/cb" || form::get(&q, "state") != Some(state) {
            reply(&mut stream, "404 Not Found", "Not found").await;
            continue;
        }
        if let Some(code) = form::get(&q, "code") {
            reply(&mut stream, "200 OK", DONE_PAGE).await;
            return Ok(code.to_string());
        }
        let error = form::get(&q, "error").unwrap_or("no code").to_string();
        reply(
            &mut stream,
            "400 Bad Request",
            "Login failed, see the terminal.",
        )
        .await;
        bail!("login refused: {error}");
    }
}

/// The request target of a `GET` (the head is read up to 8 KiB).
async fn read_target(stream: &mut TcpStream) -> anyhow::Result<String> {
    let mut head = Vec::new();
    let mut buf = [0u8; 1024];
    while !head.windows(4).any(|w| w == b"\r\n\r\n") {
        let n = stream.read(&mut buf).await?;
        if n == 0 || head.len() > 8192 {
            bail!("bad request");
        }
        head.extend_from_slice(&buf[..n]);
    }
    let line = String::from_utf8_lossy(&head);
    let mut parts = line.lines().next().unwrap_or_default().split(' ');
    match (parts.next(), parts.next()) {
        (Some("GET"), Some(target)) => Ok(target.to_string()),
        _ => bail!("not a GET"),
    }
}

async fn reply(stream: &mut TcpStream, status: &str, body: &str) {
    let msg = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(msg.as_bytes()).await;
    let _ = stream.flush().await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_has_loopback_client_and_redirect() {
        let u = authorize_url("https://home.example.org/", 4567, "abc");
        assert_eq!(
            u,
            "https://home.example.org:443/auth/authorize?response_type=code\
             &client_id=http%3A%2F%2F127%2E0%2E0%2E1%3A4567%2F\
             &redirect_uri=http%3A%2F%2F127%2E0%2E0%2E1%3A4567%2Fcb&state=abc"
        );
    }
}
