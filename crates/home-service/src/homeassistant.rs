//! The Home Assistant adapter: the WebSocket API behind the
//! `HomeProvider` port, and the login flow (OAuth in the browser, then a
//! long-lived token).
//!
//! `HaProvider::connect` opens `ws(s)://…/api/websocket` (TCP, rustls for
//! https), authenticates, subscribes the three registry events and hands
//! the socket to a task (`session`). Tests: `fake::FakeHa`, a fake server.

mod boards;
mod conn;
pub mod dashboards;
mod diff;
mod endpoint;
#[cfg(test)]
pub(crate) mod fake;
pub mod login;
mod registries;
mod session;
mod templates;
#[cfg(test)]
mod tests;
mod transport;

use serde_json::json;
use spectra_rt::BoxFuture;
use spectra_rt::time::{Duration, timeout};

use crate::provider::{HomeError, HomeProvider, Session};
use session::Keepalive;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);

/// The adapter. Stateless: every `connect` is a new session.
#[derive(Clone, Copy, Debug, Default)]
pub struct HaProvider;

impl HomeProvider for HaProvider {
    fn connect<'a>(
        &'a self,
        url: &'a str,
        token: &'a str,
    ) -> BoxFuture<'a, Result<Session, HomeError>> {
        Box::pin(async move {
            match timeout(CONNECT_TIMEOUT, connect(url, token, Keepalive::default())).await {
                Ok(r) => r,
                Err(_) => Err(HomeError::Unreachable("connect timed out".into())),
            }
        })
    }
}

/// `HaProvider::connect` with its own keepalive (tests: short ones).
pub(crate) async fn connect(
    url: &str,
    token: &str,
    keepalive: Keepalive,
) -> Result<Session, HomeError> {
    let (mut conn, version) = conn::open(url, token).await?;
    let mut subs = Vec::new();
    for event in registries::EVENTS {
        let msg = json!({ "type": "subscribe_events", "event_type": event });
        subs.push(conn.request(msg).await?);
    }
    let msg = json!({ "type": "subscribe_events", "event_type": boards::EVENT });
    let board_sub = Some(conn.request(msg).await?);
    Ok(session::start(conn, version, subs, board_sub, keepalive))
}
