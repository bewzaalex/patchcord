//! What Engine shows (spec/ui/engine.md, «What is shown»). UI-ENGINE-SHOWN-01 is in
//! ui_engine_layout.rs, with the places nodes take.

mod common;

use common::{Dump, test_graph};
use patchcord::engine::layout::Layout;
use patchcord::model::{Graph, Media};
use patchcord::render::picture::{Owner, Part, Picture};
use serde_json::json;
use std::collections::BTreeSet;

/// The ports with a dot and the links with a line in a graph's picture.
fn drawn(g: &Graph) -> (BTreeSet<u32>, BTreeSet<u32>, BTreeSet<u32>) {
    let layout = Layout::afresh_whole(g);
    let pic = Picture::of(g, &layout);
    let (mut nodes, mut ports, mut links) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    for d in pic.drawn() {
        match (d.owner, d.part) {
            (Owner::Node(n), Part::Ground) => {
                nodes.insert(*n);
            }
            (Owner::Port(_, p), Part::Dot(_)) => {
                ports.insert(*p);
            }
            (Owner::Link(l), Part::Line) => {
                links.insert(*l);
            }
            _ => {}
        }
    }
    (nodes, ports, links)
}

#[test]
fn ui_engine_shown_02() {
    for name in ["typical", "stress", "showcase"] {
        let g = test_graph(name);
        let (nodes, ports, _) = drawn(&g);
        for node in nodes {
            for p in g.nodes[&node].inputs.iter().chain(&g.nodes[&node].outputs) {
                assert!(ports.contains(p), "{name}: port {p} of node {node} shown");
            }
        }
    }
    // a sink's monitor ports
    let g = Dump::new()
        .node(20, json!({ "device.id": 1, "media.class": "Audio/Sink" }))
        .audio(21, 20, "input", "playback_FL", "FL")
        .audio(22, 20, "output", "monitor_FL", "FL")
        .graph();
    assert!(drawn(&g).1.contains(&22), "a sink's monitor: shown");
}

#[test]
fn ui_engine_shown_03() {
    for name in ["typical", "stress", "showcase"] {
        let g = test_graph(name);
        let links: BTreeSet<u32> = g.links.keys().copied().collect();
        assert_eq!(drawn(&g).2, links, "{name}: every link");
    }
    // whatever its state; between two ports of one node
    let g = Dump::new()
        .node(10, json!({ "media.class": "Audio/Duplex", "device.id": 1 }))
        .audio(11, 10, "output", "capture_FL", "FL")
        .audio(12, 10, "input", "playback_FL", "FL")
        .node(20, json!({ "device.id": 2, "media.class": "Audio/Sink" }))
        .audio(21, 20, "input", "playback_FL", "FL")
        .audio(22, 20, "input", "playback_FR", "FR")
        .link(50, (10, 11), (20, 21), "paused")
        .link(51, (10, 11), (20, 22), "error")
        .link(52, (10, 11), (10, 12), "active")
        .graph();
    assert_eq!(
        drawn(&g).2,
        BTreeSet::from([50, 51, 52]),
        "paused, failed, to its own node"
    );

    // a link listed before one of its ports is read whole (its direction still to come): laid
    // out and drawn without it, then with it once the port is
    let half = Dump::new()
        .node(10, json!({ "media.class": "Stream/Output/Audio" }))
        .audio(11, 10, "output", "output_FL", "FL")
        .node(20, json!({ "device.id": 2, "media.class": "Audio/Sink" }))
        .audio(22, 20, "input", "playback_FR", "FR")
        .object(
            21,
            "Port",
            json!({ "node.id": 20, "port.name": "playback_FL" }),
            json!({}),
        )
        .link(50, (10, 11), (20, 21), "active");
    assert!(drawn(&half.graph()).2.is_empty());
}

#[test]
fn ui_engine_shown_04() {
    let g = Dump::new()
        .node(10, json!({ "media.class": "Audio/Source", "device.id": 1 }))
        .audio(11, 10, "output", "capture_FL", "FL")
        .node(20, json!({ "media.class": "Stream/Input/Audio" }))
        .audio(21, 20, "input", "input_FL", "FL")
        .node(30, json!({ "media.class": "Midi/Bridge" }))
        .port(
            31,
            30,
            "output",
            "keys",
            json!({ "mediaType": "application", "mediaSubtype": "control" }),
        )
        .node(40, json!({ "node.name": "synth" }))
        .port(
            41,
            40,
            "input",
            "midi_in",
            json!({ "mediaType": "application", "mediaSubtype": "control" }),
        )
        .node(50, json!({ "media.class": "Video/Source", "device.id": 2 }))
        .port(
            51,
            50,
            "output",
            "camera",
            json!({ "mediaType": "video", "mediaSubtype": "raw" }),
        )
        .node(60, json!({ "media.class": "Stream/Input/Video" }))
        .port(
            61,
            60,
            "input",
            "input",
            json!({ "mediaType": "video", "mediaSubtype": "raw" }),
        )
        .node(70, json!({ "node.name": "strange" }))
        .port(
            71,
            70,
            "output",
            "out",
            json!({ "mediaType": "stream", "mediaSubtype": "unknown" }),
        )
        .node(80, json!({ "node.name": "stranger" }))
        .port(
            81,
            80,
            "input",
            "in",
            json!({ "mediaType": "stream", "mediaSubtype": "unknown" }),
        )
        .link(90, (10, 11), (20, 21), "active")
        .link(91, (30, 31), (40, 41), "active")
        .link(92, (50, 51), (60, 61), "active")
        .link(93, (70, 71), (80, 81), "active")
        .graph();
    for media in [Media::Audio, Media::Midi, Media::Video, Media::Unknown] {
        assert!(
            g.ports.values().any(|p| p.media == media),
            "{media:?} in the graph"
        );
    }
    let (nodes, ports, links) = drawn(&g);
    assert_eq!(nodes, g.nodes.keys().copied().collect());
    assert_eq!(ports, g.ports.keys().copied().collect());
    assert_eq!(links, g.links.keys().copied().collect());
}

/// A program playing into a sink, Patchcord running with it.
fn running() -> common::Running {
    common::Running::new(
        Dump::new()
            .node(10, json!({ "media.class": "Stream/Output/Audio" }))
            .audio(11, 10, "output", "output_FL", "FL")
            .node(20, json!({ "device.id": 1, "media.class": "Audio/Sink", "node.description": "Speakers" }))
            .audio(21, 20, "input", "playback_FL", "FL")
            .link(50, (10, 11), (20, 21), "active"),
    )
}

#[test]
fn ui_engine_shown_05() {
    use patchcord::pipewire::Update;
    use patchcord::tokens::GRAPH_UPDATE;
    let mut r = running();
    let one = |d: Dump| d.0.into_iter().next().unwrap();
    let started = std::time::Instant::now();
    // a node, a port and a link added: on the graph once PipeWire's report is taken in
    r.send(Update::Put(one(Dump::new().node(
        30,
        json!({ "device.id": 2, "media.class": "Audio/Sink" }),
    ))));
    r.send(Update::Put(one(Dump::new().audio(
        31,
        30,
        "input",
        "playback_FL",
        "FL",
    ))));
    r.send(Update::Put(one(Dump::new().link(
        51,
        (10, 11),
        (30, 31),
        "active",
    ))));
    assert!(r.app.layout().unwrap().places.contains_key(&30));
    assert!(r.app.graph().links.contains_key(&51));
    assert!(r.app.take_frame(), "drawn");
    // a property changed
    r.send(Update::Put(one(Dump::new().node(
        20,
        json!({ "device.id": 1, "media.class": "Audio/Sink", "node.description": "Headphones" }),
    ))));
    assert_eq!(r.app.graph().nodes[&20].name.as_deref(), Some("Headphones"));
    // removed
    r.send(Update::Remove(51));
    r.send(Update::Remove(31));
    r.send(Update::Remove(30));
    assert!(!r.app.layout().unwrap().places.contains_key(&30));
    assert!(started.elapsed() < GRAPH_UPDATE, "within graph-update");
}

#[test]
fn ui_engine_shown_07() {
    use patchcord::pipewire::Update;
    let mut r = running();
    // nothing changes, the user does nothing: no frame
    r.settle();
    assert!(!r.app.take_frame());
    // a program starts: its node, ports and links in a burst, drawn once
    let burst = Dump::new()
        .node(30, json!({ "media.class": "Stream/Output/Audio" }))
        .audio(31, 30, "output", "output_FL", "FL")
        .audio(32, 30, "output", "output_FR", "FR")
        .audio(33, 20, "input", "playback_FR", "FR")
        .link(51, (30, 31), (20, 21), "active")
        .link(52, (30, 32), (20, 33), "active");
    for object in burst.0 {
        r.arrives(Update::Put(object));
    }
    r.settle();
    assert!(r.app.take_frame(), "drawn");
    assert!(!r.app.take_frame(), "once");
    r.settle();
    assert!(!r.app.take_frame(), "and still again");
}

#[test]
fn ui_engine_shown_06() {
    use patchcord::pipewire::{Command, Update};
    use winit::keyboard::NamedKey;
    let mut r = running();
    r.send(Update::Put(
        Dump::new()
            .node(30, json!({ "device.id": 2, "media.class": "Audio/Sink" }))
            .0
            .remove(0),
    ));
    r.send(Update::Put(
        Dump::new()
            .audio(31, 30, "input", "playback_FL", "FL")
            .0
            .remove(0),
    ));
    r.app.take_frame();
    // a link carried: the next frame, nothing waited for
    let (from, to) = (r.dot(11), r.dot(31));
    r.press_and_move(from, to);
    assert!(r.app.take_frame(), "the carried line at once");
    assert_eq!(r.app.carried().unwrap().held, Some(31), "the ring at once");
    r.app.release();
    // the link itself once PipeWire lists it, not before
    assert_eq!(
        r.app.graph().links.len(),
        1,
        "not shown before PipeWire lists it"
    );
    let asked = r.asked();
    let Command::Link { request, .. } = asked[0] else {
        panic!("{asked:?}")
    };
    r.send(Update::Done {
        request,
        result: Ok(Some(51)),
    });
    r.send(Update::Put(
        Dump::new()
            .link(51, (10, 11), (30, 31), "active")
            .0
            .remove(0),
    ));
    assert!(r.app.graph().links.contains_key(&51));
    assert!(r.app.take_frame());
    // a selection, zoom and moving: the next frame
    r.click(r.link_middle(50));
    assert!(r.app.take_frame(), "selected at once");
    r.app.wheel(patchcord::ui::Wheel::Lines(1.0));
    assert!(r.app.take_frame(), "zoomed at once");
    r.app.wheel(patchcord::ui::Wheel::Pixels([10.0, 0.0]));
    assert!(r.app.take_frame(), "moved at once");
    // Delete: the selection cleared at once, the line there until PipeWire no longer lists it
    r.click(r.link_middle(50));
    r.app.take_frame();
    r.named(NamedKey::Delete);
    assert_eq!(r.app.selection(), None);
    assert!(r.app.take_frame(), "the selection cleared at once");
    assert!(
        r.app.graph().links.contains_key(&50),
        "still listed: still shown"
    );
    r.send(Update::Remove(50));
    assert!(!r.app.graph().links.contains_key(&50));
    assert!(r.app.take_frame(), "gone once PipeWire no longer lists it");
}

#[test]
fn ui_engine_shown_08() {
    use patchcord::ui::inspector::header;
    // a node's origin: in the inspector, with what decided it; Patchcord's own, a fact
    let d = Dump::new()
        .client(5, json!({ "application.name": "Patchcord" }))
        .client(6, json!({ "application.name": "Firefox" }))
        .client(
            7,
            json!({ "application.name": "WirePlumber", "wireplumber.daemon": true }),
        )
        .node(10, json!({ "device.id": 1, "media.class": "Audio/Sink" }))
        .node(
            11,
            json!({ "factory.name": "api.v4l2.source", "media.class": "Video/Source" }),
        )
        .node(12, json!({ "media.class": "Stream/Input/Audio/Internal" }))
        .node(
            13,
            json!({ "node.network": true, "media.class": "Stream/Output/Audio" }),
        )
        .node(
            14,
            json!({ "factory.name": "support.null-audio-sink", "media.class": "Audio/Sink" }),
        )
        .node(
            15,
            json!({ "media.class": "Stream/Output/Audio", "client.id": 6 }),
        )
        .node(
            16,
            json!({ "media.class": "Stream/Output/Audio", "client.id": 7 }),
        )
        .node(17, json!({ "media.class": "Stream/Output/Audio" }))
        .node(
            18,
            json!({ "media.class": "Stream/Input/Audio", "client.id": 5 }),
        );
    let objects = d.objects();
    let g = Graph::from_objects(&objects, Some(5));
    let origin = |id: u32| header(&objects, &g, id).and_then(|h| h.origin);
    for (id, said) in [
        (10, "origin: hardware · inferred from device.id"),
        (11, "origin: hardware · inferred from factory.name"),
        (12, "origin: internal · inferred from media.class"),
        (13, "origin: network · inferred from node.network"),
        (14, "origin: virtual · inferred from factory.name"),
        (15, "origin: program · inferred from its client"),
        (16, "origin: virtual · inferred from its client, the system"),
        (17, "origin: unknown · nothing told it"),
        (18, "origin: Patchcord"),
    ] {
        assert_eq!(origin(id).as_deref(), Some(said), "node {id}");
    }

    // a group's arrow: the pointer over it tells it is inferred, and from what
    let d = Dump::new()
        .node(
            10,
            json!({ "node.link-group": "filter-chain-1", "media.class": "Audio/Sink" }),
        )
        .audio(11, 10, "input", "playback_FL", "FL")
        .audio(12, 10, "output", "monitor_FL", "FL")
        .node(
            20,
            json!({ "node.link-group": "filter-chain-1", "media.class": "Stream/Output/Audio" }),
        )
        .audio(21, 20, "output", "output_FL", "FL");
    let mut r = common::Running::new(d);
    let curve = r
        .app
        .layout()
        .and_then(|l| l.arrow_curve(10, 20))
        .expect("an arrow");
    let middle = patchcord::engine::geometry::on_curve(&curve, 0.5);
    r.app.pointer_moved(r.in_window(middle));
    assert_eq!(
        r.app.tip(),
        Some(
            "inferred from their classes:\n10 · Audio/Sink takes the sound in,\n\
             20 · Stream/Output/Audio sends it on"
        )
    );
}
