use serde_json::{Value, json};

use super::board::{Listed, convert};

/// Garden as the user's (yaml, masonry): tile ×8, heading ×3, grid ×2,
/// custom:mushroom-template-card ×2.
pub(crate) fn garden() -> Value {
    json!({ "views": [{ "title": "Garden", "path": "garden", "cards": [
        { "type": "heading", "heading": "Irrigation", "icon": "mdi:sprinkler" },
        { "type": "grid", "columns": 2, "cards": [
            { "type": "tile", "entity": "switch.lawn_valve", "name": "Lawn valve" },
            { "type": "tile", "entity": "switch.beds_valve" },
            { "type": "tile", "entity": "switch.hedge_drip" },
            { "type": "tile", "entity": "sensor.soil_lawn", "icon": "mdi:grass" },
            { "type": "tile", "entity": "sensor.soil_beds" }
        ]},
        { "type": "heading", "heading": "Lights" },
        { "type": "grid", "cards": [
            { "type": "tile", "entity": "light.path", "features": [{ "type": "light-brightness" }] },
            { "type": "tile", "entity": "light.terrace" }
        ]},
        { "type": "custom:mushroom-template-card", "primary": "Sun",
          "secondary": "{{ states('sun.sun') }}", "icon": "mdi:weather-sunny", "icon_color": "amber" },
        { "type": "heading", "heading": "Weather" },
        { "type": "tile", "entity": "sensor.outdoor_temperature" },
        { "type": "custom:mushroom-template-card", "entity": "weather.home",
          "primary": "{{ states(entity) }}", "secondary": "Forecast",
          "icon": "{{ 'mdi:weather-partly-cloudy' }}", "color": "{{ 'blue' }}",
          "badge_icon": "{% if true %}mdi:alert{% endif %}", "tap_action": { "action": "more-info" } }
    ]}]})
}

/// Music as the user's (sections): media-control, custom:mini-media-player
/// ×2, custom:mushroom-select-card.
pub(crate) fn music() -> Value {
    json!({ "views": [{ "title": "Music", "type": "sections", "max_columns": 3, "sections": [
        { "type": "grid", "column_span": 2, "cards": [
            { "type": "heading", "heading": "Living room" },
            { "type": "media-control", "entity": "media_player.living_room" }
        ]},
        { "type": "grid", "cards": [
            { "type": "heading", "heading": "Speakers", "icon": "mdi:speaker-multiple" },
            { "type": "custom:mini-media-player", "entity": "media_player.kitchen" },
            { "type": "custom:mini-media-player", "entity": "media_player.bedroom", "name": "Bedroom" },
            { "type": "custom:mushroom-select-card", "entity": "input_select.music_source" }
        ]}
    ]}]})
}

fn listed(path: &str, config: Option<Result<Value, String>>) -> Listed {
    Listed {
        url_path: path.into(),
        title: Some(format!("T {path}")),
        icon: Some("mdi:flower".into()),
        sidebar: true,
        config,
    }
}

const BASE: &str = "https://ha.example.org";

#[test]
fn garden_masonry_groups_by_heading() {
    let b = convert(&listed("dashboard-garden", Some(Ok(garden()))), Some(BASE)).unwrap();
    assert_eq!(b.dash.id, "dashboard-garden");
    assert_eq!(b.dash.title, "T dashboard-garden");
    assert_eq!(b.dash.icon.as_deref(), Some("mdi:flower"));
    assert_eq!(
        b.dash.link.as_deref(),
        Some("https://ha.example.org/dashboard-garden")
    );
    let v = &b.dash.views[0];
    assert_eq!(v.layout, "masonry");
    assert_eq!(
        v.link.as_deref(),
        Some("https://ha.example.org/dashboard-garden/garden")
    );
    let titles: Vec<_> = v.sections.iter().map(|s| s.title.as_deref()).collect();
    assert_eq!(
        titles,
        [Some("Irrigation"), Some("Lights"), Some("Weather")]
    );
    assert_eq!(v.sections[0].icon.as_deref(), Some("mdi:sprinkler"));
    let kinds =
        |i: usize| -> Vec<String> { v.sections[i].cards.iter().map(|c| c.kind.clone()).collect() };
    assert_eq!(kinds(0), ["tile"; 5]);
    assert_eq!(kinds(1), ["tile", "tile", "template"]);
    assert_eq!(kinds(2), ["tile", "template"]);
    let lawn = &v.sections[0].cards[0];
    assert_eq!(lawn.entity.as_deref(), Some("switch.lawn_valve"));
    assert_eq!(lawn.name.as_deref(), Some("Lawn valve"));
    assert_eq!(v.sections[0].cards[3].icon.as_deref(), Some("mdi:grass"));
    assert_eq!(v.sections[1].cards[0].features, ["light-brightness"]);
    assert!(v.sections[1].cards[0].wide, "a tile with a feature is wide");
    // Template cards: static fields kept, templates moved out (empty until
    // HA renders them).
    let sun = &v.sections[1].cards[2];
    assert_eq!(sun.name.as_deref(), Some("Sun"));
    assert_eq!(sun.secondary, None);
    assert_eq!(sun.icon.as_deref(), Some("mdi:weather-sunny"));
    assert_eq!(sun.color.as_deref(), Some("amber"));
    assert_eq!((sun.entity.as_deref(), sun.tap.as_deref()), (None, None));
    let w = &v.sections[2].cards[1];
    assert_eq!(w.entity.as_deref(), Some("weather.home"));
    assert_eq!((w.name.as_deref(), w.icon.as_deref()), (None, None));
    assert_eq!(w.secondary.as_deref(), Some("Forecast"));
    assert_eq!(w.tap, None, "more-info: nothing in Spectra");
    let t: Vec<_> = b.templates.iter().map(|t| t.template.as_str()).collect();
    assert_eq!(
        t,
        [
            "{{ states('sun.sun') }}",
            "{{ states(entity) }}",
            "{{ 'mdi:weather-partly-cloudy' }}",
            "{{ 'blue' }}",
            "{% if true %}mdi:alert{% endif %}"
        ]
    );
    assert_eq!(b.templates[1].variables["entity"], "weather.home");
    assert_eq!(b.templates[1].variables["config"]["entity"], "weather.home");
    assert_eq!(b.fills.len(), 5);
    assert!(v.sections.iter().all(|s| s.span == 1));
    // A template card's entity is watched (its tap may toggle it).
    assert_eq!(b.ids.len(), 9);
    assert!(b.ids.contains(&"weather.home".to_string()));
}

#[test]
fn template_results_fill_the_cards() {
    use std::collections::HashMap;

    use super::template::{Field, apply};
    let b = convert(&listed("dashboard-garden", Some(Ok(garden()))), Some(BASE)).unwrap();
    let mut rendered = HashMap::new();
    rendered.insert(b.templates[0].key.clone(), " above_horizon ".to_string());
    rendered.insert(b.templates[1].key.clone(), "sunny".to_string());
    rendered.insert(b.templates[3].key.clone(), String::new());
    let mut d = b.dash.clone();
    apply(&mut d, &b.fills, &rendered);
    let v = &d.views[0];
    assert_eq!(
        v.sections[1].cards[2].secondary.as_deref(),
        Some("above_horizon")
    );
    let w = &v.sections[2].cards[1];
    assert_eq!(w.name.as_deref(), Some("sunny"));
    assert_eq!(w.color, None, "an empty result is none");
    assert_eq!(w.icon, None, "not rendered yet");
    assert!(!b.fills.iter().any(|f| f.field == Field::BadgeColor));
}

#[test]
fn template_card_taps_and_grid_columns() {
    let cfg = json!({ "views": [{ "type": "sections", "max_columns": 2, "sections": [{ "cards": [
        { "type": "custom:mushroom-template-card", "entity": "light.a", "primary": "A",
          "tap_action": { "action": "toggle" }, "grid_options": { "columns": 6 } },
        { "type": "custom:mushroom-template-card", "primary": "B",
          "tap_action": { "action": "url", "url_path": "https://example.org/x" } },
        { "type": "custom:mushroom-template-card", "primary": "C", "tap_action": { "action": "toggle" } },
        { "type": "tile", "entity": "light.b", "grid_options": { "columns": "full" } },
        { "type": "tile", "entity": "light.c", "layout_options": { "grid_columns": 2 } },
        { "type": "custom:mushroom-select-card", "entity": "select.x", "grid_options": { "columns": 40 } }
    ]}]}]});
    let b = convert(&listed("t", Some(Ok(cfg))), None).unwrap();
    let v = &b.dash.views[0];
    assert_eq!(v.max_columns, Some(2));
    let c = &v.sections[0].cards;
    assert_eq!(c[0].tap.as_deref(), Some("toggle"));
    assert_eq!(
        (c[1].tap.as_deref(), c[1].url.as_deref()),
        (Some("url"), Some("https://example.org/x"))
    );
    assert_eq!(c[2].tap, None, "toggle without an entity: nothing");
    let cols: Vec<u32> = c.iter().map(|c| c.columns).collect();
    assert_eq!(cols, [6, 0, 0, 12, 6, 12]);
    assert!(b.templates.is_empty(), "no Jinja, nothing to render");
}

/// The user's Music dashboard: one section, a media-control
/// card, two mini players, a mushroom select.
pub(crate) fn music_pi() -> Value {
    json!({ "views": [{ "title": "Music", "type": "sections", "sections": [{ "type": "grid", "cards": [
        { "type": "media-control", "entity": "media_player.music_pi" },
        { "type": "custom:mini-media-player", "entity": "media_player.living_room", "artwork": "cover" },
        { "type": "custom:mini-media-player", "entity": "media_player.dining_room" },
        { "type": "custom:mushroom-select-card", "entity": "select.music_pi_routing", "name": "Music-Pi Routing" }
    ]}]}]})
}

#[test]
fn music_pi_one_section() {
    let b = convert(&listed("music", Some(Ok(music_pi()))), Some(BASE)).unwrap();
    let v = &b.dash.views[0];
    assert_eq!((v.layout.as_str(), v.max_columns), ("sections", None));
    assert_eq!(v.sections.len(), 1);
    assert_eq!(v.sections[0].span, 1);
    let kinds: Vec<_> = v.sections[0]
        .cards
        .iter()
        .map(|c| (c.kind.as_str(), c.wide))
        .collect();
    assert_eq!(
        kinds,
        [
            ("media", true),
            ("media", false),
            ("media", false),
            ("select", false)
        ]
    );
}

#[test]
fn music_sections_keep_spans_and_media() {
    let b = convert(&listed("music", Some(Ok(music()))), Some(BASE)).unwrap();
    let v = &b.dash.views[0];
    assert_eq!(v.layout, "sections");
    assert_eq!(v.link.as_deref(), Some("https://ha.example.org/music/0"));
    assert_eq!(v.sections.len(), 2);
    assert_eq!(v.sections[0].title.as_deref(), Some("Living room"));
    assert_eq!(v.sections[0].span, 2);
    let mc = &v.sections[0].cards[0];
    assert_eq!((mc.kind.as_str(), mc.wide), ("media", true));
    let s = &v.sections[1];
    assert_eq!(s.title.as_deref(), Some("Speakers"));
    let kinds: Vec<_> = s.cards.iter().map(|c| (c.kind.as_str(), c.wide)).collect();
    assert_eq!(
        kinds,
        [("media", false), ("media", false), ("select", false)]
    );
    assert_eq!(s.cards[1].name.as_deref(), Some("Bedroom"));
    assert_eq!(
        b.ids,
        [
            "media_player.living_room",
            "media_player.kitchen",
            "media_player.bedroom",
            "input_select.music_source"
        ]
    );
}

#[test]
fn empty_strategy_and_failed_dashboards_are_left_out() {
    let empty = json!({ "views": [{ "title": "Energy", "cards": [] }] });
    assert!(convert(&listed("energy-now", Some(Ok(empty))), Some(BASE)).is_none());
    let map = json!({ "strategy": { "type": "map" } });
    assert!(convert(&listed("map", Some(Ok(map))), Some(BASE)).is_none());
    let only = json!({ "views": [{ "cards": [{ "type": "custom:mushroom-chips-card" }] }] });
    assert!(
        convert(&listed("x", Some(Ok(only))), Some(BASE)).is_none(),
        "nothing but placeholders"
    );
    assert!(
        convert(
            &listed("y", Some(Err("config_not_found".into()))),
            Some(BASE)
        )
        .is_none()
    );
    assert!(convert(&listed("z", None), Some(BASE)).is_none());
    let view_strategy = json!({ "views": [
        { "strategy": { "type": "areas" } },
        { "cards": [{ "type": "tile", "entity": "light.a" }] }
    ]});
    let b = convert(&listed("v", Some(Ok(view_strategy))), None).unwrap();
    assert_eq!(b.dash.views.len(), 1, "a strategy view is left out");
    assert_eq!(b.dash.link, None);
}

#[test]
fn other_cards_map_to_ours() {
    let cfg = json!({ "title": "Mine", "views": [{ "cards": [
        { "type": "entities", "title": "Office", "entities": [
            "light.desk",
            { "entity": "switch.fan", "name": "Fan" },
            { "type": "section", "label": "More" },
            { "type": "divider" },
            "Not An.Id"
        ]},
        { "type": "glance", "entities": ["sensor.a", { "entity": "sensor.b" }] },
        { "type": "button", "entity": "scene.evening" },
        { "type": "button", "tap_action": { "action": "call-service" } },
        { "type": "sensor", "entity": "sensor.c" },
        { "type": "light", "entity": "light.lumehub" },
        { "type": "thermostat", "entity": "climate.office" },
        { "type": "vertical-stack", "cards": [{ "type": "entity", "entity": "sensor.d" }] },
        { "type": "custom:mushroom-title-card", "title": "Mushrooms" },
        { "type": "custom:mushroom-light-card", "entity": "light.shelf" },
        { "type": "custom:mushroom-chips-card", "chips": [] },
        { "type": "custom:mushroom-media-player-card", "entity": "media_player.x" },
        { "type": "conditional", "conditions": [], "card": { "type": "tile", "entity": "light.e" } }
    ]}]});
    let mut l = listed("lovelace", Some(Ok(cfg)));
    l.title = None;
    let b = convert(&l, Some(BASE)).unwrap();
    assert_eq!(b.dash.title, "Mine");
    assert_eq!(
        b.dash.link.as_deref(),
        Some("https://ha.example.org/lovelace")
    );
    let v = &b.dash.views[0];
    let titles: Vec<_> = v.sections.iter().map(|s| s.title.as_deref()).collect();
    assert_eq!(titles, [Some("Office"), Some("Mushrooms")]);
    let flat: Vec<String> = v.sections[0]
        .cards
        .iter()
        .map(|c| {
            format!(
                "{}:{}",
                c.kind,
                c.entity.as_deref().or(c.text.as_deref()).unwrap_or("-")
            )
        })
        .collect();
    assert_eq!(
        flat,
        [
            "tile:light.desk",
            "tile:switch.fan",
            "heading:More",
            "tile:sensor.a",
            "tile:sensor.b",
            "tile:scene.evening",
            "unsupported:-",
            "tile:sensor.c",
            "light:light.lumehub",
            "thermostat:climate.office",
            "tile:sensor.d",
        ]
    );
    assert_eq!(v.sections[0].cards[1].name.as_deref(), Some("Fan"));
    let rest: Vec<_> = v.sections[1]
        .cards
        .iter()
        .map(|c| (c.kind.as_str(), c.card_type.as_deref()))
        .collect();
    assert_eq!(
        rest,
        [
            ("tile", None),
            ("unsupported", Some("custom:mushroom-chips-card")),
            ("media", None),
            ("unsupported", Some("conditional")),
        ]
    );
}

#[test]
fn hidden_and_named_dashboards() {
    use spectra_home_core::config::Dashboards;
    let mut l = listed("music", Some(Ok(music())));
    l.sidebar = false;
    let d = Dashboards::default();
    assert!(!d.listed(&l.url_path, l.title.as_deref().unwrap_or(""), l.sidebar));
}
