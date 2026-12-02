//! Home Assistant's dashboards, read only: what `get_panels` lists, and per
//! Lovelace dashboard its strategy, views, sections, badges, a histogram of card
//! types (`custom:*` by name) and how many entity ids it names. No view
//! titles, no states, no entity ids leave this module.
//!
//! The adapter (`homeassistant::dashboards`) fetches `Raw`; `summarize` and
//! `text::render` are pure.

pub mod board;
#[cfg(test)]
pub(crate) mod board_tests;
mod card;
pub mod template;
#[cfg(test)]
pub(crate) mod tests;
mod text;
mod walk;

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

pub use text::render;

/// HA's answer when a storage dashboard was never saved: the frontend then
/// generates it (strategy `original-states`).
pub const NOT_SAVED: &str = "config_not_found";

/// One panel as `get_panels` gives it, with its Lovelace config when it is
/// a Lovelace dashboard (`Err`: the error code, else its message).
#[derive(Clone, Debug, Default)]
pub struct Raw {
    pub url_path: String,
    pub component: String,
    pub title: Option<String>,
    pub sidebar: bool,
    pub mode: Option<String>,
    pub config: Option<Result<Value, String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Summary {
    pub url_path: String,
    pub title: Option<String>,
    /// `lovelace` or `builtin` (energy, map, light, history, …).
    pub kind: String,
    pub component: String,
    pub sidebar: bool,
    pub mode: Option<String>,
    /// The dashboard's strategy (`original-states` when never saved).
    pub strategy: Option<String>,
    pub views: usize,
    pub view_types: BTreeMap<String, usize>,
    pub view_strategies: BTreeMap<String, usize>,
    pub sections: usize,
    pub badges: usize,
    pub cards: BTreeMap<String, usize>,
    pub entities: usize,
    pub error: Option<String>,
}

pub fn summarize(raw: &Raw) -> Summary {
    let lovelace = raw.component == "lovelace";
    let mut s = Summary {
        url_path: raw.url_path.clone(),
        title: raw.title.clone(),
        kind: if lovelace { "lovelace" } else { "builtin" }.into(),
        component: raw.component.clone(),
        sidebar: raw.sidebar,
        mode: raw.mode.clone(),
        ..Summary::default()
    };
    match &raw.config {
        Some(Ok(cfg)) => {
            s.strategy = cfg["strategy"]["type"].as_str().map(str::to_string);
            walk::views(cfg, &mut s);
            s.entities = walk::entities(cfg).len();
        }
        Some(Err(code)) if code == NOT_SAVED => s.strategy = Some("original-states".into()),
        Some(Err(e)) => s.error = Some(e.clone()),
        None => {}
    }
    s
}

/// Lovelace dashboards first (the default one first), then the panels,
/// each by url path.
pub fn sort(list: &mut [Summary]) {
    list.sort_by_key(|s| {
        (
            s.kind != "lovelace",
            s.url_path != "lovelace",
            s.url_path.clone(),
        )
    });
}
