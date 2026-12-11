//! Every audio device's profile, its nodes' routes, and the default input and output, as
//! PipeWire has them (spec/ui/engine.md «Devices»): a device's `Profile` and `EnumProfile`, its
//! `Route` and `EnumRoute` params, its nodes by `device.id`, and the `default` metadata.

use super::{Graph, Object, Objects, name_parts};
use serde_json::Value;

/// A choice PipeWire offers: a profile or a route, by its index, as it names it.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub index: u32,
    /// As PipeWire names it for itself: a profile `off` takes a device's nodes away.
    pub name: String,
    pub description: String,
    /// PipeWire says it is not available (`available` no); `yes` and `unknown` are as any.
    pub not_available: bool,
}

/// Which way sound goes through a node, as the card's columns stand (P-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    In,
    Out,
}

/// One of a device's nodes: its route, the routes it may have, whether it is the default.
#[derive(Clone, Debug, PartialEq)]
pub struct DeviceNode {
    pub id: u32,
    /// `node.name`, as the `default` metadata names it.
    pub name: String,
    /// Its name as its block says it (UI-ENGINE-BLOCK-03): said in its route's place where it
    /// has none (UI-ENGINE-DEVICES-02).
    pub block: String,
    pub way: Way,
    /// The node's place on its device (`card.profile.device`): which `Route` is its.
    pub device_index: Option<u32>,
    /// Its route now, as the device's `Route` for it says.
    pub route: Option<Choice>,
    /// Every route it may have in the device's profile now (`EnumRoute`).
    pub routes: Vec<Choice>,
    pub default: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub id: u32,
    /// `device.description`, as the inspector names a device (UI-ENGINE-INSPECT-01).
    pub name: String,
    /// What tells it from another of its name (UI-ENGINE-DEVICES-02): its `device.nick`, or
    /// its `device.name`; None where no other has its name.
    pub told: Option<String>,
    /// `device.name`, which a device keeps from run to run.
    pub device_name: String,
    pub profile: Option<Choice>,
    pub profiles: Vec<Choice>,
    /// Every route it offers in any of its profiles (`EnumRoute`), as wide as a route's column
    /// must be (UI-ENGINE-DEVICES-03).
    pub offered: Vec<Choice>,
    pub nodes: Vec<DeviceNode>,
}

impl Device {
    /// Its name as Devices says it: where another has that name too, what tells it apart after
    /// « · » (UI-ENGINE-DEVICES-02, UI-MESSAGES-TEXT-15).
    pub fn shown(&self) -> String {
        match &self.told {
            Some(t) => format!("{} · {t}", self.name),
            None => self.name.clone(),
        }
    }

    /// Its profile is off: its nodes are gone (UI-ENGINE-DEVICES-02).
    pub fn off(&self) -> bool {
        self.profile.as_ref().is_some_and(|p| p.name == "off")
    }
}

/// Every device whose `media.class` is `Audio/Device`, in natural order of their names, then of
/// their `device.name` (UI-ENGINE-DEVICES-01); `graph` names the nodes as their blocks do.
pub fn devices(objects: &Objects, graph: &Graph) -> Vec<Device> {
    let (sink, source) = defaults(objects);
    let mut list: Vec<Device> = objects
        .of(super::Kind::Device)
        .filter(|d| d.prop("media.class").as_deref() == Some("Audio/Device"))
        .map(|d| device(objects, graph, d, sink.as_deref(), source.as_deref()))
        .collect();
    list.sort_by(|a, b| {
        (name_parts(&a.name), &a.device_name).cmp(&(name_parts(&b.name), &b.device_name))
    });
    tell_apart(&mut list);
    list
}

fn device(
    objects: &Objects,
    graph: &Graph,
    d: &Object,
    sink: Option<&str>,
    source: Option<&str>,
) -> Device {
    let profile = d.first_param("Profile").and_then(choice);
    let routes: Vec<&Value> = param(d, "Route");
    let enum_routes: Vec<&Value> = param(d, "EnumRoute");
    let mut nodes: Vec<DeviceNode> = objects
        .of(super::Kind::Node)
        .filter(|n| n.prop_u32("device.id") == Some(d.id))
        .filter_map(|n| {
            let class = n.prop("media.class")?;
            // a sink or a source, as a default can be; not one of WirePlumber's internal ones
            // (`Audio/Source/Internal`, behind a headset's loopback)
            let way = match class.as_str() {
                "Audio/Sink" => Way::Out,
                "Audio/Source" => Way::In,
                _ => return None,
            };
            let name = n.prop("node.name").unwrap_or_default();
            let device_index = n.prop_u32("card.profile.device");
            // its route: the device's `Route` whose `device` is the node's place on it
            let route = routes
                .iter()
                .find(|r| {
                    device_index.is_some() && r["device"].as_u64() == device_index.map(u64::from)
                })
                .and_then(|r| choice(r));
            let routes = enum_routes
                .iter()
                .filter(|r| {
                    let has = |key: &str, i: Option<u32>| {
                        i.is_some_and(|i| {
                            r[key]
                                .as_array()
                                .is_some_and(|a| a.iter().any(|v| v.as_u64() == Some(i.into())))
                        })
                    };
                    has("devices", device_index)
                        && (r["profiles"].is_null()
                            || has("profiles", profile.as_ref().map(|p| p.index)))
                })
                .filter_map(|r| choice(r))
                .collect();
            let default = match way {
                Way::Out => sink == Some(name.as_str()),
                Way::In => source == Some(name.as_str()),
            };
            Some(DeviceNode {
                id: n.id,
                name,
                block: graph.node_name(n.id),
                way,
                device_index,
                route,
                routes,
                default,
            })
        })
        .collect();
    nodes.sort_by_key(|n| (n.device_index, n.id));
    Device {
        id: d.id,
        // as the inspector names a device: its description, else what it is; where another
        // has that name too, its nick or device.name tells it apart (tell_apart)
        name: d
            .prop("device.description")
            .unwrap_or_else(|| d.type_name().to_string()),
        told: d.prop("device.nick"),
        device_name: d.prop("device.name").unwrap_or_default(),
        profile,
        profiles: param(d, "EnumProfile")
            .into_iter()
            .filter_map(choice)
            .collect(),
        offered: enum_routes.iter().filter_map(|r| choice(r)).collect(),
        nodes,
    }
}

/// A name another device has too: its nick after it, or where the nick repeats too, its
/// `device.name`; for the rest, nothing (UI-ENGINE-DEVICES-02).
fn tell_apart(list: &mut [Device]) {
    let names: Vec<String> = list.iter().map(|d| d.name.clone()).collect();
    let nicks: Vec<Option<String>> = list.iter().map(|d| d.told.clone()).collect();
    for (i, d) in list.iter_mut().enumerate() {
        let same: Vec<usize> = (0..names.len()).filter(|j| names[*j] == names[i]).collect();
        if same.len() < 2 {
            d.told = None;
            continue;
        }
        let nick = nicks[i].clone();
        let nick_alone = nick.is_some() && same.iter().filter(|j| nicks[**j] == nick).count() == 1;
        d.told = if nick_alone {
            nick
        } else {
            Some(d.device_name.clone())
        };
    }
}

fn param<'a>(o: &'a Object, name: &str) -> Vec<&'a Value> {
    o.info()["params"][name]
        .as_array()
        .map(|a| a.iter().collect())
        .unwrap_or_default()
}

fn choice(v: &Value) -> Option<Choice> {
    Some(Choice {
        index: u32::try_from(v["index"].as_u64()?).ok()?,
        name: v["name"].as_str().unwrap_or_default().to_string(),
        description: v["description"]
            .as_str()
            .or_else(|| v["name"].as_str())?
            .to_string(),
        not_available: v["available"].as_str() == Some("no"),
    })
}

/// The default sink's and source's `node.name`, as the `default` metadata says now
/// (UI-ENGINE-DEVICES-05).
pub fn defaults(objects: &Objects) -> (Option<String>, Option<String>) {
    let Some(m) = objects
        .of(super::Kind::Metadata)
        .find(|m| m.prop("metadata.name").as_deref() == Some("default"))
    else {
        return (None, None);
    };
    let value = |key: &str| {
        m.raw["metadata"]
            .as_array()?
            .iter()
            .rev()
            .find(|e| e["key"] == key)
            .and_then(|e| {
                match &e["value"] {
                    Value::Object(o) => o.get("name")?.as_str().map(str::to_string),
                    // as a string of JSON, as PipeWire sends it before it is read
                    Value::String(s) => serde_json::from_str::<Value>(s).ok()?["name"]
                        .as_str()
                        .map(str::to_string),
                    _ => None,
                }
            })
    };
    (value("default.audio.sink"), value("default.audio.source"))
}
