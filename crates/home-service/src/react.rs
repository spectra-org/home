//! Mode reactions (`[react]`): when a mode the host reports starts or
//! ends, the configured action runs once. `off = "restore"` returns to a
//! snapshot (HA `scene.create`, scene `scene.spectra_<mode>`) of what `on`
//! touches, taken just before `on`. The first report after the service
//! starts is the baseline: nothing runs for modes already on.

use serde_json::{Value, json};
use spectra_home_core::config::{React, ReactAction, react};

use crate::provider::ServiceCall;

#[derive(Default)]
pub struct Reactor {
    modes: Option<Vec<String>>,
}

fn call(c: &react::ReactCall) -> ServiceCall {
    ServiceCall {
        domain: c.domain.clone(),
        service: c.service.clone(),
        data: c.data.clone(),
        entities: c.entities.clone(),
        areas: c.areas.clone(),
    }
}

fn scene_id(mode: &str) -> String {
    format!("spectra_{mode}")
}

/// `area_entities(area, domain)`: that area's entities of that domain.
fn snapshot(
    mode: &str,
    c: &react::ReactCall,
    area_entities: &dyn Fn(&str, &str) -> Vec<String>,
) -> Option<ServiceCall> {
    let mut ids = c.entities.clone();
    for a in &c.areas {
        ids.extend(area_entities(a, &c.domain));
    }
    ids.sort();
    ids.dedup();
    if ids.is_empty() {
        return None;
    }
    let mut data = serde_json::Map::new();
    data.insert("scene_id".into(), json!(scene_id(mode)));
    data.insert(
        "snapshot_entities".into(),
        Value::Array(ids.into_iter().map(Value::String).collect()),
    );
    Some(ServiceCall {
        domain: "scene".into(),
        service: "create".into(),
        data,
        ..Default::default()
    })
}

impl Reactor {
    /// The calls to run, in order, for the host's new mode list.
    pub fn modes(
        &mut self,
        now: &[String],
        cfg: &React,
        area_entities: &dyn Fn(&str, &str) -> Vec<String>,
    ) -> Vec<ServiceCall> {
        let Some(before) = self.modes.replace(now.to_vec()) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (mode, r) in cfg.all() {
            let (was, is) = (
                before.iter().any(|m| m == mode),
                now.iter().any(|m| m == mode),
            );
            let parsed = |s: &Option<String>| s.as_deref().and_then(|s| react::parse(s).ok());
            match (was, is) {
                (false, true) => {
                    if let Some(ReactAction::Call(c)) = parsed(&r.on) {
                        if parsed(&r.off) == Some(ReactAction::Restore)
                            && let Some(s) = snapshot(mode, &c, area_entities)
                        {
                            out.push(s);
                        }
                        out.push(call(&c));
                    }
                }
                (true, false) => match parsed(&r.off) {
                    Some(ReactAction::Call(c)) => out.push(call(&c)),
                    Some(ReactAction::Restore) => out.push(ServiceCall {
                        domain: "scene".into(),
                        service: "turn_on".into(),
                        entities: vec![format!("scene.{}", scene_id(mode))],
                        ..Default::default()
                    }),
                    None => {}
                },
                _ => {}
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> React {
        spectra_home_core::config::parse_home_toml(
            r#"[react]
sharing = { on = "light.turn_on light.on_air color=red", off = "light.turn_off light.on_air" }
lock = { on = "light.turn_on area:office brightness_pct=10", off = "restore" }
"#,
        )
        .unwrap()
        .react
    }

    fn area(a: &str, d: &str) -> Vec<String> {
        assert_eq!((a, d), ("office", "light"));
        vec!["light.desk".into(), "light.lumehub".into()]
    }

    fn m(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn first_report_is_the_baseline() {
        let mut r = Reactor::default();
        assert!(r.modes(&m(&["sharing"]), &cfg(), &area).is_empty());
        let off = r.modes(&m(&[]), &cfg(), &area);
        assert_eq!(off.len(), 1);
        assert_eq!(off[0].service, "turn_off");
        assert!(
            r.modes(&m(&[]), &cfg(), &area).is_empty(),
            "no change, nothing"
        );
    }

    #[test]
    fn lock_snapshots_then_restores() {
        let mut r = Reactor::default();
        r.modes(&m(&[]), &cfg(), &area);
        let on = r.modes(&m(&["locked"]), &cfg(), &area);
        assert_eq!(on.len(), 2);
        assert_eq!(
            (on[0].domain.as_str(), on[0].service.as_str()),
            ("scene", "create")
        );
        assert_eq!(on[0].data["scene_id"], json!("spectra_locked"));
        assert_eq!(
            on[0].data["snapshot_entities"],
            json!(["light.desk", "light.lumehub"])
        );
        assert_eq!(on[1].areas, ["office"]);
        assert_eq!(on[1].data["brightness_pct"], json!(10));
        let off = r.modes(&m(&[]), &cfg(), &area);
        assert_eq!(off[0].entities, ["scene.spectra_locked"]);
        assert_eq!(off[0].service, "turn_on");
    }

    #[test]
    fn nothing_configured_nothing_runs() {
        let mut r = Reactor::default();
        r.modes(&m(&[]), &React::default(), &area);
        assert!(
            r.modes(&m(&["gaming", "sharing"]), &React::default(), &area)
                .is_empty()
        );
    }
}
