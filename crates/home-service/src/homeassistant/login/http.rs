//! `/auth/token` and `/auth/revoke` (form POSTs). ureq (blocking, on a
//! blocking thread): already the workspace's HTTP client, rustls included.

use anyhow::{Context, anyhow};
use serde_json::Value;
use spectra_rt::time::Duration;

use super::{Tokens, base_url};

const TIMEOUT: Duration = Duration::from_secs(15);

async fn post_form(url: String, form: Vec<(&'static str, String)>) -> anyhow::Result<String> {
    let target = url.clone();
    spectra_rt::spawn_blocking(move || {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .build()
            .into();
        let mut resp = agent.post(&target).send_form(form)?;
        resp.body_mut().read_to_string()
    })
    .await
    .map_err(|e| anyhow!("{e}"))?
    .map_err(|e: ureq::Error| anyhow!("{url}: {e}"))
}

/// Swaps the authorization code for tokens.
pub(crate) async fn exchange(base: &str, code: &str, client_id: &str) -> anyhow::Result<Tokens> {
    let url = format!("{}/auth/token", base_url(base)?);
    let form = vec![
        ("grant_type", "authorization_code".to_string()),
        ("code", code.to_string()),
        ("client_id", client_id.to_string()),
    ];
    let body = post_form(url, form).await?;
    let v: Value = serde_json::from_str(&body).context("token reply is not JSON")?;
    let field = |k: &str| v[k].as_str().map(str::to_string);
    match (field("access_token"), field("refresh_token")) {
        (Some(access), Some(refresh)) => Ok(Tokens { access, refresh }),
        _ => Err(anyhow!("token reply without access_token or refresh_token")),
    }
}

/// Ends the session the refresh token belongs to (`/auth/revoke`).
pub async fn revoke(base: &str, refresh: &str) -> anyhow::Result<()> {
    let url = format!("{}/auth/revoke", base_url(base)?);
    post_form(url, vec![("token", refresh.to_string())]).await?;
    Ok(())
}
