//! The whole home: a room per HA area, each resolved like
//! the computer's room (`resolve`), and the house-wide entities the
//! overview's summary reads: people (`person.*`) and the scenes in no area.

use spectra_home_core::config::Entities;

use super::{Member, Room, in_area_of, resolve};
use crate::provider::Registries;

/// Every area as a room, in HA's order. `here` (the computer's area, by id
/// or name) gets `over` whole; the others get it without `pin` (a pin
/// belongs to the computer's room).
pub fn rooms(reg: &Registries, here: Option<&str>, over: &Entities) -> Vec<Room> {
    let here_id = here
        .and_then(|h| super::find_area(&reg.areas, h))
        .map(|a| a.id.clone());
    let others = Entities {
        pin: Vec::new(),
        ..over.clone()
    };
    reg.areas
        .iter()
        .map(|a| {
            let o = if Some(&a.id) == here_id.as_ref() {
                over
            } else {
                &others
            };
            resolve(reg, Some(a.id.as_str()), o)
        })
        .collect()
}

/// `person.*` and the scenes in no area (their own or their device's);
/// none disabled or hidden.
pub fn house(reg: &Registries) -> Vec<Member> {
    reg.entities
        .iter()
        .filter(|e| !e.disabled && !e.hidden)
        .filter(|e| {
            let d = e.entity_id.split('.').next().unwrap_or("");
            d == "person" || (d == "scene" && in_area_of(reg, e).is_none())
        })
        .map(|e| Member {
            id: e.entity_id.clone(),
            pinned: false,
            device: e.device_id.clone(),
            name: e.name.clone(),
        })
        .collect()
}
