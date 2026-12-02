//! A client's `home` action as an HA action. Only entities shown (the
//! computer's room, the other rooms, the house's scenes) are acted on, and
//! only with what their domain takes.

use serde_json::{Map, Value, json};
use spectra_home_core::model::{HomeAction, HomeInfo};

use crate::provider::ServiceCall;

const TOGGLES: [&str; 8] = [
    "valve",
    "light",
    "switch",
    "input_boolean",
    "fan",
    "cover",
    "media_player",
    "climate",
];

fn domain(id: &str) -> &str {
    id.split('.').next().unwrap_or("")
}

fn call(id: &str, domain: &str, service: &str, data: Map<String, Value>) -> ServiceCall {
    ServiceCall {
        domain: domain.into(),
        service: service.into(),
        data,
        entities: vec![id.into()],
        areas: Vec::new(),
    }
}

fn one(k: &str, v: Value) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert(k.into(), v);
    m
}

fn rgb(hex: &str) -> Option<Value> {
    let h = hex.strip_prefix('#')?;
    if h.len() != 6 {
        return None;
    }
    let c = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some(json!([c(0)?, c(2)?, c(4)?]))
}

/// Every entity id shown in `info`.
fn shown(info: &HomeInfo) -> impl Iterator<Item = &str> {
    let rooms = info.rooms.iter().flat_map(|r| r.entities.iter());
    info.entities
        .iter()
        .chain(rooms)
        .chain(info.house.scenes.iter())
        .chain(info.dashboards.iter().flat_map(|d| d.entities.iter()))
        .map(|e| e.id.as_str())
}

/// The lights of a room (`area`) or of every room, as shown and available.
fn lights(info: &HomeInfo, area: Option<&str>) -> Result<Vec<String>, String> {
    let rooms: Vec<_> = match area {
        Some(a) => {
            let r = info.rooms.iter().find(|r| r.area.id == a);
            vec![r.ok_or_else(|| format!("{a}: no such room"))?]
        }
        None => info.rooms.iter().collect(),
    };
    let ids: Vec<String> = rooms
        .iter()
        .flat_map(|r| r.entities.iter())
        .filter(|e| e.kind == "light" && e.available)
        .map(|e| e.id.clone())
        .collect();
    if ids.is_empty() {
        return Err("no lights".into());
    }
    Ok(ids)
}

/// `info`: what clients see now (what may be acted on).
pub fn to_call(a: &HomeAction, info: &HomeInfo) -> Result<ServiceCall, String> {
    if let HomeAction::Lights { area, on } = a {
        let mut c = call(
            "",
            "light",
            if *on { "turn_on" } else { "turn_off" },
            Map::new(),
        );
        c.entities = lights(info, area.as_deref())?;
        return Ok(c);
    }
    let id = a.entity();
    if !shown(info).any(|r| r == id) {
        return Err(format!("{id} is not shown"));
    }
    let d = domain(id);
    let need = |want: &[&str]| {
        if want.contains(&d) {
            Ok(())
        } else {
            Err(format!("{id}: not for {d}"))
        }
    };
    let none = Map::new;
    Ok(match a {
        HomeAction::Toggle { .. } if d == "scene" || d == "script" => {
            call(id, d, "turn_on", none())
        }
        HomeAction::Toggle { .. } => {
            need(&TOGGLES)?;
            call(id, d, "toggle", none())
        }
        HomeAction::TurnOn { .. } => {
            need(&[&TOGGLES[..], &["scene", "script"]].concat())?;
            call(id, d, "turn_on", none())
        }
        HomeAction::TurnOff { .. } => {
            need(&TOGGLES)?;
            call(id, d, "turn_off", none())
        }
        HomeAction::Brightness { value: 0, .. } => {
            need(&["light"])?;
            call(id, d, "turn_off", none())
        }
        HomeAction::Brightness { value, .. } => {
            need(&["light"])?;
            call(
                id,
                d,
                "turn_on",
                one("brightness_pct", json!((*value).min(100))),
            )
        }
        HomeAction::Color { value, .. } => {
            need(&["light"])?;
            let c = rgb(value).ok_or_else(|| format!("{value:?} is not #rrggbb"))?;
            call(id, d, "turn_on", one("rgb_color", c))
        }
        HomeAction::Kelvin { value, .. } => {
            need(&["light"])?;
            call(id, d, "turn_on", one("color_temp_kelvin", json!(value)))
        }
        HomeAction::Effect { value, .. } => {
            need(&["light"])?;
            call(id, d, "turn_on", one("effect", json!(value)))
        }
        HomeAction::Select { value, .. } => {
            need(&["select", "input_select"])?;
            call(id, d, "select_option", one("option", json!(value)))
        }
        HomeAction::Target { value, .. } => {
            need(&["climate"])?;
            if !value.is_finite() {
                return Err("target must be a number".into());
            }
            call(id, d, "set_temperature", one("temperature", json!(value)))
        }
        HomeAction::Hvac { value, .. } => {
            need(&["climate"])?;
            call(id, d, "set_hvac_mode", one("hvac_mode", json!(value)))
        }
        HomeAction::Media { value, .. } => {
            need(&["media_player"])?;
            let service = match value.as_str() {
                "play_pause" => "media_play_pause",
                "next" => "media_next_track",
                "previous" => "media_previous_track",
                other => return Err(format!("{other:?}: play_pause, next or previous")),
            };
            call(id, d, service, none())
        }
        HomeAction::Volume { value, .. } => {
            need(&["media_player"])?;
            let level = f64::from((*value).min(100)) / 100.0;
            call(id, d, "volume_set", one("volume_level", json!(level)))
        }
        HomeAction::Lights { .. } => unreachable!("handled above"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    use spectra_home_core::model::{HomeArea, HomeEntity, HomeRoom};

    fn e(id: &str) -> HomeEntity {
        HomeEntity {
            id: id.into(),
            kind: id.split('.').next().unwrap().into(),
            available: true,
            ..Default::default()
        }
    }

    fn room(area: &str, ids: &[&str]) -> HomeRoom {
        HomeRoom {
            area: HomeArea {
                id: area.into(),
                ..Default::default()
            },
            entities: ids.iter().map(|i| e(i)).collect(),
            ..Default::default()
        }
    }

    fn info() -> HomeInfo {
        let here = [
            "light.lumehub",
            "select.scene",
            "climate.office",
            "scene.evening",
        ];
        let mut i = HomeInfo {
            entities: here.iter().map(|i| e(i)).collect(),
            rooms: vec![
                room("office", &here),
                room(
                    "kitchen",
                    &["light.kitchen", "light.counter", "switch.coffee"],
                ),
            ],
            ..Default::default()
        };
        i.house.scenes = vec![e("scene.movie")];
        i
    }

    fn go(a: HomeAction) -> Result<ServiceCall, String> {
        to_call(&a, &info())
    }

    #[test]
    fn actions_become_calls() {
        let e = || "light.lumehub".to_string();
        let c = go(HomeAction::Toggle { entity: e() }).unwrap();
        assert_eq!((c.domain.as_str(), c.service.as_str()), ("light", "toggle"));
        assert_eq!(c.entities, ["light.lumehub"]);
        let c = go(HomeAction::Brightness {
            entity: e(),
            value: 45,
        })
        .unwrap();
        assert_eq!(c.data["brightness_pct"], json!(45));
        assert_eq!(
            go(HomeAction::Brightness {
                entity: e(),
                value: 0
            })
            .unwrap()
            .service,
            "turn_off"
        );
        let c = go(HomeAction::Color {
            entity: e(),
            value: "#ff8000".into(),
        })
        .unwrap();
        assert_eq!(c.data["rgb_color"], json!([255, 128, 0]));
        let c = go(HomeAction::Effect {
            entity: e(),
            value: "Aurora".into(),
        })
        .unwrap();
        assert_eq!(c.data["effect"], json!("Aurora"));
        let c = go(HomeAction::Select {
            entity: "select.scene".into(),
            value: "Focus".into(),
        })
        .unwrap();
        assert_eq!(
            (c.service.as_str(), &c.data["option"]),
            ("select_option", &json!("Focus"))
        );
        let c = go(HomeAction::Target {
            entity: "climate.office".into(),
            value: 21.5,
        })
        .unwrap();
        assert_eq!(c.data["temperature"], json!(21.5));
        let c = go(HomeAction::Toggle {
            entity: "scene.evening".into(),
        })
        .unwrap();
        assert_eq!(c.service, "turn_on");
    }

    #[test]
    fn refused() {
        assert!(
            go(HomeAction::Toggle {
                entity: "light.bathroom".into()
            })
            .unwrap_err()
            .contains("not shown")
        );
        assert!(
            go(HomeAction::Select {
                entity: "light.lumehub".into(),
                value: "x".into()
            })
            .is_err()
        );
        assert!(
            go(HomeAction::Color {
                entity: "light.lumehub".into(),
                value: "red".into()
            })
            .is_err()
        );
        assert!(
            go(HomeAction::Toggle {
                entity: "select.scene".into()
            })
            .is_err()
        );
    }

    #[test]
    fn other_rooms_house_scenes_and_all_lights() {
        let c = go(HomeAction::Toggle {
            entity: "switch.coffee".into(),
        })
        .unwrap();
        assert_eq!(c.service, "toggle");
        assert_eq!(
            go(HomeAction::Toggle {
                entity: "scene.movie".into()
            })
            .unwrap()
            .service,
            "turn_on"
        );
        let c = go(HomeAction::Lights {
            area: Some("kitchen".into()),
            on: false,
        })
        .unwrap();
        assert_eq!(
            (c.domain.as_str(), c.service.as_str()),
            ("light", "turn_off")
        );
        assert_eq!(c.entities, ["light.kitchen", "light.counter"]);
        let c = go(HomeAction::Lights {
            area: None,
            on: true,
        })
        .unwrap();
        assert_eq!(c.entities.len(), 3);
        assert!(
            go(HomeAction::Lights {
                area: Some("garage".into()),
                on: true
            })
            .is_err()
        );
    }

    #[test]
    fn dashboard_players_take_media_and_volume() {
        let mut i = info();
        let p = "media_player.kitchen".to_string();
        let a = HomeAction::Volume {
            entity: p.clone(),
            value: 30,
        };
        assert!(to_call(&a, &i).unwrap_err().contains("not shown"));
        i.dashboards = vec![spectra_home_core::model::HomeDashboard {
            entities: vec![e(&p)],
            ..Default::default()
        }];
        let c = to_call(&a, &i).unwrap();
        assert_eq!(c.service, "volume_set");
        assert_eq!(c.data["volume_level"], json!(0.3));
        let m = |v: &str| HomeAction::Media {
            entity: p.clone(),
            value: v.into(),
        };
        assert_eq!(
            to_call(&m("play_pause"), &i).unwrap().service,
            "media_play_pause"
        );
        assert_eq!(
            to_call(&m("previous"), &i).unwrap().service,
            "media_previous_track"
        );
        assert!(to_call(&m("eject"), &i).is_err());
        let lamp = HomeAction::Media {
            entity: "light.lumehub".into(),
            value: "next".into(),
        };
        assert!(to_call(&lamp, &i).is_err());
    }
}
