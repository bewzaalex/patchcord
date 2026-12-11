//! What PipeWire reports, as it comes, for Under the hood's EVENTS (UI-ENGINE-UTH-05): an object
//! added, changed or removed, when, and for a change the fields that changed with their new
//! values. An object's first info and the first of each of its parameters are part of its
//! coming, not changes of it. What Patchcord corrects on reading PipeWire again, which PipeWire
//! changed without telling, is listed too (INTEGRATION-PIPEWIRE-READ-02).

use crate::model::Object;
use serde_json::Value;
use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventKind {
    Added,
    Changed,
    Removed,
    Corrected,
}

impl EventKind {
    pub fn word(&self) -> &'static str {
        match self {
            EventKind::Added => "added",
            EventKind::Changed => "changed",
            EventKind::Removed => "removed",
            EventKind::Corrected => "corrected",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    /// The local time it came, `12:03:41.120`.
    pub time: String,
    pub kind: EventKind,
    /// Its object's type, the last part: `Node`.
    pub type_name: String,
    pub id: u32,
    pub what: String,
}

/// The local time now, to the millisecond.
pub fn clock() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs() as libc::time_t;
    // SAFETY: an all-zero `tm` is a valid one; localtime_r writes only into it, which lives
    // here, and returns null where it can't
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&secs, &mut tm) }.is_null() {
        return "--:--:--.---".into();
    }
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec,
        now.subsec_millis()
    )
}

fn short_type(raw: &Value) -> String {
    crate::model::short_type(raw["type"].as_str().unwrap_or("")).to_string()
}

/// A value as a line shows it: a string as it is, anything else as JSON.
fn shown(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// An object PipeWire lists now: named as OBJECTS names it; a link by its two ends,
/// `140:141 → 61:62`.
pub fn added(raw: &Value) -> Event {
    let what = match Object::from_raw(raw.clone()) {
        Some(o) if short_type(raw) == "Link" => {
            let end = |node: &str, port: &str| {
                format!(
                    "{}:{}",
                    o.prop(node).unwrap_or_default(),
                    o.prop(port).unwrap_or_default()
                )
            };
            format!(
                "{} → {}",
                end("link.output.node", "link.output.port"),
                end("link.input.node", "link.input.port")
            )
        }
        Some(o) => o.listed_name().unwrap_or_default(),
        None => String::new(),
    };
    Event {
        time: clock(),
        kind: EventKind::Added,
        type_name: short_type(raw),
        id: raw["id"].as_u64().unwrap_or(0) as u32,
        what,
    }
}

pub fn removed(raw: &Value) -> Event {
    Event {
        time: clock(),
        kind: EventKind::Removed,
        type_name: short_type(raw),
        id: raw["id"].as_u64().unwrap_or(0) as u32,
        what: String::new(),
    }
}

/// What changed between two states of an object, `field → value` each: its info's fields, its
/// properties one by one, its parameters one by one (only those in `params`, when given), a
/// metadata's entries one by one. The change mask itself is left out: it names what changed.
pub fn changes(before: &Value, after: &Value, params: Option<&BTreeSet<String>>) -> Vec<String> {
    let mut found = Vec::new();
    let (bi, ai) = (&before["info"], &after["info"]);
    match params {
        Some(names) => fields(
            &bi["params"],
            &ai["params"],
            &|k| names.contains(k),
            &mut found,
        ),
        None => {
            let info_field = |k: &str| !matches!(k, "change-mask" | "props" | "params");
            fields(bi, ai, &info_field, &mut found);
            fields(&bi["props"], &ai["props"], &|_| true, &mut found);
            fields(&before["props"], &after["props"], &|_| true, &mut found);
            entries(before, after, &mut found);
        }
    }
    found
}

/// The keys of an object that changed, or went.
fn fields(old: &Value, new: &Value, keep: &dyn Fn(&str) -> bool, found: &mut Vec<String>) {
    if let Value::Object(new) = new {
        for (k, v) in new {
            if keep(k) && old.get(k).unwrap_or(&Value::Null) != v {
                found.push(format!("{k} → {}", shown(v)));
            }
        }
    }
    if let Value::Object(old) = old {
        for k in old.keys() {
            if keep(k) && new.get(k).is_none() {
                found.push(format!("{k} → null"));
            }
        }
    }
}

/// A metadata's entries that changed, or went, by subject and key.
fn entries(before: &Value, after: &Value, found: &mut Vec<String>) {
    let list = |v: &Value| -> Vec<(String, Value)> {
        v["metadata"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|e| {
                let subject = e["subject"].as_u64().unwrap_or(0);
                let key = shown(&e["key"]);
                let key = if subject == 0 {
                    key
                } else {
                    format!("{subject} {key}")
                };
                (key, e["value"].clone())
            })
            .collect()
    };
    let (old, new) = (list(before), list(after));
    for (k, v) in &new {
        if !old.iter().any(|(ok, ov)| ok == k && ov == v) {
            found.push(format!("{k} → {}", shown(v)));
        }
    }
    for (k, _) in &old {
        if !new.iter().any(|(nk, _)| nk == k) {
            found.push(format!("{k} → null"));
        }
    }
}

/// A change, when there was one.
pub fn changed(before: &Value, after: &Value, params: Option<&BTreeSet<String>>) -> Option<Event> {
    let found = changes(before, after, params);
    (!found.is_empty()).then(|| Event {
        time: clock(),
        kind: EventKind::Changed,
        type_name: short_type(after),
        id: after["id"].as_u64().unwrap_or(0) as u32,
        what: found.join(", "),
    })
}

/// What reading an object again found different from what PipeWire had told, when it did
/// (INTEGRATION-PIPEWIRE-READ-02).
pub fn corrected(before: &Value, after: &Value) -> Option<Event> {
    changed(before, after, None).map(|e| Event {
        kind: EventKind::Corrected,
        ..e
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_change_says_the_fields_and_their_new_values() {
        let before = json!({ "id": 66, "type": "PipeWire:Interface:Node",
            "info": { "change-mask": ["props"], "state": "running", "error": null, "props": { "a": 1 } } });
        let after = json!({ "id": 66, "type": "PipeWire:Interface:Node",
            "info": { "change-mask": ["state"], "state": "error", "error": "busy", "props": { "a": 1, "b": 2 } } });
        assert_eq!(
            changes(&before, &after, None),
            ["state → error", "error → busy", "b → 2"]
        );
        assert!(
            changed(&before, &before, None).is_none(),
            "nothing changed, nothing said"
        );
    }

    #[test]
    fn a_link_added_by_its_ends() {
        let link = json!({ "id": 143, "type": "PipeWire:Interface:Link", "info": { "props": {
            "link.output.node": 140, "link.output.port": 141, "link.input.node": 61, "link.input.port": 62 } } });
        assert_eq!(added(&link).what, "140:141 → 61:62");
        let node = json!({ "id": 140, "type": "PipeWire:Interface:Node", "info": { "props": { "node.name": "Spotify" } } });
        assert_eq!(added(&node).what, "Spotify");
    }

    #[test]
    fn the_time_is_a_clock() {
        let t = clock();
        assert_eq!(t.len(), 12, "{t}");
        assert_eq!(&t[2..3], ":");
        assert_eq!(&t[8..9], ".");
    }
}
