//! Loading the dashboards inside a session:
//! `lovelace/dashboards/list`, then `lovelace/config` for the default
//! dashboard and every listed one; done when every config has answered.
//! `lovelace_updated` (subscribed at connect) asks for a new load.

use serde_json::{Value, json};

use crate::dashboards::board::Listed;

/// The event HA fires when a dashboard's config is saved.
pub(crate) const EVENT: &str = "lovelace_updated";

pub(crate) fn list_request() -> Value {
    json!({ "type": "lovelace/dashboards/list" })
}

/// `lovelace/config` for a url path (`lovelace`: the default one, asked
/// with `url_path: null`).
pub(crate) fn config_request(url_path: &str) -> Value {
    let path = if url_path == "lovelace" {
        Value::Null
    } else {
        json!(url_path)
    };
    json!({ "type": "lovelace/config", "url_path": path, "force": false })
}

fn text(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

/// The default dashboard, then the list's (HA's sidebar order). A failed
/// list (a non-admin user) gives the default one only.
pub(crate) fn listed(list: Option<&Value>) -> Vec<Listed> {
    let mut out = vec![Listed {
        url_path: "lovelace".into(),
        sidebar: true,
        ..Listed::default()
    }];
    for d in list.and_then(Value::as_array).into_iter().flatten() {
        let Some(url_path) = text(&d["url_path"]) else {
            continue;
        };
        out.push(Listed {
            url_path,
            title: text(&d["title"]),
            icon: text(&d["icon"]),
            sidebar: d["show_in_sidebar"].as_bool().unwrap_or(true),
            config: None,
        });
    }
    out
}

/// A load while its configs come in.
pub(crate) struct Load {
    pub list: Vec<Listed>,
    pub waiting: usize,
}

impl Load {
    /// Sets one config (`reply`: the `result` message); true when the
    /// last one is in.
    pub fn set(&mut self, index: usize, reply: &Value) -> bool {
        if let Some(l) = self.list.get_mut(index) {
            l.config = Some(if reply["success"] == true {
                Ok(reply["result"].clone())
            } else {
                Err(text(&reply["error"]["code"]).unwrap_or_else(|| "failed".into()))
            });
        }
        self.waiting = self.waiting.saturating_sub(1);
        self.waiting == 0
    }
}
