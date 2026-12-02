//! What the run loop knows between messages: the connection, the
//! registries, the room, the states, the modes, the calls in flight.

use std::collections::{HashMap, VecDeque};

use spectra_home_core::Config;
use spectra_home_core::model::{HomeAction, HomeArea, HomeInfo};
use spectra_rt::sync::mpsc::UnboundedSender;
use spectra_rt::sync::watch;

use crate::dashboards::board::Board;
use crate::discovery::{self, Member, Room};
use crate::provider::{Command, EntityState, Registries, ServiceCall, Update};
use crate::react::Reactor;
use crate::view::Conn;
use crate::{actions, provider};

mod boards;
mod publish;

/// A failed action goes back to its client: (entity, error).
pub type Reply = UnboundedSender<(String, String)>;

pub struct Worker {
    pub cfg: Config,
    pub conn: Conn,
    pub modes: Vec<String>,
    reg: Registries,
    room: Room,
    /// Every area as a room (the computer's too), HA's order.
    rooms: Vec<Room>,
    /// People and the scenes in no area (the overview's summary).
    house: Vec<Member>,
    states: Vec<EntityState>,
    /// HA's dashboards to show (`[dashboards]`), HA's order.
    boards: Vec<Board>,
    /// The dashboards a client shows now (their templates are rendered).
    viewing: Vec<String>,
    /// Rendered templates by key.
    rendered: HashMap<String, String>,
    reactor: Reactor,
    commands: Option<UnboundedSender<Command>>,
    tag: u64,
    /// Actions in flight: tag → who asked.
    asked: HashMap<u64, (String, Option<Reply>)>,
    /// Reactions run one after another (a snapshot before its action).
    chain: VecDeque<ServiceCall>,
    chain_tag: Option<u64>,
    out: watch::Sender<HomeInfo>,
}

fn area(a: &provider::Area) -> HomeArea {
    HomeArea {
        id: a.id.clone(),
        name: a.name.clone(),
        icon: a.icon.clone(),
    }
}

impl Worker {
    pub fn new(cfg: Config, out: watch::Sender<HomeInfo>) -> Self {
        Self {
            cfg,
            conn: Conn::default(),
            modes: Vec::new(),
            reg: Registries::default(),
            room: Room::default(),
            rooms: Vec::new(),
            house: Vec::new(),
            states: Vec::new(),
            boards: Vec::new(),
            viewing: Vec::new(),
            rendered: HashMap::new(),
            reactor: Reactor::default(),
            commands: None,
            tag: 0,
            asked: HashMap::new(),
            chain: VecDeque::new(),
            chain_tag: None,
            out,
        }
    }

    pub fn conn_status(&self) -> &str {
        &self.conn.status
    }

    pub fn status(&mut self, s: &str, error: Option<String>) {
        self.conn.status = s.into();
        self.conn.error = error;
        self.publish();
    }

    /// A new session: ask for the registries.
    pub fn connected(&mut self, version: Option<String>, commands: UnboundedSender<Command>) {
        let _ = commands.send(Command::LoadRegistries);
        if self.cfg.dashboards.enable {
            let _ = commands.send(Command::LoadDashboards);
        }
        self.commands = Some(commands);
        self.conn.version = version;
        self.status("connecting", None);
    }

    /// The session ended: forget what is in flight.
    pub fn disconnected(&mut self) {
        self.commands = None;
        self.rendered.clear();
        self.chain.clear();
        self.chain_tag = None;
        for (_, (entity, reply)) in self.asked.drain() {
            if let Some(r) = reply {
                let _ = r.send((entity, "disconnected".into()));
            }
        }
    }

    fn send(&mut self, call: ServiceCall) -> Option<u64> {
        let c = self.commands.as_ref()?;
        self.tag += 1;
        c.send(Command::Call {
            tag: self.tag,
            call,
        })
        .ok()?;
        Some(self.tag)
    }

    fn next_reaction(&mut self) {
        if self.chain_tag.is_some() {
            return;
        }
        while let Some(c) = self.chain.pop_front() {
            if let Some(t) = self.send(c) {
                self.chain_tag = Some(t);
                return;
            }
        }
    }

    /// Returns false when the session is over.
    pub fn on_update(&mut self, u: Update) -> bool {
        match u {
            Update::Registries(r) => {
                self.reg = r;
                self.resolve();
            }
            // Handled by the loop (debounced reload).
            Update::RegistryChanged | Update::DashboardsChanged => {}
            Update::Dashboards(list) => self.dashboards(list),
            Update::Template { key, value } => self.template(key, value),
            Update::States(s) => {
                self.states = s;
                self.publish();
            }
            Update::CallDone { tag, error } => {
                if self.chain_tag == Some(tag) {
                    if let Some(e) = &error {
                        eprintln!("home: reaction failed: {e}");
                    }
                    self.chain_tag = None;
                    self.next_reaction();
                } else if let Some((entity, reply)) = self.asked.remove(&tag)
                    && let Some(e) = error
                {
                    eprintln!("home: {entity}: {e}");
                    if let Some(r) = reply {
                        let _ = r.send((entity, e));
                    }
                }
            }
            Update::Closed(_) => return false,
        }
        true
    }

    fn resolve(&mut self) {
        // The configured power fact is watched wherever it is.
        let mut over = self.cfg.entities.clone();
        if let Some(p) = &self.cfg.facts.power
            && !over.pin.contains(p)
        {
            over.pin.push(p.clone());
        }
        self.room = discovery::resolve(&self.reg, self.cfg.area.as_deref(), &over);
        self.rooms =
            discovery::home::rooms(&self.reg, self.cfg.area.as_deref(), &self.cfg.entities);
        self.house = discovery::home::house(&self.reg);
        self.conn.areas = self.reg.areas.iter().map(area).collect();
        self.conn.area = self.room.area.as_ref().map(area);
        if let Some(c) = &self.commands {
            let _ = c.send(Command::Watch(self.watched()));
        }
        let status = if self.room.area.is_none() && self.room.members.is_empty() {
            "no_area"
        } else {
            "ok"
        };
        self.status(status, None);
    }

    /// A new room (121): resolved at once while connected, else on the
    /// next registries.
    pub fn set_area(&mut self, area: Option<String>, chosen: bool) {
        self.cfg.area = area;
        self.cfg.area_chosen = chosen;
        if matches!(self.conn.status.as_str(), "ok" | "no_area") {
            self.resolve();
        } else {
            self.publish();
        }
    }

    pub fn action(&mut self, a: HomeAction, reply: Option<Reply>) {
        let entity = a.entity().to_string();
        let fail = |reply: &Option<Reply>, e: String| {
            if let Some(r) = reply {
                let _ = r.send((entity.clone(), e));
            }
        };
        let call = actions::to_call(&a, &self.out.borrow());
        match call {
            Err(e) => fail(&reply, e),
            Ok(call) => match self.send(call) {
                Some(t) => {
                    self.asked.insert(t, (entity.clone(), reply));
                }
                None => fail(&reply, "not connected".into()),
            },
        }
    }

    pub fn host_modes(&mut self, modes: Vec<String>) {
        let reg = &self.reg;
        let area_entities = |area: &str, domain: &str| {
            discovery::in_area(reg, area)
                .into_iter()
                .filter(|id| id.split('.').next() == Some(domain))
                .collect()
        };
        let calls = self.reactor.modes(&modes, &self.cfg.react, &area_entities);
        if !calls.is_empty() && self.commands.is_none() {
            eprintln!("home: not connected; a mode reaction is skipped");
        } else {
            self.chain.extend(calls);
            self.next_reaction();
        }
        self.modes = modes;
        self.publish();
    }
}
