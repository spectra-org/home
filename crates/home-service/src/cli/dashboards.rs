//! `spectra-home dashboards [--json]` (read only): connects to Home
//! Assistant itself with the configured token (no service needed) and
//! prints every dashboard's shape: kind, mode, strategy, views, a card
//! type histogram, how many entity ids it names. No states, no ids.

use std::sync::Arc;

use anyhow::{Context, anyhow};
use spectra_home_core::{config, paths};
use spectra_secret::SecretStore;

use crate::dashboards;
use crate::homeassistant::dashboards::fetch;

pub async fn dashboards(json: bool) -> anyhow::Result<()> {
    let cfg = config::load(&config::source(&paths::env))?;
    let url = cfg
        .url
        .clone()
        .context("no url set (home.toml or [home]); run `spectra-home login <url>`")?;
    let secrets: Arc<dyn SecretStore> = Arc::new(spectra_secret::Keyring::session("Spectra home"));
    let token = crate::run::token(&cfg, &secrets)
        .await
        .map_err(anyhow::Error::msg)?;
    let raw = fetch(&url, &token).await.map_err(|e| anyhow!("{e}"))?;
    drop(token);
    let mut list: Vec<_> = raw.iter().map(dashboards::summarize).collect();
    dashboards::sort(&mut list);
    if json {
        println!("{}", serde_json::to_string_pretty(&list)?);
    } else {
        print!("{}", dashboards::render(&list));
    }
    Ok(())
}
