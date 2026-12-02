//! A connected session: one task owns the socket, serves `Command`s and
//! turns HA's messages into `Update`s until the connection ends.

use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value, json};
use spectra_rt::sync::mpsc;
use spectra_rt::time::{Duration, Instant, interval_at, sleep_until};

use super::boards;
use super::conn::{Conn, error_text};
use super::diff::{self, States};
use super::registries::{Load, Part};
use super::templates;
use crate::provider::{Command, HomeError, ServiceCall, Session, Update};

/// A `ping` every `every`; no `pong` within `within`: the connection is
/// dead.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Keepalive {
    pub every: Duration,
    pub within: Duration,
}

impl Default for Keepalive {
    fn default() -> Self {
        Keepalive {
            every: Duration::from_secs(30),
            within: Duration::from_secs(10),
        }
    }
}

enum Pending {
    Registry {
        load: u64,
        part: Part,
    },
    Call(u64),
    BoardList {
        load: u64,
    },
    BoardConfig {
        load: u64,
        index: usize,
    },
    Watch,
    /// A `render_template` subscription (its key).
    Template,
    Ignore,
}

struct Run {
    conn: Conn,
    updates: mpsc::UnboundedSender<Update>,
    states: States,
    /// The current `subscribe_entities` id.
    watch: Option<u64>,
    registry_subs: HashSet<u64>,
    /// The `lovelace_updated` subscription.
    board_sub: Option<u64>,
    board_loads: HashMap<u64, boards::Load>,
    /// The `render_template` subscriptions.
    templates: templates::Subs,
    pending: HashMap<u64, Pending>,
    loads: HashMap<u64, Load>,
    next_load: u64,
    /// The ping waiting for its pong, and until when.
    ping: Option<(u64, Instant)>,
    keepalive: Keepalive,
}

/// Starts the task; `registry_subs` are the ids of the registry event
/// subscriptions made while connecting, `board_sub` the
/// `lovelace_updated` one.
pub(crate) fn start(
    conn: Conn,
    version: Option<String>,
    registry_subs: Vec<u64>,
    board_sub: Option<u64>,
    keepalive: Keepalive,
) -> Session {
    let (updates, updates_rx) = mpsc::unbounded_channel();
    let (commands_tx, commands) = mpsc::unbounded_channel();
    let pending = registry_subs
        .iter()
        .chain(board_sub.iter())
        .map(|id| (*id, Pending::Ignore))
        .collect();
    let run = Run {
        conn,
        updates,
        states: States::new(),
        watch: None,
        registry_subs: registry_subs.into_iter().collect(),
        board_sub,
        board_loads: HashMap::new(),
        templates: templates::Subs::default(),
        pending,
        loads: HashMap::new(),
        next_load: 0,
        ping: None,
        keepalive,
    };
    spectra_rt::spawn(run.main(commands));
    Session {
        version,
        updates: updates_rx,
        commands: commands_tx,
    }
}

impl Run {
    async fn main(mut self, mut commands: mpsc::UnboundedReceiver<Command>) {
        let reason = self.drive(&mut commands).await;
        if let Some(reason) = reason {
            let _ = self.updates.send(Update::Closed(reason));
        }
        self.conn.close().await;
    }

    /// Runs until the connection fails (the reason) or the caller has gone
    /// (`None`).
    async fn drive(
        &mut self,
        commands: &mut mpsc::UnboundedReceiver<Command>,
    ) -> Option<HomeError> {
        let every = self.keepalive.every;
        let mut tick = interval_at(Instant::now() + every, every);
        loop {
            let deadline = self.ping.map(|(_, d)| d);
            let step = spectra_rt::select! {
                msg = self.conn.recv() => match msg {
                    Ok(msg) => self.on_message(msg).await,
                    Err(e) => Err(e),
                },
                cmd = commands.recv() => match cmd {
                    Some(cmd) => self.on_command(cmd).await,
                    None => return None,
                },
                _ = tick.tick() => self.send_ping().await,
                _ = sleep_until(deadline.unwrap_or_else(Instant::now)), if deadline.is_some() => {
                    Err(HomeError::Unreachable("no answer to ping".into()))
                }
            };
            if let Err(e) = step {
                return Some(e);
            }
            if self.updates.is_closed() {
                return None;
            }
        }
    }

    fn emit(&self, update: Update) {
        let _ = self.updates.send(update);
    }

    async fn send_ping(&mut self) -> Result<(), HomeError> {
        if self.ping.is_some() {
            return Ok(());
        }
        let id = self.conn.request(json!({ "type": "ping" })).await?;
        self.ping = Some((id, Instant::now() + self.keepalive.within));
        Ok(())
    }

    async fn on_command(&mut self, cmd: Command) -> Result<(), HomeError> {
        match cmd {
            Command::LoadRegistries => {
                let load = self.next_load;
                self.next_load += 1;
                self.loads.insert(load, Load::default());
                for part in Part::ALL {
                    let id = self.conn.request(json!({ "type": part.command() })).await?;
                    self.pending.insert(id, Pending::Registry { load, part });
                }
            }
            Command::Watch(ids) => {
                if let Some(old) = self.watch.take() {
                    let msg = json!({ "type": "unsubscribe_events", "subscription": old });
                    let id = self.conn.request(msg).await?;
                    self.pending.insert(id, Pending::Ignore);
                }
                self.states.clear();
                if ids.is_empty() {
                    self.emit(Update::States(Vec::new()));
                } else {
                    let msg = json!({ "type": "subscribe_entities", "entity_ids": ids });
                    let id = self.conn.request(msg).await?;
                    self.pending.insert(id, Pending::Watch);
                    self.watch = Some(id);
                }
            }
            Command::LoadDashboards => {
                let load = self.next_load;
                self.next_load += 1;
                let id = self.conn.request(boards::list_request()).await?;
                self.pending.insert(id, Pending::BoardList { load });
            }
            Command::Templates(want) => {
                let (drop, new) = self.templates.plan(&want);
                for old in drop {
                    let msg = json!({ "type": "unsubscribe_events", "subscription": old });
                    let id = self.conn.request(msg).await?;
                    self.pending.insert(id, Pending::Ignore);
                }
                for t in new {
                    let id = self.conn.request(templates::request(t)).await?;
                    self.templates.add(t.key.clone(), id);
                    self.pending.insert(id, Pending::Template);
                }
            }
            Command::Call { tag, call } => {
                let id = self.conn.request(call_message(&call)).await?;
                self.pending.insert(id, Pending::Call(tag));
            }
        }
        Ok(())
    }

    async fn on_message(&mut self, msg: Value) -> Result<(), HomeError> {
        let id = msg["id"].as_u64();
        match msg["type"].as_str() {
            Some("result") => match id.and_then(|id| self.pending.remove(&id)) {
                Some(Pending::BoardList { load }) => self.board_list(load, &msg).await?,
                Some(Pending::BoardConfig { load, index }) => self.board_config(load, index, &msg),
                Some(p) => self.on_result(p, &msg)?,
                None => {}
            },
            Some("event") if id.is_some() && id == self.board_sub => {
                self.emit(Update::DashboardsChanged);
            }
            Some("event") if id.is_some_and(|i| self.templates.key(i).is_some()) => {
                let key = id.and_then(|i| self.templates.key(i)).cloned();
                let value = templates::event(&msg["event"]);
                if let Some(key) = key {
                    self.emit(Update::Template { key, value });
                }
            }
            Some("event") if id.is_some() && id == self.watch => {
                diff::apply(&mut self.states, &msg["event"]);
                self.emit(Update::States(diff::all(&self.states)));
            }
            Some("event") if id.is_some_and(|id| self.registry_subs.contains(&id)) => {
                self.emit(Update::RegistryChanged);
            }
            Some("pong") if id.is_some() && id == self.ping.map(|(p, _)| p) => self.ping = None,
            _ => {}
        }
        Ok(())
    }

    fn on_result(&mut self, pending: Pending, msg: &Value) -> Result<(), HomeError> {
        let ok = msg["success"] == true;
        match pending {
            Pending::Registry { load, part } => {
                if !ok {
                    return Err(HomeError::Protocol(format!(
                        "{}: {}",
                        part.command(),
                        error_text(msg)
                    )));
                }
                let Some(l) = self.loads.get_mut(&load) else {
                    return Ok(());
                };
                l.set(part, &msg["result"]);
                if let Some(r) = l.take() {
                    self.loads.remove(&load);
                    self.emit(Update::Registries(r));
                }
            }
            Pending::Call(tag) => {
                let error = (!ok).then(|| error_text(msg));
                self.emit(Update::CallDone { tag, error });
            }
            Pending::Watch if !ok => {
                return Err(HomeError::Protocol(format!(
                    "subscribe_entities: {}",
                    error_text(msg)
                )));
            }
            Pending::Template if !ok => {
                let id = msg["id"].as_u64().unwrap_or_default();
                if let Some(key) = self.templates.key(id).cloned() {
                    self.templates.failed(id);
                    self.emit(Update::Template {
                        key,
                        value: Err(error_text(msg)),
                    });
                }
            }
            Pending::Watch | Pending::Template | Pending::Ignore => {}
            Pending::BoardList { .. } | Pending::BoardConfig { .. } => {}
        }
        Ok(())
    }

    /// The list is in: ask for every config (none: done at once).
    async fn board_list(&mut self, load: u64, msg: &Value) -> Result<(), HomeError> {
        let ok = msg["success"] == true;
        let list = boards::listed(ok.then_some(&msg["result"]));
        let paths: Vec<String> = list.iter().map(|l| l.url_path.clone()).collect();
        self.board_loads.insert(
            load,
            boards::Load {
                waiting: list.len(),
                list,
            },
        );
        for (index, path) in paths.iter().enumerate() {
            let id = self.conn.request(boards::config_request(path)).await?;
            self.pending
                .insert(id, Pending::BoardConfig { load, index });
        }
        Ok(())
    }

    fn board_config(&mut self, load: u64, index: usize, msg: &Value) {
        let done = self
            .board_loads
            .get_mut(&load)
            .is_some_and(|l| l.set(index, msg));
        if done && let Some(l) = self.board_loads.remove(&load) {
            self.emit(Update::Dashboards(l.list));
        }
    }
}

pub(crate) fn call_message(call: &ServiceCall) -> Value {
    let mut msg = json!({
        "type": "call_service",
        "domain": call.domain,
        "service": call.service,
        "service_data": call.data,
    });
    let mut target = Map::new();
    if !call.entities.is_empty() {
        target.insert("entity_id".into(), json!(call.entities));
    }
    if !call.areas.is_empty() {
        target.insert("area_id".into(), json!(call.areas));
    }
    if !target.is_empty() {
        msg["target"] = Value::Object(target);
    }
    msg
}
