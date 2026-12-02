//! Which entities make up the room: HA's registries for the
//! configured area (entity → device → area; an entity's own area wins),
//! plus `[entities] pin`, minus `hide`, disabled ones and, unless pinned,
//! hidden and config/diagnostic ones. Pure; the kind of each entity comes
//! from its state (`kind`).

pub mod home;
pub mod kind;

use spectra_home_core::config::Entities;

use crate::provider::{Area, EntityEntry, Registries};

/// One entity of the room before its state is known.
#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub id: String,
    pub pinned: bool,
    /// Its HA device (id), if any.
    pub device: Option<String>,
    /// `[entities] rename`, else the user's name in HA's registry.
    pub name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Room {
    pub area: Option<Area>,
    pub members: Vec<Member>,
}

impl Room {
    pub fn ids(&self) -> Vec<String> {
        self.members.iter().map(|m| m.id.clone()).collect()
    }
}

/// Domains left out of the room unless pinned: HA's
/// plumbing, nothing to show or press in a room.
const LEFT_OUT: [&str; 3] = ["automation", "script", "update"];

fn left_out(id: &str) -> bool {
    LEFT_OUT.contains(&id.split('.').next().unwrap_or(""))
}

/// HA's `has_entity_name` rule with the repeat shown once: the device's
/// name when the entity has none or the same one (case aside); `None`
/// keeps HA's `friendly_name` ("LumeHub Scene").
fn shown_name(e: &EntityEntry, device: Option<&str>) -> Option<String> {
    if !e.has_entity_name {
        return None;
    }
    let dev = device.filter(|d| !d.is_empty())?;
    match e.original_name.as_deref().map(str::trim) {
        None | Some("") => Some(dev.into()),
        Some(o) if o.eq_ignore_ascii_case(dev) => Some(dev.into()),
        _ => None,
    }
}

fn fold(s: &str) -> String {
    s.trim().to_lowercase().replace([' ', '-'], "_")
}

/// The area by id or name, ignoring case, spaces and dashes
/// ("Living room" = "living_room").
pub fn find_area<'a>(areas: &'a [Area], wanted: &str) -> Option<&'a Area> {
    let w = fold(wanted);
    areas.iter().find(|a| a.id == wanted).or_else(|| {
        areas
            .iter()
            .find(|a| fold(&a.id) == w || fold(&a.name) == w)
    })
}

pub fn resolve(reg: &Registries, area: Option<&str>, over: &Entities) -> Room {
    let area = area.and_then(|a| find_area(&reg.areas, a)).cloned();
    let device_area = |d: &Option<String>| {
        d.as_ref().and_then(|d| {
            reg.devices
                .iter()
                .find(|x| &x.id == d)
                .and_then(|x| x.area_id.clone())
        })
    };
    let device_name = |d: &Option<String>| {
        d.as_ref()
            .and_then(|d| reg.devices.iter().find(|x| &x.id == d))
            .map(|x| x.name.as_str())
    };
    let hidden = |id: &str| over.hide.iter().any(|h| h == id);
    let name = |id: &str, registry: Option<&String>| over.rename.get(id).or(registry).cloned();
    let mut members = Vec::new();
    if let Some(a) = &area {
        for e in &reg.entities {
            let in_area = match &e.area_id {
                Some(x) => x == &a.id,
                None => device_area(&e.device_id).as_deref() == Some(a.id.as_str()),
            };
            let pinned = over.pin.contains(&e.entity_id);
            if !in_area || e.disabled || hidden(&e.entity_id) || pinned {
                continue;
            }
            if e.hidden || e.category.is_some() || left_out(&e.entity_id) {
                continue;
            }
            members.push(Member {
                id: e.entity_id.clone(),
                pinned: false,
                device: e.device_id.clone(),
                name: name(&e.entity_id, e.name.as_ref())
                    .or_else(|| shown_name(e, device_name(&e.device_id))),
            });
        }
    }
    for p in &over.pin {
        if hidden(p) || members.iter().any(|m| &m.id == p) {
            continue;
        }
        let reg_entry = reg.entities.iter().find(|e| &e.entity_id == p);
        let reg_name = reg_entry.and_then(|e| e.name.as_ref());
        members.push(Member {
            id: p.clone(),
            pinned: true,
            device: reg_entry.and_then(|e| e.device_id.clone()),
            name: name(p, reg_name),
        });
    }
    Room { area, members }
}

/// An entity outside the rooms (one a dashboard names), named like a
/// room's: the user's name in HA, else HA's `has_entity_name` rule.
pub fn named(reg: &Registries, id: &str) -> Member {
    let e = reg.entities.iter().find(|e| e.entity_id == id);
    let device = e.and_then(|e| e.device_id.clone());
    let device_name = device
        .as_ref()
        .and_then(|d| reg.devices.iter().find(|x| &x.id == d))
        .map(|x| x.name.as_str());
    Member {
        id: id.into(),
        pinned: false,
        name: e.and_then(|e| e.name.clone().or_else(|| shown_name(e, device_name))),
        device,
    }
}

/// The area an entity is in: its own, else its device's.
pub fn in_area_of(reg: &Registries, e: &EntityEntry) -> Option<String> {
    e.area_id.clone().or_else(|| {
        let d = e.device_id.as_ref()?;
        reg.devices.iter().find(|x| &x.id == d)?.area_id.clone()
    })
}

/// Every enabled entity of an area (its own or its device's), for
/// reaction snapshots.
pub fn in_area(reg: &Registries, area: &str) -> Vec<String> {
    reg.entities
        .iter()
        .filter(|e| !e.disabled)
        .filter(|e| match &e.area_id {
            Some(a) => a == area,
            None => e.device_id.as_ref().is_some_and(|d| {
                reg.devices
                    .iter()
                    .any(|x| &x.id == d && x.area_id.as_deref() == Some(area))
            }),
        })
        .map(|e| e.entity_id.clone())
        .collect()
}

#[cfg(test)]
mod tests;
