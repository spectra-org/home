//! `subscribe_entities` compact diffs: `a` adds full states, `c` changes
//! them (`+`: new `s` and merged `a`; `-`: `a` keys removed), `r` removes.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

use crate::provider::EntityState;

pub(crate) type States = BTreeMap<String, EntityState>;

pub(crate) fn apply(states: &mut States, event: &Value) {
    if let Some(added) = event["a"].as_object() {
        for (id, s) in added {
            let state = EntityState {
                entity_id: id.clone(),
                state: s["s"].as_str().unwrap_or_default().to_string(),
                attributes: s["a"].as_object().cloned().unwrap_or_default(),
            };
            states.insert(id.clone(), state);
        }
    }
    if let Some(changed) = event["c"].as_object() {
        for (id, c) in changed {
            let Some(state) = states.get_mut(id) else {
                continue;
            };
            if let Some(s) = c["+"]["s"].as_str() {
                state.state = s.to_string();
            }
            merge(&mut state.attributes, c["+"]["a"].as_object());
            for key in c["-"]["a"].as_array().into_iter().flatten() {
                if let Some(k) = key.as_str() {
                    state.attributes.remove(k);
                }
            }
        }
    }
    for id in event["r"].as_array().into_iter().flatten() {
        if let Some(id) = id.as_str() {
            states.remove(id);
        }
    }
}

fn merge(into: &mut Map<String, Value>, from: Option<&Map<String, Value>>) {
    for (k, v) in from.into_iter().flatten() {
        into.insert(k.clone(), v.clone());
    }
}

/// Every state, sorted by id.
pub(crate) fn all(states: &States) -> Vec<EntityState> {
    states.values().cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn add_change_remove() {
        let mut s = States::new();
        apply(
            &mut s,
            &json!({ "a": {
            "light.b": { "s": "off", "a": { "friendly_name": "B" }, "lc": 1.0 },
            "light.a": { "s": "on", "a": { "brightness": 10, "effect": "x" } } } }),
        );
        assert_eq!(
            all(&s)
                .iter()
                .map(|e| e.entity_id.as_str())
                .collect::<Vec<_>>(),
            ["light.a", "light.b"]
        );
        apply(
            &mut s,
            &json!({ "c": { "light.a": {
            "+": { "s": "on", "a": { "brightness": 200 }, "lu": 2.0 },
            "-": { "a": ["effect"] } } } }),
        );
        let a = &s["light.a"];
        assert_eq!(a.attributes["brightness"], 200);
        assert!(!a.attributes.contains_key("effect"));
        apply(
            &mut s,
            &json!({ "c": { "light.b": { "+": { "s": "on" } } } }),
        );
        assert_eq!(s["light.b"].state, "on");
        assert_eq!(s["light.b"].attributes["friendly_name"], "B");
        apply(&mut s, &json!({ "r": ["light.b"] }));
        assert_eq!(s.len(), 1);
    }

    #[test]
    fn change_of_unknown_is_ignored() {
        let mut s = States::new();
        apply(
            &mut s,
            &json!({ "c": { "light.x": { "+": { "s": "on" } } } }),
        );
        assert!(s.is_empty());
    }
}
