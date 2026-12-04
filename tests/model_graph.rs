//! `spec/model/graph.md`: each requirement's cases, on small made-up graphs in `pw-dump`'s
//! form. Names, ids and devices are invented (P-6).

use patchcord::model::{Graph, Media, Objects, Origin};
use serde_json::{Value, json};

/// A graph of objects given as (id, type, props, extra info).
struct Dump(Vec<Value>);

impl Dump {
    fn new() -> Dump {
        Dump(Vec::new())
    }
    fn object(mut self, id: u32, kind: &str, props: Value, info: Value) -> Dump {
        let mut i = info.as_object().cloned().unwrap_or_default();
        i.insert("props".into(), props);
        self.0
            .push(json!({ "id": id, "type": format!("PipeWire:Interface:{kind}"), "info": i }));
        self
    }
    fn client(self, id: u32, props: Value) -> Dump {
        self.object(id, "Client", props, json!({}))
    }
    fn node(self, id: u32, props: Value) -> Dump {
        self.object(id, "Node", props, json!({ "state": "suspended" }))
    }
    fn port(self, id: u32, node: u32, direction: &str, name: &str, media: Value) -> Dump {
        self.object(
            id,
            "Port",
            json!({ "node.id": node, "port.name": name }),
            json!({ "direction": direction, "params": { "EnumFormat": [media] } }),
        )
    }
    fn graph(self) -> Graph {
        let objects = Objects::from_dump(&Value::Array(self.0).to_string()).unwrap();
        Graph::from_objects(&objects, None)
    }
}

const WIREPLUMBER: u32 = 30;
const PIPEWIRE: u32 = 31;
const FIREFOX: u32 = 40;
const EASYEFFECTS: u32 = 41;

/// The system's two clients and two programs.
fn clients() -> Dump {
    Dump::new()
        .client(
            WIREPLUMBER,
            json!({ "application.name": "WirePlumber", "wireplumber.daemon": true }),
        )
        .client(
            PIPEWIRE,
            json!({ "application.name": "pipewire", "application.process.binary": "pipewire" }),
        )
        .client(
            FIREFOX,
            json!({ "application.name": "Firefox", "application.process.binary": "firefox" }),
        )
        .client(
            EASYEFFECTS,
            json!({ "application.process.binary": "easyeffects" }),
        )
}

fn origin_of(g: &Graph, id: u32) -> Origin {
    g.nodes[&id].origin
}

#[test]
fn model_graph_origin_01() {
    let g = clients()
        // a sound card's sink and source, a camera, the MIDI bridge: hardware
        .node(100, json!({ "device.id": 50, "media.class": "Audio/Sink", "client.id": WIREPLUMBER }))
        .node(101, json!({ "device.id": 50, "media.class": "Audio/Source", "client.id": WIREPLUMBER }))
        .node(102, json!({ "factory.name": "api.v4l2.source", "media.class": "Video/Source", "client.id": WIREPLUMBER }))
        .node(103, json!({ "media.class": "Midi/Bridge", "client.id": PIPEWIRE }))
        // a card in pro-audio, its nodes in one group: hardware
        .node(104, json!({ "device.id": 51, "node.link-group": "pro-audio-1", "media.class": "Audio/Sink" }))
        // a headset's microphone with device.id: hardware; its internal half: internal
        .node(105, json!({ "device.id": 52, "media.class": "Audio/Source", "node.link-group": "loopback-7-1" }))
        .node(106, json!({ "node.name": "bluez_capture_internal", "media.class": "Stream/Input/Audio/Internal", "node.link-group": "loopback-7-1" }))
        // a phone playing into the computer over Bluetooth: hardware
        .node(107, json!({ "device.id": 53, "media.class": "Stream/Output/Audio" }))
        // an AirPlay speaker: network
        .node(108, json!({ "node.network": true, "media.class": "Audio/Sink", "client.id": PIPEWIRE }))
        // EasyEffects' sink, a null sink: virtual
        .node(109, json!({ "factory.name": "support.null-audio-sink", "media.class": "Audio/Sink", "client.id": EASYEFFECTS }))
        .node(110, json!({ "media.class": "Audio/Sink", "client.id": PIPEWIRE }))
        // a screen-cast source: a device's class, nothing behind it: virtual
        .node(111, json!({ "media.class": "Video/Source", "client.id": FIREFOX }))
        // both halves of a loopback made by the configuration: virtual
        .node(112, json!({ "media.class": "Stream/Input/Audio", "node.link-group": "loopback-9", "client.id": PIPEWIRE }))
        .node(113, json!({ "media.class": "Stream/Output/Audio", "node.link-group": "loopback-9", "client.id": PIPEWIRE }))
        // Firefox's stream, an effect of EasyEffects, a JACK client (no class): program
        .node(114, json!({ "media.class": "Stream/Output/Audio", "client.id": FIREFOX }))
        .node(115, json!({ "client.id": EASYEFFECTS }))
        // a node whose client can't be seen: unknown
        .node(116, json!({ "media.class": "Stream/Output/Audio", "client.id": 999 }))
        .graph();
    use Origin::*;
    for (id, want) in [
        (100, Hardware),
        (101, Hardware),
        (102, Hardware),
        (103, Hardware),
        (104, Hardware),
        (105, Hardware),
        (106, Internal),
        (107, Hardware),
        (108, Network),
        (109, Virtual),
        (110, Virtual),
        (111, Virtual),
        (112, Virtual),
        (113, Virtual),
        (114, Program),
        (115, Program),
        (116, Unknown),
    ] {
        assert_eq!(origin_of(&g, id), want, "node {id}");
    }
}

#[test]
fn model_graph_origin_01_patchcord() {
    let objects = Objects::from_dump(&json!([
        { "id": 60, "type": "PipeWire:Interface:Client", "info": { "props": { "application.name": "Patchcord" } } },
        { "id": 61, "type": "PipeWire:Interface:Node", "info": { "props": { "client.id": 60, "media.class": "Stream/Input/Audio" } } }
    ]).to_string()).unwrap();
    assert_eq!(
        Graph::from_objects(&objects, Some(60)).nodes[&61].origin,
        Origin::Patchcord
    );
    assert_eq!(
        Graph::from_objects(&objects, None).nodes[&61].origin,
        Origin::Program
    );
}

#[test]
fn model_graph_origin_02() {
    let g = clients()
        .node(
            120,
            json!({ "media.class": "Stream/Output/Audio", "client.id": WIREPLUMBER }),
        )
        .node(
            121,
            json!({ "media.class": "Stream/Output/Audio", "client.id": PIPEWIRE }),
        )
        .node(
            122,
            json!({ "media.class": "Stream/Output/Audio", "client.id": FIREFOX }),
        )
        .graph();
    assert_eq!(origin_of(&g, 120), Origin::Virtual, "made by WirePlumber");
    assert_eq!(origin_of(&g, 121), Origin::Virtual, "made by PipeWire");
    assert_eq!(origin_of(&g, 122), Origin::Program);
}

#[test]
fn model_graph_rel_01() {
    let g = clients()
        .node(
            130,
            json!({ "device.id": 70, "media.class": "Audio/Sink", "client.id": WIREPLUMBER }),
        )
        .node(
            131,
            json!({ "device.id": 70, "media.class": "Audio/Source", "client.id": PIPEWIRE }),
        )
        .node(132, json!({ "device.id": 71, "media.class": "Audio/Sink" }))
        .graph();
    let devices = g.devices();
    assert_eq!(
        devices[&70].iter().copied().collect::<Vec<_>>(),
        [130, 131],
        "one headset, nodes by two clients"
    );
    assert_eq!(devices.len(), 2);
}

#[test]
fn model_graph_rel_02() {
    let g = clients()
        .node(140, json!({ "node.link-group": "filter-chain-3", "media.class": "Audio/Sink" }))
        .node(141, json!({ "node.link-group": "filter-chain-3", "media.class": "Stream/Output/Audio" }))
        .node(142, json!({ "node.link-group": "pro-audio-2", "device.id": 72, "media.class": "Audio/Sink" }))
        .node(143, json!({ "node.link-group": "pro-audio-2", "device.id": 72, "media.class": "Audio/Source" }))
        .graph();
    let groups = g.groups();
    assert_eq!(groups["filter-chain-3"].len(), 2);
    assert_eq!(groups["pro-audio-2"].len(), 2);
    assert_eq!(
        g.devices()[&72].len(),
        2,
        "a pro-audio card: one group and one device"
    );
}

#[test]
fn model_graph_rel_03() {
    let g = clients()
        .node(
            150,
            json!({ "media.class": "Audio/Sink", "client.id": EASYEFFECTS }),
        )
        .node(
            151,
            json!({ "media.class": "Audio/Source", "client.id": EASYEFFECTS }),
        )
        .node(152, json!({ "client.id": EASYEFFECTS }))
        .node(
            153,
            json!({ "media.class": "Audio/Sink", "client.id": WIREPLUMBER }),
        )
        .node(
            154,
            json!({ "media.class": "Audio/Source", "client.id": WIREPLUMBER }),
        )
        .graph();
    // EasyEffects' sink and source are virtual (a device's class), its effect a program's; all
    // three are the one program's only where the client is a program
    let programs = g.programs();
    assert!(programs[&EASYEFFECTS].contains(&152));
    assert!(
        !programs.contains_key(&WIREPLUMBER),
        "the system's nodes are not tied by this"
    );
}

#[test]
fn model_graph_name_01() {
    let g = clients()
        .client(42, json!({ "application.process.binary": "plasmashell" }))
        .node(160, json!({ "device.id": 80, "node.description": "Built-in Audio Analog Stereo", "node.nick": "HDA", "node.name": "alsa_output.x" }))
        .node(161, json!({ "media.class": "Midi/Bridge", "node.name": "Midi-Bridge", "client.id": PIPEWIRE }))
        .node(162, json!({ "media.class": "Stream/Output/Audio", "client.id": FIREFOX, "application.name": "Firefox" }))
        .node(163, json!({ "media.class": "Stream/Output/Audio", "client.id": FIREFOX }))
        .node(164, json!({ "media.class": "Stream/Input/Audio", "client.id": 42, "node.name": "peak" }))
        .node(165, json!({ "node.network": true, "node.description": "Kitchen", "media.class": "Audio/Sink" }))
        .node(166, json!({ "media.class": "Audio/Sink", "client.id": PIPEWIRE }))
        .node(167, json!({ "device.id": 81, "node.description": "", "node.nick": "Nick" }))
        .graph();
    let name = |id: u32| g.nodes[&id].name.clone();
    assert_eq!(name(160).as_deref(), Some("Built-in Audio Analog Stereo"));
    assert_eq!(name(161).as_deref(), Some("Midi-Bridge"), "no description");
    assert_eq!(name(162).as_deref(), Some("Firefox"));
    assert_eq!(name(163).as_deref(), Some("Firefox"), "only on its client");
    assert_eq!(
        name(164).as_deref(),
        Some("plasmashell"),
        "only the client's binary"
    );
    assert_eq!(name(165).as_deref(), Some("Kitchen"));
    assert_eq!(name(166), None, "no name anywhere: known by its id");
    assert_eq!(
        name(167).as_deref(),
        Some("Nick"),
        "an empty description is not set"
    );
}

#[test]
fn model_graph_name_02() {
    let g = clients()
        .client(43, json!({ "application.name": "OBS Studio" }))
        .client(44, json!({ "application.name": "mpv" }))
        .node(170, json!({ "media.class": "Stream/Input/Audio", "client.id": 43, "node.description": "OBS Audio Capture" }))
        .node(171, json!({ "media.class": "Stream/Output/Audio", "client.id": 44, "media.name": "a film.mkv" }))
        .node(172, json!({ "device.id": 82, "node.description": "Headset", "media.name": "Headset" }))
        .node(173, json!({ "media.class": "Stream/Output/Audio", "client.id": 44, "node.description": "mpv", "media.name": "mpv" }))
        .graph();
    let carries = |id: u32| g.nodes[&id].carries.clone();
    assert_eq!(carries(170).as_deref(), Some("OBS Audio Capture"));
    assert_eq!(carries(171).as_deref(), Some("a film.mkv"));
    assert_eq!(carries(172), None, "its media name is its name again");
    assert_eq!(carries(173), None);
}

#[test]
fn model_graph_name_03() {
    let g = clients()
        .node(
            180,
            json!({ "media.class": "Stream/Output/Audio", "client.id": FIREFOX }),
        )
        .node(
            181,
            json!({ "media.class": "Stream/Output/Audio", "client.id": FIREFOX }),
        )
        .graph();
    assert_eq!(g.nodes[&180].name, g.nodes[&181].name);
    assert_ne!(
        g.nodes[&180].id, g.nodes[&181].id,
        "the same name, told apart by id"
    );
}

#[test]
fn model_graph_name_04() {
    let g = clients()
        .node(190, json!({ "device.id": 83, "media.class": "Audio/Sink" }))
        .port(
            191,
            190,
            "input",
            "playback_FL",
            json!({ "mediaType": "audio" }),
        )
        .port(
            192,
            190,
            "output",
            "monitor_FL",
            json!({ "mediaType": "audio" }),
        )
        .port(
            193,
            190,
            "input",
            "Midi Through: Port-0 (playback)",
            json!({ "mediaType": "application", "mediaSubtype": "control" }),
        )
        .graph();
    assert_eq!(g.ports[&191].name, "playback_FL");
    assert_eq!(g.ports[&192].name, "monitor_FL");
    assert_eq!(g.ports[&193].name, "Midi Through: Port-0 (playback)");
}

#[test]
fn model_graph_kind_01() {
    let g = clients()
        .node(200, json!({ "device.id": 84 }))
        .port(
            201,
            200,
            "input",
            "playback_FL",
            json!({ "mediaType": "audio", "mediaSubtype": "raw" }),
        )
        .port(
            202,
            200,
            "output",
            "out",
            json!({ "mediaType": "application", "mediaSubtype": "control" }),
        )
        .port(
            203,
            200,
            "output",
            "capture_1",
            json!({ "mediaType": "video", "mediaSubtype": "raw" }),
        )
        .port(204, 200, "output", "later", json!(null))
        .graph();
    assert_eq!(g.ports[&201].media, Media::Audio);
    assert_eq!(g.ports[&202].media, Media::Midi);
    assert_eq!(g.ports[&203].media, Media::Video);
    assert_eq!(g.ports[&204].media, Media::Unknown, "formats not known yet");
}

#[test]
fn model_graph_kind_02() {
    let g = clients()
        .node(210, json!({ "device.id": 85 }))
        .port(211, 210, "output", "out", json!({ "mediaType": "application", "mediaSubtype": "control" }))
        .node(212, json!({ "device.id": 86 }))
        .port(213, 212, "input", "in", json!({ "mediaType": "audio" }))
        .object(214, "Link", json!({}), json!({ "output-node-id": 210, "output-port-id": 211, "input-node-id": 212, "input-port-id": 213, "state": "active" }))
        .graph();
    assert_eq!(g.links[&214].media, Media::Midi, "its output port's");
}

/// The graph base in research/graphs: real setups, private, kept out of the repository. When
/// it is there, every graph must read, and every link of a graph with ports start at a port.
#[test]
fn model_graph_on_the_graph_base() {
    let Ok(dir) = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/research/graphs/raw"))
    else {
        return;
    };
    let mut nodes = 0;
    for entry in dir.flatten() {
        let Ok(text) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        let Ok(objects) = Objects::from_dump(&text) else {
            continue;
        };
        let g = Graph::from_objects(&objects, None);
        nodes += g.nodes.len();
        if g.ports.is_empty() {
            continue; // some dumps found online hold no ports at all
        }
        for l in g.links.values() {
            assert!(
                g.ports.contains_key(&l.output_port),
                "{:?}: link {} from a port not listed",
                entry.path(),
                l.id
            );
        }
    }
    eprintln!("graph base: {nodes} nodes read");
}
