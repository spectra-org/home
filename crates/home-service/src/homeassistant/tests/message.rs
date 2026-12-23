//! The `call_service` message, built from a `ServiceCall`.

use serde_json::{Map, json};

use super::super::session::call_message;
use crate::provider::ServiceCall;

fn call() -> ServiceCall {
    ServiceCall {
        domain: "light".into(),
        service: "turn_on".into(),
        ..Default::default()
    }
}

#[test]
fn no_target_without_entities_or_areas() {
    let msg = call_message(&call());
    assert_eq!(msg["type"], "call_service");
    assert_eq!(msg["domain"], "light");
    assert_eq!(msg["service"], "turn_on");
    assert!(msg.get("target").is_none());
}

#[test]
fn target_lists_what_is_set() {
    let mut c = call();
    c.entities = vec!["light.desk".into()];
    assert_eq!(
        call_message(&c)["target"],
        json!({ "entity_id": ["light.desk"] })
    );
    c.areas = vec!["office".into()];
    assert_eq!(
        call_message(&c)["target"],
        json!({ "entity_id": ["light.desk"], "area_id": ["office"] })
    );
}

#[test]
fn service_data_is_carried() {
    let mut c = call();
    let mut data = Map::new();
    data.insert("brightness_pct".into(), json!(40));
    c.data = data;
    assert_eq!(
        call_message(&c)["service_data"],
        json!({ "brightness_pct": 40 })
    );
}
