//! One fake WebSocket connection: auth, then requests and pushes.

use std::collections::HashMap;

use async_tungstenite::WebSocketStream;
use async_tungstenite::tungstenite::Message;
use serde_json::{Map, Value, json};
use spectra_rt::stream::StreamExt;
use spectra_rt::sync::mpsc;

use super::http::Rewind;
use super::{FakeHa, Push, template};
use crate::provider::EntityState;

type Socket = WebSocketStream<Rewind>;

enum Sub {
    Event(String),
    Entities(Vec<String>),
    /// `render_template`: the template and its `entity` variable.
    Template(String, Option<String>),
}

async fn send(ws: &mut Socket, v: Value) -> bool {
    ws.send(Message::text(v.to_string())).await.is_ok()
}

async fn recv(ws: &mut Socket) -> Option<Value> {
    loop {
        match ws.next().await? {
            Ok(Message::Text(t)) => return serde_json::from_str(&t).ok(),
            Ok(Message::Close(_)) | Err(_) => return None,
            Ok(_) => {}
        }
    }
}

pub(super) async fn serve(mut ws: Socket, ha: FakeHa) {
    let version = ha.lock().version.clone();
    if !send(
        &mut ws,
        json!({ "type": "auth_required", "ha_version": version }),
    )
    .await
    {
        return;
    }
    let Some(auth) = recv(&mut ws).await else {
        return;
    };
    let token = auth["access_token"].as_str().unwrap_or_default();
    if auth["type"] != "auth" || !ha.lock().accepts(token) {
        let msg = json!({ "type": "auth_invalid", "message": "Invalid access token or password" });
        send(&mut ws, msg).await;
        let _ = ws.close(None).await;
        return;
    }
    if !send(&mut ws, json!({ "type": "auth_ok", "ha_version": version })).await {
        return;
    }
    let (tx, mut pushes) = mpsc::unbounded_channel();
    {
        let mut inner = ha.lock();
        inner.logins += 1;
        inner.conns.push(tx);
    }
    let mut subs: HashMap<u64, Sub> = HashMap::new();
    loop {
        let replies = spectra_rt::select! {
            msg = recv(&mut ws) => match msg {
                Some(msg) => request(&ha, &mut subs, msg),
                None => return,
            },
            push = pushes.recv() => match push {
                Some(Push::Close) | None => {
                    let _ = ws.close(None).await;
                    return;
                }
                Some(push) => pushed(&ha, &subs, push),
            },
        };
        for reply in replies {
            if !send(&mut ws, reply).await {
                return;
            }
        }
    }
}

fn ok(id: &Value, result: Value) -> Value {
    json!({ "id": id, "type": "result", "success": true, "result": result })
}

fn failed(id: &Value, code: &str, message: &str) -> Value {
    json!({ "id": id, "type": "result", "success": false,
            "error": { "code": code, "message": message } })
}

fn compact(s: &EntityState) -> Value {
    json!({ "s": s.state, "a": s.attributes, "c": "ctx", "lc": 1.0 })
}

fn request(ha: &FakeHa, subs: &mut HashMap<u64, Sub>, msg: Value) -> Vec<Value> {
    let id = &msg["id"];
    let mut inner = ha.lock();
    match msg["type"].as_str().unwrap_or_default() {
        "ping" if inner.no_pong => vec![],
        "ping" => vec![json!({ "id": id, "type": "pong" })],
        "config/area_registry/list" => vec![ok(id, json!(inner.registries.areas))],
        "config/device_registry/list" => vec![ok(id, json!(inner.registries.devices))],
        "config/entity_registry/list" => vec![ok(id, json!(inner.registries.entities))],
        "subscribe_events" => {
            let event = msg["event_type"].as_str().unwrap_or_default().to_string();
            subs.insert(id.as_u64().unwrap_or_default(), Sub::Event(event));
            vec![ok(id, Value::Null)]
        }
        "unsubscribe_events" => {
            let sub = msg["subscription"].as_u64().unwrap_or_default();
            inner.unsubscribed.push(sub);
            match subs.remove(&sub) {
                Some(_) => vec![ok(id, Value::Null)],
                None => vec![failed(id, "not_found", "Subscription not found.")],
            }
        }
        "subscribe_entities" => {
            let ids: Vec<String> =
                serde_json::from_value(msg["entity_ids"].clone()).unwrap_or_default();
            inner.watches.push(ids.clone());
            let added: Map<String, Value> = ids
                .iter()
                .filter_map(|e| inner.states.get(e).map(|s| (e.clone(), compact(s))))
                .collect();
            subs.insert(id.as_u64().unwrap_or_default(), Sub::Entities(ids));
            vec![
                ok(id, Value::Null),
                json!({ "id": id, "type": "event", "event": { "a": added } }),
            ]
        }
        "call_service" => {
            let mut call = msg.clone();
            call.as_object_mut().map(|o| o.remove("id"));
            inner.calls.push(call);
            match &inner.call_error {
                Some(e) => vec![failed(id, "home_assistant_error", e)],
                None => vec![ok(id, json!({ "context": { "id": "ctx" } }))],
            }
        }
        "render_template" => {
            let t = msg["template"].as_str().unwrap_or_default().to_string();
            let entity = msg["variables"]["entity"].as_str().map(str::to_string);
            inner.templates.push(t.clone());
            let first = template::render(&t, entity.as_deref(), &inner.states);
            subs.insert(id.as_u64().unwrap_or_default(), Sub::Template(t, entity));
            vec![
                ok(id, Value::Null),
                json!({ "id": id, "type": "event", "event": first }),
            ]
        }
        "lovelace/dashboards/list" => vec![ok(id, json!(inner.dashboards))],
        "get_panels" => vec![ok(id, inner.panels.clone())],
        "lovelace/config" => {
            let path = msg["url_path"].as_str().unwrap_or("lovelace");
            match inner.lovelace.get(path) {
                Some(c) => vec![ok(id, c.clone())],
                None => vec![failed(id, "config_not_found", "No config found.")],
            }
        }
        "auth/current_user" => vec![ok(
            id,
            json!({ "id": "u1", "name": inner.user, "is_owner": true }),
        )],
        "auth/long_lived_access_token" => {
            inner.long_lived.push(msg.clone());
            vec![ok(
                id,
                json!(format!(
                    "llat-{}",
                    msg["client_name"].as_str().unwrap_or_default()
                )),
            )]
        }
        _ => vec![failed(id, "unknown_command", "Unknown command.")],
    }
}

fn pushed(ha: &FakeHa, subs: &HashMap<u64, Sub>, push: Push) -> Vec<Value> {
    let mut out = Vec::new();
    for (sub, kind) in subs {
        let event = match (kind, &push) {
            (Sub::Event(e), Push::Event(fired)) if e == fired => {
                json!({ "event_type": e, "data": { "action": "update" }, "origin": "LOCAL" })
            }
            (Sub::Template(t, entity), Push::State { id, .. })
                if t.contains(id.as_str()) || entity.as_deref() == Some(id.as_str()) =>
            {
                template::render(t, entity.as_deref(), &ha.lock().states)
            }
            (Sub::Entities(ids), Push::State { id, old, new }) if ids.contains(id) => {
                state_diff(id, old.as_ref(), new.as_ref())
            }
            _ => continue,
        };
        out.push(json!({ "id": sub, "type": "event", "event": event }));
    }
    out
}

fn state_diff(id: &str, old: Option<&EntityState>, new: Option<&EntityState>) -> Value {
    match (old, new) {
        (_, None) => json!({ "r": [id] }),
        (None, Some(n)) => json!({ "a": { id: compact(n) } }),
        (Some(o), Some(n)) => {
            let changed: Map<String, Value> = n
                .attributes
                .iter()
                .filter(|(k, v)| o.attributes.get(*k) != Some(*v))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            let gone: Vec<&String> = o
                .attributes
                .keys()
                .filter(|k| !n.attributes.contains_key(*k))
                .collect();
            json!({ "c": { id: { "+": { "s": n.state, "a": changed, "lu": 2.0 }, "-": { "a": gone } } } })
        }
    }
}
