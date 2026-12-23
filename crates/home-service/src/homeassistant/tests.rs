//! The adapter against the fake server (`fake`).

mod dashboards;
mod login;
mod message;

use serde_json::json;
use spectra_rt::time::{Duration, timeout};

use super::HaProvider;
use super::fake::{self, FakeConfig, FakeHa};
use super::session::Keepalive;
use crate::provider::{Command, HomeError, HomeProvider, ServiceCall, Session, Update};

fn config() -> FakeConfig {
    FakeConfig {
        areas: vec![fake::area("office", "Office")],
        devices: vec![fake::device("d1", "Hue bulb", Some("office"))],
        entities: vec![fake::entity("light.desk", Some("d1"), None)],
        states: vec![
            fake::state(
                "light.desk",
                "on",
                json!({ "brightness": 80, "effect": "rainbow" }),
            ),
            fake::state(
                "sensor.temp",
                "21.5",
                json!({ "unit_of_measurement": "°C" }),
            ),
            fake::state("switch.fan", "off", json!({})),
        ],
        ..FakeConfig::default()
    }
}

async fn connected() -> (FakeHa, Session) {
    let (url, ha) = FakeHa::start(config()).await;
    let session = HaProvider
        .connect(&url, fake::TOKEN)
        .await
        .expect("connect");
    (ha, session)
}

async fn next(s: &mut Session) -> Update {
    timeout(Duration::from_secs(5), s.updates.recv())
        .await
        .expect("an update in time")
        .expect("session open")
}

fn ids(u: &Update) -> Vec<&str> {
    match u {
        Update::States(s) => s.iter().map(|e| e.entity_id.as_str()).collect(),
        other => panic!("expected States, got {other:?}"),
    }
}

#[spectra_rt::test]
async fn auth_ok_gives_version() {
    let (ha, s) = connected().await;
    assert_eq!(s.version.as_deref(), Some("2026.11.0"));
    assert_eq!(ha.logins(), 1);
}

#[spectra_rt::test]
async fn wrong_token_is_auth_error_without_the_token() {
    let (url, _ha) = FakeHa::start(config()).await;
    let err = HaProvider
        .connect(&url, "wrong-secret")
        .await
        .err()
        .unwrap();
    assert!(matches!(err, HomeError::Auth(_)), "{err:?}");
    assert!(!err.to_string().contains("wrong-secret"));
}

#[spectra_rt::test]
async fn unreachable_server() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    drop(listener);
    let err = HaProvider.connect(&url, "t").await.err().unwrap();
    assert!(matches!(err, HomeError::Unreachable(_)), "{err:?}");
}

#[spectra_rt::test]
async fn loads_registries_and_reports_changes() {
    let (ha, mut s) = connected().await;
    s.commands.send(Command::LoadRegistries).unwrap();
    let Update::Registries(r) = next(&mut s).await else {
        panic!()
    };
    assert_eq!(r.areas[0].name, "Office");
    assert_eq!(r.devices[0].name, "Hue bulb");
    assert_eq!(r.entities[0].entity_id, "light.desk");
    ha.edit_registries(|r| r.areas.push(fake::area("kitchen", "Kitchen")));
    ha.registry_changed("area_registry_updated");
    assert_eq!(next(&mut s).await, Update::RegistryChanged);
    s.commands.send(Command::LoadRegistries).unwrap();
    let Update::Registries(r) = next(&mut s).await else {
        panic!()
    };
    assert_eq!(r.areas.len(), 2);
}

#[spectra_rt::test]
async fn watch_changes_removal_and_rewatch() {
    let (ha, mut s) = connected().await;
    let watch = vec![
        "light.desk".to_string(),
        "sensor.temp".into(),
        "light.missing".into(),
    ];
    s.commands.send(Command::Watch(watch)).unwrap();
    assert_eq!(ids(&next(&mut s).await), ["light.desk", "sensor.temp"]);

    ha.set_state(fake::state(
        "light.desk",
        "on",
        json!({ "brightness": 200 }),
    ));
    let Update::States(states) = next(&mut s).await else {
        panic!()
    };
    let desk = &states[0];
    assert_eq!(desk.attributes["brightness"], 200);
    assert!(!desk.attributes.contains_key("effect"));

    ha.set_state(fake::state("light.missing", "off", json!({})));
    assert_eq!(
        ids(&next(&mut s).await),
        ["light.desk", "light.missing", "sensor.temp"]
    );
    ha.remove_state("sensor.temp");
    assert_eq!(ids(&next(&mut s).await), ["light.desk", "light.missing"]);

    s.commands
        .send(Command::Watch(vec!["switch.fan".into()]))
        .unwrap();
    assert_eq!(ids(&next(&mut s).await), ["switch.fan"]);
    assert_eq!(ha.unsubscribed().len(), 1);
    // A change of an entity of the old watch: nothing comes.
    ha.set_state(fake::state("light.desk", "off", json!({})));
    ha.set_state(fake::state("switch.fan", "on", json!({})));
    let Update::States(states) = next(&mut s).await else {
        panic!()
    };
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].state, "on");

    s.commands.send(Command::Watch(vec![])).unwrap();
    assert_eq!(next(&mut s).await, Update::States(vec![]));
    assert_eq!(ha.watches().len(), 2);
}

#[spectra_rt::test]
async fn call_service_done_and_failed() {
    let (ha, mut s) = connected().await;
    let call = ServiceCall {
        domain: "light".into(),
        service: "turn_on".into(),
        data: json!({ "brightness": 100 }).as_object().cloned().unwrap(),
        entities: vec!["light.desk".into()],
        areas: vec![],
    };
    s.commands
        .send(Command::Call {
            tag: 7,
            call: call.clone(),
        })
        .unwrap();
    assert_eq!(
        next(&mut s).await,
        Update::CallDone {
            tag: 7,
            error: None
        }
    );
    assert_eq!(
        ha.calls()[0],
        json!({ "type": "call_service", "domain": "light", "service": "turn_on",
                "service_data": { "brightness": 100 }, "target": { "entity_id": ["light.desk"] } })
    );
    ha.fail_calls(Some("Light is offline"));
    s.commands.send(Command::Call { tag: 8, call }).unwrap();
    let error = Some("Light is offline".to_string());
    assert_eq!(next(&mut s).await, Update::CallDone { tag: 8, error });
}

#[spectra_rt::test]
async fn server_close_ends_the_session() {
    let (ha, mut s) = connected().await;
    ha.close_all();
    assert!(matches!(
        next(&mut s).await,
        Update::Closed(HomeError::Unreachable(_))
    ));
    let end = timeout(Duration::from_secs(5), s.updates.recv())
        .await
        .unwrap();
    assert!(end.is_none());
}

#[spectra_rt::test]
async fn keepalive_closes_without_pong() {
    let (url, ha) = FakeHa::start(config()).await;
    let ms = Duration::from_millis;
    let keepalive = Keepalive {
        every: ms(30),
        within: ms(200),
    };
    let mut s = super::connect(&url, fake::TOKEN, keepalive).await.unwrap();
    // Pongs come: a few pings pass quietly.
    assert!(timeout(ms(300), s.updates.recv()).await.is_err());
    ha.set_pong(false);
    let u = timeout(ms(2000), s.updates.recv()).await.unwrap();
    assert!(
        matches!(u, Some(Update::Closed(HomeError::Unreachable(_)))),
        "{u:?}"
    );
}

#[spectra_rt::test]
async fn dropping_the_session_ends_the_task() {
    let (ha, s) = connected().await;
    drop(s);
    // The fake sees the connection go: a push finds no connection left.
    for _ in 0..50 {
        ha.close_all();
        if ha.connections() == 0 {
            return;
        }
        spectra_rt::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("connection still open");
}

#[spectra_rt::test]
async fn https_to_a_plain_server_is_unreachable() {
    // A server that answers the TLS hello with plain HTTP.
    let listener = spectra_rt::tcp::TcpListener::bind(("127.0.0.1", 0))
        .await
        .unwrap();
    let url = format!("https://{}", listener.local_addr().unwrap());
    spectra_rt::spawn(async move {
        use spectra_rt::io::AsyncWriteExt;
        while let Ok((mut s, _)) = listener.accept().await {
            let _ = s.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n").await;
        }
    });
    let err = HaProvider.connect(&url, fake::TOKEN).await.err().unwrap();
    assert!(
        matches!(&err, HomeError::Unreachable(m) if m.starts_with("TLS")),
        "{err:?}"
    );
}
