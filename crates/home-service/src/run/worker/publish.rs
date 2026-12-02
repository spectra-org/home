//! What the worker publishes: the computer's room at the top level,
//! every room with something to show (`rooms`) and the house summary.

use spectra_home_core::model::{HomeDashboard, HomeEntity};

use super::{Worker, area};
use crate::dashboards::board::Board;
use crate::dashboards::template;
use crate::discovery::{self, Member, Room};
use crate::provider::EntityState;
use crate::view;

impl Worker {
    fn state_of(&self, id: &str) -> Option<&EntityState> {
        self.states.iter().find(|s| s.entity_id == id)
    }

    /// A room's entities as shown: clutter out unless pinned, sorted.
    fn shown(&self, room: &Room) -> Vec<HomeEntity> {
        let entities = room
            .members
            .iter()
            .filter_map(|m| {
                let st = self.state_of(&m.id);
                // Voltage, current and the like: not unless pinned.
                if !m.pinned && st.is_some_and(|s| view::clutter(&s.entity_id, &s.attributes)) {
                    return None;
                }
                Some(view::entity(m, st))
            })
            .collect();
        view::sorted(entities, &self.cfg.entities.order)
    }

    pub fn publish(&self) {
        let mut info = view::info(&self.cfg, &self.conn, self.shown(&self.room), &self.modes);
        let here = self.room.area.as_ref().map(|a| a.id.as_str());
        let mut rooms: Vec<_> = self
            .rooms
            .iter()
            .filter_map(|r| {
                let a = r.area.as_ref()?;
                let is_here = here == Some(a.id.as_str());
                let src = if is_here { &self.room } else { r };
                view::room(&self.cfg, area(a), is_here, self.shown(src))
            })
            .collect();
        rooms.sort_by_key(|r| !r.here);
        let people = self
            .house
            .iter()
            .filter(|m| m.id.starts_with("person."))
            .map(|m| view::person(m, self.state_of(&m.id)))
            .collect();
        let scenes = self
            .house
            .iter()
            .filter(|m| m.id.starts_with("scene."))
            .map(|m| view::entity(m, self.state_of(&m.id)))
            .collect();
        let power = self.cfg.facts.house_power.as_deref().and_then(|p| {
            let m = Member {
                id: p.into(),
                pinned: true,
                device: None,
                name: None,
            };
            view::fact_of(&[view::entity(&m, self.state_of(p))], p)
        });
        info.house = view::house(&rooms, people, scenes, power);
        info.rooms = rooms;
        info.dashboards = self.boards.iter().map(|b| self.board(b)).collect();
        self.out.send_if_modified(|i| {
            let changed = *i != info;
            *i = info;
            changed
        });
    }

    /// A dashboard with the states of its entities (media players with
    /// their cover on HA's address) and its rendered templates.
    fn board(&self, b: &Board) -> HomeDashboard {
        let (dash, ids) = (&b.dash, &b.ids);
        let base = self.cfg.url.as_deref().map(|u| u.trim_end_matches('/'));
        let entities = ids
            .iter()
            .map(|id| {
                let mut e = view::entity(&discovery::named(&self.reg, id), self.state_of(id));
                if let Some(m) = e.media.as_mut() {
                    m.picture = match (m.picture.take(), base) {
                        (Some(p), Some(b)) if p.starts_with('/') => Some(format!("{b}{p}")),
                        (Some(p), _) if p.starts_with("http") => Some(p),
                        _ => None,
                    };
                }
                e
            })
            .collect();
        let mut out = HomeDashboard {
            entities,
            ..dash.clone()
        };
        template::apply(&mut out, &b.fills, &self.rendered);
        out
    }

    /// What HA is asked to watch: every room, the house, the facts (once).
    pub(super) fn watched(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.room.ids();
        let rest = self.rooms.iter().flat_map(Room::ids);
        let house = self.house.iter().map(|m| m.id.clone());
        let fact = self.cfg.facts.house_power.clone();
        let boards = self.boards.iter().flat_map(|b| b.ids.iter().cloned());
        for id in rest.chain(house).chain(fact).chain(boards) {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        ids
    }
}
