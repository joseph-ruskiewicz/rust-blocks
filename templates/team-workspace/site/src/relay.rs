//! Bounded, in-memory demo rooms. The invitation token is the only access check.
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashMap},
    sync::{LazyLock, Mutex},
    time::Instant,
};
use topcoat::{
    Result,
    context::Cx,
    router::{content::Json, route},
};

struct Session {
    touched: Instant,
    events: BTreeMap<String, Value>,
    peers: HashMap<String, (Instant, Value)>,
}
type Rooms = HashMap<String, Session>;
static ROOMS: LazyLock<Mutex<Rooms>> = LazyLock::new(Mutex::default);
fn token(s: &str) -> bool {
    s.len() == 36 && s.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-')
}
fn short(v: &Value, limit: usize) -> bool {
    v.as_str()
        .is_some_and(|s| !s.trim().is_empty() && s.len() <= limit)
}
fn valid(e: &Value) -> bool {
    token(e["id"].as_str().unwrap_or(""))
        && short(&e["author"], 100)
        && short(&e["anchor"], 100)
        && e["time"]
            .as_u64()
            .is_some_and(|t| t < 8_640_000_000_000_000)
        && match e["kind"].as_str() {
            Some("post") => {
                short(&e["text"], 8000) && e["parent"].as_str().is_some_and(|p| p.len() <= 100)
            }
            Some("resolve") => e["value"].is_boolean(),
            Some("react") => e["value"].is_boolean() && short(&e["target"], 100),
            Some("move" | "create") => {
                short(&e["title"], 400)
                    && e["lane"].as_u64().is_some_and(|i| i < 3)
                    && short(&e["tag"], 96)
                    && short(&e["owner"], 128)
            }
            _ => false,
        }
}
fn exchange(rooms: &mut Rooms, request: Value, now: Instant) -> Value {
    let (Some(key), Some(id), Some(batch), Some(known)) = (
        request["room"].as_str(),
        request["peer"]["id"].as_str(),
        request["send"].as_array(),
        request["known"].as_array(),
    ) else {
        return json!({"error":"Invalid request"});
    };
    let peer = &request["peer"];
    if !token(key)
        || !token(id)
        || !short(&peer["name"], 100)
        || peer.to_string().len() > 600
        || known.len() > 200
        || batch.len() > 10
        || batch
            .iter()
            .any(|v| !valid(v) || v.to_string().len() > 14000)
    {
        return json!({"error":"Invalid room update"});
    }
    rooms.retain(|_, s| now.duration_since(s.touched).as_secs() < 1200);
    if rooms.len() >= 64 && !rooms.contains_key(key) {
        return json!({"error":"All demo rooms are in use"});
    }
    let room = rooms.entry(key.to_owned()).or_insert_with(|| Session {
        touched: now,
        events: BTreeMap::new(),
        peers: HashMap::new(),
    });
    room.touched = now;
    room.peers
        .retain(|_, (t, _)| now.duration_since(*t).as_secs() < 10);
    if peer["online"] == true {
        if room.peers.len() >= 12 && !room.peers.contains_key(id) {
            return json!({"error":"Room full"});
        }
        room.peers.insert(id.to_owned(), (now, peer.clone()));
    } else {
        room.peers.remove(id);
    }
    for op in batch {
        let key = op["id"].as_str().unwrap();
        if room.events.len() >= 200 && !room.events.contains_key(key) {
            return json!({"error":"Room limit reached. Further edits are local."});
        }
        room.events
            .entry(key.to_owned())
            .or_insert_with(|| op.clone());
    }
    let changes = room
        .events
        .iter()
        .filter(|(k, _)| !known.iter().any(|x| x.as_str() == Some(k.as_str())))
        .map(|(_, v)| v)
        .collect::<Vec<_>>();
    let peers = room.peers.values().map(|(_, v)| v).collect::<Vec<_>>();
    json!({"known":room.events.keys().collect::<Vec<_>>(),"events":changes,"peers":peers})
}
#[route(POST "./sync")]
async fn sync(cx: &Cx, Json(body): Json<Value>) -> Result<Json<Value>> {
    let mut rooms = ROOMS.lock().unwrap_or_else(|e| e.into_inner());
    Ok(Json(exchange(&mut rooms, body, Instant::now())))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isolation_dedup_and_expiry() {
        let mut rooms = Rooms::new();
        let now = Instant::now();
        let id = "a".repeat(36);
        let mut q = json!({"room":id,"peer":{"id":id,"name":"Sam","online":true},"known":[],"send":[{"id":id,"author":"Sam","kind":"post","text":"Hello","parent":"","time":1,"anchor":"t"}]});
        for _ in 0..2 {
            assert_eq!(
                exchange(&mut rooms, q.clone(), now)["events"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            )
        }
        q["send"] = json!([]);
        q["room"] = json!("b".repeat(36));
        assert_eq!(exchange(&mut rooms, q.clone(), now)["events"], json!([]));
        q["room"] = json!(id);
        assert_eq!(
            exchange(&mut rooms, q, now + std::time::Duration::from_secs(1201))["events"],
            json!([])
        );
    }
    #[test]
    fn reject_invalid() {
        assert!(exchange(&mut Rooms::new(), Value::Null, Instant::now())["error"].is_string());
        assert!(!valid(&json!({"kind":"post"})))
    }
}
