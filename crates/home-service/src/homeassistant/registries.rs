//! The three registry lists (`config/*_registry/list`) into the port's
//! `Registries`.

use serde_json::Value;

use crate::provider::{Area, Device, EntityEntry, Registries};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Areas,
    Devices,
    Entities,
}

impl Part {
    pub const ALL: [Part; 3] = [Part::Areas, Part::Devices, Part::Entities];

    pub fn command(self) -> &'static str {
        match self {
            Part::Areas => "config/area_registry/list",
            Part::Devices => "config/device_registry/list",
            Part::Entities => "config/entity_registry/list",
        }
    }
}

/// The registry events subscribed at connect (each → `RegistryChanged`).
pub(crate) const EVENTS: [&str; 3] = [
    "area_registry_updated",
    "device_registry_updated",
    "entity_registry_updated",
];

/// One `LoadRegistries` while its three answers come in.
#[derive(Default)]
pub(crate) struct Load {
    areas: Option<Vec<Area>>,
    devices: Option<Vec<Device>>,
    entities: Option<Vec<EntityEntry>>,
}

impl Load {
    pub fn set(&mut self, part: Part, list: &Value) {
        let items = list.as_array().map(Vec::as_slice).unwrap_or_default();
        match part {
            Part::Areas => self.areas = Some(items.iter().map(area).collect()),
            Part::Devices => self.devices = Some(items.iter().map(device).collect()),
            Part::Entities => self.entities = Some(items.iter().map(entity).collect()),
        }
    }

    /// All three are in.
    pub fn take(&mut self) -> Option<Registries> {
        if self.areas.is_none() || self.devices.is_none() || self.entities.is_none() {
            return None;
        }
        Some(Registries {
            areas: self.areas.take()?,
            devices: self.devices.take()?,
            entities: self.entities.take()?,
        })
    }
}

fn text(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

pub(crate) fn area(v: &Value) -> Area {
    Area {
        id: text(&v["area_id"]).unwrap_or_default(),
        name: text(&v["name"]).unwrap_or_default(),
        icon: text(&v["icon"]),
    }
}

fn device(v: &Value) -> Device {
    Device {
        id: text(&v["id"]).unwrap_or_default(),
        name: text(&v["name_by_user"])
            .or_else(|| text(&v["name"]))
            .unwrap_or_default(),
        area_id: text(&v["area_id"]),
    }
}

fn entity(v: &Value) -> EntityEntry {
    EntityEntry {
        entity_id: text(&v["entity_id"]).unwrap_or_default(),
        device_id: text(&v["device_id"]),
        area_id: text(&v["area_id"]),
        name: text(&v["name"]),
        has_entity_name: v["has_entity_name"].as_bool().unwrap_or(false),
        original_name: text(&v["original_name"]),
        hidden: !v["hidden_by"].is_null(),
        disabled: !v["disabled_by"].is_null(),
        category: text(&v["entity_category"]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn complete_after_three_parts() {
        let mut load = Load::default();
        load.set(
            Part::Areas,
            &json!([{ "area_id": "office", "name": "Office", "icon": "mdi:desk" }]),
        );
        load.set(
            Part::Devices,
            &json!([{ "id": "d1", "name": "Hue", "name_by_user": "Desk lamp", "area_id": "office" },
                    { "id": "d2", "name": "Plug", "name_by_user": null, "area_id": null }]),
        );
        assert!(load.take().is_none());
        load.set(
            Part::Entities,
            &json!([{ "entity_id": "light.desk", "device_id": "d1", "area_id": null, "name": null,
                      "hidden_by": "user", "disabled_by": null, "entity_category": "config" }]),
        );
        let r = load.take().unwrap();
        assert_eq!(
            r.areas[0],
            Area {
                id: "office".into(),
                name: "Office".into(),
                icon: Some("mdi:desk".into())
            }
        );
        assert_eq!(r.devices[0].name, "Desk lamp");
        assert_eq!(r.devices[1].name, "Plug");
        assert_eq!(r.devices[1].area_id, None);
        let e = &r.entities[0];
        assert!(e.hidden && !e.disabled);
        assert_eq!(e.category.as_deref(), Some("config"));
        assert_eq!(e.device_id.as_deref(), Some("d1"));
    }
}
