//! The home service (088): `spectra-home serve`. One per socket; it owns
//! the HA connection (`run`) and answers clients (`clients`). Config:
//! home.toml or Spectra's `[home]`, watched; a valid change restarts the
//! connection (the host's modes are kept, the reaction baseline starts
//! over). Accounts (106): the accounts side (`accounts`) answers the
//! accounts page; what it or the CLI writes to accounts.json, and a new
//! token, restart the connection with the account as it is now. Stops on
//! `quit`, SIGTERM/SIGINT, or, while home is off, once no client was
//! connected for `IDLE`.

mod clients;
mod feed;
mod viewers;

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use spectra_accounts::store;
use spectra_home_core::accounts as core;
use spectra_home_core::choices::{self, Choices};
use spectra_home_core::config::{self, Config, Source};
use spectra_home_core::model::HomeInfo;
use spectra_home_core::protocol::{self, ClientMsg, ServerMsg};
use spectra_rt::sync::{mpsc, watch as wch};
use spectra_rt::time::Instant;

use crate::accounts;
use crate::run::{self, Input};
use clients::FromClient;

const IDLE: Duration = Duration::from_secs(10);
const TICK: Duration = Duration::from_millis(500);

/// The socket, ours; `None`: another service has it (or holds its lock for 3 s).
pub async fn claim(
    sock: &std::path::Path,
) -> std::io::Result<Option<spectra_servicekit::socket::Bound>> {
    spectra_servicekit::socket::claim(sock, Duration::from_secs(3)).await
}

pub struct Opts {
    pub socket: PathBuf,
    /// A fresh set of deps per connection run.
    pub deps: Box<dyn Fn() -> run::Deps + Send>,
    /// Where the config is now (looked at every tick).
    pub source: Box<dyn Fn() -> Source + Send>,
    /// The state dir (accounts.json, the log).
    pub dir: PathBuf,
    pub shutdown: Pin<Box<dyn Future<Output = ()>>>,
}

fn load(src: &Source) -> Option<Config> {
    match config::load(src) {
        // 106 fix: the service is the installed app; a config that does not
        // set `enable` means on (a fresh install opens Add account).
        Ok(mut c) => {
            if !c.enable_set {
                c.enable = true;
            }
            Some(c)
        }
        Err(e) => {
            eprintln!("home: config: {e:#}");
            None
        }
    }
}

struct Worker {
    task: spectra_rt::JoinHandle<()>,
    inbox: mpsc::UnboundedSender<Input>,
}

fn start(
    cfg: &Config,
    o: &Opts,
    out: &wch::Sender<HomeInfo>,
    modes: &Option<Vec<String>>,
    viewing: &viewers::Viewers,
) -> Worker {
    let (tx, rx) = mpsc::unbounded_channel();
    if let Some(m) = modes {
        let _ = tx.send(Input::Modes(m.clone()));
    }
    if !viewing.ids().is_empty() {
        let _ = tx.send(Input::Viewing(viewing.ids()));
    }
    let task = spectra_rt::spawn(run::run(cfg.clone(), (o.deps)(), rx, out.clone()));
    Worker { task, inbox: tx }
}

pub async fn serve(mut o: Opts) -> anyhow::Result<()> {
    // Before this service writes its first log line (106: adoption).
    let used_before = accounts::used_before(&o.dir);
    let Some(bound) = claim(&o.socket).await? else {
        eprintln!("home: one is already running ({})", o.socket.display());
        return Ok(());
    };
    eprintln!(
        "home: service {} on {}",
        std::process::id(),
        o.socket.display()
    );
    let (loop_out, loop_state) = wch::channel(HomeInfo::default());
    let (acc_out, acc_state) = wch::channel(accounts::AccountsState::default());
    let (out, state_rx) = wch::channel(HomeInfo::default());
    let feed = spectra_rt::spawn(feed::feed(loop_state, acc_state, out));
    let (bye_tx, bye_rx) = wch::channel(false);
    let (tx, mut from) = mpsc::unbounded_channel();
    // Which build this is (108): clients replace another install.
    let me = spectra_home_core::launch::Build::running();
    let ctx = Arc::new(clients::Ctx {
        state: state_rx,
        bye: bye_rx,
        tx,
        hello: protocol::line(&ServerMsg::Hello {
            version: protocol::VERSION,
            pid: std::process::id(),
            build: me.id,
            exe: me.exe,
        }),
        clients: Default::default(),
        next: Default::default(),
        open: wch::channel(0).0,
        apps: Default::default(),
    });
    let listener = &bound.listener;
    let server = spectra_rt::spawn(clients::serve(listener.clone(), ctx.clone()));
    let mut src = (o.source)();
    let loaded = load(&src);
    // 106: the config's account moves into the app once (a config that loaded).
    if let Some(c) = &loaded {
        accounts::adopt_at_start(&o.dir, c, &src, used_before);
    }
    let mut raw = loaded.unwrap_or_default();
    let acc_file = core::file(&o.dir);
    let mut acc_watch = store::Watch::new(&acc_file);
    // The app's room choice (121) over the account in use.
    let choices_file = choices::file(&o.dir);
    let mut choices_watch = store::Watch::new(&choices_file);
    let effective = |raw: &Config| {
        Choices::load(&choices_file).apply(&core::effective(raw, &store::load(&acc_file, "home")))
    };
    let mut cfg = effective(&raw);
    // The accounts side wrote accounts.json or a token.
    let (changed, mut changes) = mpsc::unbounded_channel::<()>();
    let accts = accounts::spawn(
        accounts::Ctx {
            dir: o.dir.clone(),
            secrets: (o.deps)().secrets,
            out: acc_out,
            changed: Box::new(move || {
                let _ = changed.send(());
            }),
            client: accounts::signin::client_name(),
        },
        raw.clone(),
        core::managed_by(&src),
    );
    let mut watch = spectra_servicekit::watch::Watch::new(src.clone(), None);
    let mut modes: Option<Vec<String>> = None;
    let mut viewers = viewers::Viewers::default();
    let mut worker = start(&cfg, &o, &loop_out, &modes, &viewers);
    let mut alone_since: Option<Instant> = None;
    loop {
        spectra_rt::select! {
            m = from.recv() => match m {
                Some(FromClient::Msg(ClientMsg::Home(a), reply)) => {
                    let _ = worker.inbox.send(Input::Action(a, Some(reply)));
                }
                Some(FromClient::Msg(ClientMsg::Area { area }, _)) => {
                    let mut c = Choices::load(&choices_file);
                    c.set_area(&cfg.name, area.as_deref());
                    if let Err(e) = c.save(&choices_file) {
                        eprintln!("home: {}: {e}", choices_file.display());
                    }
                    choices_watch.mark();
                    cfg = effective(&raw);
                    eprintln!("home: room {:?} ({})", cfg.area, if cfg.area_chosen { "chosen in the app" } else { "the config's" });
                    let _ = worker.inbox.send(Input::Area(cfg.area.clone(), cfg.area_chosen));
                }
                Some(FromClient::Msg(ClientMsg::Host { modes: m }, _)) => {
                    modes = Some(m.clone());
                    let _ = worker.inbox.send(Input::Modes(m));
                }
                Some(FromClient::Viewing(conn, id)) => {
                    if viewers.set(conn, id) {
                        let _ = worker.inbox.send(Input::Viewing(viewers.ids()));
                    }
                }
                Some(FromClient::Account(msg, out)) => {
                    accts.send(accounts::Msg::Request { msg, out });
                }
                Some(FromClient::Msg(ClientMsg::Quit, _)) => {
                    eprintln!("home: quit");
                    bye_tx.send_replace(true);
                    break;
                }
                Some(FromClient::Msg(ClientMsg::Hello { client }, _)) => {
                    eprintln!("home: client {client:?}");
                }
                Some(FromClient::Msg(_, _)) => {}
                None => break,
            },
            // Reconnect with the account as it is now.
            Some(()) = changes.recv() => {
                acc_watch.mark();
                cfg = effective(&raw);
                worker.task.abort();
                worker = start(&cfg, &o, &loop_out, &modes, &viewers);
            },
            () = spectra_rt::time::sleep(TICK) => {
                let mut restart = false;
                if let Some(new) = watch.tick((o.source)())
                    && let Some(c) = load(&new)
                {
                    src = new;
                    raw = c;
                    restart = true;
                    eprintln!("home: config reloaded ({})", src.path().map_or("defaults".into(), |p| p.display().to_string()));
                }
                // Another process wrote it (the CLI's login).
                if acc_watch.changed() {
                    restart = true;
                    eprintln!("home: accounts changed");
                }
                if choices_watch.changed() {
                    restart = true;
                    eprintln!("home: choices changed");
                }
                if restart {
                    cfg = effective(&raw);
                    accts.send(accounts::Msg::Reload { cfg: Box::new(raw.clone()), managed_by: core::managed_by(&src) });
                    worker.task.abort();
                    worker = start(&cfg, &o, &loop_out, &modes, &viewers);
                }
                let alone = ctx.clients.load(Ordering::Relaxed) == 0 && !cfg.enable;
                match (alone, alone_since) {
                    (false, _) => alone_since = None,
                    (true, None) => alone_since = Some(Instant::now()),
                    (true, Some(t)) if t.elapsed() >= IDLE => {
                        eprintln!("home: off and no client; stopping");
                        break;
                    }
                    _ => {}
                }
            },
            () = &mut o.shutdown => {
                eprintln!("home: stopping");
                break;
            },
        }
    }
    worker.task.abort();
    // The last lines (`bye`) go out before the connections close.
    spectra_rt::time::sleep(Duration::from_millis(100)).await;
    server.abort();
    feed.abort();
    drop(bound);
    Ok(())
}

#[cfg(test)]
mod tests;
