//! The loop with the real adapter against the fake HA: the room appears,
//! grows live when a sensor joins the area, takes an action, and comes back
//! after the connection drops.

use serde_json::json;
use spectra_home_core::model::HomeAction;
use spectra_rt::sync::mpsc::unbounded_channel;
use spectra_secret::FakeStore;

use super::*;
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

#[spectra_rt::test]
async fn the_office_live() {
    let (url, ha) = FakeHa::start(FakeConfig {
        areas: vec![fake::area("office", "Office")],
        devices: vec![fake::device("d1", "LumeHub", Some("office"))],
        entities: vec![
            fake::entity("light.lumehub", Some("d1"), None),
            fake::entity("select.lumehub_scene", Some("d1"), None),
        ],
        states: vec![
            fake::state(
                "light.lumehub",
                "on",
                json!({"friendly_name": "LumeHub", "supported_color_modes": ["rgb"], "brightness": 179,
                       "effect_list": ["Solid", "Aurora"], "effect": "Aurora"}),
            ),
            fake::state(
                "select.lumehub_scene",
                "Evening glow",
                json!({"options": ["Focus", "Evening glow"]}),
            ),
        ],
        ..FakeConfig::default()
    })
    .await;
    let cfg = spectra_home_core::config::parse_home_toml(&format!(
        "url = \"{url}\"\narea = \"Office\"\n"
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
    let i = until(&out, |i| i.lights_on == 1).await;
    assert_eq!(i.status, "ok");
    assert_eq!(i.entities[0].effects, ["Solid", "Aurora"]);
    assert_eq!(i.entities[1].options.len(), 2);
    assert!(i.facts.temperature.is_none());

    // A thermometer joins the office in HA: it shows up, no restart.
    ha.set_state(fake::state(
        "sensor.office_temp",
        "21.4",
        json!({"device_class": "temperature", "unit_of_measurement": "°C"}),
    ));
    ha.edit_registries(|r| {
        r.entities
            .push(fake::entity("sensor.office_temp", None, Some("office")))
    });
    ha.registry_changed("entity_registry_updated");
    let i = until(&out, |i| i.facts.temperature.is_some()).await;
    assert_eq!(i.entities[0].id, "sensor.office_temp", "facts first");

    tx.send(Input::Action(
        HomeAction::Effect {
            entity: "light.lumehub".into(),
            value: "Solid".into(),
        },
        None,
    ))
    .unwrap();
    for _ in 0..500 {
        if !ha.calls().is_empty() {
            break;
        }
        spectra_rt::time::sleep(Duration::from_millis(10)).await;
    }
    let c = &ha.calls()[0];
    assert_eq!(c["domain"], "light");
    assert_eq!(c["service_data"]["effect"], "Solid");

    // Brightness in percent, a colour as rgb (HA converts it for hs/xy
    // lights), a select's option: as HA's actions take them.
    let light = || "light.lumehub".to_string();
    for a in [
        HomeAction::Brightness {
            entity: light(),
            value: 3,
        },
        HomeAction::Color {
            entity: light(),
            value: "#ff7c04".into(),
        },
        HomeAction::Select {
            entity: "select.lumehub_scene".into(),
            value: "Focus".into(),
        },
    ] {
        tx.send(Input::Action(a, None)).unwrap();
    }
    for _ in 0..500 {
        if ha.calls().len() >= 4 {
            break;
        }
        spectra_rt::time::sleep(Duration::from_millis(10)).await;
    }
    let calls = ha.calls();
    assert_eq!(
        (
            &calls[1]["service"],
            &calls[1]["service_data"]["brightness_pct"]
        ),
        (&json!("turn_on"), &json!(3))
    );
    assert_eq!(calls[2]["service_data"]["rgb_color"], json!([255, 124, 4]));
    assert_eq!(
        (&calls[3]["domain"], &calls[3]["service"]),
        (&json!("select"), &json!("select_option"))
    );
    assert_eq!(calls[3]["service_data"]["option"], "Focus");
    assert_eq!(
        calls[3]["target"]["entity_id"],
        json!(["select.lumehub_scene"])
    );

    // The connection drops: away, then back by itself.
    ha.close_all();
    until(&out, |i| i.status != "ok").await;
    until(&out, |i| i.status == "ok" && i.facts.temperature.is_some()).await;
    assert!(ha.logins() >= 2);
}
