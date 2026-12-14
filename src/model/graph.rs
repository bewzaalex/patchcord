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

/// What decided a node's origin, the first condition of MODEL-GRAPH-ORIGIN-01 that held; the
/// inspector names it (UI-ENGINE-INSPECT-01, UI-ENGINE-SHOWN-08).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Told {
    /// Patchcord's own client: a fact, not inferred.
    OwnClient,
    MediaClass,
    DeviceId,
    FactoryName,
    NodeNetwork,
    /// Made by the system (MODEL-GRAPH-ORIGIN-02).
    SystemClient,
    Client,
    /// No condition held.
    Nothing,
}

impl Origin {
    /// The origin as the inspector says it: «hardware».
    pub fn word(self) -> &'static str {
        match self {
            Origin::Patchcord => "Patchcord",
            Origin::Internal => "internal",
            Origin::Hardware => "hardware",
            Origin::Network => "network",
            Origin::Virtual => "virtual",
            Origin::Program => "program",
            Origin::Unknown => "unknown",
        }
    }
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
    /// What decided its origin.
    pub origin_told: Told,
    /// None: it has no name, and is known by its id (MODEL-GRAPH-NAME-01, 03).
    pub name: Option<String>,
    /// What it carries, shown below its name (MODEL-GRAPH-NAME-02).
    pub carries: Option<String>,
    /// `media.class`, as PipeWire spells it.
    pub class: Option<String>,
    /// Its device (MODEL-GRAPH-REL-01).
    pub device: Option<u32>,
    /// Its group, `node.link-group`; none where that is a list (MODEL-GRAPH-REL-02).
    pub group: Option<String>,
    /// The client that made it, any, and its `application.name`: a group's maker
    /// (MODEL-GRAPH-REL-02).
    pub maker: Option<(u32, Option<String>)>,
    /// Its `factory.name` begins with `api.`: a device's own node (MODEL-GRAPH-REL-02).
    pub device_made: bool,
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
    /// `object.serial`, which PipeWire never gives again as it does an id
    /// (BEHAVIOR-ENGINE-UNDO-02).
    pub serial: Option<u64>,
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
fn origin(node: &Object, client: Option<&Object>, own_client: Option<u32>) -> (Origin, Told) {
    let class = node.prop("media.class").unwrap_or_default();
    let factory = node.prop("factory.name").unwrap_or_default();
    if own_client.is_some() && node.prop_u32("client.id") == own_client {
        (Origin::Patchcord, Told::OwnClient)
    } else if class.ends_with("/Internal") {
        (Origin::Internal, Told::MediaClass)
    } else if node.prop("device.id").is_some() {
        (Origin::Hardware, Told::DeviceId)
    } else if factory.starts_with("api.") {
        (Origin::Hardware, Told::FactoryName)
    } else if class == "Midi/Bridge" {
        (Origin::Hardware, Told::MediaClass)
    } else if node.prop_true("node.network") {
        (Origin::Network, Told::NodeNetwork)
    } else if factory == "support.null-audio-sink" {
        (Origin::Virtual, Told::FactoryName)
    } else if !class.is_empty() && !class.starts_with("Stream/") {
        (Origin::Virtual, Told::MediaClass)
    } else if client.is_some_and(is_system) {
        (Origin::Virtual, Told::SystemClient)
    } else if client.is_some() {
        (Origin::Program, Told::Client)
    } else {
        (Origin::Unknown, Told::Nothing)
    }
}

/// How a node stands to the sound by its class, for what a group infers (MODEL-GRAPH-REL-02).
#[derive(Clone, Copy, PartialEq)]
enum Role {
    TakesIn,
    SendsOn,
}

fn role(class: Option<&str>) -> Option<Role> {
    let class = class?;
    let part = |p: &str| class.split('/').any(|c| c == p);
    let takes = class.starts_with("Stream/Input") || part("Sink");
    let sends = class.starts_with("Stream/Output") || part("Source");
    match (takes, sends) {
        (true, false) => Some(Role::TakesIn),
        (false, true) => Some(Role::SendsOn),
        _ => None,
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

/// A `node.link-group` naming one group; none for a list, which PipeWire allows and no graph
/// seen yet has (MODEL-GRAPH-REL-02). PipeWire reads it as a JSON array, its brackets
/// optional, its items parted by white space, `,`, `:` or `=` (1.6.9 impl-node.c,
/// pw_strv_parse; spa/utils/json-core.h): more than one item is a list.
fn one_link_group(value: &str) -> Option<String> {
    let value = value.trim();
    if value.starts_with('[') {
        return None;
    }
    let mut items = Vec::new();
    let (mut item, mut quoted) = (String::new(), false);
    for c in value.chars() {
        match c {
            '"' => quoted = !quoted,
            ' ' | '\t' | '\r' | '\n' | ',' | ':' | '=' if !quoted => {
                items.extend((!item.is_empty()).then(|| std::mem::take(&mut item)));
            }
            _ => item.push(c),
        }
    }
    items.extend((!item.is_empty()).then_some(item));
    match items.as_slice() {
        [one] => Some(one.clone()),
        _ => None,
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
            let (origin, origin_told) = origin(o, client, own_client);
            let name = name(o, origin, client);
            let carries = carries(o, name.as_deref());
            graph.nodes.insert(
                o.id,
                Node {
                    id: o.id,
                    origin,
                    origin_told,
                    carries,
                    name,
                    class: o.prop("media.class"),
                    device: o.prop_u32("device.id"),
                    group: o.prop("node.link-group").and_then(|g| one_link_group(&g)),
                    maker: client.map(|c| (c.id, c.prop("application.name"))),
                    device_made: o
                        .prop("factory.name")
                        .is_some_and(|f| f.starts_with("api.")),
                    // whatever its own origin: Easy Effects' sink, virtual, is its program's
                    // as its effects are (MODEL-GRAPH-REL-03)
                    program: client.filter(|c| !is_system(c)).map(|c| c.id),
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
                    serial: o.prop("object.serial").and_then(|s| s.parse().ok()),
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

    // The three relations as the specification states them, checked by its tests
    // (MODEL-GRAPH-REL-01..03). Engine needs only a chain's groups, and finds them as it lays the
    // chain out (`layout::groups_of`); Mixer and Rack are to use the rest.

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
        self.groups_among(self.nodes.keys())
    }

    /// The groups among these nodes, each with those of them in it: looked through these alone,
    /// as layout asks it of each chain (MODEL-GRAPH-REL-02).
    pub fn groups_among<'a>(
        &self,
        members: impl IntoIterator<Item = &'a u32>,
    ) -> BTreeMap<String, BTreeSet<u32>> {
        let mut out: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
        for m in members {
            if let Some(g) = self.nodes.get(m).and_then(|n| n.group.as_ref()) {
                out.entry(g.clone()).or_default().insert(*m);
            }
        }
        out
    }

    /// How sound goes inside a group of these `members`, as inferred from them: from each that
    /// takes it in to each that sends it on; none where it isn't known (MODEL-GRAPH-REL-02).
    pub fn sound_inside(&self, members: &[u32]) -> Vec<(u32, u32)> {
        let nodes: Vec<&Node> = members.iter().filter_map(|m| self.nodes.get(m)).collect();
        if nodes.iter().any(|n| n.device_made) {
            return Vec::new();
        }
        let roles: Option<Vec<Role>> = nodes.iter().map(|n| role(n.class.as_deref())).collect();
        let Some(roles) = roles else {
            return Vec::new();
        };
        let of = |r: Role| -> Vec<u32> {
            nodes
                .iter()
                .zip(&roles)
                .filter(|(_, role)| **role == r)
                .map(|(n, _)| n.id)
                .collect()
        };
        let (takers, senders) = (of(Role::TakesIn), of(Role::SendsOn));
        if takers.is_empty() || senders.is_empty() || (takers.len() > 1 && senders.len() > 1) {
            return Vec::new();
        }
        takers
            .iter()
            .flat_map(|t| senders.iter().map(move |s| (*t, *s)))
            .collect()
    }

    /// The program that made a group of these `members`: their one client's
    /// `application.name`; none where they were made by different clients, or it isn't told
    /// (MODEL-GRAPH-REL-02).
    pub fn group_maker(&self, members: &[u32]) -> Option<String> {
        let mut makers = members
            .iter()
            .map(|m| self.nodes.get(m).and_then(|n| n.maker.as_ref()));
        let first = makers.next()??;
        if makers.all(|m| m.is_some_and(|m| m.0 == first.0)) {
            first.1.clone()
        } else {
            None
        }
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
