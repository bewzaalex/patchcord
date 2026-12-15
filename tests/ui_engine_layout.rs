//! spec/ui/engine.md, «What is shown», «Areas, drivers and groups», «Layout»: where blocks
//! stand, on small made-up graphs and on the test graphs.

mod common;

use common::{Dump, test_graph};
use patchcord::engine::geometry::{BLOCK_WIDTH, link_curve_of, on_curve};
use patchcord::engine::layout::{FrameKind, Layout, NOT_LINKED_LINE};
use patchcord::model::Graph;
use patchcord::render::picture::{Look, Owner, Part, Picture};
use patchcord::tokens::{
    BLOCK_GAP, CHAIN_GAP, ERROR, FRAME_CLEAR, GROUP_TOP, LOOP_GAP, NOT_LINKED_COLUMNS, SIZE_TITLE,
    SLOT,
};
use serde_json::json;

/// No two blocks overlap.
fn no_overlap(layout: &Layout) {
    let ps: Vec<_> = layout.places.iter().collect();
    for (i, (a, p)) in ps.iter().enumerate() {
        for (b, q) in &ps[i + 1..] {
            let apart = p.x + BLOCK_WIDTH <= q.x
                || q.x + BLOCK_WIDTH <= p.x
                || p.y + p.height <= q.y
                || q.y + q.height <= p.y;
            assert!(apart, "blocks {a} and {b} overlap");
        }
    }
}

/// A microphone, a program recording it into a sink a driver runs; a node with no ports; a
/// program linked to a sleeping sink; a microphone nothing records.
fn chain_and_strays() -> Graph {
    Dump::new()
        .running(
            10,
            Some(10),
            json!({ "device.id": 1, "media.class": "Audio/Sink" }),
        )
        .audio(11, 10, "input", "playback_FL", "FL")
        .running(
            20,
            Some(10),
            json!({ "device.id": 2, "media.class": "Audio/Source" }),
        )
        .audio(21, 20, "output", "capture_MONO", "MONO")
        .running(
            30,
            Some(10),
            json!({ "media.class": "Stream/Output/Audio" }),
        )
        .audio(31, 30, "input", "in_1", "AUX0")
        .audio(32, 30, "output", "out_1", "AUX0")
        .link(40, (20, 21), (30, 31), "active")
        .link(41, (30, 32), (10, 11), "active")
        .node(
            50,
            json!({ "node.name": "Dummy-Driver", "node.driver": true }),
        )
        .node(60, json!({ "device.id": 3, "media.class": "Audio/Sink" }))
        .audio(61, 60, "input", "playback_FL", "FL")
        .node(70, json!({ "media.class": "Stream/Output/Audio" }))
        .audio(71, 70, "output", "output_FL", "FL")
        .link(72, (70, 71), (60, 61), "paused")
        .node(80, json!({ "device.id": 4, "media.class": "Audio/Source" }))
        .audio(81, 80, "output", "capture_FL", "FL")
        .graph()
}

#[test]
fn ui_engine_shown_01() {
    let layout = Layout::afresh(&chain_and_strays());
    assert!(
        !layout.places.contains_key(&50),
        "a node with no ports isn't on the graph"
    );
    for id in [10, 20, 30, 60, 70, 80] {
        assert!(layout.places.contains_key(&id), "node {id} is on the graph");
    }
}

#[test]
fn ui_engine_area_01() {
    // no chain at all: the nodes with no link `not-linked-columns` wide, by id, then a row more
    let mut d = Dump::new();
    for i in 0..(NOT_LINKED_COLUMNS as u32 + 1) {
        d = d
            .node(
                10 + i,
                json!({ "media.class": "Audio/Sink", "device.id": 1 }),
            )
            .audio(100 + i, 10 + i, "input", "playback_FL", "FL");
    }
    let alone = Layout::afresh(&d.graph());
    let at = |id: u32| alone.places[&id];
    let last = 10 + NOT_LINKED_COLUMNS as u32 - 1;
    assert!(
        (10..=last).all(|id| at(id).y == at(10).y),
        "a row of not-linked-columns"
    );
    assert!(at(last + 1).y > at(10).y, "the next row");
    assert_eq!(at(last + 1).x, at(10).x, "from the left again");
    let layout = Layout::afresh(&chain_and_strays());
    let chain = |id: u32| layout.chains.get(&id).copied();
    assert_eq!(
        chain(20),
        chain(30),
        "a microphone and what records it: one chain"
    );
    assert_eq!(chain(30), chain(10));
    assert_eq!(
        chain(70),
        chain(60),
        "a paused program and its sink: one chain"
    );
    assert_ne!(chain(30), chain(70));
    assert_eq!(
        chain(80),
        None,
        "a microphone nothing records from: not linked"
    );
    let top = |id: u32| layout.places[&id].y;
    assert!(top(30) < top(70), "the bigger chain first");
    let line = layout.not_linked.expect("a line over «not linked»");
    assert!(top(70) < line && line < top(80));
    // chain-gap between the rows of chains
    let bottom = |id: u32| layout.places[&id].y + layout.places[&id].height;
    let first_row_bottom = [10, 20, 30].map(bottom).into_iter().fold(0.0, f32::max);
    assert_eq!(top(70) - first_row_bottom, CHAIN_GAP);
    // «not linked» block-gap under the lowest block, its first row block-gap under its line
    let lowest = [60, 70].map(bottom).into_iter().fold(0.0, f32::max);
    assert_eq!(line - lowest, BLOCK_GAP);
    assert_eq!(top(80) - (line + NOT_LINKED_LINE), BLOCK_GAP);

    // the bigger chain first even where its ids are higher; of two as big, the lowest id first
    let mut d = Dump::new();
    for (from, to) in [(1, 2), (5, 6), (3, 4), (50, 51), (51, 52)] {
        for id in [from, to] {
            if !d.0.iter().any(|o| o["id"] == id) {
                d = d
                    .node(id, json!({ "node.name": format!("n{id}") }))
                    .audio(5000 + id * 10 + 1, id, "output", "out", "FL")
                    .audio(5000 + id * 10 + 2, id, "input", "in", "FL");
            }
        }
        d = d.link(
            9000 + from,
            (from, 5000 + from * 10 + 1),
            (to, 5000 + to * 10 + 2),
            "active",
        );
    }
    let layout = Layout::afresh(&d.graph());
    let order: Vec<u32> = {
        let mut heads: Vec<(f32, f32, u32)> = [50, 1, 3, 5]
            .iter()
            .map(|id| (layout.places[id].y, layout.places[id].x, *id))
            .collect();
        heads.sort_by(|a, b| a.partial_cmp(b).unwrap());
        heads.into_iter().map(|(_, _, id)| id).collect()
    };
    assert_eq!(order, [50, 1, 3, 5], "by size, then by the lowest id");

    // a node linked only to itself has a link: not under «not linked»
    let g = Dump::new()
        .node(10, json!({ "node.name": "looper" }))
        .audio(11, 10, "output", "out_1", "AUX0")
        .audio(12, 10, "input", "in_1", "AUX0")
        .link(13, (10, 11), (10, 12), "active")
        .graph();
    let layout = Layout::afresh(&g);
    assert_eq!(layout.chains.get(&10), Some(&10), "a chain of its own");
    assert!(layout.not_linked.is_none());

    // a node only Patchcord's own listens to: a chain with it, as with any other
    let g = Dump::new()
        .client(5, json!({ "application.name": "Patchcord" }))
        .running(90, None, json!({ "media.class": "Stream/Output/Audio" }))
        .audio(91, 90, "output", "output_FL", "FL")
        .object(
            92,
            "Node",
            json!({ "client.id": 5, "media.class": "Stream/Input/Audio" }),
            json!({ "state": "running" }),
        )
        .audio(93, 92, "input", "input_FL", "FL")
        .link(94, (90, 91), (92, 93), "active")
        .graph_with_own(5);
    let layout = Layout::afresh(&g);
    assert_eq!(layout.chains.get(&90), Some(&90));
    assert_eq!(layout.chains.get(&92), Some(&90), "one chain");
    assert!(layout.not_linked.is_none());

    // Chains in rows: five pairs under a chain seven columns wide, two pairs a row, a column
    // left empty between (UI-ENGINE-AREA-01).
    {
        let mut d = Dump::new();
        // a chain of seven, running
        for k in 0..7u32 {
            let id = 100 + 10 * k;
            d = d.running(id, Some(100), json!({ "node.name": format!("step {k}") }));
            d = d.audio(id + 1, id, "input", "in_FL", "FL");
            d = d.audio(id + 2, id, "output", "out_FL", "FL");
            if k > 0 {
                d = d.link(id + 3, (id - 10, id - 8), (id, id + 1), "active");
            }
        }
        // five pairs
        for k in 0..5u32 {
            let (a, b) = (300 + 10 * k, 305 + 10 * k);
            d = d
                .node(a, json!({ "media.class": "Stream/Input/Audio" }))
                .audio(a + 1, a, "output", "monitor_FL", "FL")
                .node(b, json!({ "media.class": "Stream/Input/Audio" }))
                .audio(b + 1, b, "input", "input_FL", "FL")
                .link(b + 2, (a, a + 1), (b, b + 1), "active");
        }
        let layout = Layout::afresh(&d.graph());
        let at = |id: u32| (layout.places[&id].x, layout.places[&id].y);
        let column = |id: u32| ((at(id).0 - at(100).0) / 290.0).round() as i32;
        assert_eq!(
            (column(300), column(305)),
            (0, 1),
            "the first pair at the left"
        );
        assert_eq!(
            (column(310), column(315)),
            (3, 4),
            "the next beside it, a column between"
        );
        assert_eq!(at(300).1, at(310).1, "in one row");
        assert_eq!(column(320), 0, "the third begins the next row");
        assert!(at(320).1 > at(300).1);
    }

    // The line over «not linked» stays under every chain and every group's frame
    // (UI-ENGINE-AREA-01, 03).
    {
        for name in ["typical", "stress"] {
            let g = test_graph(name);
            let layout = Layout::afresh(&g);
            let Some(line) = layout.not_linked else {
                continue;
            };
            for (id, p) in layout
                .places
                .iter()
                .filter(|(id, _)| layout.chains.contains_key(id))
            {
                assert!(p.y + p.height < line, "{name}: node {id} under the line");
            }
            for f in &layout.frames {
                assert!(f.y + f.height < line, "{name}: a frame under the line");
            }
        }
    }

    // two chains of one size: the one with the lowest id first, though the other has the
    // lower highest id (5 and 50 against 10 and 20)
    let pair = |d: Dump, a: u32, b: u32| {
        d.node(a, json!({ "node.name": format!("from {a}") }))
            .audio(a + 1, a, "output", "out", "FL")
            .node(b, json!({ "node.name": format!("to {b}") }))
            .audio(b + 1, b, "input", "in", "FL")
            .link(a + 2, (a, a + 1), (b, b + 1), "active")
    };
    let g = pair(pair(Dump::new(), 10, 20), 5, 50).graph();
    let layout = Layout::afresh_whole(&g);
    let at = |id: u32| (layout.places[&id].y, layout.places[&id].x);
    assert!(
        at(5) < at(10),
        "the chain of 5 first, above or left: {:?} {:?}",
        layout.places[&5],
        layout.places[&10]
    );
}

#[test]
fn ui_engine_area_02() {
    // two drivers' nodes linked: one chain, no frame by driver
    let g = Dump::new()
        .running(
            10,
            Some(10),
            json!({ "device.id": 1, "media.class": "Audio/Sink" }),
        )
        .audio(11, 10, "input", "playback_FL", "FL")
        .running(
            20,
            Some(20),
            json!({ "device.id": 2, "media.class": "Audio/Source" }),
        )
        .audio(21, 20, "output", "capture_FL", "FL")
        .link(30, (20, 21), (10, 11), "active")
        .graph();
    let layout = Layout::afresh(&g);
    assert_eq!(layout.chains.get(&10), layout.chains.get(&20));
    assert!(layout.frames.is_empty(), "no frame but a group's");
    assert_eq!(layout.places[&10].y, layout.places[&20].y, "side by side");
}

#[test]
fn ui_engine_area_03() {
    // a filter-chain from PipeWire's configuration, its sink with monitor ports as a real one
    // has: framed, titled by its maker, an arrow from its sink to its output stream
    let filter_chain = || {
        Dump::new()
            .client(5, json!({ "application.name": "pipewire" }))
            .node(10, json!({ "node.link-group": "filter-chain-12", "media.class": "Audio/Sink", "client.id": 5 }))
            .audio(11, 10, "input", "playback_FL", "FL")
            .audio(12, 10, "output", "monitor_FL", "FL")
            .node(20, json!({ "node.link-group": "filter-chain-12", "media.class": "Stream/Output/Audio", "client.id": 5 }))
            .audio(21, 20, "output", "output_FL", "FL")
            .node(30, json!({ "media.class": "Stream/Output/Audio" }))
            .audio(31, 30, "output", "output_FL", "FL")
            .link(40, (30, 31), (10, 11), "paused")
    };
    let g = filter_chain().graph();
    let layout = Layout::afresh(&g);
    let group = layout
        .frames
        .iter()
        .find(|f| matches!(&f.kind, FrameKind::Group(k) if k == "filter-chain-12"))
        .expect("a group's frame");
    assert_eq!(group.members.len(), 2);
    assert!(
        group.y < layout.places[&10].y && layout.places[&10].y - group.y == GROUP_TOP,
        "group-top above its blocks"
    );
    let pic = Picture::of(&g, &layout);
    let title = pic
        .labels
        .iter()
        .find(|l| l.text.ends_with("INTERNALLY LINKED"))
        .expect("a title");
    assert_eq!(title.text, "PIPEWIRE · FILTER-CHAIN · INTERNALLY LINKED");
    assert!(
        (title.baseline - group.y).abs() < SIZE_TITLE,
        "on the frame's top line"
    );
    assert_eq!(layout.arrows, [(10, 20)], "its monitor ports don't count");
    assert!(layout.places[&20].x > layout.places[&10].x, "right of it");

    // made by a device, as a pro-audio card: framed, no arrow, no maker
    let g = Dump::new()
        .node(10, json!({ "node.link-group": "pro-audio-0", "factory.name": "api.alsa.pcm.sink", "media.class": "Audio/Sink", "device.id": 7 }))
        .audio(11, 10, "input", "playback_AUX0", "AUX0")
        .node(20, json!({ "node.link-group": "pro-audio-0", "factory.name": "api.alsa.pcm.source", "media.class": "Audio/Source", "device.id": 7 }))
        .audio(21, 20, "output", "capture_AUX0", "AUX0")
        .graph();
    let layout = Layout::afresh(&g);
    assert_eq!(layout.frames.len(), 1, "one frame");
    assert!(layout.arrows.is_empty(), "nothing known inside");
    let pic = Picture::of(&g, &layout);
    assert!(
        pic.labels
            .iter()
            .any(|l| l.text == "PRO-AUDIO · INTERNALLY LINKED")
    );

    // a group of which one node has ports: no frame
    let g = Dump::new()
        .node(
            10,
            json!({ "node.link-group": "loopback-3-1", "media.class": "Audio/Sink" }),
        )
        .audio(11, 10, "input", "playback_FL", "FL")
        .node(
            20,
            json!({ "node.link-group": "loopback-3-1", "media.class": "Stream/Output/Audio" }),
        )
        .graph();
    assert!(Layout::afresh(&g).frames.is_empty());
    // the same, its one node shown linked in a chain: no frame either
    let g = Dump::new()
        .node(
            10,
            json!({ "node.link-group": "loopback-3-1", "media.class": "Audio/Sink" }),
        )
        .audio(11, 10, "input", "playback_FL", "FL")
        .node(
            20,
            json!({ "node.link-group": "loopback-3-1", "media.class": "Stream/Output/Audio" }),
        )
        .node(30, json!({ "media.class": "Stream/Output/Audio" }))
        .audio(31, 30, "output", "output_FL", "FL")
        .link(40, (30, 31), (10, 11), "active")
        .graph();
    let layout = Layout::afresh(&g);
    assert!(layout.chains.contains_key(&10), "in a chain");
    assert!(layout.frames.is_empty(), "no frame round one node");
}

#[test]
fn ui_engine_layout_01() {
    let layout = Layout::afresh(&chain_and_strays());
    assert_eq!(
        (
            layout.columns[&20],
            layout.columns[&30],
            layout.columns[&10]
        ),
        (0, 1, 2),
        "a microphone, what records it, the sink"
    );
    // a loop: Bitwig sends to an EQ that returns to Bitwig and plays to a card
    let g = Dump::new()
        .running(
            10,
            Some(40),
            json!({ "media.class": "Stream/Output/Audio" }),
        )
        .audio(11, 10, "output", "out_1", "AUX0")
        .audio(12, 10, "input", "in_1", "AUX0")
        .audio(13, 10, "output", "out_2", "AUX1")
        .running(
            20,
            Some(40),
            json!({ "node.link-group": "eq-1", "media.class": "Audio/Sink" }),
        )
        .audio(21, 20, "input", "playback_FL", "FL")
        .running(
            30,
            Some(40),
            json!({ "node.link-group": "eq-1", "media.class": "Stream/Output/Audio" }),
        )
        .audio(31, 30, "output", "output_FL", "FL")
        .running(
            40,
            Some(40),
            json!({ "device.id": 1, "media.class": "Audio/Sink" }),
        )
        .audio(41, 40, "input", "playback_FL", "FL")
        .link(50, (10, 11), (20, 21), "active")
        .link(51, (30, 31), (10, 12), "active")
        .link(52, (10, 13), (40, 41), "active")
        .graph();
    let layout = Layout::afresh(&g);
    let c = |id| layout.columns[&id];
    assert_eq!(
        (c(10), c(20), c(30)),
        (0, 1, 2),
        "Bitwig, the EQ's sink, its output; the return is the loop"
    );
    assert!(c(40) >= 1);
    assert!(layout.sags.contains_key(&51), "the way back swings below");

    // the same, the EQ's ids lower than Bitwig's: still Bitwig first, the group left to right
    let g = Dump::new()
        .running(
            10,
            Some(40),
            json!({ "media.class": "Stream/Output/Audio" }),
        )
        .audio(11, 10, "output", "out_1", "AUX0")
        .audio(12, 10, "input", "in_1", "AUX0")
        .audio(13, 10, "output", "out_2", "AUX1")
        .running(
            5,
            Some(40),
            json!({ "node.link-group": "eq-1", "media.class": "Audio/Sink" }),
        )
        .audio(6, 5, "input", "playback_FL", "FL")
        .running(
            7,
            Some(40),
            json!({ "node.link-group": "eq-1", "media.class": "Stream/Output/Audio" }),
        )
        .audio(8, 7, "output", "output_FL", "FL")
        .running(
            40,
            Some(40),
            json!({ "device.id": 1, "media.class": "Audio/Sink" }),
        )
        .audio(41, 40, "input", "playback_FL", "FL")
        .link(50, (10, 11), (5, 6), "active")
        .link(51, (7, 8), (10, 12), "active")
        .link(52, (10, 13), (40, 41), "active")
        .graph();
    let layout = Layout::afresh(&g);
    let c = |id| layout.columns[&id];
    assert_eq!((c(10), c(5), c(7)), (0, 1, 2), "whatever the ids");
}

#[test]
fn ui_engine_layout_02() {
    for name in ["typical", "stress", "showcase"] {
        let g = test_graph(name);
        let layout = Layout::afresh_whole(&g);
        for f in layout
            .frames
            .iter()
            .filter(|f| matches!(f.kind, FrameKind::Group(_)))
        {
            // a group's nodes next to each other: none further than a column apart
            let columns: Vec<usize> = f.members.iter().map(|m| layout.columns[m]).collect();
            let (first, last) = (columns.iter().min().unwrap(), columns.iter().max().unwrap());
            assert!(last - first < f.members.len(), "{name}: a group spread out");
            for (id, p) in &layout.places {
                // nothing else in its frame, no block nearer than frame-clear to its line
                let near = p.x < f.x + f.width + FRAME_CLEAR
                    && p.x + BLOCK_WIDTH > f.x - FRAME_CLEAR
                    && p.y < f.y + f.height + FRAME_CLEAR
                    && p.y + p.height > f.y - FRAME_CLEAR;
                assert!(
                    !near || f.members.contains(id),
                    "{name}: block {id} in or nearer than frame-clear to a group not its own"
                );
            }
        }
    }
}

/// Bitwig sends to an EQ that returns to Bitwig and plays to a sink: the return is a loop.
fn a_loop() -> Graph {
    Dump::new()
        .running(10, Some(10), json!({ "media.class": "Audio/Sink" }))
        .audio(11, 10, "input", "playback_FL", "FL")
        .running(20, Some(10), json!({ "node.name": "Bitwig" }))
        .audio(21, 20, "input", "in_1", "AUX0")
        .audio(22, 20, "output", "out_1", "AUX0")
        .audio(23, 20, "output", "out_2", "AUX1")
        .running(30, Some(10), json!({ "node.name": "EQ" }))
        .audio(31, 30, "input", "in_1", "AUX0")
        .audio(32, 30, "output", "out_1", "AUX0")
        .link(60, (20, 23), (30, 31), "active")
        .link(61, (30, 32), (20, 21), "active")
        .link(62, (20, 22), (10, 11), "active")
        .graph()
}

/// Every loop's lowest point, sampled, is `loop-gap` (to a pixel) under the lower of its two
/// blocks; how many loops there are.
fn loops_just_under(g: &Graph, layout: &Layout) -> usize {
    let mut loops = 0;
    for l in g.links.values() {
        let Some(curve) = link_curve_of(g, layout, l.id) else {
            continue;
        };
        if !patchcord::engine::geometry::goes_back(curve[0], curve[3]) {
            continue;
        }
        loops += 1;
        let bottom = |id: u32| layout.places[&id].y + layout.places[&id].height;
        let lower = bottom(l.output_node).max(bottom(l.input_node));
        let lowest = (0..=2000)
            .map(|k| on_curve(&curve, k as f32 / 2000.0)[1])
            .fold(f32::MIN, f32::max);
        assert!(
            (lowest - (lower + LOOP_GAP)).abs() <= 1.0,
            "link {}: lowest at {lowest}, its lower block's bottom {lower}",
            l.id
        );
    }
    loops
}

#[test]
fn ui_engine_link_06() {
    use patchcord::engine::geometry::goes_back;
    // a link whose input is left of its output closes a loop; one whose input is well right of
    // it goes forward, whatever its rows
    assert!(goes_back([500.0, 100.0], [300.0, 100.0]));
    assert!(goes_back([500.0, 100.0], [300.0, 600.0]));
    assert!(!goes_back([300.0, 100.0], [500.0, 100.0]));
    assert!(!goes_back([300.0, 600.0], [500.0, 100.0]));
    // right of it by `loop-reach` at most: still a loop; just past it, forward
    let reach = patchcord::tokens::LOOP_REACH;
    assert!(goes_back([300.0, 100.0], [300.0 + reach, 100.0]));
    assert!(!goes_back([300.0, 100.0], [300.0 + reach + 1.0, 100.0]));
    let g = a_loop();
    let layout = Layout::afresh(&g);
    let back = link_curve_of(&g, &layout, 61).unwrap();
    assert!(
        back[1][1] > back[0][1] && back[1][0] > back[0][0],
        "the return leaves to the right and swings round below"
    );
    assert_eq!(loops_just_under(&g, &layout), 1);
    // every loop on the test graphs, however many there are
    for name in ["typical", "stress"] {
        let g = test_graph(name);
        eprintln!(
            "{name}: {} loops",
            loops_just_under(&g, &Layout::afresh(&g))
        );
    }
}

#[test]
fn ui_engine_layout_05() {
    let g = test_graph("stress");
    let started = std::time::Instant::now();
    let layout = Layout::afresh(&g);
    eprintln!(
        "stress laid out in {:?}, {} blocks, size {:?}",
        started.elapsed(),
        layout.places.len(),
        layout.size()
    );
    assert_eq!(
        layout.places.len(),
        g.nodes
            .values()
            .filter(|n| !n.inputs.is_empty() || !n.outputs.is_empty())
            .count()
    );
    no_overlap(&layout);
}

/// A program `id` (its port `id + 1`) playing into the input `to` of node `node`.
fn plays(d: Dump, id: u32, node: u32, to: u32) -> Dump {
    d.node(
        id,
        json!({ "media.class": "Stream/Output/Audio", "node.name": format!("program {id}") }),
    )
    .audio(id + 1, id, "output", "output_FL", "FL")
    .link(id + 2, (id, id + 1), (node, to), "active")
}

/// A sink `id`, its input `id + 1`, its output `id + 2`.
fn sink(d: Dump, id: u32) -> Dump {
    d.node(id, json!({ "device.id": id, "media.class": "Audio/Sink" }))
        .audio(id + 1, id, "input", "playback_FL", "FL")
        .audio(id + 2, id, "output", "monitor_FL", "FL")
}

/// Rows of chains: a chain of six steps; under it, four programs into a mixer (300) and two
/// into the Scarlett (400), side by side; under them a program into HDMI (500); a microphone
/// and a camera with no link.
fn rows() -> Dump {
    let mut d = Dump::new();
    for k in 0..6u32 {
        let id = 100 + 10 * k;
        d = d
            .node(id, json!({ "node.name": format!("step {k}") }))
            .audio(id + 1, id, "input", "in", "FL")
            .audio(id + 2, id, "output", "out", "FL");
        if k > 0 {
            d = d.link(id + 3, (id - 10, id - 8), (id, id + 1), "active");
        }
    }
    d = sink(d, 300);
    for p in [310, 320, 330, 340] {
        d = plays(d, p, 300, 301);
    }
    d = sink(d, 400);
    for p in [410, 420] {
        d = plays(d, p, 400, 401);
    }
    d = sink(d, 500);
    d = plays(d, 510, 500, 501);
    d.node(
        600,
        json!({ "device.id": 600, "media.class": "Audio/Source" }),
    )
    .audio(601, 600, "output", "capture_FL", "FL")
    .node(
        700,
        json!({ "device.id": 700, "media.class": "Audio/Source" }),
    )
    .audio(701, 700, "output", "capture_FL", "FL")
}

/// How many times a link passes under a block it doesn't end at (UI-ENGINE-LAYOUT-03).
fn links_under(g: &Graph, layout: &Layout) -> usize {
    let mut under = 0;
    for l in g.links.values() {
        let Some(c) = link_curve_of(g, layout, l.id) else {
            continue;
        };
        if patchcord::engine::geometry::goes_back(c[0], c[3]) {
            continue; // a loop swings round below
        }
        for (id, p) in &layout.places {
            if *id == l.output_node || *id == l.input_node {
                continue;
            }
            let hits = (1..80).any(|k| {
                let [x, y] = on_curve(&c, k as f32 / 80.0);
                p.x + 2.0 < x
                    && x < p.x + BLOCK_WIDTH - 2.0
                    && p.y - 4.0 < y
                    && y < p.y + p.height + 4.0
            });
            under += usize::from(hits);
        }
    }
    under
}

/// The nodes whose places differ between two layouts.
fn moved(a: &Layout, b: &Layout) -> Vec<u32> {
    a.places
        .iter()
        .filter(|(id, p)| b.places.get(id).is_some_and(|q| q != *p))
        .map(|(id, _)| *id)
        .collect()
}

#[test]
fn ui_engine_layout_06() {
    let before = Layout::afresh_whole(&rows().graph());
    let row = |id: u32| before.rows[&id];
    assert!(row(100) < row(300) && row(300) == row(400) && row(400) < row(500));

    // a program starts and plays to the Scarlett: its block appears, nothing else moves
    let g = plays(rows(), 430, 400, 401).graph();
    let after = before.update(&g);
    assert_eq!(moved(&before, &after), Vec::<u32>::new());
    assert_eq!(
        links_under(&g, &after),
        0,
        "its place keeps UI-ENGINE-LAYOUT-03"
    );
    assert!(after.places.contains_key(&430));
    assert_eq!(after.rows[&430], row(400), "in the Scarlett's row");

    // the same, no free place in the mixer's row: the rows under it move down, as they are
    let g = plays(rows(), 350, 300, 301).graph();
    let after = before.update(&g);
    assert_eq!(links_under(&g, &after), 0);
    let down = after.places[&500].y - before.places[&500].y;
    assert!(
        down > 0.0 && down % SLOT == 0.0,
        "down by whole positions: {down}"
    );
    for (id, p) in &before.places {
        let q = after.places[id];
        let under = before.rows.get(id).is_none_or(|r| *r > row(300));
        let by = if under { down } else { 0.0 };
        assert_eq!((q.x, q.y), (p.x, p.y + by), "node {id}");
    }

    // a chain grows bigger than the one before it: both stay where they are (the Scarlett's,
    // three, to six: two programs more, and a recorder of its monitor)
    let mut d = rows();
    for p in [430, 440] {
        d = plays(d, p, 400, 401);
    }
    let d = d
        .node(
            460,
            json!({ "media.class": "Stream/Input/Audio", "node.name": "recorder" }),
        )
        .audio(461, 460, "input", "input_FL", "FL")
        .link(462, (400, 402), (460, 461), "active");
    let after = before.update(&d.graph());
    assert_eq!(moved(&before, &after), Vec::<u32>::new());

    // a node goes away: the others stay, its place left empty
    let mut g = rows().graph();
    for id in [320, 600] {
        g.nodes.remove(&id);
    }
    let after = before.update(&g);
    assert_eq!(moved(&before, &after), Vec::<u32>::new());
    assert!(!after.places.contains_key(&320) && !after.places.contains_key(&600));

    // the program between HDMI and nothing goes away: HDMI, left with no link, moves under
    // «not linked»; the others stay
    let mut g = rows().graph();
    g.nodes.remove(&510);
    let after = before.update(&g);
    assert_eq!(moved(&before, &after), vec![500]);
    assert!(after.places[&500].y > after.not_linked.unwrap());

    // the microphone under «not linked» starts playing to HDMI: it goes to HDMI's chain as a
    // new node, its place under the line left empty; the others stay, the camera under the
    // line moved down with it where HDMI's row grows
    let g = rows().link(900, (600, 601), (500, 501), "active").graph();
    let after = before.update(&g);
    assert_eq!(after.rows[&600], row(500), "in HDMI's row");
    assert!(after.places[&600].y < after.not_linked.unwrap());
    let down = after.not_linked.unwrap() - before.not_linked.unwrap();
    for (id, p) in &before.places {
        let q = after.places[id];
        if *id != 600 {
            let by = if before.rows.contains_key(id) {
                0.0
            } else {
                down
            };
            assert_eq!((q.x, q.y), (p.x, p.y + by), "node {id}");
        }
    }
    assert!(
        !after
            .places
            .iter()
            .any(|(id, q)| !after.rows.contains_key(id) && q.x == before.places[&600].x),
        "its place under the line left empty"
    );

    // a recorder comes and records the camera under «not linked»: a row of their own under the
    // others, chain-gap under the lowest; the chains stay, the microphone under the line moved
    // down with it
    let g = rows()
        .node(
            800,
            json!({ "media.class": "Stream/Input/Audio", "node.name": "recorder" }),
        )
        .audio(801, 800, "input", "input_FL", "FL")
        .link(802, (700, 701), (800, 801), "active")
        .graph();
    let after = before.update(&g);
    let down = after.not_linked.unwrap() - before.not_linked.unwrap();
    for (id, p) in &before.places {
        let q = after.places[id];
        if *id != 700 {
            let by = if before.rows.contains_key(id) {
                0.0
            } else {
                down
            };
            assert_eq!((q.x, q.y), (p.x, p.y + by), "node {id}");
        }
    }
    assert_eq!(after.rows[&700], after.rows[&800], "one row");
    let lowest = before
        .rows
        .keys()
        .map(|id| before.places[id].y + before.places[id].height)
        .fold(0.0, f32::max);
    let top = after.places[&700].y.min(after.places[&800].y);
    assert_eq!(top, lowest + CHAIN_GAP, "chain-gap under the lowest row");

    // a stream appears, not yet linked, its id lower than all: the first free place under «not
    // linked», beside the camera, not first by id; the others stay
    let g = rows()
        .node(
            5,
            json!({ "media.class": "Stream/Output/Audio", "node.name": "stream" }),
        )
        .audio(6, 5, "output", "output_FL", "FL")
        .graph();
    let after = before.update(&g);
    assert_eq!(moved(&before, &after), Vec::<u32>::new());
    assert_eq!(
        after.places[&5].y, before.places[&600].y,
        "in the first row"
    );
    assert!(
        after.places[&5].x > before.places[&700].x,
        "after the others"
    );

    // a program whose link to the headphones would pass under Easy Effects wherever it stood
    // in the row: right under the row, never further (seen live)
    let ee = || {
        let mut d = Dump::new();
        d = sink(d, 20);
        d = d
            .node(
                30,
                json!({ "node.name": "ee one", "node.link-group": "ee_sink_group" }),
            )
            .audio(31, 30, "input", "input_FL", "FL")
            .audio(32, 30, "output", "output_FL", "FL")
            .node(
                40,
                json!({ "node.name": "ee two", "node.link-group": "ee_sink_group" }),
            )
            .audio(41, 40, "input", "input_FL", "FL")
            .audio(42, 40, "output", "output_FL", "FL");
        d = sink(d, 50);
        d = plays(d, 10, 20, 21);
        d = plays(d, 13, 20, 21);
        d.link(60, (20, 22), (30, 31), "active")
            .link(61, (30, 32), (40, 41), "active")
            .link(62, (40, 42), (50, 51), "active")
    };
    let before = Layout::afresh_whole(&ee().graph());
    let g = plays(ee(), 70, 50, 51).graph();
    let after = before.update(&g);
    let reach = before
        .places
        .values()
        .map(|p| p.y + p.height)
        .fold(0.0, f32::max);
    // the row's whole positions begin where its blocks do: under a group's frame's room
    let grid = before.places[&10].y.rem_euclid(SLOT);
    assert!(
        after.places[&70].y <= grid + ((reach - grid + 26.0) / SLOT).ceil() * SLOT,
        "fooyin at {} under a row reaching {reach}",
        after.places[&70].y
    );
    assert_eq!(links_under(&g, &after), 0);
    let before = Layout::afresh_whole(&rows().graph());

    // the mixer's ports come, sixteen more: it stays where it stands, as tall as its ports; the
    // rows under it move down by whole positions, each as it is (seen live: Carla's equalizer)
    let mut d = rows();
    for k in 0..16u32 {
        d = d.audio(380 + k, 300, "input", &format!("aux_{k}"), "FL");
    }
    let g = d.graph();
    let after = before.update(&g);
    let tall = Layout::afresh_whole(&g).places[&300].height;
    assert!(tall > before.places[&300].height);
    assert_eq!(after.places[&300].height, tall, "as tall as its ports");
    assert_eq!(
        (after.places[&300].x, after.places[&300].y),
        (before.places[&300].x, before.places[&300].y),
        "where it stood"
    );
    let down = after.places[&500].y - before.places[&500].y;
    assert!(
        down > 0.0 && down % SLOT == 0.0,
        "down by whole positions: {down}"
    );
    for (id, p) in &before.places {
        let q = after.places[id];
        let under = before.rows.get(id).is_none_or(|r| *r > row(300));
        assert_eq!(
            (q.x, q.y),
            (p.x, p.y + if under { down } else { 0.0 }),
            "node {id}"
        );
    }
    assert_eq!(links_under(&g, &after), 0);

    // under «not linked»: a node there gets its ports later; the row under its own moves down
    let alone = |more: bool| {
        let mut d = rows()
            .node(650, json!({ "node.name": "equalizer" }))
            .audio(651, 650, "input", "events-in", "FL")
            .audio(652, 650, "output", "events-out", "FL");
        for k in 0..8u32 {
            let id = 800 + 2 * k;
            d = d
                .node(
                    id,
                    json!({ "device.id": id, "media.class": "Audio/Source" }),
                )
                .audio(id + 1, id, "output", "capture_FL", "FL");
        }
        if more {
            for k in 0..4u32 {
                d = d.audio(653 + k, 650, "input", &format!("Input {k}"), "FL");
            }
        }
        d.graph()
    };
    let before = Layout::afresh_whole(&alone(false));
    let g = alone(true);
    let after = before.update(&g);
    let p = before.places[&650];
    let q = after.places[&650];
    assert_eq!((q.x, q.y), (p.x, p.y), "where it stood");
    assert_eq!(q.height, Layout::afresh_whole(&g).places[&650].height);
    for (id, b) in &before.places {
        let a = after.places[id];
        if *id != 650 {
            assert!(
                a.x != q.x
                    || a.y + a.height + BLOCK_GAP <= q.y
                    || q.y + q.height + BLOCK_GAP <= a.y,
                "node {id} clear of it"
            );
        }
        if b.y <= p.y || before.rows.contains_key(id) {
            assert_eq!(
                (a.x, a.y),
                (b.x, b.y),
                "node {id} above or in its row stays"
            );
        }
    }
    let under: Vec<f32> = before
        .places
        .iter()
        .filter(|(id, b)| !before.rows.contains_key(id) && b.y > p.y)
        .map(|(id, b)| after.places[id].y - b.y)
        .collect();
    assert!(!under.is_empty(), "a row under it");
    assert!(
        under
            .iter()
            .all(|d| *d == under[0] && *d > 0.0 && d % SLOT == 0.0),
        "the row under moved down as it is: {under:?}"
    );

    // a chain all new comes on a graph laid out already: its search too stops past
    // layout-stop (QUALITY-PERFORMANCE-LAYOUT-01); stopped at once, its places as settled,
    // not as the whole search finds them
    let small = Dump::new()
        .node(1, json!({ "node.name": "x" }))
        .audio(2, 1, "output", "out", "FL")
        .node(3, json!({ "node.name": "y" }))
        .audio(4, 3, "input", "in", "FL")
        .link(5, (1, 2), (3, 4), "active");
    let laid = Layout::afresh_whole(&small.graph());
    let g = common::test_graph("typical");
    assert_ne!(
        laid.update_within(&g, &|| false).places,
        laid.update_within(&g, &|| true).places,
        "the all-new chains' search stopped"
    );
    let before = Layout::afresh_whole(&rows().graph());

    // a node joins two chains into one: laid out afresh
    let g = rows().link(900, (410, 411), (300, 301), "active").graph();
    let after = before.update(&g);
    assert_eq!(after.places, Layout::afresh(&g).places);

    // on the test graphs: a node at the end of a chain goes, a program comes to a sink
    for name in ["typical", "stress", "showcase"] {
        let g = test_graph(name);
        let before = Layout::afresh_whole(&g);
        let end = g
            .nodes
            .values()
            .filter(|n| {
                before.chains.contains_key(&n.id)
                    && !g.links.values().any(|l| l.output_node == n.id)
            })
            .find(|n| {
                // what plays into it keeps a link of its own
                g.links.values().filter(|l| l.input_node == n.id).all(|l| {
                    g.links.values().any(|o| {
                        o.input_node != n.id
                            && (o.output_node == l.output_node || o.input_node == l.output_node)
                    })
                })
            })
            .map(|n| n.id)
            .expect("a node at the end of a chain");
        let mut fewer = g.clone();
        fewer.nodes.remove(&end);
        let after = before.update(&fewer);
        assert_eq!(
            moved(&before, &after),
            Vec::<u32>::new(),
            "{name}: {end} gone"
        );

        // a program comes, playing to a sink in a chain: nothing moves but the rows under it,
        // each as it is; or, where no place in or right under its row keeps the rules, the
        // graph laid out afresh
        let sink = g
            .nodes
            .values()
            .find(|n| n.class.as_deref() == Some("Audio/Sink") && before.chains.contains_key(&n.id))
            .expect("a sink in a chain");
        let more = plays(common::test_dump(name), 90_000, sink.id, sink.inputs[0]);
        let g = more.graph();
        let after = before.update(&g);
        assert_eq!(
            links_under(&g, &after),
            0,
            "{name}: its place keeps UI-ENGINE-LAYOUT-03"
        );
        if after.places == Layout::afresh(&g).places {
            eprintln!("{name}: no place for the program in or under its row: laid out afresh");
            continue;
        }
        let row = before.rows[&sink.id];
        let downs: std::collections::BTreeSet<i64> = before
            .places
            .iter()
            .map(|(id, p)| {
                let q = after.places[id];
                assert_eq!(q.x, p.x, "{name}: node {id} in its column");
                let under = before.rows.get(id).is_none_or(|r| *r > row);
                assert!(
                    under || q.y == p.y,
                    "{name}: node {id} above or beside stays"
                );
                (q.y - p.y) as i64
            })
            .collect();
        assert!(
            downs.len() <= 2,
            "{name}: the rows under, each moved as it is: {downs:?}"
        );
    }

    // a group's node comes, unlinked: kept where they stand, a player outside the group would be
    // nearer its frame than frame-clear; the graph laid out afresh instead, none near it
    // (UI-ENGINE-LAYOUT-02)
    let combined = |with: bool| {
        let g = "combine-sink-1-2";
        let mut d = Dump::new()
            .client(5, json!({ "application.name": "pipewire" }))
            .client(6, json!({ "application.name": "Player" }));
        if with {
            d = d
                .node(20, json!({ "media.class": "Stream/Output/Audio", "node.link-group": g, "client.id": 5 }))
                .audio(21, 20, "output", "output_FL", "FL")
                .audio(22, 20, "output", "output_FR", "FR");
        }
        d.node(
            30,
            json!({ "media.class": "Stream/Output/Audio", "node.link-group": g, "client.id": 5 }),
        )
        .audio(31, 30, "output", "output_FL", "FL")
        .audio(32, 30, "output", "output_FR", "FR")
        .node(
            40,
            json!({ "media.class": "Audio/Sink", "node.description": "Effects" }),
        )
        .audio(41, 40, "input", "playback_FL", "FL")
        .audio(42, 40, "input", "playback_FR", "FR")
        .audio(43, 40, "output", "monitor_FL", "FL")
        .audio(44, 40, "output", "monitor_FR", "FR")
        .node(
            50,
            json!({ "media.class": "Stream/Output/Audio", "node.link-group": g, "client.id": 5 }),
        )
        .audio(51, 50, "output", "output_FL", "FL")
        .audio(52, 50, "output", "output_FR", "FR")
        .node(
            60,
            json!({ "media.class": "Stream/Output/Audio", "client.id": 6 }),
        )
        .audio(61, 60, "output", "output_FL", "FL")
        .audio(62, 60, "output", "output_FR", "FR")
        .node(70, json!({ "node.description": "Filter" }))
        .audio(71, 70, "input", "input_FL", "FL")
        .audio(72, 70, "input", "input_FR", "FR")
        .audio(73, 70, "output", "output_FL", "FL")
        .audio(74, 70, "output", "output_FR", "FR")
        .link(80, (50, 51), (40, 41), "active")
        .link(81, (50, 52), (40, 42), "active")
        .link(82, (40, 43), (70, 71), "active")
        .link(83, (40, 44), (70, 72), "active")
        .link(84, (60, 61), (40, 41), "active")
        .link(85, (60, 62), (40, 42), "active")
        .graph()
    };
    let after = Layout::afresh(&combined(false)).update(&combined(true));
    for f in &after.frames {
        for (id, p) in &after.places {
            let near = p.x < f.x + f.width + FRAME_CLEAR
                && p.x + BLOCK_WIDTH > f.x - FRAME_CLEAR
                && p.y < f.y + f.height + FRAME_CLEAR
                && p.y + p.height > f.y - FRAME_CLEAR;
            assert!(
                f.members.contains(id) || !near,
                "block {id} nearer than frame-clear to a group not its own"
            );
        }
    }
}

/// Every block at a whole position of its chain; no link passing under a block it doesn't end
/// at (UI-ENGINE-LAYOUT-03).
#[test]
fn ui_engine_layout_03() {
    for name in ["typical", "stress", "showcase"] {
        let g = test_graph(name);
        let layout = Layout::afresh_whole(&g);
        let mut tops: std::collections::BTreeMap<u32, f32> = Default::default();
        for (id, chain) in &layout.chains {
            let y = layout.places[id].y;
            let t = tops.entry(*chain).or_insert(y);
            *t = t.min(y);
        }
        for (id, chain) in &layout.chains {
            let off = (layout.places[id].y - tops[chain]) / SLOT;
            assert!(
                (off - off.round()).abs() < 1e-3,
                "{name}: node {id} between positions"
            );
        }
        let under = links_under(&g, &layout);
        eprintln!("{name}: {under} times a link passes under a block it doesn't end at");
        assert_eq!(under, 0, "{name}: links under blocks they don't end at");

        // where its links are shortest and its chain highest: none better moved alone
        assert_eq!(
            Layout::better_alone(&g),
            Vec::<u32>::new(),
            "{name}: blocks that would stand better elsewhere"
        );

        // the same anywhere: the graph's objects in another order, the same places
        let mut dump = common::test_dump(name);
        dump.0.reverse();
        assert_eq!(
            Layout::afresh_whole(&dump.graph()).places,
            layout.places,
            "{name}: objects in another order"
        );
    }
}

#[test]
fn ui_engine_area_04() {
    let reason = "error changing node state: Device or resource busy";
    let g = Dump::new()
        .object(
            10,
            "Node",
            json!({ "device.id": 1, "media.class": "Audio/Sink" }),
            json!({ "state": "error", "error": reason }),
        )
        .audio(11, 10, "input", "playback_FL", "FL")
        .graph();
    let layout = Layout::afresh_whole(&g);
    let pic = Picture::of(&g, &layout);
    let drawn = pic.drawn();
    let frame = drawn
        .iter()
        .find(|d| *d.owner == Owner::Node(10) && d.part == Part::Line)
        .unwrap();
    assert_eq!(frame.look, Look::solid(ERROR), "its frame in error");
    // a cross at its middle, over everything in its block: drawn after its ports
    let place = layout.places[&10];
    let mid = [place.x + BLOCK_WIDTH / 2.0, place.y + place.height / 2.0];
    let cross = drawn
        .iter()
        .rposition(|d| {
            *d.owner == Owner::Node(10) && d.look == Look::solid(ERROR) && d.part == Part::Plain
        })
        .expect("a cross");
    let last_port = drawn
        .iter()
        .rposition(|d| matches!(d.owner, Owner::Port(10, _)))
        .unwrap();
    assert!(cross > last_port, "over everything in its block");
    let first = pic
        .vertices
        .iter()
        .position(|v| v.element == cross as u32)
        .unwrap();
    assert!(
        first as u32 >= pic.marks_from,
        "drawn over the graph's text too"
    );
    let ring = &drawn[cross].points;
    let centre = ring[0]; // a filled shape starts at its middle
    assert!(
        (centre[0] - mid[0]).abs() < 0.01 && (centre[1] - mid[1]).abs() < 8.0,
        "at its middle"
    );
    // a disc `error-mark-node` across: the element in error that fans from the middle
    let disc = drawn
        .iter()
        .find(|d| {
            *d.owner == Owner::Node(10)
                && d.look == Look::solid(ERROR)
                && d.part == Part::Plain
                && (d.points[0][0] - mid[0]).abs() < 0.01
                && (d.points[0][1] - mid[1]).abs() < 8.0
        })
        .expect("the disc");
    // the same element edges the reason's box, whose corners stand farther than 15 px
    let reach = disc
        .points
        .iter()
        .map(|p| (p[0] - centre[0]).hypot(p[1] - centre[1]))
        .filter(|d| *d < 15.0)
        .fold(0.0, f32::max);
    assert!(
        (reach - patchcord::tokens::ERROR_MARK_NODE[0] / 2.0).abs() < 0.01,
        "error-mark-node across: {reach}"
    );
    // PipeWire's reason under it, on one line, whole in a tooltip, over the graph's text
    let label = pic
        .mark_labels
        .iter()
        .find(|l| l.owner == Owner::Node(10) && l.text == reason)
        .expect("the reason");
    assert!(label.centred && label.baseline > centre[1] && !label.wrap && label.tip);
    assert_eq!(label.colour, ERROR);
    assert_eq!(
        label.size,
        patchcord::tokens::SIZE_ERROR_NODE,
        "size-error-node"
    );
    // on a box as wide as the reason measured in the font it is drawn in, 8 px each side, no
    // wider than the block less 12 px each side (INTEGRATION-DESKTOP-FONTS-01)
    let box_width = |reason: &str| {
        let g = Dump::new()
            .object(
                10,
                "Node",
                json!({ "device.id": 1, "media.class": "Audio/Sink" }),
                json!({ "state": "error", "error": reason }),
            )
            .audio(11, 10, "input", "playback_FL", "FL")
            .graph();
        let pic = Picture::of(&g, &Layout::afresh_whole(&g));
        let drawn = pic.drawn();
        let boxed = drawn
            .iter()
            .find(|d| {
                *d.owner == Owner::Node(10) && d.look == Look::solid(patchcord::tokens::TIP_GROUND)
            })
            .expect("a box under the reason");
        let xs = boxed.points.iter().map(|p| p[0]);
        xs.clone().fold(f32::MIN, f32::max) - xs.fold(f32::MAX, f32::min)
    };
    // the width the reason takes shaped in `font-sans`, as the renderer draws it
    let (size, mut fonts) = (label.size, common::font_system());
    for reason in [reason, "Device or resource busy", "busy"] {
        let shaped = patchcord::render::picture::Label::new(
            reason,
            patchcord::render::picture::Face::Sans,
            size,
            ERROR,
            [0.0, 0.0],
            1000.0,
        );
        let measured = patchcord::render::text::shape(&mut fonts, &shaped, false).width;
        let want = (measured + 16.0).min(BLOCK_WIDTH - 24.0);
        let width = box_width(reason);
        assert!(
            (width - want).abs() < 1.0,
            "{reason}: {width} for {measured} measured"
        );
    }

    // PipeWire gave no reason: the cross alone
    let g = Dump::new()
        .object(
            10,
            "Node",
            json!({ "device.id": 1, "media.class": "Audio/Sink" }),
            json!({ "state": "error" }),
        )
        .audio(11, 10, "input", "playback_FL", "FL")
        .graph();
    let pic = Picture::of(&g, &Layout::afresh_whole(&g));
    let crosses = pic
        .drawn()
        .iter()
        .filter(|d| {
            *d.owner == Owner::Node(10) && d.look == Look::solid(ERROR) && d.part == Part::Plain
        })
        .count();
    assert_eq!(crosses, 1, "a cross with no reason under it");
    assert!(pic.mark_labels.is_empty());

    // a short reason: its box as wide as it, not the block
    let g = Dump::new()
        .object(
            10,
            "Node",
            json!({ "device.id": 1, "media.class": "Audio/Sink" }),
            json!({ "state": "error", "error": "busy" }),
        )
        .audio(11, 10, "input", "playback_FL", "FL")
        .graph();
    let pic = Picture::of(&g, &Layout::afresh_whole(&g));
    let ground = patchcord::tokens::TIP_GROUND;
    let boxed = pic
        .drawn()
        .into_iter()
        .find(|d| d.look == Look::solid(ground))
        .expect("a box under the reason");
    let [l, _, r, _] = common::bounds(&boxed.points);
    assert!(r - l < 60.0, "as wide as «busy»: {}", r - l);
}

/// A chain far longer than any real one, laid out on a thread with a small stack: the layout's
/// walk keeps its own stack, so how long a chain is never overflows the thread's (review of
/// d62c290). Checks no single requirement.
#[test]
fn a_long_chain_on_a_small_stack() {
    let mut d = Dump::new();
    let n = 3000u32;
    for k in 0..n {
        let id = 10 + k * 10;
        d = d
            .node(id, json!({ "node.description": format!("filter {k}") }))
            .audio(id + 1, id, "input", "in", "FL")
            .audio(id + 2, id, "output", "out", "FL");
        if k > 0 {
            d = d.link(id + 3, (id - 10, id - 8), (id, id + 1), "active");
        }
    }
    let g = d.graph();
    let laid = std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(move || Layout::afresh(&g).places.len())
        .unwrap()
        .join()
        .expect("laid out, its stack not overflowed");
    assert_eq!(laid, n as usize);
}
