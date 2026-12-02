//! The port: how the service talks to a home server. One adapter
//! today, `homeassistant` (WebSocket API). A connection is a `Session`: the
//! adapter runs it in its own task, the caller sends `Command`s and reads
//! `Update`s; the session is over when `updates` ends (after `Closed`).

use serde_json::{Map, Value};
use spectra_rt::BoxFuture;
use spectra_rt::sync::mpsc;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Area {
    pub id: String,
    pub name: String,
    /// HA's icon for it (`mdi:sofa`), if set.
    pub icon: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Device {
    pub id: String,
    /// The user's name, else the integration's.
    pub name: String,
    pub area_id: Option<String>,
}

/// An entity registry entry. `area_id` set here wins over its device's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntityEntry {
    pub entity_id: String,
    pub device_id: Option<String>,
    pub area_id: Option<String>,
    /// The user's name for it (else the state's `friendly_name`).
    pub name: Option<String>,
    /// HA's `has_entity_name`: the name shown is the device's name, then
    /// `original_name` (none: the device's name alone).
    pub has_entity_name: bool,
    pub original_name: Option<String>,
    /// `hidden_by` or `disabled_by` is set.
    pub hidden: bool,
    pub disabled: bool,
    /// `config` or `diagnostic` (not shown unless pinned).
    pub category: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Registries {
    pub areas: Vec<Area>,
    pub devices: Vec<Device>,
    pub entities: Vec<EntityEntry>,
}

/// An entity's state and attributes as HA has them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntityState {
    pub entity_id: String,
    pub state: String,
    pub attributes: Map<String, Value>,
}

/// An HA action (`call_service`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServiceCall {
    pub domain: String,
    pub service: String,
    pub data: Map<String, Value>,
    pub entities: Vec<String>,
    pub areas: Vec<String>,
}

/// A Jinja template HA renders for us (`render_template`), known by `key`
/// (the same text with the same variables: one key).
#[derive(Clone, Debug, PartialEq)]
pub struct Template {
    pub key: String,
    pub template: String,
    pub variables: Value,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HomeError {
    /// Not reachable (network, TLS, DNS, closed): try again later.
    Unreachable(String),
    /// The token was refused.
    Auth(String),
    /// The server said something unexpected.
    Protocol(String),
}

impl std::fmt::Display for HomeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HomeError::Unreachable(m) => write!(f, "unreachable: {m}"),
            HomeError::Auth(m) => write!(f, "token refused: {m}"),
            HomeError::Protocol(m) => write!(f, "protocol: {m}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Answered by `Update::Registries`.
    LoadRegistries,
    /// Watch exactly these entities (replaces the last watch); answered by
    /// `Update::States` now and after every change.
    Watch(Vec<String>),
    /// Answered by `Update::Dashboards`.
    LoadDashboards,
    /// Render exactly these templates (replaces the last set: gone ones
    /// are unsubscribed, kept ones stay); answered by `Update::Template`
    /// now and after every change of what they read.
    Templates(Vec<Template>),
    /// Answered by `Update::CallDone` with the same tag.
    Call { tag: u64, call: ServiceCall },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Update {
    Registries(Registries),
    /// The area, device or entity registry changed: load them again.
    RegistryChanged,
    /// A dashboard was saved in HA (`lovelace_updated`): load them again.
    DashboardsChanged,
    /// A template's result (`None`: it rendered to nothing), or HA's
    /// error for it.
    Template {
        key: String,
        value: Result<Option<String>, String>,
    },
    /// The dashboards with their configs.
    Dashboards(Vec<crate::dashboards::board::Listed>),
    /// Every watched entity that exists, after each change.
    States(Vec<EntityState>),
    CallDone {
        tag: u64,
        error: Option<String>,
    },
    /// The last update of a session.
    Closed(HomeError),
}

pub struct Session {
    /// The server's version (HA's `ha_version`).
    pub version: Option<String>,
    pub updates: mpsc::UnboundedReceiver<Update>,
    pub commands: mpsc::UnboundedSender<Command>,
}

pub trait HomeProvider: Send + Sync {
    /// Connects and authenticates; registry change events are subscribed
    /// already.
    fn connect<'a>(
        &'a self,
        url: &'a str,
        token: &'a str,
    ) -> BoxFuture<'a, Result<Session, HomeError>>;
}
