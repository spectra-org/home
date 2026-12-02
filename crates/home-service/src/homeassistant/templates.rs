//! Templates inside a session: one
//! `render_template` subscription per key, HA sends the result now and
//! again whenever what the template reads changes. A new set replaces the
//! last one: gone keys are unsubscribed, kept ones stay as they are.

use std::collections::HashMap;

use serde_json::{Value, json};

use crate::dashboards::template::result_text;
use crate::provider::Template;

#[derive(Default)]
pub(crate) struct Subs {
    by_key: HashMap<String, u64>,
    by_id: HashMap<u64, String>,
}

impl Subs {
    /// The key a subscription renders.
    pub fn key(&self, id: u64) -> Option<&String> {
        self.by_id.get(&id)
    }

    /// Forgets the keys not in `want`: gives their subscription ids (to
    /// unsubscribe) and the templates not subscribed yet.
    pub fn plan<'a>(&mut self, want: &'a [Template]) -> (Vec<u64>, Vec<&'a Template>) {
        let gone: Vec<String> = self
            .by_key
            .keys()
            .filter(|k| !want.iter().any(|t| &t.key == *k))
            .cloned()
            .collect();
        let mut drop = Vec::new();
        for k in gone {
            if let Some(id) = self.by_key.remove(&k) {
                self.by_id.remove(&id);
                drop.push(id);
            }
        }
        let new = want
            .iter()
            .filter(|t| !self.by_key.contains_key(&t.key))
            .collect();
        (drop, new)
    }

    pub fn add(&mut self, key: String, id: u64) {
        self.by_id.insert(id, key.clone());
        self.by_key.insert(key, id);
    }

    /// A subscription HA refused: forgotten, so the next set naming it
    /// asks again.
    pub fn failed(&mut self, id: u64) {
        if let Some(k) = self.by_id.remove(&id) {
            self.by_key.remove(&k);
        }
    }
}

pub(crate) fn request(t: &Template) -> Value {
    json!({
        "type": "render_template",
        "template": t.template,
        "variables": t.variables,
        "report_errors": true,
        "strict": false,
    })
}

/// One `render_template` event: its result, or the error HA reports.
pub(crate) fn event(e: &Value) -> Result<Option<String>, String> {
    if let Some(err) = e["error"].as_str() {
        return Err(err.to_string());
    }
    Ok(result_text(&e["result"]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(key: &str) -> Template {
        Template {
            key: key.into(),
            template: format!("{{{{ {key} }}}}"),
            variables: Value::Null,
        }
    }

    #[test]
    fn plan_keeps_drops_and_adds() {
        let mut s = Subs::default();
        let first = [t("a"), t("b")];
        let (drop, new) = s.plan(&first);
        assert!(drop.is_empty());
        assert_eq!(new.len(), 2);
        s.add("a".into(), 7);
        s.add("b".into(), 8);
        let second = [t("b"), t("c")];
        let (drop, new) = s.plan(&second);
        assert_eq!(drop, [7]);
        assert_eq!(
            new.iter().map(|t| t.key.as_str()).collect::<Vec<_>>(),
            ["c"]
        );
        assert_eq!(s.key(8).map(String::as_str), Some("b"));
        assert_eq!(s.key(7), None);
    }

    #[test]
    fn events_give_text_or_error() {
        assert_eq!(event(&json!({ "result": "On" })), Ok(Some("On".into())));
        assert_eq!(event(&json!({ "result": 21.5 })), Ok(Some("21.5".into())));
        assert_eq!(event(&json!({ "result": null })), Ok(None));
        assert_eq!(
            event(&json!({ "error": "UndefinedError", "level": "ERROR" })),
            Err("UndefinedError".into())
        );
    }
}
