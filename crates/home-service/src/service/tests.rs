//! The service on a temp socket: hello and state on connect, a second one
//! refused, `quit` ends it with `bye`.

use std::sync::Arc;

use spectra_rt::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, NextLine};
use spectra_rt::net::UnixStream;

use super::*;
use crate::provider::{HomeError, HomeProvider, Session};

struct Never;

impl HomeProvider for Never {
    fn connect<'a>(
        &'a self,
        _: &'a str,
        _: &'a str,
    ) -> spectra_rt::BoxFuture<'a, Result<Session, HomeError>> {
        Box::pin(async { Err(HomeError::Unreachable("test".into())) })
    }
}

fn opts(sock: &std::path::Path, src: Source) -> Opts {
    Opts {
        socket: sock.to_path_buf(),
        deps: Box::new(|| run::Deps {
            provider: Arc::new(Never),
            secrets: Arc::new(spectra_secret::FakeStore::default()),
        }),
        source: Box::new(move || src.clone()),
        dir: sock.with_file_name("state"),
        shutdown: Box::pin(std::future::pending()),
    }
}

#[spectra_rt::test]
async fn clients_get_state_and_bye() {
    let t = tempfile::tempdir().unwrap();
    let sock = t.path().join("s-home");
    let cfg = t.path().join("home.toml");
    std::fs::write(&cfg, "url = \"https://home.example.invalid\"\n").unwrap();
    let src = Source::App(cfg);
    let (done_tx, done) = spectra_rt::sync::oneshot::channel();
    let (s2, src2) = (sock.clone(), src.clone());
    std::thread::spawn(move || {
        let r = spectra_rt::block_on(serve(opts(&s2, src2)));
        let _ = done_tx.send(r.is_ok());
    });
    let mut s = None;
    for _ in 0..100 {
        if let Ok(c) = UnixStream::connect(&sock).await {
            s = Some(c);
            break;
        }
        spectra_rt::time::sleep(Duration::from_millis(20)).await;
    }
    let s = s.expect("the service listens");
    let mut lines = BufReader::new(s.clone()).lines();
    let mut w = s;
    let hello = lines.next_line().await.unwrap().unwrap();
    assert!(
        hello.starts_with("{\"type\":\"hello\",\"version\":1"),
        "{hello}"
    );
    // States until the token is found missing (no keyring item).
    loop {
        let l = lines.next_line().await.unwrap().unwrap();
        if l.contains("\"status\":\"no_token\"") {
            assert!(l.contains("\"host\":\"home.example.invalid\""), "{l}");
            break;
        }
    }
    // A second service on the same socket gives up.
    serve(opts(&sock, src)).await.unwrap();
    w.write_all(b"{\"type\":\"quit\"}\n").await.unwrap();
    loop {
        let l = lines.next_line().await.unwrap().unwrap();
        if l == "{\"type\":\"bye\"}" {
            break;
        }
    }
    // A client coming while it stops (a new daemon right after `quit`) is
    // not told `bye`, or it would never start a new service (2026-11-22).
    let late = UnixStream::connect(&sock)
        .await
        .expect("the window while it stops");
    let mut late = BufReader::new(late).lines();
    while let Ok(Some(l)) = late.next_line().await {
        assert_ne!(l, "{\"type\":\"bye\"}", "a late client got bye");
    }
    assert!(done.await.unwrap());
    assert!(!sock.exists(), "the socket is removed");
}

type Lines = spectra_rt::io::Lines<BufReader<UnixStream>>;

async fn connect(sock: &std::path::Path) -> (Lines, UnixStream) {
    for _ in 0..100 {
        if let Ok(c) = UnixStream::connect(sock).await {
            return (BufReader::new(c.clone()).lines(), c);
        }
        spectra_rt::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("the service listens")
}

async fn until(lines: &mut Lines, want: &str) -> String {
    loop {
        let l = lines.next_line().await.unwrap().unwrap();
        if l.starts_with(want) {
            return l;
        }
    }
}

/// `open` (the "Spectra Home" launcher entry) reaches the app clients (the
/// shell) only; the asker hears how many there were.
#[spectra_rt::test]
async fn open_goes_to_app_clients() {
    let t = tempfile::tempdir().unwrap();
    let sock = t.path().join("s-home");
    let cfg = t.path().join("home.toml");
    std::fs::write(&cfg, "url = \"https://home.example.invalid\"\n").unwrap();
    let src = Source::App(cfg);
    let (done_tx, done) = spectra_rt::sync::oneshot::channel();
    let s2 = sock.clone();
    std::thread::spawn(move || {
        let r = spectra_rt::block_on(serve(opts(&s2, src)));
        let _ = done_tx.send(r.is_ok());
    });
    // Nobody to tell yet.
    let (mut cli, mut cli_w) = connect(&sock).await;
    cli_w.write_all(b"{\"type\":\"open\"}\n").await.unwrap();
    let l = until(&mut cli, "{\"type\":\"opened\"").await;
    assert_eq!(l, "{\"type\":\"opened\",\"apps\":0}");
    // The shell names itself an app; the daemon stays a host.
    let (mut shell, mut shell_w) = connect(&sock).await;
    shell_w
        .write_all(b"{\"type\":\"hello\",\"client\":\"shell\"}\n")
        .await
        .unwrap();
    let (mut daemon, mut daemon_w) = connect(&sock).await;
    daemon_w
        .write_all(b"{\"type\":\"hello\",\"client\":\"spectra\"}\n")
        .await
        .unwrap();
    until(&mut shell, "{\"type\":\"state\"").await;
    until(&mut daemon, "{\"type\":\"state\"").await;
    // Let both hellos land before asking.
    spectra_rt::time::sleep(Duration::from_millis(100)).await;
    cli_w.write_all(b"{\"type\":\"open\"}\n").await.unwrap();
    let l = until(&mut cli, "{\"type\":\"opened\"").await;
    assert_eq!(l, "{\"type\":\"opened\",\"apps\":1}");
    until(&mut shell, "{\"type\":\"open\"}").await;
    // The daemon is never told: nothing but states until `bye`.
    cli_w.write_all(b"{\"type\":\"quit\"}\n").await.unwrap();
    loop {
        let l = daemon.next_line().await.unwrap().unwrap();
        assert_ne!(l, "{\"type\":\"open\"}", "the host got open");
        if l == "{\"type\":\"bye\"}" {
            break;
        }
    }
    assert!(done.await.unwrap());
}

/// `area` (121) is kept in choices.json, never in the config; the config's
/// `area` stays the default and comes back with `null`.
#[spectra_rt::test]
async fn the_room_is_kept_in_app_state() {
    let t = tempfile::tempdir().unwrap();
    let sock = t.path().join("s-home");
    let cfg = t.path().join("home.toml");
    let text = "url = \"https://home.example.invalid\"\narea = \"bedroom\"\n";
    std::fs::write(&cfg, text).unwrap();
    let src = Source::App(cfg.clone());
    let s2 = sock.clone();
    std::thread::spawn(move || spectra_rt::block_on(serve(opts(&s2, src))));
    let (mut c, mut w) = connect(&sock).await;
    // The first state can still be the default, before the config loaded.
    let l = loop {
        let l = until(&mut c, "{\"type\":\"state\"").await;
        if l.contains("\"area_default\":\"bedroom\"") {
            break l;
        }
    };
    assert!(
        l.contains("\"area_default\":\"bedroom\",\"area_chosen\":false"),
        "{l}"
    );
    w.write_all(b"{\"type\":\"area\",\"area\":\"office\"}\n")
        .await
        .unwrap();
    loop {
        let l = until(&mut c, "{\"type\":\"state\"").await;
        if l.contains("\"area_chosen\":true") {
            break;
        }
    }
    let file = sock.with_file_name("state").join("choices.json");
    let kept = std::fs::read_to_string(&file).unwrap();
    assert!(kept.contains("\"default\": \"office\""), "{kept}");
    assert_eq!(
        std::fs::read_to_string(&cfg).unwrap(),
        text,
        "config untouched"
    );
    w.write_all(b"{\"type\":\"area\",\"area\":null}\n")
        .await
        .unwrap();
    loop {
        let l = until(&mut c, "{\"type\":\"state\"").await;
        if l.contains("\"area_chosen\":false") {
            break;
        }
    }
    assert!(!std::fs::read_to_string(&file).unwrap().contains("office"));
    w.write_all(b"{\"type\":\"quit\"}\n").await.unwrap();
    until(&mut c, "{\"type\":\"bye\"}").await;
}

mod accounts;
