//! A Lovelace dashboard as ours: views (masonry
//! and sections; panel and sidebar read as masonry; strategy views left
//! out), blocks, cards (`card`). Pure: the adapter fetches, the worker
//! adds the states.

use serde_json::Value;
use spectra_home_core::model::{HomeBoardSection, HomeBoardView, HomeCard, HomeDashboard};

use super::card;
use super::template::{self, Fill};
use crate::provider::Template;

/// A dashboard as `lovelace/dashboards/list` lists it, with its config
/// (`Err`: HA's error code; `None`: not fetched).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Listed {
    pub url_path: String,
    pub title: Option<String>,
    pub icon: Option<String>,
    pub sidebar: bool,
    pub config: Option<Result<Value, String>>,
}

/// A dashboard to show, the entity ids its cards name (placeholders
/// aside) in card order, the templates its cards need rendered and where
/// their results go (`template`).
#[derive(Clone, Debug, PartialEq)]
pub struct Board {
    pub dash: HomeDashboard,
    pub ids: Vec<String>,
    pub templates: Vec<Template>,
    pub fills: Vec<Fill>,
}

fn text(v: &Value) -> Option<String> {
    v.as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(Into::into)
}

/// Takes a leading heading as the block's title.
fn section(mut cards: Vec<HomeCard>, span: u32) -> HomeBoardSection {
    let (mut title, mut icon) = (None, None);
    if cards.first().is_some_and(|c| c.kind == "heading") {
        let h = cards.remove(0);
        title = h.text;
        icon = h.icon;
    }
    HomeBoardSection {
        title,
        icon,
        span,
        cards,
    }
}

/// Masonry: a block per heading-like card and the cards after it.
fn masonry(cards: &Value) -> Vec<HomeBoardSection> {
    let mut out = Vec::new();
    let mut cur: Vec<HomeCard> = Vec::new();
    for c in cards.as_array().into_iter().flatten() {
        if card::starts_block(c) && !cur.is_empty() {
            out.push(section(std::mem::take(&mut cur), 1));
        }
        card::convert(c, &mut cur);
    }
    if !cur.is_empty() {
        out.push(section(cur, 1));
    }
    out
}

fn sections(list: &Value) -> Vec<HomeBoardSection> {
    list.as_array()
        .into_iter()
        .flatten()
        .map(|s| {
            let mut cards = Vec::new();
            if let Some(t) = text(&s["title"]) {
                cards.push(card::heading(t, None));
            }
            for c in s["cards"].as_array().into_iter().flatten() {
                card::convert(c, &mut cards);
            }
            let span = s["column_span"].as_u64().unwrap_or(1).clamp(1, 4) as u32;
            section(cards, span)
        })
        .collect()
}

fn view(v: &Value, index: usize, link: Option<&str>) -> Option<HomeBoardView> {
    if v["strategy"].is_object() {
        return None;
    }
    let is_sections = v["type"] == "sections" || (v["type"].is_null() && v["sections"].is_array());
    let mut list = if is_sections {
        sections(&v["sections"])
    } else {
        masonry(&v["cards"])
    };
    list.retain(|s| !s.cards.is_empty() || s.title.is_some());
    if list.is_empty() {
        return None;
    }
    let path = text(&v["path"]).unwrap_or_else(|| index.to_string());
    Some(HomeBoardView {
        title: text(&v["title"]),
        icon: text(&v["icon"]),
        layout: if is_sections { "sections" } else { "masonry" }.into(),
        link: link.map(|l| format!("{l}/{path}")),
        max_columns: v["max_columns"]
            .as_u64()
            .filter(|_| is_sections)
            .map(|n| n.clamp(1, 12) as u32),
        sections: list,
    })
}

fn shows(c: &HomeCard) -> bool {
    c.kind != "unsupported" && c.kind != "heading"
}

/// The dashboard as ours, or `None` when it has nothing we render (empty,
/// a strategy, only placeholders, no config). `base`: HA's address.
pub fn convert(l: &Listed, base: Option<&str>) -> Option<Board> {
    let cfg = l.config.as_ref()?.as_ref().ok()?;
    if cfg["strategy"].is_object() {
        return None;
    }
    let link = base.map(|b| format!("{}/{}", b.trim_end_matches('/'), l.url_path));
    let mut views: Vec<_> = cfg["views"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .filter_map(|(i, v)| view(v, i, link.as_deref()))
        .collect();
    let cards = || {
        views
            .iter()
            .flat_map(|v| v.sections.iter())
            .flat_map(|s| s.cards.iter())
    };
    if !cards().any(shows) {
        return None;
    }
    let mut ids: Vec<String> = Vec::new();
    for e in cards()
        .filter(|c| shows(c))
        .filter_map(|c| c.entity.clone())
    {
        if !ids.contains(&e) {
            ids.push(e);
        }
    }
    let title = l
        .title
        .clone()
        .or_else(|| text(&cfg["title"]))
        .unwrap_or_else(|| match l.url_path.as_str() {
            "lovelace" => "Dashboard".into(),
            p => p.into(),
        });
    let (templates, fills) = template::extract(&mut views);
    Some(Board {
        templates,
        fills,
        dash: HomeDashboard {
            id: l.url_path.clone(),
            title,
            icon: l.icon.clone(),
            link,
            views,
            entities: Vec::new(),
        },
        ids,
    })
}
