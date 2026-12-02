use serde_json::{Value, json};

use super::*;

/// A sections dashboard: heading + tiles, a grid with a nested stack and
/// a conditional, custom cards, badges, a masonry view and a view strategy.
pub(crate) fn sections_dashboard() -> Value {
    json!({
        "title": "Flat",
        "views": [
            {
                "type": "sections",
                "title": "Home",
                "badges": [{ "type": "entity", "entity": "person.alice" }],
                "sections": [
                    { "type": "grid", "cards": [
                        { "type": "heading", "heading": "Office" },
                        { "type": "tile", "entity": "light.desk" },
                        { "type": "tile", "entity": "light.desk" },
                        { "type": "custom:mushroom-light-card", "entity": "light.shelf" }
                    ]},
                    { "type": "grid", "cards": [
                        { "type": "vertical-stack", "cards": [
                            { "type": "entities", "entities": [
                                "sensor.temp",
                                { "entity": "switch.fan", "name": "Fan" },
                                { "type": "section", "label": "x" }
                            ]},
                            { "type": "conditional", "conditions": [], "card":
                                { "type": "custom:button-card", "entity": "Not An.Id" } }
                        ]}
                    ]}
                ]
            },
            {
                "title": "Old",
                "cards": [
                    { "type": "history-graph", "entities": [{ "entity": "sensor.temp" }] },
                    { "type": "glance", "entities": ["sensor.hum"] }
                ]
            },
            { "title": "Area", "strategy": { "type": "area", "area": "office" } }
        ]
    })
}

pub(crate) fn strategy_dashboard() -> Value {
    json!({ "strategy": { "type": "custom:mushroom-strategy" } })
}

fn raw(component: &str, url: &str, config: Option<Result<Value, String>>) -> Raw {
    Raw {
        url_path: url.into(),
        component: component.into(),
        title: Some("T".into()),
        sidebar: true,
        mode: Some("storage".into()),
        config,
    }
}

#[test]
fn counts_views_sections_cards_entities() {
    let s = summarize(&raw("lovelace", "flat", Some(Ok(sections_dashboard()))));
    assert_eq!(s.kind, "lovelace");
    assert_eq!(s.strategy, None);
    assert_eq!(s.views, 3);
    assert_eq!(s.view_types["sections"], 1);
    assert_eq!(s.view_types["masonry"], 2);
    assert_eq!(s.view_strategies["area"], 1);
    assert_eq!(s.sections, 2);
    assert_eq!(s.badges, 1);
    assert_eq!(s.cards["tile"], 2);
    assert_eq!(s.cards["custom:mushroom-light-card"], 1);
    assert_eq!(s.cards["custom:button-card"], 1);
    assert_eq!(s.cards["vertical-stack"], 1);
    assert_eq!(s.cards["conditional"], 1);
    assert!(!s.cards.contains_key("section"), "entity rows are no cards");
    assert_eq!(s.cards.values().sum::<usize>(), 10);
    // person.alice light.desk light.shelf sensor.temp switch.fan sensor.hum
    assert_eq!(s.entities, 6);
}

#[test]
fn strategy_and_never_saved_and_errors() {
    let s = summarize(&raw("lovelace", "m", Some(Ok(strategy_dashboard()))));
    assert_eq!(s.strategy.as_deref(), Some("custom:mushroom-strategy"));
    assert_eq!(s.views, 0);
    let s = summarize(&raw("lovelace", "lovelace", Some(Err(NOT_SAVED.into()))));
    assert_eq!(s.strategy.as_deref(), Some("original-states"));
    let s = summarize(&raw("lovelace", "y", Some(Err("boom".into()))));
    assert_eq!(s.error.as_deref(), Some("boom"));
    let s = summarize(&raw("energy", "energy", None));
    assert_eq!(s.kind, "builtin");
}

#[test]
fn sorted_and_rendered() {
    let mut list = vec![
        summarize(&raw("energy", "energy", None)),
        summarize(&raw("lovelace", "flat", Some(Ok(sections_dashboard())))),
        summarize(&raw("lovelace", "lovelace", Some(Err(NOT_SAVED.into())))),
    ];
    sort(&mut list);
    let order: Vec<_> = list.iter().map(|s| s.url_path.as_str()).collect();
    assert_eq!(order, ["lovelace", "flat", "energy"]);
    let text = render(&list);
    assert!(text.contains("strategy original-states"), "{text}");
    assert!(text.contains("10 cards: tile 2,"), "{text}");
    assert!(text.contains("3 views (masonry 2, sections 1)"), "{text}");
    assert!(text.contains("energy"), "{text}");
    assert!(!text.contains("light.desk"), "no entity ids: {text}");
    assert!(!text.contains("Office"), "no card text: {text}");
}
