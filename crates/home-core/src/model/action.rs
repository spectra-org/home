//! What a client asks (`{"type":"home","action":...}`). Only entities
//! shown (the room, the other rooms, the house) are acted on; the service
//! turns these into Home Assistant actions.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum HomeAction {
    Toggle {
        entity: String,
    },
    TurnOn {
        entity: String,
    },
    TurnOff {
        entity: String,
    },
    /// Percent, 1-100 (0 turns it off).
    Brightness {
        entity: String,
        value: u8,
    },
    /// `#rrggbb`.
    Color {
        entity: String,
        value: String,
    },
    Kelvin {
        entity: String,
        value: u32,
    },
    Effect {
        entity: String,
        value: String,
    },
    /// A select's option.
    Select {
        entity: String,
        value: String,
    },
    /// A climate's target temperature.
    Target {
        entity: String,
        value: f64,
    },
    /// A climate's HVAC mode.
    Hvac {
        entity: String,
        value: String,
    },
    /// A media player: `play_pause`, `next` or `previous`.
    Media {
        entity: String,
        value: String,
    },
    /// A media player's volume, percent 0-100.
    Volume {
        entity: String,
        value: u8,
    },
    /// Every shown light of a room (`area`: its id) or, without one, of
    /// the whole home, on or off (the overview's switches).
    Lights {
        #[serde(default)]
        area: Option<String>,
        on: bool,
    },
}

impl HomeAction {
    pub fn entity(&self) -> &str {
        match self {
            HomeAction::Toggle { entity }
            | HomeAction::TurnOn { entity }
            | HomeAction::TurnOff { entity }
            | HomeAction::Brightness { entity, .. }
            | HomeAction::Color { entity, .. }
            | HomeAction::Kelvin { entity, .. }
            | HomeAction::Effect { entity, .. }
            | HomeAction::Select { entity, .. }
            | HomeAction::Target { entity, .. }
            | HomeAction::Hvac { entity, .. }
            | HomeAction::Media { entity, .. }
            | HomeAction::Volume { entity, .. } => entity,
            HomeAction::Lights { area, .. } => area.as_deref().unwrap_or("home"),
        }
    }
}
