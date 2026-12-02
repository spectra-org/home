//! A fake Home Assistant for tests (test builds only): one 127.0.0.1 port
//! serving the WebSocket API (`/api/websocket`, plain ws) and the two
//! login endpoints (`POST /auth/token`, `POST /auth/revoke`).
//!
//! ```ignore
//! use crate::homeassistant::fake::{self, FakeConfig, FakeHa};
//! let (url, ha) = FakeHa::start(FakeConfig {
//!     areas: vec![fake::area("office", "Office")],
//!     devices: vec![fake::device("d1", "Hue", Some("office"))],
//!     entities: vec![fake::entity("light.desk", Some("d1"), None)],
//!     states: vec![fake::state("light.desk", "on", json!({ "brightness": 80 }))],
//!     ..FakeConfig::default()
//! }).await;
//! let session = HaProvider.connect(&url, fake::TOKEN).await?;
//! ```
//!
//! `url` is `http://127.0.0.1:<port>`. The server:
//! - authenticates with `config.token` (default `fake::TOKEN`) or a
//!   long-lived token it made, any other token gets `auth_invalid`;
//!   `auth_ok` carries `config.version`;
//! - `GET /manifest.json` names Home Assistant, `GET /api/config` gives
//!   `{version}` with an accepted `Authorization: Bearer` token, else 401
//!   (Test connection);
//! - answers `config/{area,device,entity}_registry/list` with the raw JSON
//!   in `config.areas/devices/entities` (build them with `area`, `device`,
//!   `entity` or `json!`), `subscribe_events`, `unsubscribe_events`,
//!   `subscribe_entities` (initial `a` event of the asked ids that exist,
//!   then `a`/`c`/`r` diffs as the handle changes them), `call_service`
//!   (recorded; succeeds unless `fail_calls`), `ping` (`pong` unless
//!   `set_pong(false)`), `auth/current_user` (`config.user`) and
//!   `auth/long_lived_access_token` (`"llat-<client_name>"`, recorded);
//! - `POST /auth/token` with `code == config.code` gives
//!   `{access_token: config.token, refresh_token: fake::REFRESH}` (forms
//!   recorded), `POST /auth/revoke` records the `token`;
//! - `get_panels` gives `config.panels`, `lovelace/config` gives
//!   `config.lovelace[url_path]` (null = `lovelace`), else
//!   `config_not_found`; `lovelace/dashboards/list` gives `config.dashboards`;
//!   `set_lovelace(path, config)` saves one and fires `lovelace_updated`;
//! - `render_template` renders with the tiny Jinja of `fake::template`
//!   (result event at once, again when an entity it names or its `entity`
//!   variable changes; `templates()` lists every one asked).
//!
//! Handle (`FakeHa`, cheap to clone; every method is sync):
//! `set_state(state)` / `remove_state(id)` push diffs to every watching
//! connection; `edit_registries(|r| …)` then `registry_changed(event)`
//! (e.g. `"entity_registry_updated"`) fires the event; `calls()`,
//! `fail_calls(Some(msg))`, `watches()` (every `entity_ids` list asked),
//! `unsubscribed()` (subscription ids), `long_lived()`, `token_forms()`,
//! `revoked()`, `logins()` (successful auths), `set_pong(bool)`,
//! `close_all()` (closes every WebSocket).

mod http;
mod template;
mod ws;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

use serde_json::{Value, json};
use spectra_rt::sync::mpsc;
use spectra_rt::tcp::TcpListener;

use crate::provider::EntityState;

pub(crate) const TOKEN: &str = "fake-token";
pub(crate) const REFRESH: &str = "fake-refresh";

#[derive(Clone, Debug)]
pub(crate) struct FakeConfig {
    pub token: String,
    pub version: String,
    pub user: String,
    /// The authorization code `/auth/token` accepts.
    pub code: String,
    pub areas: Vec<Value>,
    pub devices: Vec<Value>,
    pub entities: Vec<Value>,
    pub states: Vec<EntityState>,
    /// `get_panels`' answer (an object keyed by url path).
    pub panels: Value,
    /// `lovelace/config` by url path (`lovelace`: the default one, asked
    /// with `url_path: null`); missing ones answer `config_not_found`.
    pub lovelace: BTreeMap<String, Value>,
    /// `lovelace/dashboards/list`'s answer.
    pub dashboards: Vec<Value>,
}

impl Default for FakeConfig {
    fn default() -> Self {
        FakeConfig {
            token: TOKEN.into(),
            version: "2026.11.0".into(),
            user: "Alice".into(),
            code: "fake-code".into(),
            areas: Vec::new(),
            devices: Vec::new(),
            entities: Vec::new(),
            states: Vec::new(),
            panels: json!({}),
            lovelace: BTreeMap::new(),
            dashboards: Vec::new(),
        }
    }
}

/// The registries as the fake serves them (raw HA JSON).
#[derive(Clone, Debug, Default)]
pub(crate) struct FakeRegistries {
    pub areas: Vec<Value>,
    pub devices: Vec<Value>,
    pub entities: Vec<Value>,
}

pub(crate) fn area(id: &str, name: &str) -> Value {
    json!({ "area_id": id, "name": name, "aliases": [], "floor_id": null })
}

pub(crate) fn device(id: &str, name: &str, area: Option<&str>) -> Value {
    json!({ "id": id, "name": name, "name_by_user": null, "area_id": area })
}

pub(crate) fn entity(id: &str, device: Option<&str>, area: Option<&str>) -> Value {
    json!({ "entity_id": id, "device_id": device, "area_id": area, "name": null,
            "hidden_by": null, "disabled_by": null, "entity_category": null })
}

pub(crate) fn state(id: &str, s: &str, attributes: Value) -> EntityState {
    EntityState {
        entity_id: id.into(),
        state: s.into(),
        attributes: attributes.as_object().cloned().unwrap_or_default(),
    }
}

#[derive(Clone, Debug)]
enum Push {
    State {
        id: String,
        old: Option<EntityState>,
        new: Option<EntityState>,
    },
    Event(String),
    Close,
}

#[derive(Default)]
struct Inner {
    token: String,
    version: String,
    user: String,
    code: String,
    registries: FakeRegistries,
    states: BTreeMap<String, EntityState>,
    conns: Vec<mpsc::UnboundedSender<Push>>,
    calls: Vec<Value>,
    call_error: Option<String>,
    no_pong: bool,
    watches: Vec<Vec<String>>,
    unsubscribed: Vec<u64>,
    templates: Vec<String>,
    long_lived: Vec<Value>,
    token_forms: Vec<Vec<(String, String)>>,
    revoked: Vec<String>,
    logins: usize,
    panels: Value,
    lovelace: BTreeMap<String, Value>,
    dashboards: Vec<Value>,
}

impl Inner {
    /// `config.token`, or a long-lived token it made.
    fn accepts(&self, token: &str) -> bool {
        token == self.token
            || token.strip_prefix("llat-").is_some_and(|c| {
                self.long_lived
                    .iter()
                    .any(|m| m["client_name"].as_str() == Some(c))
            })
    }
}

#[derive(Clone)]
pub(crate) struct FakeHa {
    inner: Arc<Mutex<Inner>>,
}

impl FakeHa {
    /// Listens on 127.0.0.1:<free port>; gives `http://127.0.0.1:<port>`.
    pub async fn start(config: FakeConfig) -> (String, FakeHa) {
        let inner = Inner {
            token: config.token,
            version: config.version,
            user: config.user,
            code: config.code,
            registries: FakeRegistries {
                areas: config.areas,
                devices: config.devices,
                entities: config.entities,
            },
            panels: config.panels,
            lovelace: config.lovelace,
            dashboards: config.dashboards,
            states: config
                .states
                .into_iter()
                .map(|s| (s.entity_id.clone(), s))
                .collect(),
            ..Inner::default()
        };
        let ha = FakeHa {
            inner: Arc::new(Mutex::new(inner)),
        };
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.expect("bind");
        let url = format!("http://{}", listener.local_addr().expect("addr"));
        let server = ha.clone();
        spectra_rt::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                spectra_rt::spawn(http::serve(stream, server.clone()));
            }
        });
        (url, ha)
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn push(&self, push: Push) {
        self.lock().conns.retain(|c| c.send(push.clone()).is_ok());
    }

    pub fn set_state(&self, state: EntityState) {
        let id = state.entity_id.clone();
        let old = self.lock().states.insert(id.clone(), state.clone());
        self.push(Push::State {
            id,
            old,
            new: Some(state),
        });
    }

    pub fn remove_state(&self, id: &str) {
        let old = self.lock().states.remove(id);
        self.push(Push::State {
            id: id.into(),
            old,
            new: None,
        });
    }

    pub fn edit_registries(&self, edit: impl FnOnce(&mut FakeRegistries)) {
        edit(&mut self.lock().registries);
    }

    /// Fires `event` (e.g. `"area_registry_updated"`) to its subscribers.
    pub fn registry_changed(&self, event: &str) {
        self.push(Push::Event(event.into()));
    }

    /// Saves a dashboard's config and fires `lovelace_updated`.
    pub fn set_lovelace(&self, url_path: &str, config: Value) {
        self.lock().lovelace.insert(url_path.into(), config);
        self.push(Push::Event("lovelace_updated".into()));
    }

    pub fn calls(&self) -> Vec<Value> {
        self.lock().calls.clone()
    }

    pub fn fail_calls(&self, error: Option<&str>) {
        self.lock().call_error = error.map(str::to_string);
    }

    pub fn watches(&self) -> Vec<Vec<String>> {
        self.lock().watches.clone()
    }

    /// Every template `render_template` was asked for.
    pub fn templates(&self) -> Vec<String> {
        self.lock().templates.clone()
    }

    pub fn unsubscribed(&self) -> Vec<u64> {
        self.lock().unsubscribed.clone()
    }

    pub fn long_lived(&self) -> Vec<Value> {
        self.lock().long_lived.clone()
    }

    pub fn token_forms(&self) -> Vec<Vec<(String, String)>> {
        self.lock().token_forms.clone()
    }

    pub fn revoked(&self) -> Vec<String> {
        self.lock().revoked.clone()
    }

    pub fn logins(&self) -> usize {
        self.lock().logins
    }

    /// WebSockets open now (as of the last push).
    pub fn connections(&self) -> usize {
        self.lock().conns.len()
    }

    pub fn set_pong(&self, on: bool) {
        self.lock().no_pong = !on;
    }

    pub fn close_all(&self) {
        self.push(Push::Close);
    }
}
