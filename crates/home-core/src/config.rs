//! The home config: home.toml at the top level, or the `[home]`
//! table of Spectra's config.toml (see `file`).

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::Deserialize;

macro_rules! str_enum {
    ($(#[$m:meta])* $name:ident { $($v:ident => $s:literal),+ $(,)? } default $d:ident) => {
        $(#[$m])*
        #[derive(Deserialize, serde::Serialize, schemars::JsonSchema, Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name {
            $(
                #[serde(rename = $s)]
                $v,
            )+
        }
        impl $name {
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$v => $s,)+ }
            }
        }
        impl Default for $name {
            fn default() -> Self {
                Self::$d
            }
        }
    };
}

mod file;
pub mod react;
mod validate;

pub use file::{Source, load, parse_home_toml, parse_spectra_toml, source};
pub use react::{ReactAction, ReactCall};
pub use validate::{check_url, valid_entity_id, valid_name};

str_enum!(
    /// The bar entry: a room chip or the glyph only.
    BarLook { Chip => "chip", Glyph => "glyph" } default Chip
);
str_enum!(
    /// What opens the popout from the bar entry.
    Open { Hover => "hover", Click => "click" } default Hover
);
str_enum!(
    /// The widget's corner on its monitor (docked: the edge of that corner).
    Position {
        TopLeft => "top-left", TopRight => "top-right", BottomLeft => "bottom-left",
        BottomRight => "bottom-right", Center => "center"
    } default BottomLeft
);
str_enum!(
    /// Whether the widget moves away when its spot is covered.
    Follow { Covered => "covered", Busy => "busy", Off => "off" } default Covered
);
str_enum!(
    /// A desktop widget or a section of the dock column.
    Place { Float => "float", Dock => "dock" } default Float
);
str_enum!(
    /// A docked widget's shape: full height or as tall as its
    /// content.
    DockLook { Panel => "panel", Card => "card" } default Panel
);
str_enum!(
    /// Compact (chips per light) or full (every light with its slider).
    WidgetLook { Compact => "compact", Full => "full" } default Compact
);
str_enum!(
    /// While the mode is on: the bar entry and the widget stay (`shown`) or
    /// are hidden.
    Privacy { Shown => "shown", Hidden => "hidden" } default Shown
);
str_enum!(
    /// Where the home overview opens: an app window, a big panel over the
    /// desktop, or a drawer out of the right edge.
    OverviewPlace { Panel => "panel", Window => "window", Drawer => "drawer" } default Window
);
str_enum!(
    /// How the overview's window is placed (like music's `window`): opened
    /// floating and centred, tiled by Hyprland, or left to your rules.
    WindowMode { Float => "float", Tile => "tile", Rules => "rules" } default Float
);

#[derive(Deserialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Bar {
    pub look: BarLook,
    pub open: Open,
    /// The entry's Material Symbols glyph; filled while a light is on.
    pub icon: String,
}

impl Default for Bar {
    fn default() -> Self {
        Self {
            look: BarLook::default(),
            open: Open::default(),
            icon: "home".into(),
        }
    }
}

/// `[facts]`: the headline numbers that are not just the room's first
/// sensor of a kind. `power`: the computer's plug (shown as the room's
/// power fact; pinned, so it may be outside the area). Without it no power
/// fact: a lamp's plug is not the PC.
#[derive(Deserialize, Debug, Clone, Default, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Facts {
    /// The computer's plug: a power sensor's entity id (shown as the
    /// room's power fact).
    pub power: Option<String>,
    /// The whole house's power (the overview's summary; pinned like
    /// `power`). Without it the overview shows no house power.
    pub house_power: Option<String>,
}

/// `[overview]`: the whole home, a card per room.
#[derive(Deserialize, Debug, Clone, Default, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Overview {
    pub place: OverviewPlace,
    pub window: WindowMode,
    /// The panel darkens the desktop behind it.
    pub scrim: bool,
}

/// `[dashboards]`: HA's Lovelace dashboards in the
/// overview window's sidebar. Listed: the ones HA shows in its sidebar,
/// minus `hide`, plus HA-hidden ones named in `show` (url path or title,
/// any case). Dashboards with nothing we render are left out anyway.
#[derive(Deserialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Dashboards {
    /// Load HA's dashboards into the overview's sidebar.
    pub enable: bool,
    /// Dashboards left out (url path or title, any case).
    pub hide: Vec<String>,
    /// Dashboards HA hides from its sidebar, listed anyway (url path or
    /// title, any case).
    pub show: Vec<String>,
}

impl Default for Dashboards {
    fn default() -> Self {
        Self {
            enable: true,
            hide: Vec::new(),
            show: Vec::new(),
        }
    }
}

impl Dashboards {
    /// Whether a dashboard (`url_path`, `title`; `sidebar`: HA shows it)
    /// is listed.
    pub fn listed(&self, url_path: &str, title: &str, sidebar: bool) -> bool {
        let named = |list: &[String]| {
            list.iter().any(|n| {
                n.eq_ignore_ascii_case(url_path) || n.trim().eq_ignore_ascii_case(title.trim())
            })
        };
        if named(&self.hide) {
            return false;
        }
        sidebar || named(&self.show)
    }
}

#[derive(Deserialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Widget {
    /// Show the home widget (the room's lights and facts).
    pub enable: bool,
    /// The widget's monitor: a role like `main`, a port or `desc:<description>`.
    pub monitor: String,
    pub position: Position,
    /// The card's width in logical px, 200-800.
    #[schemars(range(min = 200, max = 800))]
    pub size: u32,
    pub follow: Follow,
    /// Monitors to follow to, in order (roles, ports or `desc:` specs);
    /// empty: home, then every monitor left to right.
    pub follow_monitors: Vec<String>,
    pub place: Place,
    /// The docked shape (with `place = "dock"`).
    pub dock: DockLook,
    pub look: WidgetLook,
}

impl Default for Widget {
    fn default() -> Self {
        Self {
            enable: false,
            monitor: "main".into(),
            position: Position::default(),
            size: 360,
            follow: Follow::default(),
            follow_monitors: Vec::new(),
            place: Place::default(),
            dock: DockLook::default(),
            look: WidgetLook::default(),
        }
    }
}

/// Overrides of what discovery finds: `pin` adds entities from
/// outside the area, `hide` drops some, `order` puts these first within
/// their section, `rename` gives a name; unavailable entities (HA says
/// `unavailable` or `unknown`) are left out unless `show_unavailable` or pinned.
#[derive(Deserialize, Debug, Clone, Default, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Entities {
    /// Entity ids added to the room, also from outside the area.
    pub pin: Vec<String>,
    /// Entity ids left out.
    pub hide: Vec<String>,
    /// Entity ids put first within their section, in this order.
    pub order: Vec<String>,
    /// Names by entity id, instead of HA's.
    pub rename: BTreeMap<String, String>,
    /// Also show entities HA reports as `unavailable` or `unknown`.
    pub show_unavailable: bool,
}

/// What a mode does when it starts (`on`) and ends (`off`); see `react`.
#[derive(Deserialize, Debug, Clone, Default, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Reaction {
    /// When the mode starts: `"scene.x"` / `"script.x"`, or
    /// `"<domain>.<service> <entity>|area:<id> key=value … [option]"`.
    pub on: Option<String>,
    /// When it ends: an action like `on`, or `"restore"` (the snapshot
    /// taken before `on`).
    pub off: Option<String>,
}

/// `[react]`: Spectra's modes drive Home Assistant. Empty by default.
#[derive(Deserialize, Debug, Clone, Default, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct React {
    pub sharing: Option<Reaction>,
    pub lock: Option<Reaction>,
    pub gaming: Option<Reaction>,
}

impl React {
    /// (mode name as the host sends it, reaction).
    pub fn all(&self) -> Vec<(&'static str, &Reaction)> {
        [
            ("sharing", &self.sharing),
            ("locked", &self.lock),
            ("gaming", &self.gaming),
        ]
        .into_iter()
        .filter_map(|(m, r)| r.as_ref().map(|r| (m, r)))
        .collect()
    }
}

/// `[modes]`: what a mode hides (the bar entry and the widget).
#[derive(Deserialize, Debug, Clone, Default, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Modes {
    /// While a screen share is on.
    pub sharing: Privacy,
    /// While game mode is on.
    pub gaming: Privacy,
}

#[derive(Deserialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Turns home on (the service, the bar entry, the overview, the widget).
    /// Default: on in home.toml (the app's own file), off as `[home]` in config.toml.
    pub enable: bool,
    /// Optional: the account lives in the app (the overview's Accounts
    /// page or `spectra-home login`). Set here, Home Assistant's address,
    /// e.g. `https://home.example.org`, read-only in the app; with
    /// `token_file` / `token_command` it needs no sign-in.
    pub url: Option<String>,
    /// The keyring entry is `home/<name>`.
    pub name: String,
    /// A file holding the long-lived access token (trimmed); else
    /// `token_command`, else the keyring.
    pub token_file: Option<PathBuf>,
    /// A shell command (`sh -c`) that prints the access token.
    pub token_command: Option<String>,
    /// The HA area this computer is in (id or name): only the default;
    /// the room is chosen in the app (the Accounts page, or
    /// `spectra-home area`), which wins.
    pub area: Option<String>,
    /// `[bar]`: the "home" entry in Spectra's bar.
    pub bar: Bar,
    /// `[widget]`: the home widget on the desktop or in the dock.
    pub widget: Widget,
    pub entities: Entities,
    pub facts: Facts,
    pub overview: Overview,
    pub dashboards: Dashboards,
    pub react: React,
    pub modes: Modes,
    /// The file sets `enable`: without it, accounts added in the app
    /// turn home on (`accounts::effective`).
    #[serde(skip)]
    pub enable_set: bool,
    /// The config's own `area` when the app chose another (`choices`).
    #[serde(skip)]
    pub area_default: Option<String>,
    /// `area` is the app's choice, not the config's.
    #[serde(skip)]
    pub area_chosen: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enable: false,
            url: None,
            name: "default".into(),
            token_file: None,
            token_command: None,
            area: None,
            bar: Bar::default(),
            widget: Widget::default(),
            entities: Entities::default(),
            facts: Facts::default(),
            overview: Overview::default(),
            dashboards: Dashboards::default(),
            react: React::default(),
            modes: Modes::default(),
            enable_set: false,
            area_default: None,
            area_chosen: false,
        }
    }
}

/// The keyring key of an account name.
pub fn key(name: &str) -> String {
    format!("home/{name}")
}

#[cfg(test)]
mod tests;
