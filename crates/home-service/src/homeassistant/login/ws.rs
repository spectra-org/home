//! The login's WebSocket requests: a long-lived token and a check.

use anyhow::anyhow;
use serde_json::json;

use super::Check;
use crate::homeassistant::conn::{self, Conn};
use crate::homeassistant::registries::{self, Part};
use crate::provider::HomeError;

/// Valid for ten years (HA's `lifespan` is in days).
const LIFESPAN_DAYS: u32 = 3650;

async fn open(base: &str, token: &str) -> anyhow::Result<(Conn, Option<String>)> {
    conn::open(base, token).await.map_err(err)
}

fn err(e: HomeError) -> anyhow::Error {
    anyhow!("{e}")
}

/// Asks HA for a long-lived token named `client_name` (shown in the
/// profile under Security), with the short `access` token.
pub async fn long_lived(base: &str, access: &str, client_name: &str) -> anyhow::Result<String> {
    let (mut conn, _) = open(base, access).await?;
    let msg = json!({
        "type": "auth/long_lived_access_token",
        "client_name": client_name,
        "lifespan": LIFESPAN_DAYS,
    });
    let reply = conn.call(msg).await.map_err(err);
    conn.close().await;
    reply?
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| anyhow!("long-lived token reply is not a string"))
}

/// Connects with `token`: the user, the version and the areas.
pub async fn check(base: &str, token: &str) -> anyhow::Result<Check> {
    let (mut conn, version) = open(base, token).await?;
    let reply = async {
        let user = conn.call(json!({ "type": "auth/current_user" })).await?;
        let areas = conn.call(json!({ "type": Part::Areas.command() })).await?;
        Ok::<_, HomeError>((user, areas))
    }
    .await;
    conn.close().await;
    let (user, areas) = reply.map_err(err)?;
    Ok(Check {
        user: user["name"].as_str().map(str::to_string),
        version,
        areas: areas
            .as_array()
            .into_iter()
            .flatten()
            .map(registries::area)
            .collect(),
    })
}
