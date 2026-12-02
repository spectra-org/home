//! Dashboards: Home Assistant's Lovelace
//! dashboards turned into our model by the service; the shell never sees
//! HA's card JSON. A dashboard has views, a view sections (a section of a
//! sections view, or a heading and the cards after it in a masonry view),
//! a section cards of our kinds.

use serde::{Deserialize, Serialize};

use super::HomeEntity;

/// One card as Spectra renders it. `kind`:
/// - `tile`: an entity as a tile (HA's tile, entity rows, glance, button,
///   sensor and most `custom:mushroom-*` cards); `features` are HA's tile
///   features (`light-brightness` gives the brightness bar);
/// - `heading`: `text` as a title inside a section;
/// - `light`: HA's light card (our light card);
/// - `thermostat`: HA's thermostat card (our climate card);
/// - `media`: a media player (`wide`: HA's media-control card; else a
///   mini player, `custom:mini-media-player`);
/// - `select`: a select or input_select (`custom:mushroom-select-card`);
/// - `template`: mushroom's template card as a tile: `name` (its
///   `primary`), `secondary`, `icon`, `color`, `badge`, `badge_color`,
///   each rendered by HA when it is a template; a click does
///   `tap`;
/// - `unsupported`: anything else, `card_type` is HA's type (shown as a
///   placeholder that opens the dashboard in HA).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HomeCard {
    pub kind: String,
    #[serde(default)]
    pub entity: Option<String>,
    /// The card's own name for its entity (else the entity's).
    #[serde(default)]
    pub name: Option<String>,
    /// The card's icon as HA has it (`mdi:flower`).
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub card_type: Option<String>,
    #[serde(default)]
    pub wide: bool,
    #[serde(default)]
    pub features: Vec<String>,
    /// The line under the name (a template card's `secondary`).
    #[serde(default)]
    pub secondary: Option<String>,
    /// The icon's colour as HA names it (`green`, `amber`, `#ff8800`,
    /// `disabled`); the shell maps it onto the scheme's palette.
    #[serde(default)]
    pub color: Option<String>,
    /// A small icon on the glyph (`mdi:alert`) and its colour.
    #[serde(default)]
    pub badge: Option<String>,
    #[serde(default)]
    pub badge_color: Option<String>,
    /// What a click does: `toggle`, `url` (opens `url`), none: nothing
    /// (template cards; other kinds act by their kind).
    #[serde(default)]
    pub tap: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    /// HA's `grid_options.columns` in a sections view (of 12; 0: the
    /// kind's own width).
    #[serde(default)]
    pub columns: u32,
}

/// A block of cards: a section of a sections view (`span`: HA's
/// `column_span`, 1-4) or, in a masonry view, a heading with the cards
/// after it (the cards before the first heading: no title).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HomeBoardSection {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    pub span: u32,
    pub cards: Vec<HomeCard>,
}

/// A view of a dashboard. `layout`: `masonry` (blocks flow into columns)
/// or `sections` (blocks in a grid by `span`); `link`: the view in HA.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HomeBoardView {
    pub title: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    pub layout: String,
    #[serde(default)]
    pub link: Option<String>,
    /// A sections view's `max_columns` (none: HA's default, 4).
    #[serde(default)]
    pub max_columns: Option<u32>,
    pub sections: Vec<HomeBoardSection>,
}

/// A Lovelace dashboard (`id`: its url path) with the states of every
/// entity its cards name (`entities`; media players included, unlike the
/// rooms).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HomeDashboard {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub icon: Option<String>,
    /// The dashboard in HA's web UI.
    #[serde(default)]
    pub link: Option<String>,
    pub views: Vec<HomeBoardView>,
    pub entities: Vec<HomeEntity>,
}

/// A media player's now playing (dashboards only): what HA says, the
/// cover (HA's `entity_picture` on HA's address), volume in percent, and
/// what it supports.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HomeMedia {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    /// The app or source playing (`app_name`, else `source`).
    pub app: Option<String>,
    pub picture: Option<String>,
    pub volume: Option<u8>,
    pub muted: bool,
    pub can_pause: bool,
    pub can_next: bool,
    pub can_previous: bool,
    pub can_volume: bool,
    /// Turns on and off (HA's turn_on/turn_off features).
    #[serde(default)]
    pub can_power: bool,
}
