//! A room as clients see it: its entities tidied (unavailable ones
//! out unless asked, plugs folded), its facts and light counts; the same
//! for the computer's room (`info`) and every other one (`room`); and the
//! house summary for the overview (`house`).

use spectra_home_core::Config;
use spectra_home_core::model::{
    HomeArea, HomeEntity, HomeFact, HomeFacts, HomeHouse, HomePerson, HomeRoom,
};

use crate::discovery::Member;
use crate::provider::EntityState;

/// What a room shows.
pub struct Parts {
    pub entities: Vec<HomeEntity>,
    pub facts: HomeFacts,
    pub lights: u32,
    pub lights_on: u32,
}

/// Kinds that show in a room: not `other`, not media players (no
/// design yet).
fn shows(e: &HomeEntity) -> bool {
    e.kind != "other" && e.kind != "media_player"
}

fn fact(v: &[HomeEntity], k: &str) -> Option<HomeFact> {
    v.iter()
        .find(|e| e.kind == k && e.available && e.value.is_some())
        .map(to_fact)
}

fn to_fact(e: &HomeEntity) -> HomeFact {
    HomeFact {
        entity: e.id.clone(),
        value: e.value.unwrap_or_default(),
        unit: e.unit.clone(),
    }
}

pub fn fact_of(v: &[HomeEntity], id: &str) -> Option<HomeFact> {
    v.iter()
        .find(|e| e.id == id && e.available && e.value.is_some())
        .map(to_fact)
}

/// `power`: the configured power fact (the computer's room only).
pub fn parts(cfg: &Config, mut entities: Vec<HomeEntity>, power: Option<&str>) -> Parts {
    if !cfg.entities.show_unavailable {
        entities.retain(|e| e.available || e.pinned);
    }
    let entities = super::fold::plugs(entities, power);
    let lights = || entities.iter().filter(|e| e.kind == "light");
    Parts {
        facts: HomeFacts {
            temperature: fact(&entities, "temperature"),
            humidity: fact(&entities, "humidity"),
            power: power.and_then(|p| fact_of(&entities, p)),
        },
        lights: lights().count() as u32,
        lights_on: lights().filter(|e| e.state == "on").count() as u32,
        entities,
    }
}

/// The area's page in HA's web UI.
pub fn link(cfg: &Config, area: &str) -> Option<String> {
    let u = cfg.url.as_deref()?.trim_end_matches('/');
    Some(format!("{u}/config/areas/area/{area}"))
}

/// A room, or `None` when nothing in it shows (a room of plumbing only);
/// the computer's room (`here`) always.
pub fn room(
    cfg: &Config,
    area: HomeArea,
    here: bool,
    entities: Vec<HomeEntity>,
) -> Option<HomeRoom> {
    let power = if here {
        cfg.facts.power.as_deref()
    } else {
        None
    };
    let p = parts(cfg, entities, power);
    if !here && !p.entities.iter().any(shows) {
        return None;
    }
    Some(HomeRoom {
        link: link(cfg, &area.id),
        area,
        here,
        entities: p.entities,
        facts: p.facts,
        lights: p.lights,
        lights_on: p.lights_on,
    })
}

pub fn person(m: &Member, st: Option<&EntityState>) -> HomePerson {
    let name = m
        .name
        .clone()
        .or_else(|| {
            st.and_then(|s| s.attributes.get("friendly_name"))
                .and_then(|v| v.as_str())
                .map(Into::into)
        })
        .unwrap_or_else(|| m.id.trim_start_matches("person.").into());
    let state = st.map_or_else(|| "unknown".into(), |s| s.state.clone());
    HomePerson {
        id: m.id.clone(),
        name,
        home: state == "home",
        state,
    }
}

pub fn house(
    rooms: &[HomeRoom],
    people: Vec<HomePerson>,
    scenes: Vec<HomeEntity>,
    power: Option<HomeFact>,
) -> HomeHouse {
    HomeHouse {
        people,
        scenes: scenes.into_iter().filter(|e| e.available).collect(),
        power,
        lights: rooms.iter().map(|r| r.lights).sum(),
        lights_on: rooms.iter().map(|r| r.lights_on).sum(),
        rooms_lit: rooms.iter().filter(|r| r.lights_on > 0).count() as u32,
    }
}
