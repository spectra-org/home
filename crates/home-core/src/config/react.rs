//! A `[react]` action, one line each:
//!
//! - `"restore"` (only `off`): back to the snapshot taken when the mode
//!   started (HA `scene.create` of what `on` touches).
//! - `"scene.office_dim"` / `"script.x"`: turn that scene or script on.
//! - `"<domain>.<service> [targets] [key=value …] [option]"`: a target is
//!   an entity id (`light.on_air`) or `area:<id>`; values are numbers,
//!   `true`/`false`, comma lists of numbers (`rgb_color=255,0,0`) or text
//!   (`"two words"` in double quotes); `color=` means HA's `color_name`.
//!   `select.select_option` (and `input_select.`) takes the option as a
//!   plain word: `select.select_option select.lumehub_scene Gaming`.

use serde_json::{Map, Value};

use super::validate::valid_entity_id;

#[derive(Clone, Debug, PartialEq)]
pub struct ReactCall {
    pub domain: String,
    pub service: String,
    pub entities: Vec<String>,
    pub areas: Vec<String>,
    pub data: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ReactAction {
    Restore,
    Call(ReactCall),
}

fn word(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Splits on spaces, keeping `"quoted text"` (also in `key="a b"`) whole.
fn tokens(s: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut any = false;
    for c in s.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            c if c.is_whitespace() && !quoted => {
                if any {
                    out.push(std::mem::take(&mut cur));
                    any = false;
                }
            }
            c => {
                cur.push(c);
                any = true;
            }
        }
    }
    if quoted {
        return Err("a \" is not closed".into());
    }
    if any {
        out.push(cur);
    }
    Ok(out)
}

fn value(v: &str) -> Value {
    if v == "true" || v == "false" {
        return Value::Bool(v == "true");
    }
    if let Ok(i) = v.parse::<i64>() {
        return i.into();
    }
    if let Ok(f) = v.parse::<f64>()
        && f.is_finite()
    {
        return f.into();
    }
    if v.contains(',') {
        let parts: Option<Vec<Value>> = v
            .split(',')
            .map(|p| p.trim().parse::<i64>().ok().map(Value::from))
            .collect();
        if let Some(p) = parts {
            return Value::Array(p);
        }
    }
    Value::String(v.into())
}

pub fn parse(s: &str) -> Result<ReactAction, String> {
    let t = tokens(s)?;
    let Some(first) = t.first() else {
        return Err("empty".into());
    };
    if first == "restore" {
        return if t.len() == 1 {
            Ok(ReactAction::Restore)
        } else {
            Err("\"restore\" takes nothing after it".into())
        };
    }
    let Some((domain, rest)) = first.split_once('.') else {
        return Err(format!("{first:?}: expected domain.service or a scene"));
    };
    if !word(domain) || !word(rest) {
        return Err(format!("{first:?}: expected domain.service or a scene"));
    }
    // A scene or script alone: turn it on.
    if t.len() == 1 && (domain == "scene" || domain == "script") {
        return Ok(ReactAction::Call(ReactCall {
            domain: domain.into(),
            service: "turn_on".into(),
            entities: vec![first.clone()],
            areas: Vec::new(),
            data: Map::new(),
        }));
    }
    let mut call = ReactCall {
        domain: domain.into(),
        service: rest.into(),
        entities: Vec::new(),
        areas: Vec::new(),
        data: Map::new(),
    };
    let takes_option = rest == "select_option";
    for tok in &t[1..] {
        if let Some(a) = tok.strip_prefix("area:") {
            if !word(a) {
                return Err(format!(
                    "{tok:?}: an area id is lower-case letters, digits and _"
                ));
            }
            call.areas.push(a.into());
        } else if let Some((k, v)) = tok.split_once('=') {
            if !word(k) {
                return Err(format!("{tok:?}: bad key"));
            }
            let k = if k == "color" { "color_name" } else { k };
            call.data.insert(k.into(), value(v));
        } else if valid_entity_id(tok) {
            call.entities.push(tok.clone());
        } else if takes_option && !call.data.contains_key("option") {
            call.data
                .insert("option".into(), Value::String(tok.clone()));
        } else {
            return Err(format!("{tok:?}: not an entity id, area:<id> or key=value"));
        }
    }
    if takes_option && !call.data.contains_key("option") {
        return Err("select_option needs an option".into());
    }
    Ok(ReactAction::Call(call))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn call(s: &str) -> ReactCall {
        match parse(s).unwrap() {
            ReactAction::Call(c) => c,
            ReactAction::Restore => panic!("restore"),
        }
    }

    #[test]
    fn sketch_lines_parse() {
        let c = call("light.turn_on light.on_air color=red");
        assert_eq!(
            (c.domain.as_str(), c.service.as_str()),
            ("light", "turn_on")
        );
        assert_eq!(c.entities, ["light.on_air"]);
        assert_eq!(c.data["color_name"], json!("red"));
        let c = call("light.turn_on area:office brightness_pct=10");
        assert_eq!(c.areas, ["office"]);
        assert_eq!(c.data["brightness_pct"], json!(10));
        let c = call("select.select_option select.lumehub_scene Gaming");
        assert_eq!(c.entities, ["select.lumehub_scene"]);
        assert_eq!(c.data["option"], json!("Gaming"));
        let c = call("select.select_option select.lumehub_scene \"Evening glow\"");
        assert_eq!(c.data["option"], json!("Evening glow"));
        let c = call("scene.office_dim");
        assert_eq!(
            (c.domain.as_str(), c.service.as_str()),
            ("scene", "turn_on")
        );
        assert_eq!(c.entities, ["scene.office_dim"]);
        let c = call("light.turn_on light.a rgb_color=255,0,0 transition=1.5 flash=false");
        assert_eq!(c.data["rgb_color"], json!([255, 0, 0]));
        assert_eq!(c.data["transition"], json!(1.5));
        assert_eq!(c.data["flash"], json!(false));
        assert_eq!(parse(" restore ").unwrap(), ReactAction::Restore);
    }

    #[test]
    fn bad_lines_say_why() {
        assert!(parse("").is_err());
        assert!(parse("restore now").is_err());
        assert!(parse("light").unwrap_err().contains("domain.service"));
        assert!(
            parse("light.turn_on Office")
                .unwrap_err()
                .contains("Office")
        );
        assert!(
            parse("select.select_option select.x")
                .unwrap_err()
                .contains("option")
        );
        assert!(parse("light.turn_on \"x").unwrap_err().contains("closed"));
        assert!(parse("light.turn_on area:Office").is_err());
    }
}
