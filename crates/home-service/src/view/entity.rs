//! One `HomeEntity` from a member of the room and its state.

use serde_json::{Map, Value};
use spectra_home_core::model::{HomeEntity, HomeMedia};

use crate::discovery::{Member, kind};
use crate::provider::EntityState;

const COLOUR_MODES: [&str; 5] = ["hs", "rgb", "rgbw", "rgbww", "xy"];

fn f(a: &Map<String, Value>, k: &str) -> Option<f64> {
    a.get(k).and_then(Value::as_f64)
}

fn s(a: &Map<String, Value>, k: &str) -> Option<String> {
    a.get(k).and_then(Value::as_str).map(Into::into)
}

fn list(a: &Map<String, Value>, k: &str) -> Vec<String> {
    a.get(k)
        .and_then(Value::as_array)
        .map(|v| v.iter().filter_map(Value::as_str).map(Into::into).collect())
        .unwrap_or_default()
}

fn hex(rgb: &[Value]) -> Option<String> {
    let c: Vec<u8> = rgb
        .iter()
        .filter_map(Value::as_f64)
        .map(|v| v.clamp(0.0, 255.0).round() as u8)
        .collect();
    (c.len() == 3).then(|| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]))
}

/// A name said twice ("LumeHub LumeHub": HA's device name plus an entity
/// name repeating it) once; anything else as it is. The registry rule
/// (discovery) covers what HA's registry knows; this one pinned entities.
fn once(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let n = words.len();
    if n >= 2 && n.is_multiple_of(2) {
        let (a, b) = words.split_at(n / 2);
        if a.iter().zip(b).all(|(x, y)| x.eq_ignore_ascii_case(y)) {
            return a.join(" ");
        }
    }
    name.to_string()
}

fn light(e: &mut HomeEntity, a: &Map<String, Value>) {
    let modes = list(a, "supported_color_modes");
    e.colorable = modes.iter().any(|m| COLOUR_MODES.contains(&m.as_str()));
    e.dimmable = modes.iter().any(|m| m != "onoff");
    e.temperable = modes.iter().any(|m| m == "color_temp");
    let k = |key: &str| f(a, key).map(|v| v.round() as u32);
    e.kelvin_min = k("min_color_temp_kelvin");
    e.kelvin_max = k("max_color_temp_kelvin");
    e.effects = list(a, "effect_list");
    if e.state != "on" {
        return;
    }
    e.brightness =
        f(a, "brightness").map(|b| ((b / 255.0) * 100.0).round().clamp(1.0, 100.0) as u8);
    let mode = s(a, "color_mode").unwrap_or_default();
    if mode == "color_temp" {
        e.kelvin = f(a, "color_temp_kelvin").map(|k| k.round() as u32);
    } else if COLOUR_MODES.contains(&mode.as_str()) {
        e.color = a
            .get("rgb_color")
            .and_then(Value::as_array)
            .and_then(|v| hex(v));
    }
    e.effect = s(a, "effect").filter(|x| x != "none" && !x.is_empty());
}

fn climate(e: &mut HomeEntity, a: &Map<String, Value>) {
    e.value = f(a, "current_temperature");
    e.target = f(a, "temperature");
    e.step = f(a, "target_temp_step");
    e.min = f(a, "min_temp");
    e.max = f(a, "max_temp");
    e.action = s(a, "hvac_action");
    e.options = list(a, "hvac_modes");
    e.unit = s(a, "temperature_unit");
}

// HA's media player feature bits.
const PAUSE: u64 = 1;
const VOLUME_SET: u64 = 4;
const PREVIOUS: u64 = 16;
const NEXT: u64 = 32;
const TURN_ON: u64 = 128;
const TURN_OFF: u64 = 256;
const PLAY: u64 = 16384;

/// A media player's now playing; `picture` as HA gives it (a path on HA,
/// made absolute by the caller).
fn media(a: &Map<String, Value>) -> HomeMedia {
    let bits = a
        .get("supported_features")
        .and_then(Value::as_u64)
        .unwrap_or_default();
    HomeMedia {
        title: s(a, "media_title"),
        artist: s(a, "media_artist"),
        album: s(a, "media_album_name"),
        app: s(a, "app_name").or_else(|| s(a, "source")),
        picture: s(a, "entity_picture"),
        volume: f(a, "volume_level").map(|v| (v * 100.0).round().clamp(0.0, 100.0) as u8),
        muted: a
            .get("is_volume_muted")
            .and_then(Value::as_bool)
            .unwrap_or_default(),
        can_pause: bits & (PAUSE | PLAY) != 0,
        can_next: bits & NEXT != 0,
        can_previous: bits & PREVIOUS != 0,
        can_volume: bits & VOLUME_SET != 0,
        can_power: (bits & (TURN_ON | TURN_OFF)) == (TURN_ON | TURN_OFF),
    }
}

pub fn entity(m: &Member, st: Option<&EntityState>) -> HomeEntity {
    let attrs = st.map(|s| &s.attributes);
    let empty = Map::new();
    let a = attrs.unwrap_or(&empty);
    let state = st.map_or_else(|| "unavailable".to_string(), |s| s.state.clone());
    let mut e = HomeEntity {
        id: m.id.clone(),
        kind: kind::of(&m.id, attrs).into(),
        name: m
            .name
            .clone()
            .or_else(|| s(a, "friendly_name").map(|n| once(&n)))
            .unwrap_or_else(|| m.id.clone()),
        available: state != "unavailable" && state != "unknown",
        state,
        pinned: m.pinned,
        device: m.device.clone(),
        ..Default::default()
    };
    match e.kind.as_str() {
        "light" => light(&mut e, a),
        "media_player" if st.is_some() => e.media = Some(media(a)),
        "climate" => climate(&mut e, a),
        // An empty option ("") is nothing to pick.
        "select" => {
            e.options = list(a, "options")
                .into_iter()
                .filter(|o| !o.trim().is_empty())
                .collect()
        }
        "temperature" | "humidity" | "power" | "energy" | "other" => {
            e.value = e.state.parse::<f64>().ok().filter(|v| v.is_finite());
            e.unit = s(a, "unit_of_measurement");
        }
        _ => {}
    }
    e
}
