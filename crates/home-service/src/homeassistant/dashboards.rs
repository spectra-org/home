//! Reading the dashboards (read only): `get_panels`, then
//! `lovelace/config` for every Lovelace panel, on one short connection.

use serde_json::{Value, json};

use super::conn::{self, Conn, error_text};
use crate::dashboards::Raw;
use crate::provider::HomeError;

/// Every panel HA's sidebar knows, Lovelace ones with their config.
pub async fn fetch(base: &str, token: &str) -> Result<Vec<Raw>, HomeError> {
    let (mut c, _) = conn::open(base, token).await?;
    let r = read(&mut c).await;
    c.close().await;
    r
}

fn text(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

async fn read(c: &mut Conn) -> Result<Vec<Raw>, HomeError> {
    let panels = c.call(json!({ "type": "get_panels" })).await?;
    let mut out = Vec::new();
    for (key, p) in panels.as_object().into_iter().flatten() {
        let mut raw = Raw {
            url_path: p["url_path"].as_str().unwrap_or(key).to_string(),
            component: p["component_name"].as_str().unwrap_or_default().to_string(),
            title: text(&p["title"]),
            sidebar: p["show_in_sidebar"]
                .as_bool()
                .unwrap_or(p["title"].is_string()),
            mode: text(&p["config"]["mode"]),
            config: None,
        };
        if raw.component == "lovelace" {
            raw.config = Some(config(c, &raw.url_path).await?);
        }
        out.push(raw);
    }
    Ok(out)
}

/// One dashboard's config (the default one is `url_path: null`); a
/// failure gives its error code (`config_not_found`: never saved).
async fn config(c: &mut Conn, url_path: &str) -> Result<Result<Value, String>, HomeError> {
    let path = if url_path == "lovelace" {
        Value::Null
    } else {
        json!(url_path)
    };
    let msg = json!({ "type": "lovelace/config", "url_path": path, "force": false });
    let reply = c.reply(msg).await?;
    Ok(if reply["success"] == true {
        Ok(reply["result"].clone())
    } else {
        Err(text(&reply["error"]["code"]).unwrap_or_else(|| error_text(&reply)))
    })
}
