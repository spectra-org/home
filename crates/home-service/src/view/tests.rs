use super::*;
use crate::discovery::Member;
use crate::provider::EntityState;
use serde_json::json;

fn member(id: &str) -> Member {
    Member {
        id: id.into(),
        pinned: false,
        device: None,
        name: None,
    }
}

fn state(id: &str, s: &str, a: serde_json::Value) -> EntityState {
    EntityState {
        entity_id: id.into(),
        state: s.into(),
        attributes: a.as_object().unwrap().clone(),
    }
}

#[test]
fn a_lumehub_light() {
    let st = state(
        "light.lumehub",
        "on",
        json!({"friendly_name": "LumeHub", "supported_color_modes": ["rgb"], "color_mode": "rgb",
               "rgb_color": [255, 128, 0], "brightness": 179, "effect": "Aurora",
               "effect_list": ["Solid", "Aurora"]}),
    );
    let e = entity(&member("light.lumehub"), Some(&st));
    assert_eq!((e.kind.as_str(), e.name.as_str()), ("light", "LumeHub"));
    assert_eq!(e.brightness, Some(70));
    assert_eq!(e.color.as_deref(), Some("#ff8000"));
    assert!(e.colorable && e.dimmable && e.available);
    assert_eq!(e.effect.as_deref(), Some("Aurora"));
    assert_eq!(e.effects, ["Solid", "Aurora"]);
    let off = state(
        "light.c",
        "off",
        json!({"supported_color_modes": ["onoff"]}),
    );
    let e = entity(&member("light.c"), Some(&off));
    assert_eq!(
        (e.brightness, e.dimmable, e.colorable),
        (None, false, false)
    );
    let warm = state(
        "light.d",
        "on",
        json!({"supported_color_modes": ["color_temp"], "color_mode": "color_temp", "color_temp_kelvin": 2700, "brightness": 115}),
    );
    let e = entity(&member("light.d"), Some(&warm));
    assert_eq!(
        (e.kelvin, e.color, e.brightness),
        (Some(2700), None, Some(45))
    );
}

#[test]
fn sensors_selects_climate_and_missing() {
    let t = state(
        "sensor.t",
        "21.4",
        json!({"device_class": "temperature", "unit_of_measurement": "°C"}),
    );
    let e = entity(&member("sensor.t"), Some(&t));
    assert_eq!(
        (e.kind.as_str(), e.value, e.unit.as_deref()),
        ("temperature", Some(21.4), Some("°C"))
    );
    let s = state(
        "select.scene",
        "Evening glow",
        json!({"options": ["Focus", "Evening glow"]}),
    );
    assert_eq!(entity(&member("select.scene"), Some(&s)).options.len(), 2);
    let c = state(
        "climate.office",
        "heat",
        json!({"current_temperature": 21.4, "temperature": 21.5, "target_temp_step": 0.5,
               "hvac_modes": ["heat", "auto", "off"], "hvac_action": "heating"}),
    );
    let e = entity(&member("climate.office"), Some(&c));
    assert_eq!(
        (e.value, e.target, e.step),
        (Some(21.4), Some(21.5), Some(0.5))
    );
    assert_eq!(e.action.as_deref(), Some("heating"));
    let gone = entity(
        &Member {
            name: Some("Lamp".into()),
            ..member("light.gone")
        },
        None,
    );
    assert!(!gone.available);
    assert_eq!(gone.name, "Lamp");
}

#[test]
fn info_sorts_counts_and_hides() {
    let mk = |id: &str, kind: &str, name: &str, st: &str| spectra_home_core::model::HomeEntity {
        id: id.into(),
        kind: kind.into(),
        name: name.into(),
        state: st.into(),
        available: true,
        value: st.parse().ok(),
        ..Default::default()
    };
    let v = sorted(
        vec![
            mk("select.s", "select", "Scene", "x"),
            mk("light.b", "light", "B", "off"),
            mk("light.a", "light", "A", "on"),
            mk("sensor.t", "temperature", "T", "21.4"),
        ],
        &["light.b".into()],
    );
    let ids: Vec<_> = v.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["sensor.t", "light.b", "light.a", "select.s"]);
    let mut cfg = spectra_home_core::config::parse_home_toml(
        "url = \"https://home.example.org/\"\n[modes]\nsharing = \"hidden\"\n",
    )
    .unwrap();
    let conn = Conn {
        status: "ok".into(),
        area: Some(spectra_home_core::model::HomeArea {
            id: "office".into(),
            name: "Office".into(),
            ..Default::default()
        }),
        ..Default::default()
    };
    let i = info(&cfg, &conn, v.clone(), &["sharing".into()]);
    assert_eq!((i.lights, i.lights_on), (2, 1));
    assert_eq!(i.facts.temperature.as_ref().unwrap().value, 21.4);
    assert!(i.facts.power.is_none());
    assert_eq!(
        i.link.as_deref(),
        Some("https://home.example.org/config/areas/area/office")
    );
    assert_eq!(i.host.as_deref(), Some("home.example.org"));
    assert!(i.hidden);
    assert!(!info(&cfg, &conn, v.clone(), &[]).hidden);
    cfg.enable = false;
    assert_eq!(info(&cfg, &conn, v, &[]).status, "off");
}

#[test]
fn unavailable_entities_hidden_unless_shown_or_pinned() {
    let mk = |id: &str, available: bool, pinned: bool| spectra_home_core::model::HomeEntity {
        id: id.into(),
        kind: "light".into(),
        name: id.into(),
        state: if available { "on" } else { "unavailable" }.into(),
        available,
        pinned,
        ..Default::default()
    };
    let v = || {
        vec![
            mk("light.a", true, false),
            mk("light.gone", false, false),
            mk("light.pin", false, true),
        ]
    };
    let conn = Conn {
        status: "ok".into(),
        ..Default::default()
    };
    let cfg =
        spectra_home_core::config::parse_home_toml("url = \"https://h.example.org\"\n").unwrap();
    let ids = |i: spectra_home_core::model::HomeInfo| {
        i.entities.into_iter().map(|e| e.id).collect::<Vec<_>>()
    };
    assert_eq!(ids(info(&cfg, &conn, v(), &[])), ["light.a", "light.pin"]);
    let cfg = spectra_home_core::config::parse_home_toml(
        "url = \"https://h.example.org\"\n[entities]\nshow_unavailable = true\n",
    )
    .unwrap();
    assert_eq!(
        ids(info(&cfg, &conn, v(), &[])),
        ["light.a", "light.gone", "light.pin"]
    );
}

#[test]
fn the_real_lumehub_shapes() {
    // As HA reports the LumeHub: friendly_name repeats the
    // device's name, capitalised effects, brightness 8 of 255.
    let st = state(
        "light.lumehub_lumehub",
        "on",
        json!({"friendly_name": "LumeHub LumeHub", "supported_color_modes": ["rgb"],
               "color_mode": "rgb", "rgb_color": [255, 124, 4], "brightness": 8,
               "effect_list": ["Aurora", "Breathing"], "effect": null}),
    );
    let e = entity(&member("light.lumehub_lumehub"), Some(&st));
    assert_eq!(e.name, "LumeHub");
    assert_eq!(e.brightness, Some(3), "percent of 255");
    assert!(e.dimmable && e.colorable && !e.temperable);
    assert_eq!(e.effect, None);
    let off = state(
        "light.esp",
        "off",
        json!({"friendly_name": "LumeHub ESP32 LumeHub ESP32", "supported_color_modes": ["rgb"],
               "effect_list": ["aurora"], "brightness": null}),
    );
    let e = entity(&member("light.esp"), Some(&off));
    assert_eq!(e.name, "LumeHub ESP32");
    assert!(e.dimmable && e.colorable, "capabilities also while off");
    assert_eq!((e.brightness, e.effects.len()), (None, 1));
    let sel = state(
        "select.lumehub_scene",
        "default",
        json!({"friendly_name": "LumeHub Scene", "options": ["", "Cool", "TV", "default"]}),
    );
    let e = entity(&member("select.lumehub_scene"), Some(&sel));
    assert_eq!(e.name, "LumeHub Scene");
    assert_eq!(
        e.options,
        ["Cool", "TV", "default"],
        "the empty option skipped"
    );
}

#[test]
fn colour_temperature_lights() {
    let st = state(
        "light.desk",
        "off",
        json!({"supported_color_modes": ["color_temp", "hs"],
               "min_color_temp_kelvin": 2202, "max_color_temp_kelvin": 6535}),
    );
    let e = entity(&member("light.desk"), Some(&st));
    assert!(e.temperable && e.colorable && e.dimmable);
    assert_eq!((e.kelvin_min, e.kelvin_max), (Some(2202), Some(6535)));
}

fn plug_room() -> Vec<spectra_home_core::model::HomeEntity> {
    let mk = |id: &str, kind: &str, st: &str, device: &str| spectra_home_core::model::HomeEntity {
        id: id.into(),
        kind: kind.into(),
        name: id.into(),
        state: st.into(),
        available: true,
        value: st.parse().ok(),
        device: Some(device.into()),
        ..Default::default()
    };
    vec![
        mk("light.stehlampe", "light", "off", "d-lamp"),
        mk("switch.tv_dongle", "switch", "on", "d-tv"),
        mk("sensor.stehlampe_power", "power", "0.0", "d-lamp"),
        mk("sensor.tv_dongle_power", "power", "8.0", "d-tv"),
        mk("sensor.pc_plug_power", "power", "182", "d-pc"),
    ]
}

#[test]
fn a_plug_reading_goes_on_its_device_row() {
    let cfg =
        spectra_home_core::config::parse_home_toml("url = \"https://h.example.org\"\n").unwrap();
    let conn = Conn {
        status: "ok".into(),
        ..Default::default()
    };
    let i = info(&cfg, &conn, plug_room(), &[]);
    let ids: Vec<_> = i.entities.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "light.stehlampe",
            "switch.tv_dongle",
            "sensor.pc_plug_power"
        ]
    );
    assert_eq!(i.entities[0].power, Some(0.0));
    assert_eq!(i.entities[1].power, Some(8.0));
    assert!(i.facts.power.is_none(), "no power fact unless configured");
    let cfg = spectra_home_core::config::parse_home_toml(
        "url = \"https://h.example.org\"\n[facts]\npower = \"sensor.tv_dongle_power\"\n",
    )
    .unwrap();
    let i = info(&cfg, &conn, plug_room(), &[]);
    assert_eq!(i.facts.power.as_ref().unwrap().value, 8.0);
    assert!(
        i.entities.iter().any(|e| e.id == "sensor.tv_dongle_power"),
        "the configured one stays"
    );
}

#[test]
fn electrical_details_are_clutter() {
    let a = |c: &str| json!({ "device_class": c }).as_object().unwrap().clone();
    for c in [
        "voltage",
        "current",
        "energy",
        "power_factor",
        "signal_strength",
    ] {
        assert!(clutter("sensor.x", &a(c)), "{c}");
    }
    assert!(!clutter("sensor.x", &a("power")));
    assert!(!clutter("sensor.x", &a("temperature")));
    assert!(!clutter("light.x", &a("voltage")));
}
