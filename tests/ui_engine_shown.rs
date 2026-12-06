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
    for name in ["typical", "stress"] {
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
    for name in ["typical", "stress"] {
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
