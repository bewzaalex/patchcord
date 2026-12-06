//! The graph as Patchcord sees it: nodes with their origin and name, ports with their media
//! type, links; and what ties nodes together (`spec/model/graph.md`).

use super::objects::{Kind, Object, Objects};
use std::collections::{BTreeMap, BTreeSet};

/// Where a node comes from (MODEL-GRAPH-ORIGIN-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Origin {
    Patchcord,
    Internal,
    Hardware,
    Network,
    Virtual,
    Program,
    Unknown,
}

/// What a port or a link carries (MODEL-GRAPH-KIND-01, 02).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Media {
    Audio,
    Midi,
    Video,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Input,
    Output,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub id: u32,
    pub origin: Origin,
    /// None: it has no name, and is known by its id (MODEL-GRAPH-NAME-01, 03).
    pub name: Option<String>,
    /// What it carries, shown below its name (MODEL-GRAPH-NAME-02).
    pub carries: Option<String>,
    /// `media.class`, as PipeWire spells it.
    pub class: Option<String>,
    /// Its device (MODEL-GRAPH-REL-01).
    pub device: Option<u32>,
    /// Its group, `node.link-group` (MODEL-GRAPH-REL-02).
    pub group: Option<String>,
    /// The client that made it, when that client is a program (MODEL-GRAPH-REL-03).
    pub program: Option<u32>,
    /// `running`, `idle`, `suspended`, `creating`, `error`; None until PipeWire says.
    pub state: Option<String>,
    /// PipeWire's reason, when it is in error.
    pub error: Option<String>,
    /// `node.driver-id`: the driver that runs it.
    pub driver: Option<u32>,
    pub inputs: Vec<u32>,
    pub outputs: Vec<u32>,
}

#[derive(Clone, Debug)]
pub struct Port {
    pub id: u32,
    pub node: u32,
    pub direction: Direction,
    /// `port.name`, as PipeWire spells it (MODEL-GRAPH-NAME-04).
    pub name: String,
    /// `audio.channel`: `FL`, `MONO`, `AUX0`, …
    pub channel: Option<String>,
    pub media: Media,
    /// `port.passive`
    pub passive: bool,
}

#[derive(Clone, Debug)]
pub struct Link {
    pub id: u32,
    pub output_node: u32,
    pub output_port: u32,
    pub input_node: u32,
    pub input_port: u32,
    /// `active`, `paused`, `init`, `negotiating`, `allocating`, `unlinked`, `error`.
    pub state: Option<String>,
    pub error: Option<String>,
    /// `link.passive`, or a passive port at either end.
    pub passive: bool,
    /// Its output port's (MODEL-GRAPH-KIND-02).
    pub media: Media,
}

#[derive(Clone, Debug, Default)]
pub struct Graph {
    pub nodes: BTreeMap<u32, Node>,
    pub ports: BTreeMap<u32, Port>,
    pub links: BTreeMap<u32, Link>,
}

/// A client that is PipeWire's own or WirePlumber (MODEL-GRAPH-ORIGIN-02).
fn is_system(client: &Object) -> bool {
    client.prop("application.process.binary").as_deref() == Some("pipewire")
        || client.prop_true("wireplumber.daemon")
}

/// Where a node comes from: the first rule that holds (MODEL-GRAPH-ORIGIN-01). `own_client`
/// is Patchcord's own client, whose nodes are Patchcord's.
fn origin(node: &Object, client: Option<&Object>, own_client: Option<u32>) -> Origin {
    let class = node.prop("media.class").unwrap_or_default();
    let factory = node.prop("factory.name").unwrap_or_default();
    let made_by_system = client.is_some_and(is_system);
    if own_client.is_some() && node.prop_u32("client.id") == own_client {
        Origin::Patchcord
    } else if class.ends_with("/Internal") {
        Origin::Internal
    } else if node.prop("device.id").is_some()
        || factory.starts_with("api.")
        || class == "Midi/Bridge"
    {
        Origin::Hardware
    } else if node.prop_true("node.network") {
        Origin::Network
    } else if factory == "support.null-audio-sink"
        || (!class.is_empty() && !class.starts_with("Stream/"))
        || made_by_system
    {
        Origin::Virtual
    } else if client.is_some() {
        Origin::Program
    } else {
        Origin::Unknown
    }
}

/// A node's name by its origin (MODEL-GRAPH-NAME-01).
fn name(node: &Object, origin: Origin, client: Option<&Object>) -> Option<String> {
    let from_client = |key: &str| client.and_then(|c| c.prop(key));
    match origin {
        Origin::Hardware => node
            .prop("node.description")
            .or_else(|| node.prop("node.nick"))
            .or_else(|| node.prop("node.name")),
        Origin::Program => node
            .prop("application.name")
            .or_else(|| from_client("application.name"))
            .or_else(|| from_client("application.process.binary"))
            .or_else(|| node.prop("node.name")),
        _ => node
            .prop("node.description")
            .or_else(|| node.prop("node.name")),
    }
}

/// What a node carries: the first of its description and media name that differs from its
/// name (MODEL-GRAPH-NAME-02).
fn carries(node: &Object, name: Option<&str>) -> Option<String> {
    ["node.description", "media.name"]
        .into_iter()
        .filter_map(|key| node.prop(key))
        .find(|s| Some(s.as_str()) != name)
}

/// A port's media type, from its `EnumFormat` (MODEL-GRAPH-KIND-01).
fn media(port: &Object) -> Media {
    let Some(format) = port.first_param("EnumFormat") else {
        return Media::Unknown;
    };
    match (
        format["mediaType"].as_str(),
        format["mediaSubtype"].as_str(),
    ) {
        (Some("audio"), _) => Media::Audio,
        (Some("video"), _) => Media::Video,
        (Some("application"), Some("control")) => Media::Midi,
        _ => Media::Unknown,
    }
}

impl Node {
    /// Whether it has ports on both sides, inputs and outputs (UI-ENGINE-PORT-04).
    pub fn both_sides(&self) -> bool {
        !self.inputs.is_empty() && !self.outputs.is_empty()
    }
}

impl Graph {
    /// A node's name as its block shows it: its name, or its id (UI-ENGINE-BLOCK-03, 05).
    pub fn node_name(&self, node: u32) -> String {
        self.nodes
            .get(&node)
            .and_then(|n| n.name.clone())
            .unwrap_or_else(|| node.to_string())
    }

    /// A port's name; nothing for a port not in the graph.
    pub fn port_name(&self, port: u32) -> String {
        self.ports
            .get(&port)
            .map(|p| p.name.clone())
            .unwrap_or_default()
    }

    /// The graph from all of PipeWire's objects. `own_client`: Patchcord's own client, if it
    /// is connected.
    pub fn from_objects(objects: &Objects, own_client: Option<u32>) -> Graph {
        let mut graph = Graph::default();
        for o in objects.of(Kind::Node) {
            let client = o
                .prop_u32("client.id")
                .and_then(|c| objects.get(c))
                .filter(|c| c.kind == Kind::Client);
            let origin = origin(o, client, own_client);
            let name = name(o, origin, client);
            let carries = carries(o, name.as_deref());
            graph.nodes.insert(
                o.id,
                Node {
                    id: o.id,
                    origin,
                    carries,
                    name,
                    class: o.prop("media.class"),
                    device: o.prop_u32("device.id"),
                    group: o.prop("node.link-group"),
                    program: client
                        .filter(|c| origin == Origin::Program && !is_system(c))
                        .map(|c| c.id),
                    state: o.field("state"),
                    error: o.field("error"),
                    driver: o.prop_u32("node.driver-id"),
                    inputs: Vec::new(),
                    outputs: Vec::new(),
                },
            );
        }
        for o in objects.of(Kind::Port) {
            let Some(node) = o.prop_u32("node.id") else {
                continue;
            };
            let direction = match o.field("direction").as_deref() {
                Some("input") => Direction::Input,
                Some("output") => Direction::Output,
                _ => continue,
            };
            graph.ports.insert(
                o.id,
                Port {
                    id: o.id,
                    node,
                    direction,
                    name: o.prop("port.name").unwrap_or_default(),
                    channel: o.prop("audio.channel"),
                    media: media(o),
                    passive: o.prop_true("port.passive"),
                },
            );
            if let Some(n) = graph.nodes.get_mut(&node) {
                match direction {
                    Direction::Input => n.inputs.push(o.id),
                    Direction::Output => n.outputs.push(o.id),
                }
            }
        }
        for o in objects.of(Kind::Link) {
            let ends = (
                o.field_u32("output-node-id"),
                o.field_u32("output-port-id"),
                o.field_u32("input-node-id"),
                o.field_u32("input-port-id"),
            );
            let (Some(output_node), Some(output_port), Some(input_node), Some(input_port)) = ends
            else {
                continue;
            };
            // a link to a port not read whole yet, its direction still to come: it is on the
            // graph once that port is
            if !graph.ports.contains_key(&output_port) || !graph.ports.contains_key(&input_port) {
                continue;
            }
            let port_passive = |p: u32| graph.ports.get(&p).is_some_and(|p| p.passive);
            graph.links.insert(
                o.id,
                Link {
                    id: o.id,
                    output_node,
                    output_port,
                    input_node,
                    input_port,
                    state: o.field("state"),
                    error: o.field("error"),
                    passive: o.prop_true("link.passive")
                        || port_passive(output_port)
                        || port_passive(input_port),
                    media: graph
                        .ports
                        .get(&output_port)
                        .map_or(Media::Unknown, |p| p.media),
                },
            );
        }
        graph
    }

    /// Nodes of one device, by `device.id` (MODEL-GRAPH-REL-01).
    pub fn devices(&self) -> BTreeMap<u32, BTreeSet<u32>> {
        let mut out: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
        for n in self.nodes.values() {
            if let Some(d) = n.device {
                out.entry(d).or_default().insert(n.id);
            }
        }
        out
    }

    /// Nodes of one group, by `node.link-group` (MODEL-GRAPH-REL-02).
    pub fn groups(&self) -> BTreeMap<String, BTreeSet<u32>> {
        let mut out: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
        for n in self.nodes.values() {
            if let Some(g) = &n.group {
                out.entry(g.clone()).or_default().insert(n.id);
            }
        }
        out
    }

    /// Nodes of one program, by the client that made them (MODEL-GRAPH-REL-03).
    pub fn programs(&self) -> BTreeMap<u32, BTreeSet<u32>> {
        let mut out: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
        for n in self.nodes.values() {
            if let Some(c) = n.program {
                out.entry(c).or_default().insert(n.id);
            }
        }
        out
    }
}
