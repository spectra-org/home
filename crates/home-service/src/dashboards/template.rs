//! Mushroom's template card: its fields are Jinja
//! templates HA renders (`render_template`). `card` reads one as ours with
//! the raw text; `extract` moves every field that is a template out of the
//! cards into `Template`s (what to render) and `Fill`s (where a result
//! goes); `apply` puts the results back in. Pure.

use std::collections::HashMap;

use serde_json::{Value, json};
use spectra_home_core::model::{HomeBoardView, HomeCard, HomeDashboard};

use crate::provider::Template;

/// A card field a template can fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Name,
    Secondary,
    Icon,
    Color,
    Badge,
    BadgeColor,
}

const FIELDS: [Field; 6] = [
    Field::Name,
    Field::Secondary,
    Field::Icon,
    Field::Color,
    Field::Badge,
    Field::BadgeColor,
];

/// Where a template's result goes: view, section, card, field.
#[derive(Clone, Debug, PartialEq)]
pub struct Fill {
    pub at: (usize, usize, usize),
    pub field: Field,
    pub key: String,
}

fn slot(c: &mut HomeCard, f: Field) -> &mut Option<String> {
    match f {
        Field::Name => &mut c.name,
        Field::Secondary => &mut c.secondary,
        Field::Icon => &mut c.icon,
        Field::Color => &mut c.color,
        Field::Badge => &mut c.badge,
        Field::BadgeColor => &mut c.badge_color,
    }
}

/// Whether HA has to render it (Jinja markers).
pub fn is_template(s: &str) -> bool {
    s.contains("{{") || s.contains("{%")
}

fn text(v: &Value) -> Option<String> {
    v.as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(Into::into)
}

/// The template card as ours, its fields as written (templates still raw).
/// `icon_color` (mushroom 4) or `color` (mushroom 5); `tap_action`:
/// `toggle` (with an entity) or `url`, anything else does nothing.
pub(super) fn card(c: &Value, entity: Option<String>) -> HomeCard {
    let tap = &c["tap_action"];
    let url = text(&tap["url_path"]).filter(|u| !is_template(u));
    let tap = match tap["action"].as_str() {
        Some("toggle") if entity.is_some() => Some("toggle".to_string()),
        Some("url") if url.is_some() => Some("url".to_string()),
        _ => None,
    };
    HomeCard {
        kind: "template".into(),
        entity,
        name: text(&c["primary"]),
        secondary: text(&c["secondary"]),
        icon: text(&c["icon"]),
        color: text(&c["icon_color"]).or_else(|| text(&c["color"])),
        badge: text(&c["badge_icon"]),
        badge_color: text(&c["badge_color"]),
        url: if tap.as_deref() == Some("url") {
            url
        } else {
            None
        },
        tap,
        ..HomeCard::default()
    }
}

/// What mushroom gives its templates: `entity` and `config.entity`.
fn variables(entity: Option<&str>) -> Value {
    json!({ "entity": entity, "config": { "entity": entity } })
}

/// Moves the template fields out of every template card (they read `None`
/// until rendered); gives what to render (once per key) and where each
/// result goes.
pub fn extract(views: &mut [HomeBoardView]) -> (Vec<Template>, Vec<Fill>) {
    let mut templates: Vec<Template> = Vec::new();
    let mut fills = Vec::new();
    for (v, view) in views.iter_mut().enumerate() {
        for (s, section) in view.sections.iter_mut().enumerate() {
            for (i, card) in section.cards.iter_mut().enumerate() {
                if card.kind != "template" {
                    continue;
                }
                let entity = card.entity.clone();
                for f in FIELDS {
                    let field = slot(card, f);
                    let Some(t) = field.take_if(|t| is_template(t)) else {
                        continue;
                    };
                    let key = format!("{}\u{1f}{t}", entity.as_deref().unwrap_or(""));
                    if !templates.iter().any(|x| x.key == key) {
                        templates.push(Template {
                            key: key.clone(),
                            template: t,
                            variables: variables(entity.as_deref()),
                        });
                    }
                    fills.push(Fill {
                        at: (v, s, i),
                        field: f,
                        key,
                    });
                }
            }
        }
    }
    (templates, fills)
}

/// Puts the rendered results in (a key not rendered yet: the field stays
/// empty).
pub fn apply(dash: &mut HomeDashboard, fills: &[Fill], rendered: &HashMap<String, String>) {
    for f in fills {
        let (v, s, i) = f.at;
        let Some(card) = dash
            .views
            .get_mut(v)
            .and_then(|v| v.sections.get_mut(s))
            .and_then(|s| s.cards.get_mut(i))
        else {
            continue;
        };
        *slot(card, f.field) = rendered
            .get(&f.key)
            .map(|r| r.trim().to_string())
            .filter(|r| !r.is_empty());
    }
}

/// HA's rendered value as text (numbers and booleans too; null: none).
pub fn result_text(v: &Value) -> Option<String> {
    match v {
        Value::Null => None,
        Value::String(s) => Some(s.clone()),
        other => Some(other.to_string()),
    }
}
