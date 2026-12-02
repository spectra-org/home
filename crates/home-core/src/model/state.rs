//! `state.home`: the connection, the resolved room and the looks.

use serde::{Deserialize, Serialize};

/// An HA area (id and name; `icon` as HA has it, `mdi:sofa`, if set).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeArea {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub icon: Option<String>,
}

/// One entity of the room, trimmed to what the shell shows. `kind` is the
/// section it belongs to: `climate`, `temperature`, `humidity`, `power`,
/// `energy`, `light`, `scene`, `select`, `switch`, `fan`, `cover`,
/// `media_player` or `other` (not shown; listed by `spectra-home entities`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HomeEntity {
    pub id: String,
    pub kind: String,
    pub name: String,
    /// HA's state as it says it: `on`, `off`, `21.4`, `heat`, an option.
    pub state: String,
    /// False while HA says `unavailable` or `unknown`.
    pub available: bool,
    /// Added from outside the area by `[entities] pin`.
    pub pinned: bool,
    /// Its HA device (id), if any.
    #[serde(default)]
    pub device: Option<String>,
    /// Lights, switches: the watts of a power sensor on the same device
    /// (its plug), folded into this row.
    #[serde(default)]
    pub power: Option<f64>,
    /// A sensor's number; a climate's current temperature.
    pub value: Option<f64>,
    pub unit: Option<String>,
    /// Lights: percent while on.
    pub brightness: Option<u8>,
    pub dimmable: bool,
    /// Lights: `#rrggbb` while on in a colour mode.
    pub color: Option<String>,
    /// Lights: takes any colour (hs, rgb, rgbw, rgbww or xy).
    pub colorable: bool,
    /// Lights: colour temperature while on in that mode.
    pub kelvin: Option<u32>,
    /// Lights: takes a colour temperature (`color_temp`), in this range.
    #[serde(default)]
    pub temperable: bool,
    #[serde(default)]
    pub kelvin_min: Option<u32>,
    #[serde(default)]
    pub kelvin_max: Option<u32>,
    pub effect: Option<String>,
    pub effects: Vec<String>,
    /// Selects: the options (the state is the chosen one); climate: its
    /// HVAC modes (the state is the mode).
    pub options: Vec<String>,
    /// Climate: the target temperature, its step and range, and what it
    /// does now (`heating`, `idle` ...).
    pub target: Option<f64>,
    pub step: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub action: Option<String>,
    /// Media players (dashboards only): now playing, volume, what it takes.
    #[serde(default)]
    pub media: Option<super::HomeMedia>,
}

/// A headline number of the room (the first entity of its kind).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HomeFact {
    pub entity: String,
    pub value: f64,
    pub unit: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HomeFacts {
    pub temperature: Option<HomeFact>,
    pub humidity: Option<HomeFact>,
    pub power: Option<HomeFact>,
}

/// One room of the home: an HA area with something to show,
/// built like the computer's room (same rules, same sections). Only the
/// computer's room (`here`) has `[entities] pin` and the power fact.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HomeRoom {
    pub area: HomeArea,
    pub here: bool,
    /// The area in HA's web UI.
    pub link: Option<String>,
    pub entities: Vec<HomeEntity>,
    pub facts: HomeFacts,
    pub lights: u32,
    pub lights_on: u32,
}

/// A `person.*` of HA: at home or not (`state`: `home`, `not_home` or a
/// zone's name).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HomePerson {
    pub id: String,
    pub name: String,
    pub state: String,
    pub home: bool,
}

/// The whole home for the overview's summary: people (when HA has
/// `person.*`), the scenes in no area (quick scenes), the house's power
/// (`[facts] house_power` only), the lights on in every room.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HomeHouse {
    pub people: Vec<HomePerson>,
    pub scenes: Vec<HomeEntity>,
    pub power: Option<HomeFact>,
    pub lights: u32,
    pub lights_on: u32,
    /// Rooms with a light on.
    pub rooms_lit: u32,
}

/// `[overview]`: `place` = `window` (default) | `panel` | `drawer`;
/// `window` = `float` | `tile` | `rules`; `scrim`: the panel darkens
/// the desktop.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeOverviewInfo {
    pub place: String,
    #[serde(default = "float")]
    pub window: String,
    #[serde(default)]
    pub scrim: bool,
}

fn float() -> String {
    "float".into()
}

impl Default for HomeOverviewInfo {
    fn default() -> Self {
        Self {
            place: "window".into(),
            window: float(),
            scrim: false,
        }
    }
}

/// `[bar]`: `look` = `chip` | `glyph`; `icon`; `open` = `hover` |
/// `click` (the popout).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeBarInfo {
    pub look: String,
    pub open: String,
    /// The Material Symbols glyph (`[bar] icon`, default `home`).
    #[serde(default)]
    pub icon: String,
}

impl Default for HomeBarInfo {
    fn default() -> Self {
        Self {
            look: "chip".into(),
            open: "hover".into(),
            icon: "home".into(),
        }
    }
}

/// `[widget]` as configured (the shell resolves `monitor` and
/// `follow_monitors` with Spectra's roles); `look` = `compact` |
/// `full`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeWidgetInfo {
    pub enable: bool,
    pub monitor: String,
    pub position: String,
    pub size: u32,
    pub follow: String,
    pub follow_monitors: Vec<String>,
    pub place: String,
    pub dock: String,
    pub look: String,
}

impl Default for HomeWidgetInfo {
    fn default() -> Self {
        Self {
            enable: false,
            monitor: "main".into(),
            position: "bottom-left".into(),
            size: 360,
            follow: "covered".into(),
            follow_monitors: Vec::new(),
            place: "float".into(),
            dock: "panel".into(),
            look: "compact".into(),
        }
    }
}

/// `state.home`. `status`: `off` (disabled), `no_url`, `no_token`, `keyring`,
/// `connecting`, `ok`, `away` (HA unreachable), `auth` (token refused) or
/// `no_area` (none set or none matches; `areas` lists them). `entities`:
/// the resolved room in section order; `link`: the area in HA's web UI.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HomeInfo {
    pub enable: bool,
    pub status: String,
    pub error: Option<String>,
    pub host: Option<String>,
    pub version: Option<String>,
    pub link: Option<String>,
    pub area: Option<HomeArea>,
    pub areas: Vec<HomeArea>,
    /// The config's `area` (the default; 121), as written there.
    #[serde(default)]
    pub area_default: Option<String>,
    /// The room was chosen in the app (else it is the config's or none).
    #[serde(default)]
    pub area_chosen: bool,
    pub entities: Vec<HomeEntity>,
    pub facts: HomeFacts,
    pub lights: u32,
    pub lights_on: u32,
    pub bar: HomeBarInfo,
    pub widget: HomeWidgetInfo,
    /// A mode hides the bar entry and the widget (`[modes]`).
    pub hidden: bool,
    /// Every room with something to show, the computer's first.
    #[serde(default)]
    pub rooms: Vec<HomeRoom>,
    #[serde(default)]
    pub house: HomeHouse,
    #[serde(default)]
    pub overview: HomeOverviewInfo,
    /// HA's dashboards with something to show (`[dashboards]`), HA's order.
    #[serde(default)]
    pub dashboards: Vec<super::HomeDashboard>,
    /// The accounts page: every account, the running sign-in, the
    /// last connection test.
    #[serde(default)]
    pub accounts: Vec<super::HomeAccountInfo>,
    #[serde(default)]
    pub signin: Option<super::HomeSignIn>,
    #[serde(default)]
    pub check: Option<super::HomeCheck>,
}

impl Default for HomeInfo {
    fn default() -> Self {
        Self {
            enable: false,
            status: "off".into(),
            error: None,
            host: None,
            version: None,
            link: None,
            area: None,
            areas: Vec::new(),
            area_default: None,
            area_chosen: false,
            entities: Vec::new(),
            facts: HomeFacts::default(),
            lights: 0,
            lights_on: 0,
            bar: HomeBarInfo::default(),
            widget: HomeWidgetInfo::default(),
            hidden: false,
            rooms: Vec::new(),
            house: HomeHouse::default(),
            overview: HomeOverviewInfo::default(),
            dashboards: Vec::new(),
            accounts: Vec::new(),
            signin: None,
            check: None,
        }
    }
}
