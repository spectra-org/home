//! The fake's Jinja (tests only): each `{{ … }}` is `states(entity)`,
//! `states(config.entity)`, `states('<id>')`, a quoted text, or `fail`
//! (HA's error event); the text around stays.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::provider::EntityState;

fn expr(e: &str, entity: Option<&str>, states: &BTreeMap<String, EntityState>) -> Option<String> {
    let state = |id: &str| {
        states
            .get(id)
            .map_or_else(|| "unknown".to_string(), |s| s.state.clone())
    };
    let e = e.trim();
    if e == "fail" {
        return None;
    }
    if let Some(arg) = e.strip_prefix("states(").and_then(|r| r.strip_suffix(')')) {
        let arg = arg.trim();
        return Some(match arg {
            "entity" | "config.entity" => state(entity.unwrap_or_default()),
            q => state(q.trim_matches('\'').trim_matches('"')),
        });
    }
    Some(e.trim_matches('\'').trim_matches('"').to_string())
}

/// The event HA sends for `template`: `{result}` or `{error, level}`.
pub(super) fn render(
    template: &str,
    entity: Option<&str>,
    states: &BTreeMap<String, EntityState>,
) -> Value {
    let mut out = String::new();
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            break;
        };
        match expr(&after[..end], entity, states) {
            Some(v) => out.push_str(&v),
            None => return json!({ "error": "UndefinedError: fail", "level": "ERROR" }),
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    json!({ "result": out, "listeners": { "all": false, "entities": [], "domains": [], "time": false } })
}
