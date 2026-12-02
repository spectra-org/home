//! Tidying the room: per-plug power belongs to its device row; voltage
//! and the like are clutter.

use serde_json::{Map, Value};
use spectra_home_core::model::HomeEntity;

/// Sensor classes left out of the room unless pinned: a plug's electrical
/// details and radio diagnostics, nothing to read in a room.
const CLUTTER: [&str; 8] = [
    "voltage",
    "current",
    "energy",
    "power_factor",
    "frequency",
    "apparent_power",
    "reactive_power",
    "signal_strength",
];

/// A sensor of a clutter class.
pub fn clutter(id: &str, attributes: &Map<String, Value>) -> bool {
    id.starts_with("sensor.")
        && attributes
            .get("device_class")
            .and_then(Value::as_str)
            .is_some_and(|c| CLUTTER.contains(&c))
}

const ROWS: [&str; 3] = ["light", "switch", "fan"];

/// A power sensor on the same device as a light, switch or fan goes onto
/// that row (`power`) and leaves the list; `keep` (the configured power
/// fact) stays as well.
pub fn plugs(mut v: Vec<HomeEntity>, keep: Option<&str>) -> Vec<HomeEntity> {
    let readings: Vec<(String, String, Option<f64>)> = v
        .iter()
        .filter(|e| e.kind == "power")
        .filter_map(|e| Some((e.id.clone(), e.device.clone()?, e.value)))
        .collect();
    let mut folded = Vec::new();
    for (id, device, value) in readings {
        let row = v
            .iter_mut()
            .find(|e| ROWS.contains(&e.kind.as_str()) && e.device.as_deref() == Some(&device));
        if let Some(row) = row {
            row.power = value;
            if keep != Some(id.as_str()) {
                folded.push(id);
            }
        }
    }
    v.retain(|e| !folded.contains(&e.id));
    v
}
