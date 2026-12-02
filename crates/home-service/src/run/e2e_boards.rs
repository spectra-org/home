//! Dashboards end to end against the fake HA:
//! listed ones with something to show, their entities watched (media
//! players too, outside every area), a media action, and a dashboard saved
//! in HA shows up again changed.

use serde_json::{Value, json};
use spectra_home_core::model::HomeAction;
use spectra_rt::sync::mpsc::unbounded_channel;
use spectra_secret::FakeStore;

use super::*;
use crate::dashboards::board_tests::{garden, music};
use crate::homeassistant::HaProvider;
use crate::homeassistant::fake::{self, FakeConfig, FakeHa};

async fn until(out: &watch::Receiver<HomeInfo>, f: impl Fn(&HomeInfo) -> bool) -> HomeInfo {
    for _ in 0..500 {
        if f(&out.borrow()) {
            return out.borrow().clone();
        }
        spectra_rt::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("never: {:?}", *out.borrow());
}

fn listed(path: &str, title: &str, sidebar: bool) -> Value {
    json!({ "id": path, "url_path": path, "title": title, "icon": "mdi:flower",
            "show_in_sidebar": sidebar, "require_admin": false, "mode": "storage" })
}

fn home() -> FakeConfig {
    let mut c = FakeConfig {
        areas: vec![fake::area("office", "Office")],
        entities: vec![
            fake::entity("light.desk", None, Some("office")),
            fake::entity("media_player.kitchen", None, None),
        ],
        states: vec![
            fake::state("light.desk", "on", json!({ "friendly_name": "Desk" })),
            fake::state("sun.sun", "above_horizon", json!({})),
            fake::state("weather.home", "sunny", json!({ "friendly_name": "Home" })),
            fake::state(
                "switch.lawn_valve",
                "on",
                json!({ "friendly_name": "Lawn" }),
            ),
            fake::state(
                "media_player.kitchen",
                "playing",
                json!({ "friendly_name": "Kitchen speaker", "media_title": "Maria También",
                        "media_artist": "Khruangbin", "volume_level": 0.3,
                        "supported_features": 16437, "entity_picture": "/api/media_player_proxy/media_player.kitchen?token=t" }),
            ),
        ],
        dashboards: vec![
            listed("dashboard-garden", "Garden", true),
            listed("music", "Music", true),
            listed("energy-now", "Energy Now", true),
            listed("map", "Map", true),
            listed("secret", "Secret", false),
        ],
        ..FakeConfig::default()
    };
    c.lovelace.insert("dashboard-garden".into(), garden());
    c.lovelace.insert("music".into(), music());
    c.lovelace
        .insert("energy-now".into(), json!({ "views": [{ "cards": [] }] }));
    c.lovelace
        .insert("map".into(), json!({ "strategy": { "type": "map" } }));
    c.lovelace.insert(
        "secret".into(),
        json!({ "views": [{ "cards": [{ "type": "tile", "entity": "light.desk" }] }] }),
    );
    c
}

async fn start(
    extra: &str,
) -> (
    FakeHa,
    watch::Receiver<HomeInfo>,
    mpsc::UnboundedSender<Input>,
) {
    let (url, ha) = FakeHa::start(home()).await;
    let cfg = spectra_home_core::config::parse_home_toml(&format!(
        "url = \"{url}\"\narea = \"Office\"\n{extra}"
    ))
    .unwrap();
    let store = FakeStore::default();
    store
        .items
        .lock()
        .unwrap()
        .insert("home/default".into(), fake::TOKEN.into());
    let (tx, rx) = unbounded_channel();
    let (otx, out) = watch::channel(HomeInfo::default());
    let deps = Deps {
        provider: Arc::new(HaProvider),
        secrets: Arc::new(store),
    };
    spectra_rt::spawn(run(cfg, deps, rx, otx));
    (ha, out, tx)
}

#[spectra_rt::test]
async fn dashboards_live() {
    let (ha, out, tx) = start("").await;
    let i = until(&out, |i| {
        i.dashboards.len() == 2 && i.dashboards[1].entities.iter().any(|e| e.media.is_some())
    })
    .await;
    let ids: Vec<_> = i.dashboards.iter().map(|d| d.id.as_str()).collect();
    assert_eq!(
        ids,
        ["dashboard-garden", "music"],
        "empty, map, hidden: out"
    );
    let kitchen = i.dashboards[1]
        .entities
        .iter()
        .find(|e| e.id == "media_player.kitchen")
        .unwrap();
    assert_eq!(kitchen.kind, "media_player");
    let m = kitchen.media.as_ref().unwrap();
    assert_eq!(m.title.as_deref(), Some("Maria También"));
    assert_eq!(m.volume, Some(30));
    assert!(m.can_pause && m.can_next && m.can_volume);
    assert!(
        m.picture.as_deref().is_some_and(
            |p| p.starts_with("http://127.0.0.1:") && p.contains("/api/media_player_proxy/")
        ),
        "{m:?}"
    );
    assert!(
        i.dashboards[0]
            .entities
            .iter()
            .any(|e| e.id == "switch.lawn_valve" && e.state == "on")
    );
    let watched = ha.watches().last().cloned().unwrap();
    assert!(watched.contains(&"media_player.kitchen".to_string()));
    assert!(watched.contains(&"light.desk".to_string()));

    // A media action on a dashboard's player.
    tx.send(Input::Action(
        HomeAction::Media {
            entity: "media_player.kitchen".into(),
            value: "next".into(),
        },
        None,
    ))
    .unwrap();
    for _ in 0..200 {
        if !ha.calls().is_empty() {
            break;
        }
        spectra_rt::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(ha.calls()[0]["service"], "media_next_track");

    // Saved in HA: the dashboard follows.
    ha.set_lovelace(
        "music",
        json!({ "views": [{ "cards": [{ "type": "tile", "entity": "switch.lawn_valve" }] }] }),
    );
    let i = until(&out, |i| {
        i.dashboards
            .get(1)
            .is_some_and(|d| d.entities.len() == 1 && d.entities[0].id == "switch.lawn_valve")
    })
    .await;
    assert_eq!(i.dashboards[1].views[0].layout, "masonry");
}

#[spectra_rt::test]
async fn show_and_hide_and_off() {
    let (_ha, out, _tx) = start("[dashboards]\nshow = [\"secret\"]\nhide = [\"Garden\"]\n").await;
    let i = until(&out, |i| i.dashboards.len() == 2).await;
    let ids: Vec<_> = i.dashboards.iter().map(|d| d.id.as_str()).collect();
    assert_eq!(ids, ["music", "secret"]);

    let (ha, out, _tx) = start("[dashboards]\nenable = false\n").await;
    until(&out, |i| i.lights_on == 1).await;
    spectra_rt::time::sleep(Duration::from_millis(100)).await;
    assert!(out.borrow().dashboards.is_empty());
    let watched = ha.watches().last().cloned().unwrap();
    assert!(!watched.contains(&"media_player.kitchen".to_string()));
}

/// Garden's weather template card.
fn weather_card(i: &HomeInfo) -> Option<spectra_home_core::model::HomeCard> {
    let d = i.dashboards.iter().find(|d| d.id == "dashboard-garden")?;
    d.views[0].sections[2].cards.get(1).cloned()
}

#[spectra_rt::test]
async fn templates_render_while_a_client_shows_the_dashboard() {
    let (ha, out, tx) = start("").await;
    let i = until(&out, |i| weather_card(i).is_some()).await;
    let w = weather_card(&i).unwrap();
    assert_eq!((w.kind.as_str(), w.name.as_deref()), ("template", None));
    spectra_rt::time::sleep(Duration::from_millis(50)).await;
    assert!(
        ha.templates().is_empty(),
        "nothing rendered while not shown"
    );

    tx.send(Input::Viewing(vec!["dashboard-garden".into()]))
        .unwrap();
    let i = until(&out, |i| {
        weather_card(i).is_some_and(|w| {
            w.name.as_deref() == Some("sunny") && w.color.as_deref() == Some("blue")
        })
    })
    .await;
    let w = weather_card(&i).unwrap();
    assert_eq!(w.icon.as_deref(), Some("mdi:weather-partly-cloudy"));
    let sun = &i.dashboards[0].views[0].sections[1].cards[2];
    assert_eq!(sun.secondary.as_deref(), Some("above_horizon"));
    assert_eq!(ha.templates().len(), 5);

    // HA renders again when what a template reads changes.
    ha.set_state(fake::state("weather.home", "rainy", json!({})));
    until(&out, |i| {
        weather_card(i).is_some_and(|w| w.name.as_deref() == Some("rainy"))
    })
    .await;

    // Nobody shows it: unsubscribed, the results gone.
    let before = ha.unsubscribed().len();
    tx.send(Input::Viewing(Vec::new())).unwrap();
    until(&out, |i| weather_card(i).is_some_and(|w| w.name.is_none())).await;
    for _ in 0..200 {
        if ha.unsubscribed().len() >= before + 5 {
            break;
        }
        spectra_rt::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(ha.unsubscribed().len(), before + 5);
    assert_eq!(ha.templates().len(), 5, "nothing asked again");
}
