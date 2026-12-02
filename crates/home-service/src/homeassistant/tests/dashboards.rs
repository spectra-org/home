//! Reading dashboards against the fake: panels, configs, a never-saved
//! default, a strategy dashboard and custom cards.

use serde_json::json;

use crate::dashboards::{self, NOT_SAVED};
use crate::homeassistant::dashboards::fetch;
use crate::homeassistant::fake::{self, FakeConfig, FakeHa};

fn panels() -> serde_json::Value {
    json!({
        "lovelace": { "component_name": "lovelace", "url_path": "lovelace",
                      "title": null, "icon": null, "config": null, "show_in_sidebar": true },
        "flat": { "component_name": "lovelace", "url_path": "flat", "title": "Flat",
                  "config": { "mode": "storage" }, "show_in_sidebar": true },
        "mush": { "component_name": "lovelace", "url_path": "mush", "title": "Mushroom",
                  "config": { "mode": "yaml" }, "show_in_sidebar": false },
        "energy": { "component_name": "energy", "url_path": "energy", "title": "energy",
                    "config": null, "show_in_sidebar": true },
        "light": { "component_name": "light", "url_path": "light", "title": "light",
                   "config": null, "show_in_sidebar": false }
    })
}

#[spectra_rt::test]
async fn reads_every_panel_and_lovelace_config() {
    let mut config = FakeConfig {
        panels: panels(),
        ..FakeConfig::default()
    };
    config.lovelace.insert(
        "flat".into(),
        crate::dashboards::tests::sections_dashboard(),
    );
    config.lovelace.insert(
        "mush".into(),
        crate::dashboards::tests::strategy_dashboard(),
    );
    let (url, _ha) = FakeHa::start(config).await;
    let raw = fetch(&url, fake::TOKEN).await.unwrap();
    assert_eq!(raw.len(), 5);
    let by = |p: &str| raw.iter().find(|r| r.url_path == p).unwrap();
    assert_eq!(by("lovelace").config, Some(Err(NOT_SAVED.into())));
    assert_eq!(by("flat").mode.as_deref(), Some("storage"));
    assert!(matches!(by("flat").config, Some(Ok(_))));
    assert!(!by("mush").sidebar);
    assert_eq!(by("energy").config, None);

    let mut list: Vec<_> = raw.iter().map(dashboards::summarize).collect();
    dashboards::sort(&mut list);
    let order: Vec<_> = list.iter().map(|s| s.url_path.as_str()).collect();
    assert_eq!(order, ["lovelace", "flat", "mush", "energy", "light"]);
    assert_eq!(
        list[2].strategy.as_deref(),
        Some("custom:mushroom-strategy")
    );
    assert_eq!(list[1].cards["custom:mushroom-light-card"], 1);
}

#[spectra_rt::test]
async fn a_bad_token_fails() {
    let (url, _ha) = FakeHa::start(FakeConfig::default()).await;
    assert!(fetch(&url, "nope").await.is_err());
}
