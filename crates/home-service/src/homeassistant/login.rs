//! Login helpers for `spectra-home login`: HA's OAuth flow in the
//! browser (`browser`: a one-shot loopback listener as client id and
//! redirect, no PKCE), the code exchange and revocation over HTTP (`http`),
//! then a long-lived token and a check over the WebSocket (`ws`). Nothing
//! here logs or keeps a token; storing it is the caller's job.

mod browser;
pub(crate) mod form;
mod http;
mod ws;

pub use browser::{Pending, authorize_url, browser_login, start};
pub use http::revoke;
pub use ws::{check, long_lived};

use crate::provider::Area;

/// The short session from the browser login.
#[derive(Clone, PartialEq, Eq)]
pub struct Tokens {
    pub access: String,
    pub refresh: String,
}

impl std::fmt::Debug for Tokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Tokens { .. }")
    }
}

/// What `check` found with a token.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Check {
    /// The HA user's name.
    pub user: Option<String>,
    pub version: Option<String>,
    pub areas: Vec<Area>,
}

/// `http(s)://host:port[/prefix]` from what the user typed.
pub(crate) fn base_url(base: &str) -> anyhow::Result<String> {
    super::endpoint::Endpoint::parse(base)
        .map(|e| e.http_base())
        .map_err(anyhow::Error::msg)
}
