//! The section an entity belongs to, from its domain and device class.

use serde_json::{Map, Value};

/// Sections in display order; `other` is never shown.
pub const ORDER: [&str; 13] = [
    "climate",
    "temperature",
    "humidity",
    "power",
    "energy",
    "light",
    "scene",
    "select",
    "switch",
    "fan",
    "cover",
    "media_player",
    "other",
];

pub fn rank(kind: &str) -> usize {
    ORDER.iter().position(|k| *k == kind).unwrap_or(ORDER.len())
}

pub fn of(entity_id: &str, attributes: Option<&Map<String, Value>>) -> &'static str {
    let domain = entity_id.split('.').next().unwrap_or("");
    let class = attributes
        .and_then(|a| a.get("device_class"))
        .and_then(Value::as_str);
    match domain {
        "climate" => "climate",
        "sensor" => match class {
            Some("temperature") => "temperature",
            Some("humidity") => "humidity",
            Some("power") => "power",
            Some("energy") => "energy",
            _ => "other",
        },
        "light" => "light",
        "scene" => "scene",
        "select" | "input_select" => "select",
        "switch" | "input_boolean" => "switch",
        "fan" => "fan",
        "cover" => "cover",
        "media_player" => "media_player",
        _ => "other",
    }
}
