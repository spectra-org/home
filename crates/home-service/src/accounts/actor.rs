//! The accounts side of the service: one task that holds the merged
//! accounts (config + accounts.json), whether each can sign in, the running
//! sign-in and the last test; it answers the `account_*` requests
//! (`actions`) and publishes its part of the state. It writes
//! accounts.json or the keyring and says so (`changed`): the service then
//! restarts the connection with the account as it is now.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use spectra_accounts::flow::run::Run;
use spectra_accounts::flow::{FlowError, Form, LoginFlow, SignedIn, Step};
use spectra_accounts::store::{self, Stored};
use spectra_accounts::{Account, Login, Source as From};
use spectra_home_core::accounts as core;
use spectra_home_core::config::{Config, key};
use spectra_home_core::model::{HomeAccountInfo, HomeCheck, HomeSignIn};
use spectra_home_core::protocol::{ClientMsg, ServerMsg};
use spectra_rt::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};
use spectra_rt::sync::watch;
use spectra_secret::SecretStore;

use super::view::AccountsState;

pub struct Ctx {
    /// The state dir (accounts.json).
    pub dir: PathBuf,
    pub secrets: Arc<dyn SecretStore>,
    /// Where the accounts page's part goes (the service composes it).
    pub out: watch::Sender<AccountsState>,
    /// accounts.json or a token changed: reconnect now.
    pub changed: Box<dyn Fn() + Send + Sync>,
    /// The long-lived token's name in HA ("Spectra (<host>)").
    pub client: String,
}

pub enum Msg {
    Request {
        msg: ClientMsg,
        out: UnboundedSender<ServerMsg>,
    },
    /// The config (re)loaded, or accounts.json changed.
    Reload {
        cfg: Box<Config>,
        managed_by: String,
    },
    Step(u64, Step),
    Done(u64, Result<SignedIn, FlowError>),
    Checked(u64, HomeCheck),
}

#[derive(Clone)]
pub struct Handle {
    pub tx: UnboundedSender<Msg>,
}

impl Handle {
    pub fn send(&self, m: Msg) {
        let _ = self.tx.send(m);
    }
}

/// What a finished sign-in is for.
pub(super) enum Pending {
    /// A new account: kept once signed in.
    Add(Stored),
    /// One there already signs in (again).
    Again,
}

pub(super) struct Running {
    pub round: u64,
    pub pending: Pending,
    pub form: Form,
    pub run: Run,
}

pub(super) struct Actor {
    pub ctx: Ctx,
    pub tx: UnboundedSender<Msg>,
    pub cfg: Config,
    pub managed_by: String,
    /// Merged, in order.
    pub list: Vec<Account>,
    pub logins: BTreeMap<String, Login>,
    pub running: Option<Running>,
    pub signin: Option<HomeSignIn>,
    pub check: Option<HomeCheck>,
    pub round: u64,
    pub check_round: u64,
}

pub fn spawn(ctx: Ctx, cfg: Config, managed_by: String) -> Handle {
    let (tx, rx) = mpsc::unbounded_channel();
    let a = Actor {
        ctx,
        tx: tx.clone(),
        cfg,
        managed_by,
        list: Vec::new(),
        logins: BTreeMap::new(),
        running: None,
        signin: None,
        check: None,
        round: 0,
        check_round: 0,
    };
    spectra_rt::spawn(a.serve(rx));
    Handle { tx }
}

impl Actor {
    async fn serve(mut self, mut rx: UnboundedReceiver<Msg>) {
        self.reload().await;
        self.publish();
        while let Some(m) = rx.recv().await {
            match m {
                Msg::Request { msg, out } => self.on_request(msg, &out).await,
                Msg::Reload { cfg, managed_by } => {
                    self.cfg = *cfg;
                    self.managed_by = managed_by;
                    self.reload().await;
                }
                Msg::Step(r, s) => {
                    if self.running.as_ref().is_some_and(|x| x.round == r)
                        && let Some(v) = &mut self.signin
                    {
                        v.apply(&s);
                    }
                }
                Msg::Done(r, out) => self.on_done(r, out).await,
                Msg::Checked(r, c) => {
                    if r == self.check_round {
                        self.check = Some(c);
                    }
                }
            }
            self.publish();
        }
    }

    /// The merged list again, and who can sign in.
    pub(super) async fn reload(&mut self) {
        let s = store::load(&core::file(&self.ctx.dir), "home");
        self.list = core::merged(&self.cfg, &s);
        let mut logins = BTreeMap::new();
        for a in &self.list {
            let l = if core::auth_of(a) == "file" {
                Login::Ok
            } else {
                match self.ctx.secrets.get(&key(&a.name)).await {
                    Ok(Some(t)) if !t.is_empty() => Login::Ok,
                    Ok(_) => Login::Needed,
                    // A locked keyring is no "Sign in needed": the loop says.
                    Err(_) => Login::Ok,
                }
            };
            logins.insert(a.name.clone(), l);
        }
        self.logins = logins;
    }

    pub(super) fn find(&self, name: &str) -> Option<&Account> {
        self.list.iter().find(|a| a.name == name)
    }

    fn state(&self) -> AccountsState {
        let active = core::active(&self.list).map(|a| a.name.clone());
        let accounts = self
            .list
            .iter()
            .map(|a| {
                let managed = a.source == From::Config;
                let url = a.str("url").unwrap_or_default().to_string();
                HomeAccountInfo {
                    name: a.name.clone(),
                    kind: a.kind.clone(),
                    host: spectra_accounts::wire::host(&url),
                    url,
                    source: a.source.as_str().into(),
                    locked: if managed {
                        a.locked.clone()
                    } else {
                        Vec::new()
                    },
                    managed_by: if managed {
                        self.managed_by.clone()
                    } else {
                        String::new()
                    },
                    adopted: a.adopted,
                    login: self
                        .logins
                        .get(&a.name)
                        .copied()
                        .unwrap_or(Login::Ok)
                        .as_str()
                        .into(),
                    auth: core::auth_of(a).into(),
                    active: active.as_deref() == Some(a.name.as_str()),
                    ..Default::default()
                }
            })
            .collect();
        AccountsState {
            accounts,
            signin: self.signin.clone(),
            check: self.check.clone(),
        }
    }

    fn publish(&mut self) {
        let s = self.state();
        self.ctx.out.send_if_modified(|old| {
            let changed = *old != s;
            if changed {
                *old = s;
            }
            changed
        });
    }

    /// Starts a sign-in (the one before is cancelled).
    pub(super) fn start(&mut self, flow: Arc<dyn LoginFlow>, form: Form, pending: Pending) {
        self.round += 1;
        let round = self.round;
        let (a, b) = (self.tx.clone(), self.tx.clone());
        self.signin = Some(HomeSignIn {
            account: form.name.clone(),
            step: "checking".into(),
            ..Default::default()
        });
        let run = spectra_accounts::flow::run::start(
            flow,
            form.clone(),
            round,
            move |r, s| {
                let _ = a.send(Msg::Step(r, s));
            },
            move |r, out| {
                let _ = b.send(Msg::Done(r, out));
            },
        );
        self.running = Some(Running {
            round,
            pending,
            form,
            run,
        });
    }
}
