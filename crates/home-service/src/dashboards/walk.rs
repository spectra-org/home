//! Walking a Lovelace config: views, sections, cards (nested through
//! `cards` and `card`), badges, and the entity ids it names.

use std::collections::BTreeSet;

use serde_json::Value;

use super::Summary;

fn bump(map: &mut std::collections::BTreeMap<String, usize>, key: &str) {
    *map.entry(key.to_string()).or_default() += 1;
}

/// Counts views, their types and strategies, sections, badges and cards.
pub(super) fn views(cfg: &Value, s: &mut Summary) {
    for view in cfg["views"].as_array().into_iter().flatten() {
        s.views += 1;
        if let Some(t) = view["strategy"]["type"].as_str() {
            bump(&mut s.view_strategies, t);
        }
        let default = if view["sections"].is_array() {
            "sections"
        } else {
            "masonry"
        };
        bump(&mut s.view_types, view["type"].as_str().unwrap_or(default));
        s.badges += view["badges"].as_array().map_or(0, Vec::len);
        cards(&view["cards"], s);
        for section in view["sections"].as_array().into_iter().flatten() {
            s.sections += 1;
            if let Some(t) = section["strategy"]["type"].as_str() {
                bump(&mut s.view_strategies, &format!("section:{t}"));
            }
            cards(&section["cards"], s);
        }
    }
}

fn cards(list: &Value, s: &mut Summary) {
    for c in list.as_array().into_iter().flatten() {
        card(c, s);
    }
}

/// One card and the cards inside it (stacks, grid, conditional, …).
fn card(c: &Value, s: &mut Summary) {
    bump(&mut s.cards, c["type"].as_str().unwrap_or("?"));
    cards(&c["cards"], s);
    if c["card"].is_object() {
        card(&c["card"], s);
    }
}

/// Every entity id the config names (`entity`, `entity_id`, `entities`).
pub(super) fn entities(v: &Value) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    collect(v, &mut out);
    out
}

fn collect(v: &Value, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                match (k.as_str(), x) {
                    ("entity" | "entity_id", Value::String(id)) => add(id, out),
                    ("entity_id" | "entities", Value::Array(items)) => {
                        for i in items {
                            match i {
                                Value::String(id) => add(id, out),
                                other => collect(other, out),
                            }
                        }
                    }
                    _ => collect(x, out),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|i| collect(i, out)),
        _ => {}
    }
}

fn add(id: &str, out: &mut BTreeSet<String>) {
    let ok = |p: &str| {
        !p.is_empty()
            && p.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    };
    if let Some((domain, object)) = id.split_once('.')
        && ok(domain)
        && ok(object)
    {
        out.insert(id.to_string());
    }
}
