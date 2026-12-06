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
    Profiler,
    Other(String),
}

/// The last part of an object's type: `PipeWire:Interface:Node` is `Node`.
pub fn short_type(t: &str) -> &str {
    t.rsplit(':').next().unwrap_or(t)
}

impl Kind {
    fn from_type(t: &str) -> Kind {
        match short_type(t) {
            "Core" => Kind::Core,
            "Client" => Kind::Client,
            "Device" => Kind::Device,
            "Node" => Kind::Node,
            "Port" => Kind::Port,
            "Link" => Kind::Link,
            "Metadata" => Kind::Metadata,
            "Profiler" => Kind::Profiler,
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

impl Object {
    /// Its type's last part: `Node`, `Client`, `Profiler`…
    pub fn type_name(&self) -> &str {
        short_type(self.raw["type"].as_str().unwrap_or(""))
    }

    /// An object from what PipeWire gives; None without an id or a type.
    pub fn from_raw(raw: Value) -> Option<Object> {
        let id = u32::try_from(raw["id"].as_u64()?).ok()?;
        let kind = Kind::from_type(raw["type"].as_str()?);
        Some(Object { id, kind, raw })
    }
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

    /// The name PipeWire gives it for its kind (UI-ENGINE-UTH-03): a node's `node.name`, a
    /// port's `port.name`, a client's `application.name` and so on; None for a link, and for a
    /// kind that has none.
    pub fn listed_name(&self) -> Option<String> {
        let key = match self.type_name() {
            "Node" => "node.name",
            "Port" => "port.name",
            "Module" => "module.name",
            "Factory" => "factory.name",
            "Client" => "application.name",
            "Metadata" => "metadata.name",
            "Device" => "device.name",
            "Core" => "core.name",
            _ => return None,
        };
        self.prop(key)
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
        if let Some(object) = Object::from_raw(raw) {
            self.by_id.insert(object.id, object);
        }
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
