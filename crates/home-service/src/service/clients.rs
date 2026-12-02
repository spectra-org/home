//! The service's clients (088): the shell, the Spectra daemon, the CLI.
//! Each gets `hello` and the state, then every state change; its actions
//! and host modes go to the loop, a failed action comes back to it alone,
//! as does the answer to an accounts request (106). `open` goes on to every
//! app client (the overview opens in the shell). Until a client names
//! itself as an app (`hello` from anyone but `spectra`), it gets the state
//! without the accounts page's addresses, sign-in and test (`for_host`):
//! Spectra's daemon never sees them.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use spectra_home_core::model::HomeInfo;
use spectra_home_core::protocol::{ClientMsg, ServerMsg, line};
use spectra_rt::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, NextLine};
use spectra_rt::net::{UnixListener, UnixStream};
use spectra_rt::sync::mpsc::{self, UnboundedSender};
use spectra_rt::sync::watch;

/// From a client to the service.
pub enum FromClient {
    Msg(ClientMsg, UnboundedSender<(String, String)>),
    /// Client `conn` shows this dashboard now (none: none, or it left).
    Viewing(u64, Option<String>),
    /// An `account_*` request (106) and where its answer goes.
    Account(ClientMsg, UnboundedSender<ServerMsg>),
}

pub struct Ctx {
    pub state: watch::Receiver<HomeInfo>,
    pub bye: watch::Receiver<bool>,
    pub tx: UnboundedSender<FromClient>,
    pub hello: String,
    pub clients: AtomicUsize,
    /// The next client's number.
    pub next: AtomicU64,
    /// Bumped by `open`: every app client is told `open`.
    pub open: watch::Sender<u64>,
    /// Clients that named themselves as an app (the shell).
    pub apps: AtomicUsize,
}

/// Accepts clients until the task is aborted.
pub async fn serve(listener: UnixListener, ctx: Arc<Ctx>) {
    let mut conns = spectra_rt::JoinSet::new();
    loop {
        spectra_rt::select! {
            a = listener.accept() => match a {
                Ok((s, _)) => { conns.spawn(client(s, ctx.clone())); },
                Err(_) => spectra_rt::time::sleep(Duration::from_millis(100)).await,
            },
            Some(_) = conns.join_next() => {},
        }
    }
}

fn state(i: &HomeInfo, host: bool) -> String {
    let home = if host {
        i.clone().for_host()
    } else {
        i.clone()
    };
    line(&ServerMsg::State {
        home: Box::new(home),
    })
}

async fn client(s: UnixStream, ctx: Arc<Ctx>) {
    // Quit already: closed at once, without `hello` or `bye` (a `bye` is
    // only for those there when it was quit; a client coming late, e.g. a
    // new daemon, still starts a new service).
    if *ctx.bye.borrow() {
        return;
    }
    ctx.clients.fetch_add(1, Ordering::Relaxed);
    let conn = ctx.next.fetch_add(1, Ordering::Relaxed);
    let mut lines = BufReader::new(s.clone()).lines();
    let mut w = s;
    let mut st = ctx.state.clone();
    let mut bye = ctx.bye.clone();
    let mut open = ctx.open.subscribe();
    let (ftx, mut frx) = mpsc::unbounded_channel::<(String, String)>();
    let (atx, mut arx) = mpsc::unbounded_channel::<ServerMsg>();
    // Without the accounts page's addresses until a client names itself as
    // an app (the shell's `hello`); Spectra's daemon and the CLI stay so.
    let mut host = true;
    let first = format!("{}{}", ctx.hello, state(&st.borrow_and_update(), host));
    if w.write_all(first.as_bytes()).await.is_ok() {
        loop {
            let out = spectra_rt::select! {
                l = lines.next_line() => match l {
                    Ok(Some(l)) => match serde_json::from_str::<ClientMsg>(&l) {
                        Ok(ClientMsg::Open) => {
                            let apps = ctx.apps.load(Ordering::Relaxed);
                            ctx.open.send_modify(|n| *n += 1);
                            line(&ServerMsg::Opened { apps })
                        }
                        Ok(ClientMsg::Dashboard { id }) => {
                            let _ = ctx.tx.send(FromClient::Viewing(conn, id));
                            continue;
                        }
                        Ok(m) if m.is_account() => {
                            let _ = ctx.tx.send(FromClient::Account(m, atx.clone()));
                            continue;
                        }
                        Ok(m) => {
                            let named = match &m {
                                ClientMsg::Hello { client } => Some(client == "spectra"),
                                _ => None,
                            };
                            let _ = ctx.tx.send(FromClient::Msg(m, ftx.clone()));
                            match named {
                                // An app (the shell): the whole state now.
                                Some(false) if host => {
                                    host = false;
                                    ctx.apps.fetch_add(1, Ordering::Relaxed);
                                    state(&st.borrow(), host)
                                }
                                _ => continue,
                            }
                        }
                        Err(_) => {
                            eprintln!("home: a client sent a line it should not");
                            continue;
                        }
                    },
                    _ => break,
                },
                c = st.changed() => match c {
                    Ok(()) => state(&st.borrow_and_update(), host),
                    Err(_) => break,
                },
                f = frx.recv() => match f {
                    Some((entity, error)) => line(&ServerMsg::HomeFailed { entity, error }),
                    None => continue,
                },
                a = arx.recv() => match a {
                    Some(m) => line(&m),
                    None => continue,
                },
                o = open.changed() => match o {
                    Ok(()) if !host => line(&ServerMsg::Open),
                    _ => continue,
                },
                b = bye.changed() => match b {
                    Ok(()) if *bye.borrow() => line(&ServerMsg::Bye),
                    _ => continue,
                },
            };
            if w.write_all(out.as_bytes()).await.is_err() {
                break;
            }
        }
    }
    if !host {
        ctx.apps.fetch_sub(1, Ordering::Relaxed);
    }
    let _ = ctx.tx.send(FromClient::Viewing(conn, None));
    ctx.clients.fetch_sub(1, Ordering::Relaxed);
}
