//! The service's loop: token, connect with backoff, the session
//! (registries → room → watch → states), client actions and host modes.
//! A registry change reloads the registries after a short quiet time, so a
//! device added to the area in HA shows within a second, no restart.

mod worker;

use std::sync::Arc;
use std::time::Duration;

use spectra_home_core::Config;
use spectra_home_core::model::{HomeAction, HomeInfo};
use spectra_rt::sync::{mpsc, watch};
use spectra_secret::SecretStore;

use crate::provider::{Command, HomeError, HomeProvider, Update};
pub use worker::Reply;
use worker::Worker;

const QUIET: Duration = Duration::from_millis(500);
const AWAY_FIRST: Duration = Duration::from_secs(2);
const AWAY_MAX: Duration = Duration::from_secs(60);
const AUTH_RETRY: Duration = Duration::from_secs(300);
const TOKEN_RETRY: Duration = Duration::from_secs(60);

pub enum Input {
    Action(HomeAction, Option<Reply>),
    /// The host's modes now (`gaming`, `sharing`, `locked`).
    Modes(Vec<String>),
    /// The dashboards clients show now.
    Viewing(Vec<String>),
    /// The room chosen in the app (121): (area, chosen there). The room
    /// is resolved again without a reconnect.
    Area(Option<String>, bool),
}

pub struct Deps {
    pub provider: Arc<dyn HomeProvider>,
    pub secrets: Arc<dyn SecretStore>,
}

/// `token_file`, `token_command`, else the keyring (`home/<name>`).
pub async fn token(cfg: &Config, secrets: &Arc<dyn SecretStore>) -> Result<String, String> {
    resolve_token(cfg, secrets).await.map_err(token_words)
}

async fn resolve_token(
    cfg: &Config,
    secrets: &Arc<dyn SecretStore>,
) -> Result<String, spectra_secret::PasswordError> {
    spectra_secret::resolve(
        cfg.token_file.as_deref(),
        cfg.token_command.as_deref(),
        &spectra_home_core::config::key(&cfg.name),
        secrets,
    )
    .await
}

fn token_words(e: spectra_secret::PasswordError) -> String {
    match e {
        spectra_secret::PasswordError::Missing => {
            "no token yet: sign in on the Accounts page, or set token_file or token_command".into()
        }
        e => e.to_string().replace("password", "token"),
    }
}

/// Waits `d` while still taking inputs (modes, failing actions).
async fn wait(w: &mut Worker, inbox: &mut mpsc::UnboundedReceiver<Input>, d: Duration) -> bool {
    wait_on(w, inbox, spectra_rt::time::sleep(d)).await
}

/// Waits for `until` while still taking inputs; false when the inbox closed.
async fn wait_on(
    w: &mut Worker,
    inbox: &mut mpsc::UnboundedReceiver<Input>,
    until: impl std::future::Future<Output = ()>,
) -> bool {
    let mut sleep = std::pin::pin!(until);
    loop {
        spectra_rt::select! {
            () = &mut sleep => return true,
            i = inbox.recv() => match i {
                Some(i) => take(w, i),
                None => return false,
            },
        }
    }
}

fn take(w: &mut Worker, i: Input) {
    match i {
        Input::Action(a, reply) => w.action(a, reply),
        Input::Modes(m) => w.host_modes(m),
        Input::Viewing(v) => w.viewing(v),
        Input::Area(a, chosen) => w.set_area(a, chosen),
    }
}

pub async fn run(
    cfg: Config,
    deps: Deps,
    mut inbox: mpsc::UnboundedReceiver<Input>,
    out: watch::Sender<HomeInfo>,
) {
    let mut w = Worker::new(cfg.clone(), out);
    let url = cfg.url.clone().filter(|_| cfg.enable);
    let Some(url) = url else {
        w.status(if cfg.enable { "no_url" } else { "off" }, None);
        while let Some(i) = inbox.recv().await {
            take(&mut w, i);
        }
        return;
    };
    let mut away = AWAY_FIRST;
    loop {
        let token = match resolve_token(&cfg, &deps.secrets).await {
            Ok(t) => t,
            // A locked keyring (an autologin before the lock screen's
            // PAM run): quiet, no prompt; on once it unlocks.
            Err(e) if e.locked() => {
                if w.conn_status() != "keyring" {
                    eprintln!("home: waiting for the keyring to unlock");
                }
                w.status("keyring", None);
                if !wait_on(&mut w, &mut inbox, deps.secrets.wait_unlocked()).await {
                    return;
                }
                continue;
            }
            Err(e) => {
                w.status("no_token", Some(token_words(e)));
                if !wait(&mut w, &mut inbox, TOKEN_RETRY).await {
                    return;
                }
                continue;
            }
        };
        let delay = match deps.provider.connect(&url, &token).await {
            Ok(s) => {
                drop(token);
                away = AWAY_FIRST;
                match session(&mut w, &mut inbox, s).await {
                    None => return,
                    Some(e) => {
                        eprintln!("home: connection ended: {e}");
                        w.status("away", Some(e.to_string()));
                        AWAY_FIRST
                    }
                }
            }
            Err(HomeError::Auth(e)) => {
                eprintln!("home: the token was refused");
                w.status("auth", Some(e));
                AUTH_RETRY
            }
            Err(e) => {
                w.status("away", Some(e.to_string()));
                let d = away;
                away = (away * 2).min(AWAY_MAX);
                d
            }
        };
        if !wait(&mut w, &mut inbox, delay).await {
            return;
        }
    }
}

/// Runs one session; `None` when the inbox closed (stop), else why it ended.
async fn session(
    w: &mut Worker,
    inbox: &mut mpsc::UnboundedReceiver<Input>,
    mut s: crate::provider::Session,
) -> Option<HomeError> {
    w.connected(s.version.clone(), s.commands.clone());
    let mut reload: Option<spectra_rt::time::Instant> = None;
    let mut boards: Option<spectra_rt::time::Instant> = None;
    let far = Duration::from_secs(3600);
    let r = loop {
        let left = |at: Option<spectra_rt::time::Instant>| {
            at.map_or(far, |t| {
                t.saturating_duration_since(spectra_rt::time::Instant::now())
            })
        };
        let until = left(reload);
        let until_boards = left(boards);
        spectra_rt::select! {
            u = s.updates.recv() => match u {
                Some(Update::RegistryChanged) => {
                    reload = Some(spectra_rt::time::Instant::now() + QUIET);
                }
                Some(Update::DashboardsChanged) => {
                    boards = Some(spectra_rt::time::Instant::now() + QUIET);
                }
                Some(Update::Closed(e)) => break Some(e),
                Some(u) => { w.on_update(u); }
                None => break Some(HomeError::Unreachable("closed".into())),
            },
            i = inbox.recv() => match i {
                Some(i) => take(w, i),
                None => break None,
            },
            () = spectra_rt::time::sleep(until), if reload.is_some() => {
                reload = None;
                let _ = s.commands.send(Command::LoadRegistries);
            },
            () = spectra_rt::time::sleep(until_boards), if boards.is_some() => {
                boards = None;
                let _ = s.commands.send(Command::LoadDashboards);
            },
        }
    };
    w.disconnected();
    r
}

#[cfg(test)]
mod e2e;
#[cfg(test)]
mod e2e_boards;
#[cfg(test)]
mod tests;
