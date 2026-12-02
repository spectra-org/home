//! The login helpers against the fake (HTTP endpoints and WebSocket).

use spectra_rt::io::{AsyncReadExt, AsyncWriteExt};
use spectra_rt::tcp::TcpStream;

use crate::homeassistant::fake::{self, FakeConfig, FakeHa};
use crate::homeassistant::login::{self, form};

#[spectra_rt::test]
async fn long_lived_token() {
    let (url, ha) = FakeHa::start(FakeConfig::default()).await;
    let t = login::long_lived(&url, fake::TOKEN, "Spectra (desk)")
        .await
        .unwrap();
    assert_eq!(t, "llat-Spectra (desk)");
    assert_eq!(ha.long_lived()[0]["lifespan"], 3650);
}

#[spectra_rt::test]
async fn long_lived_with_a_bad_token_fails() {
    let (url, _ha) = FakeHa::start(FakeConfig::default()).await;
    let e = login::long_lived(&url, "nope", "x").await.unwrap_err();
    assert!(e.to_string().contains("token refused"), "{e}");
}

#[spectra_rt::test]
async fn check_reports_user_version_areas() {
    let config = FakeConfig {
        areas: vec![fake::area("office", "Office")],
        ..FakeConfig::default()
    };
    let (url, _ha) = FakeHa::start(config).await;
    let c = login::check(&url, fake::TOKEN).await.unwrap();
    assert_eq!(c.user.as_deref(), Some("Alice"));
    assert_eq!(c.version.as_deref(), Some("2026.11.0"));
    assert_eq!(c.areas[0].id, "office");
}

#[spectra_rt::test]
async fn revoke_posts_the_token() {
    let (url, ha) = FakeHa::start(FakeConfig::default()).await;
    login::revoke(&url, "r-1").await.unwrap();
    assert_eq!(ha.revoked(), ["r-1"]);
}

/// A fake browser: GETs `target` from the loopback listener; the reply.
async fn get(port: u16, target: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let req = format!("GET {target} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n");
    s.write_all(req.as_bytes()).await.unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).await.unwrap();
    out
}

#[spectra_rt::test]
async fn browser_login_swaps_the_code() {
    let (url, ha) = FakeHa::start(FakeConfig::default()).await;
    let (pages_tx, pages_rx) = std::sync::mpsc::channel();
    let open = move |page: &str| {
        let (_, query) = page.split_once('?').unwrap();
        let q = form::parse(query);
        let state = form::get(&q, "state").unwrap().to_string();
        let redirect = form::get(&q, "redirect_uri").unwrap().to_string();
        assert_eq!(
            redirect,
            format!("{}cb", form::get(&q, "client_id").unwrap())
        );
        let port: u16 = redirect
            .trim_end_matches("/cb")
            .rsplit(':')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let pages_tx = pages_tx.clone();
        spectra_rt::spawn(async move {
            let favicon = get(port, "/favicon.ico").await;
            let forged = get(port, "/cb?code=evil&state=other").await;
            let done = get(port, &format!("/cb?code=fake-code&state={state}")).await;
            pages_tx.send((favicon, forged, done)).unwrap();
        });
        Ok(())
    };
    let tokens = login::browser_login(&url, open).await.unwrap();
    assert_eq!(tokens.access, fake::TOKEN);
    assert_eq!(tokens.refresh, fake::REFRESH);
    let (favicon, forged, done) = pages_rx.recv().unwrap();
    assert!(favicon.starts_with("HTTP/1.1 404"));
    assert!(forged.starts_with("HTTP/1.1 404"));
    assert!(done.contains("Signed in to Home Assistant"));
    let forms = ha.token_forms();
    assert_eq!(forms.len(), 1);
    assert_eq!(form::get(&forms[0], "code"), Some("fake-code"));
    assert!(
        form::get(&forms[0], "client_id")
            .unwrap()
            .starts_with("http://127.0.0.1:")
    );
}

#[spectra_rt::test]
async fn browser_login_refused() {
    let (url, _ha) = FakeHa::start(FakeConfig::default()).await;
    let open = |page: &str| {
        let q = form::parse(page.split_once('?').unwrap().1);
        let state = form::get(&q, "state").unwrap().to_string();
        let port: u16 = form::get(&q, "redirect_uri")
            .unwrap()
            .trim_end_matches("/cb")
            .rsplit(':')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        spectra_rt::spawn(async move {
            get(port, &format!("/cb?error=access_denied&state={state}")).await;
        });
        Ok(())
    };
    let e = login::browser_login(&url, open).await.unwrap_err();
    assert!(e.to_string().contains("access_denied"), "{e}");
}
