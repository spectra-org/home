use super::kind;
use super::*;
use crate::provider::{Device, EntityEntry};
use serde_json::json;

fn entry(id: &str, device: Option<&str>, area: Option<&str>) -> EntityEntry {
    EntityEntry {
        entity_id: id.into(),
        device_id: device.map(Into::into),
        area_id: area.map(Into::into),
        ..Default::default()
    }
}

fn office() -> Registries {
    Registries {
        areas: vec![
            Area {
                id: "office".into(),
                name: "Office".into(),
                ..Default::default()
            },
            Area {
                id: "living_room".into(),
                name: "Living room".into(),
                ..Default::default()
            },
        ],
        devices: vec![
            Device {
                id: "d-lume".into(),
                name: "LumeHub".into(),
                area_id: Some("office".into()),
            },
            Device {
                id: "d-tv".into(),
                name: "TV".into(),
                area_id: Some("living_room".into()),
            },
        ],
        entities: vec![
            entry("light.lumehub", Some("d-lume"), None),
            entry("select.lumehub_scene", Some("d-lume"), None),
            EntityEntry {
                category: Some("diagnostic".into()),
                ..entry("sensor.lumehub_rssi", Some("d-lume"), None)
            },
            // Its own area wins over its device's.
            entry("light.desk", Some("d-tv"), Some("office")),
            entry("light.tv", Some("d-tv"), None),
            EntityEntry {
                hidden: true,
                ..entry("light.hidden", None, Some("office"))
            },
            EntityEntry {
                disabled: true,
                ..entry("light.off", None, Some("office"))
            },
            EntityEntry {
                name: Some("Ceiling".into()),
                ..entry("light.office_ceiling", None, Some("office"))
            },
            entry("sensor.pc_plug_power", None, Some("living_room")),
        ],
    }
}

#[test]
fn area_by_id_or_name() {
    let r = office();
    assert_eq!(find_area(&r.areas, "office").unwrap().id, "office");
    assert_eq!(
        find_area(&r.areas, "Living Room").unwrap().id,
        "living_room"
    );
    assert_eq!(
        find_area(&r.areas, "living-room").unwrap().id,
        "living_room"
    );
    assert!(find_area(&r.areas, "kitchen").is_none());
}

#[test]
fn the_room_is_what_the_area_has() {
    let room = resolve(&office(), Some("Office"), &Entities::default());
    assert_eq!(room.area.unwrap().name, "Office");
    assert_eq!(
        room.members
            .iter()
            .map(|m| m.id.as_str())
            .collect::<Vec<_>>(),
        [
            "light.lumehub",
            "select.lumehub_scene",
            "light.desk",
            "light.office_ceiling"
        ]
    );
    assert_eq!(room.members[3].name.as_deref(), Some("Ceiling"));
    assert!(
        resolve(&office(), None, &Entities::default())
            .members
            .is_empty()
    );
    assert!(
        resolve(&office(), Some("kitchen"), &Entities::default())
            .area
            .is_none()
    );
}

#[test]
fn overrides_pin_hide_rename() {
    let over = Entities {
        pin: vec!["sensor.pc_plug_power".into(), "sensor.lumehub_rssi".into()],
        hide: vec!["light.desk".into()],
        rename: [("light.lumehub".to_string(), "Strip".to_string())].into(),
        ..Default::default()
    };
    let room = resolve(&office(), Some("office"), &over);
    let ids: Vec<_> = room.members.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "light.lumehub",
            "select.lumehub_scene",
            "light.office_ceiling",
            "sensor.pc_plug_power",
            "sensor.lumehub_rssi"
        ]
    );
    assert_eq!(room.members[0].name.as_deref(), Some("Strip"));
    assert!(room.members[3].pinned && !room.members[0].pinned);
    // Pins count without an area too.
    assert_eq!(resolve(&office(), None, &over).members.len(), 2);
}

#[test]
fn kinds_by_domain_and_class() {
    let attrs = |c: &str| json!({ "device_class": c }).as_object().unwrap().clone();
    assert_eq!(
        kind::of("sensor.t", Some(&attrs("temperature"))),
        "temperature"
    );
    assert_eq!(kind::of("sensor.p", Some(&attrs("power"))), "power");
    assert_eq!(kind::of("sensor.x", Some(&attrs("pm25"))), "other");
    assert_eq!(kind::of("sensor.x", None), "other");
    assert_eq!(kind::of("light.x", None), "light");
    assert_eq!(kind::of("input_boolean.x", None), "switch");
    assert_eq!(kind::of("binary_sensor.door", None), "other");
    assert!(kind::rank("climate") < kind::rank("light"));
    assert!(kind::rank("light") < kind::rank("select"));
}

#[test]
fn automations_scripts_updates_left_out_unless_pinned() {
    let mut r = office();
    for id in [
        "automation.lumehub_on_off",
        "script.lumehub_dim",
        "update.lumehub_firmware",
    ] {
        r.entities.push(entry(id, Some("d-lume"), None));
    }
    let room = resolve(&r, Some("office"), &Entities::default());
    assert!(room.members.iter().all(|m| !m.id.starts_with("automation.")
        && !m.id.starts_with("script.")
        && !m.id.starts_with("update.")));
    let over = Entities {
        pin: vec!["script.lumehub_dim".into()],
        ..Default::default()
    };
    let room = resolve(&r, Some("office"), &over);
    assert!(
        room.members
            .iter()
            .any(|m| m.id == "script.lumehub_dim" && m.pinned)
    );
}

#[test]
fn names_follow_has_entity_name() {
    let mut r = office();
    let named = |id: &str, orig: Option<&str>| EntityEntry {
        has_entity_name: true,
        original_name: orig.map(Into::into),
        ..entry(id, Some("d-lume"), None)
    };
    r.entities = vec![
        // The entity's name repeats the device's: shown once.
        named("light.lumehub", Some("LumeHub")),
        // No entity name: the device's name.
        named("light.lumehub_two", None),
        // Its own name: HA's friendly_name ("LumeHub Scene") stays.
        named("select.lumehub_scene", Some("Scene")),
        // The user's name wins.
        EntityEntry {
            name: Some("Strip".into()),
            ..named("light.lumehub_three", Some("lumehub"))
        },
    ];
    let room = resolve(&r, Some("office"), &Entities::default());
    let names: Vec<_> = room.members.iter().map(|m| m.name.as_deref()).collect();
    assert_eq!(
        names,
        [Some("LumeHub"), Some("LumeHub"), None, Some("Strip")]
    );
}

#[test]
fn every_area_is_a_room_pins_only_here() {
    let over = Entities {
        pin: vec!["sensor.pc_plug_power".into()],
        hide: vec!["light.tv".into()],
        ..Default::default()
    };
    let rooms = home::rooms(&office(), Some("Office"), &over);
    assert_eq!(rooms.len(), 2);
    let ids = |r: &Room| r.ids();
    assert!(ids(&rooms[0]).contains(&"sensor.pc_plug_power".to_string()));
    assert_eq!(rooms[1].area.as_ref().unwrap().id, "living_room");
    // The plug is in the living room too (where it is), unpinned; hide counts.
    assert_eq!(ids(&rooms[1]), ["sensor.pc_plug_power"]);
    assert!(!rooms[1].members[0].pinned);
}

#[test]
fn house_has_people_and_scenes_in_no_area() {
    let mut r = office();
    r.entities.push(entry("person.alice", None, None));
    r.entities.push(entry("scene.movie", None, None));
    r.entities
        .push(entry("scene.office_focus", None, Some("office")));
    r.entities.push(entry("scene.lume", Some("d-lume"), None));
    r.entities.push(EntityEntry {
        disabled: true,
        ..entry("person.gone", None, None)
    });
    let ids: Vec<_> = home::house(&r).into_iter().map(|m| m.id).collect();
    assert_eq!(ids, ["person.alice", "scene.movie"]);
}
