//! Every object PipeWire lists, kept as PipeWire gives it, in `pw-dump`'s form: an id, a type
//! and its info (fields, `props`, `params`). Nothing is renamed or dropped, so the inspector and
//! Under the hood can show it as it is (UI-ENGINE-INSPECT-02).

use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// What kind of object it is, from its type, `PipeWire:Interface:Node` and the like.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Core,
    Client,
    Device,
    Node,
    Port,
    Link,
    Metadata,
    Other(String),
}

impl Kind {
    fn from_type(t: &str) -> Kind {
        match t.rsplit(':').next().unwrap_or(t) {
            "Core" => Kind::Core,
            "Client" => Kind::Client,
            "Device" => Kind::Device,
            "Node" => Kind::Node,
            "Port" => Kind::Port,
            "Link" => Kind::Link,
            "Metadata" => Kind::Metadata,
            _ => Kind::Other(t.to_string()),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Object {
    pub id: u32,
    pub kind: Kind,
    /// The whole object as PipeWire gives it.
    pub raw: Value,
}

static NO_PROPS: std::sync::LazyLock<Map<String, Value>> = std::sync::LazyLock::new(Map::new);

impl Object {
    pub fn info(&self) -> &Value {
        &self.raw["info"]
    }

    /// Its properties: in its info, or, for a kind without one (metadata, a profiler), on
    /// the object itself, as `pw-dump` writes them.
    pub fn props(&self) -> &Map<String, Value> {
        self.info()["props"]
            .as_object()
            .or_else(|| self.raw["props"].as_object())
            .unwrap_or(&NO_PROPS)
    }

    /// A property as text. PipeWire gives properties as strings; `pw-dump` writes numbers and
    /// booleans as such: both are read. An empty string counts as not set.
    pub fn prop(&self, key: &str) -> Option<String> {
        match self.props().get(key)? {
            Value::String(s) if s.is_empty() => None,
            Value::String(s) => Some(s.clone()),
            Value::Null => None,
            other => Some(other.to_string()),
        }
    }

    pub fn prop_u32(&self, key: &str) -> Option<u32> {
        self.prop(key)?.parse().ok()
    }

    /// A property that is true: `true`, or `"true"`, or `"1"`.
    pub fn prop_true(&self, key: &str) -> bool {
        matches!(self.prop(key).as_deref(), Some("true") | Some("1"))
    }

    /// A field of the object's info, as text: `state`, `error`, `direction` and the like.
    pub fn field(&self, key: &str) -> Option<String> {
        match &self.info()[key] {
            Value::String(s) if !s.is_empty() => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        }
    }

    pub fn field_u32(&self, key: &str) -> Option<u32> {
        self.info()[key]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
    }

    /// The first value of a parameter, `EnumFormat` and the like, if PipeWire has given it.
    pub fn first_param(&self, name: &str) -> Option<&Value> {
        self.info()["params"][name].as_array()?.first()
    }
}

/// All the objects, by id.
#[derive(Clone, Debug, Default)]
pub struct Objects {
    by_id: BTreeMap<u32, Object>,
}

impl Objects {
    /// From `pw-dump`'s output: an array of objects.
    pub fn from_dump(json: &str) -> Result<Objects, serde_json::Error> {
        let all: Vec<Value> = serde_json::from_str(json)?;
        let mut objects = Objects::default();
        for raw in all {
            objects.put(raw);
        }
        Ok(objects)
    }

    /// Adds an object, or replaces the one with its id. One without an id or a type is skipped:
    /// `pw-dump` gives none such, and nothing could be done with it.
    pub fn put(&mut self, raw: Value) {
        let (Some(id), Some(t)) = (raw["id"].as_u64(), raw["type"].as_str()) else {
            return;
        };
        let Ok(id) = u32::try_from(id) else { return };
        let kind = Kind::from_type(t);
        self.by_id.insert(id, Object { id, kind, raw });
    }

    pub fn remove(&mut self, id: u32) {
        self.by_id.remove(&id);
    }

    pub fn get(&self, id: u32) -> Option<&Object> {
        self.by_id.get(&id)
    }

    pub fn all(&self) -> impl Iterator<Item = &Object> {
        self.by_id.values()
    }

    pub fn of(&self, kind: Kind) -> impl Iterator<Item = &Object> {
        self.by_id.values().filter(move |o| o.kind == kind)
    }
}
