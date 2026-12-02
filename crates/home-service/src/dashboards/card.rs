//! One Lovelace card as ours: HA's core cards we
//! render, the common `custom:*` families mapped, the rest a placeholder.
//! Containers (grid, stacks) give their cards in place; an entities or
//! glance card gives a tile per entity (a titled one a heading first).

use serde_json::Value;
use spectra_home_core::model::HomeCard;

fn text(v: &Value) -> Option<String> {
    v.as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(Into::into)
}

/// `domain.object_id`, lower-case like HA's.
pub(super) fn entity_ok(id: &str) -> bool {
    let ok = |p: &str| {
        !p.is_empty()
            && p.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    };
    id.split_once('.').is_some_and(|(d, o)| ok(d) && ok(o))
}

fn entity_of(c: &Value) -> Option<String> {
    text(&c["entity"]).filter(|e| entity_ok(e))
}

pub(super) fn heading(t: String, icon: Option<String>) -> HomeCard {
    HomeCard {
        kind: "heading".into(),
        text: Some(t),
        icon,
        ..HomeCard::default()
    }
}

fn of(kind: &str, c: &Value, entity: String) -> HomeCard {
    HomeCard {
        kind: kind.into(),
        entity: Some(entity),
        name: text(&c["name"]),
        icon: text(&c["icon"]),
        ..HomeCard::default()
    }
}

/// HA's width for a card in a sections view, of 12: `grid_options.columns`
/// (a number or `full`), else the older `layout_options.grid_columns` (of
/// 4); 0: not set.
pub(super) fn columns(c: &Value) -> u32 {
    let full = |v: &Value| v.as_str() == Some("full");
    let g = &c["grid_options"]["columns"];
    let l = &c["layout_options"]["grid_columns"];
    if full(g) || full(l) {
        12
    } else if let Some(n) = g.as_u64() {
        n.clamp(1, 12) as u32
    } else if let Some(n) = l.as_u64() {
        (n.clamp(1, 4) * 3) as u32
    } else {
        0
    }
}

fn unsupported(t: &str) -> HomeCard {
    HomeCard {
        kind: "unsupported".into(),
        card_type: Some(t.into()),
        ..HomeCard::default()
    }
}

/// The tile features' types (`light-brightness` …).
fn features(c: &Value) -> Vec<String> {
    c["features"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| text(&f["type"]))
        .collect()
}

/// A tile per row of an entities or glance card (a `section` row: a
/// heading; dividers, buttons and the like left out).
fn rows(c: &Value, out: &mut Vec<HomeCard>) {
    for row in c["entities"].as_array().into_iter().flatten() {
        match row {
            Value::String(id) if entity_ok(id) => out.push(of("tile", &Value::Null, id.clone())),
            Value::Object(_) => {
                if let Some(id) = entity_of(row) {
                    out.push(of("tile", row, id));
                } else if row["type"] == "section"
                    && let Some(l) = text(&row["label"])
                {
                    out.push(heading(l, None));
                }
            }
            _ => {}
        }
    }
}

/// A card as ours, appended to `out` (a container: its cards in place);
/// a single card keeps its `grid_options` width.
pub(super) fn convert(c: &Value, out: &mut Vec<HomeCard>) {
    let from = out.len();
    one(c, out);
    let cols = columns(c);
    if cols > 0 && out.len() == from + 1 && out[from].kind != "heading" {
        out[from].columns = cols;
    }
}

fn one(c: &Value, out: &mut Vec<HomeCard>) {
    let t = c["type"].as_str().unwrap_or("?");
    let entity = entity_of(c);
    match (t, entity) {
        ("grid" | "vertical-stack" | "horizontal-stack", _) => {
            if let Some(title) = text(&c["title"]) {
                out.push(heading(title, None));
            }
            for inner in c["cards"].as_array().into_iter().flatten() {
                convert(inner, out);
            }
        }
        ("heading", _) => {
            if let Some(h) = text(&c["heading"]) {
                out.push(heading(h, text(&c["icon"])));
            }
        }
        ("custom:mushroom-title-card", _) => {
            if let Some(h) = text(&c["title"]) {
                out.push(heading(h, None));
            }
        }
        ("entities" | "glance", _) => {
            if let Some(title) = text(&c["title"]) {
                out.push(heading(title, text(&c["icon"])));
            }
            rows(c, out);
        }
        ("tile", Some(e)) => {
            let mut card = of("tile", c, e);
            card.features = features(c);
            card.wide = !card.features.is_empty();
            out.push(card);
        }
        ("entity" | "button" | "sensor" | "gauge", Some(e)) => out.push(of("tile", c, e)),
        ("light", Some(e)) => out.push(of("light", c, e)),
        ("thermostat", Some(e)) => out.push(of("thermostat", c, e)),
        ("media-control", Some(e)) => {
            let mut card = of("media", c, e);
            card.wide = true;
            out.push(card);
        }
        ("custom:mini-media-player" | "custom:mushroom-media-player-card", Some(e)) => {
            out.push(of("media", c, e))
        }
        ("custom:mushroom-select-card", Some(e)) => out.push(of("select", c, e)),
        // Templates: rendered by HA. Chips need HA's frontend;
        // any other mushroom card with an entity reads as a tile.
        ("custom:mushroom-template-card", e) => out.push(super::template::card(c, e)),
        ("custom:mushroom-chips-card", _) => out.push(unsupported(t)),
        (t, Some(e)) if t.starts_with("custom:mushroom-") => out.push(of("tile", c, e)),
        (t, _) => out.push(unsupported(t)),
    }
}

/// Whether a converted card starts a block in a masonry view: the cards a
/// heading-like card gave start with a heading.
pub(super) fn starts_block(c: &Value) -> bool {
    match c["type"].as_str().unwrap_or("") {
        "heading" | "custom:mushroom-title-card" => true,
        "entities" | "glance" | "grid" | "vertical-stack" | "horizontal-stack" => {
            text(&c["title"]).is_some()
        }
        _ => false,
    }
}
