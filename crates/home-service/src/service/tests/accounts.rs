//! The accounts page through the socket (106), against the fake Home
//! Assistant and a fake keyring: a config account without a token is
//! "Sign in needed" and locked, a pasted token signs it in; an account
//! added in the app with HA's browser sign-in lands in accounts.json and
//! the keyring and connects; a token file needs no sign-in; Spectra's
//! daemon never sees the addresses.

use std::sync::Arc;
use std::time::Duration;

use spectra_home_core::config::Source;
use spectra_home_core::model::{HomeAccountForm, HomeAccountInfo, HomeInfo};
use spectra_home_core::protocol::{ClientMsg, ServerMsg, line};
use spectra_rt::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Lines, NextLine};
use spectra_rt::net::UnixStream;
use spectra_rt::tcp::TcpStream;
use spectra_secret::{FakeStore, SecretStore};

use crate::homeassistant::fake::{self, FakeConfig, FakeHa};
use crate::homeassistant::{HaProvider, login::form as qs};
use crate::run;
use crate::service::{Opts, serve};

struct Client {
    lines: Lines<BufReader<UnixStream>>,
    w: UnixStream,
}

impl Client {
    async fn connect(sock: &std::path::Path, hello: Option<&str>) -> Client {
        for _ in 0..100 {
            if let Ok(s) = UnixStream::connect(sock).await {
                let mut c = Client {
                    lines: BufReader::new(s.clone()).lines(),
                    w: s,
                };
                if let Some(h) = hello {
                    c.send(&ClientMsg::Hello { client: h.into() }).await;
                }
                return c;
            }
            spectra_rt::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("no service on {}", sock.display());
    }

    async fn send(&mut self, m: &ClientMsg) {
        self.w.write_all(line(m).as_bytes()).await.unwrap();
    }

    /// The next message that `want` takes (10 s at most).
    async fn until<T>(&mut self, mut want: impl FnMut(ServerMsg) -> Option<T>) -> T {
        let wait = async {
            loop {
                let l = self.lines.next_line().await.unwrap().expect("closed");
                if let Some(t) = want(serde_json::from_str(&l).unwrap()) {
                    return t;
                }
            }
        };
        spectra_rt::time::timeout(Duration::from_secs(10), wait)
            .await
            .expect("no such message")
    }

    async fn state(&mut self, want: impl Fn(&HomeInfo) -> bool) -> HomeInfo {
        self.until(|m| match m {
            ServerMsg::State { home } if want(&home) => Some(*home),
            _ => None,
        })
        .await
    }

    /// Sends an accounts request; its `home_done`.
    async fn done(&mut self, m: ClientMsg) -> Result<(), String> {
        let req = match &m {
            ClientMsg::AccountAdd { req, .. }
            | ClientMsg::AccountTest { req, .. }
            | ClientMsg::AccountLogin { req, .. }
            | ClientMsg::AccountLogout { req, .. }
            | ClientMsg::AccountRemove { req, .. } => req.clone(),
            _ => unreachable!(),
        };
        self.send(&m).await;
        self.until(|m| match m {
            ServerMsg::HomeDone { req: r, ok, error } if r == req => Some(if ok {
                Ok(())
            } else {
                Err(error.unwrap_or_default())
            }),
            _ => None,
        })
        .await
    }
}

fn acct<'a>(i: &'a HomeInfo, name: &str) -> Option<&'a HomeAccountInfo> {
    i.accounts.iter().find(|a| a.name == name)
}

fn form(name: &str, url: &str, method: &str, token: Option<&str>) -> HomeAccountForm {
    HomeAccountForm {
        kind: "homeassistant".into(),
        name: name.into(),
        url: url.into(),
        method: method.into(),
        token: token.map(Into::into),
    }
}

fn opts(sock: &std::path::Path, src: Source, keyring: &Arc<FakeStore>) -> Opts {
    let secrets: Arc<dyn SecretStore> = keyring.clone();
    Opts {
        socket: sock.to_path_buf(),
        deps: Box::new(move || run::Deps {
            provider: Arc::new(HaProvider),
            secrets: secrets.clone(),
        }),
        source: Box::new(move || src.clone()),
        dir: sock.with_file_name("state"),
        shutdown: Box::pin(std::future::pending()),
    }
}

/// Runs the service beside `check` until `check` ends.
async fn with_service(o: Opts, check: impl std::future::Future<Output = ()>) {
    spectra_rt::select! {
        r = serve(o) => panic!("the service ended: {r:?}"),
        () = check => {},
    }
}

fn kept(k: &FakeStore, key: &str) -> Option<String> {
    k.items.lock().unwrap().get(key).cloned()
}

#[spectra_rt::test]
async fn a_config_account_signs_in_with_a_token_and_out() {
    let (url, _ha) = FakeHa::start(FakeConfig::default()).await;
    let t = tempfile::tempdir().unwrap();
    let sock = t.path().join("s-home");
    let conf = t.path().join("home.toml");
    std::fs::write(&conf, format!("url = \"{url}\"\n")).unwrap();
    let keyring = Arc::new(FakeStore::default());
    let o = opts(&sock, Source::App(conf), &keyring);
    with_service(o, async {
        let mut c = Client::connect(&sock, Some("shell")).await;
        // Fresh install: Sign in needed, locked, managed by home.toml.
        let i = c
            .state(|i| acct(i, "default").is_some_and(|a| a.status == "error" && !a.url.is_empty()))
            .await;
        let a = acct(&i, "default").unwrap();
        assert_eq!(
            (a.source.as_str(), a.managed_by.as_str()),
            ("config", "home.toml")
        );
        assert_eq!(
            (a.login.as_str(), a.error.as_deref()),
            ("needed", Some("needed"))
        );
        assert!(a.locked.contains(&"url".into()) && a.active);
        assert_eq!(a.url, url);

        // Spectra's daemon: no addresses.
        let mut d = Client::connect(&sock, Some("spectra")).await;
        let i = d.state(|i| !i.accounts.is_empty()).await;
        assert!(i.accounts[0].url.is_empty() && i.accounts[0].host.is_empty());

        // A config account is not removed here.
        let rm = ClientMsg::AccountRemove {
            req: "r".into(),
            account: "default".into(),
        };
        assert_eq!(c.done(rm).await, Err("in_config".into()));
        // A wrong token, then the right one.
        let login = |req: &str, tok: &str| ClientMsg::AccountLogin {
            req: req.into(),
            account: "default".into(),
            form: Some(form("", "", "token", Some(tok))),
        };
        assert_eq!(c.done(login("l1", "nope")).await, Ok(()));
        let i = c
            .state(|i| i.signin.as_ref().is_some_and(|s| s.step == "error"))
            .await;
        assert_eq!(i.signin.unwrap().error.as_deref(), Some("auth"));
        assert_eq!(c.done(login("l2", fake::TOKEN)).await, Ok(()));
        let i = c
            .state(|i| acct(i, "default").is_some_and(|a| a.status == "ok"))
            .await;
        assert_eq!(acct(&i, "default").unwrap().login, "ok");
        assert_eq!(kept(&keyring, "home/default").as_deref(), Some(fake::TOKEN));
        // Nothing written for a config account.
        let s = spectra_accounts::store::read(&t.path().join("state/accounts.json")).unwrap();
        assert!(
            s.added.is_empty() && s.adopted,
            "a fresh install adopts nothing"
        );

        // Sign out: the token leaves the keyring.
        let out = ClientMsg::AccountLogout {
            req: "o".into(),
            account: "default".into(),
        };
        assert_eq!(c.done(out).await, Ok(()));
        c.state(|i| acct(i, "default").is_some_and(|a| a.login == "needed"))
            .await;
        assert_eq!(kept(&keyring, "home/default"), None);
    })
    .await;
}

/// A fake browser: GETs `target` from the loopback listener.
async fn get(port: u16, target: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let req = format!("GET {target} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n");
    s.write_all(req.as_bytes()).await.unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).await.unwrap();
    out
}

#[spectra_rt::test]
async fn an_app_account_with_the_browser_sign_in() {
    let (url, ha) = FakeHa::start(FakeConfig::default()).await;
    let t = tempfile::tempdir().unwrap();
    let sock = t.path().join("s-home");
    let keyring = Arc::new(FakeStore::default());
    // No home.toml at all (SPECTRA_HOME_CONFIG to a missing file: on, no url).
    let o = opts(&sock, Source::App(t.path().join("none.toml")), &keyring);
    let file = t.path().join("state/accounts.json");
    with_service(o, async {
        let mut c = Client::connect(&sock, Some("shell")).await;
        let i = c.state(|i| i.status == "no_url").await;
        assert!(i.accounts.is_empty());

        // Test connection without a token: HA answers, unchecked.
        let test = ClientMsg::AccountTest {
            req: "t".into(),
            account: None,
            form: Some(form("flat", &url, "browser", None)),
        };
        assert_eq!(c.done(test).await, Ok(()));
        let i = c
            .state(|i| i.check.as_ref().is_some_and(|k| k.step == "done"))
            .await;
        let k = i.check.unwrap();
        assert!(k.ok && k.warn.as_deref() == Some("unchecked"), "{k:?}");

        let bad = ClientMsg::AccountAdd {
            req: "b".into(),
            form: form("flat", "http://ha.example.invalid", "browser", None),
        };
        assert_eq!(c.done(bad).await, Err("bad_url".into()));
        let add = |req: &str| ClientMsg::AccountAdd {
            req: req.into(),
            form: form("flat", &url, "browser", None),
        };
        assert_eq!(c.done(add("a")).await, Ok(()));
        let i = c
            .state(|i| i.signin.as_ref().is_some_and(|s| s.step == "browser"))
            .await;
        let page = i.signin.unwrap().url.unwrap();
        let q = qs::parse(page.split_once('?').unwrap().1);
        let state = qs::get(&q, "state").unwrap().to_string();
        let port: u16 = qs::get(&q, "redirect_uri")
            .unwrap()
            .trim_end_matches("/cb")
            .rsplit(':')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let back = get(port, &format!("/cb?code=fake-code&state={state}")).await;
        assert!(back.contains("Signed in to Home Assistant"));
        let i = c
            .state(|i| acct(i, "flat").is_some_and(|a| a.status == "ok"))
            .await;
        let a = acct(&i, "flat").unwrap();
        assert_eq!((a.source.as_str(), a.active), ("app", true));
        assert!(a.locked.is_empty());
        assert!(i.enable, "an app account turns home on");
        let tok = kept(&keyring, "home/flat").unwrap();
        assert!(tok.starts_with("llat-Spectra ("), "{tok}");
        assert_eq!(ha.revoked(), [fake::REFRESH], "the short session ends");
        let s = std::fs::read_to_string(&file).unwrap();
        assert!(s.contains("\"flat\"") && !s.contains("llat"), "{s}");

        assert_eq!(c.done(add("again")).await, Err("taken".into()));
        let rm = ClientMsg::AccountRemove {
            req: "r".into(),
            account: "flat".into(),
        };
        assert_eq!(c.done(rm).await, Ok(()));
        c.state(|i| i.accounts.is_empty()).await;
        assert_eq!(kept(&keyring, "home/flat"), None);
    })
    .await;
}

#[spectra_rt::test]
async fn a_token_file_needs_no_sign_in() {
    let (url, _ha) = FakeHa::start(FakeConfig::default()).await;
    let t = tempfile::tempdir().unwrap();
    let sock = t.path().join("s-home");
    let tok = t.path().join("token");
    std::fs::write(&tok, format!("{}\n", fake::TOKEN)).unwrap();
    let conf = t.path().join("home.toml");
    std::fs::write(
        &conf,
        format!("url = \"{url}\"\ntoken_file = \"{}\"\n", tok.display()),
    )
    .unwrap();
    let keyring = Arc::new(FakeStore::default());
    let o = opts(&sock, Source::App(conf), &keyring);
    with_service(o, async {
        let mut c = Client::connect(&sock, Some("shell")).await;
        let i = c
            .state(|i| acct(i, "default").is_some_and(|a| a.status == "ok"))
            .await;
        let a = acct(&i, "default").unwrap();
        assert_eq!((a.login.as_str(), a.auth.as_str()), ("ok", "file"));
        assert!(a.locked.contains(&"token_file".into()));
        let login = ClientMsg::AccountLogin {
            req: "l".into(),
            account: "default".into(),
            form: None,
        };
        assert_eq!(c.done(login).await, Err("not_keyring".into()));
        // Test connection with the account's own token.
        let test = ClientMsg::AccountTest {
            req: "t".into(),
            account: Some("default".into()),
            form: None,
        };
        assert_eq!(c.done(test).await, Ok(()));
        let i = c
            .state(|i| i.check.as_ref().is_some_and(|k| k.step == "done"))
            .await;
        let k = i.check.unwrap();
        assert!(k.ok && k.warn.is_none(), "{k:?}");
        assert_eq!(k.server.as_deref(), Some("Home Assistant 2026.11.0"));
    })
    .await;
    assert!(keyring.items.lock().unwrap().is_empty());
}
