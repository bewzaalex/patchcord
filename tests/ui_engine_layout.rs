//! spec/ui/engine.md, «What is shown», «Areas, drivers and groups», «Layout»: where blocks
//! stand, on small made-up graphs and on the test graphs.

mod common;

use common::{Dump, test_graph};
use patchcord::engine::geometry::{BLOCK_WIDTH, link_curve_of, on_curve};
use patchcord::engine::layout::{Area, Band, FrameKind, Layout};
use patchcord::model::Graph;
use patchcord::tokens::LOOP_GAP;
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
fn small() -> Graph {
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
    let layout = Layout::afresh(&small());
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
    let layout = Layout::afresh(&small());
    assert_eq!(layout.bands[&30].area(), Area::Active);
    assert_eq!(layout.bands[&70], Band::Asleep, "linked, no driver runs it");
    assert_eq!(layout.bands[&60], Band::Asleep);
    assert_eq!(layout.bands[&80], Band::NotLinked);
    let titles: Vec<Area> = layout.titles.iter().map(|t| t.0).collect();
    assert_eq!(
        titles,
        [Area::Active, Area::Asleep, Area::NotLinked],
        "top to bottom"
    );
    let top = |id: u32| layout.places[&id].y;
    assert!(top(30) < top(70) && top(70) < top(80));
}

#[test]
fn ui_engine_area_02() {
    let g = Dump::new()
        .running(10, Some(10), json!({ "device.id": 1 }))
        .audio(11, 10, "input", "playback_FL", "FL")
        .running(20, Some(20), json!({ "device.id": 2 }))
        .audio(21, 20, "input", "playback_FL", "FL")
        .running(30, None, json!({ "device.id": 3 }))
        .audio(31, 30, "input", "playback_FL", "FL")
        .graph();
    let layout = Layout::afresh(&g);
    let drivers: Vec<&FrameKind> = layout.frames.iter().map(|f| &f.kind).collect();
    assert_eq!(
        drivers,
        [
            &FrameKind::Driver(Some(10)),
            &FrameKind::Driver(Some(20)),
            &FrameKind::Driver(None)
        ],
        "one frame a driver, and one for a driver not named"
    );
    // a driver gone, its id now a link's: as no driver named
    let g = Dump::new()
        .running(
            201,
            Some(91),
            json!({ "media.class": "Stream/Input/Audio" }),
        )
        .audio(202, 201, "input", "input_FL", "FL")
        .link(91, (300, 301), (201, 202), "init")
        .graph();
    let layout = Layout::afresh(&g);
    assert_eq!(
        layout.frames.iter().map(|f| &f.kind).collect::<Vec<_>>(),
        [&FrameKind::Driver(None)],
        "a driver id that names no node"
    );
    for f in &layout.frames {
        for (id, p) in &layout.places {
            let inside = p.y >= f.y && p.y + p.height <= f.y + f.height;
            assert_eq!(
                inside,
                f.members.contains(id),
                "one driver's nodes never in another's frame"
            );
        }
    }
}

#[test]
fn ui_engine_area_03() {
    // a filter-chain: its sink takes the sound in, its output stream sends it on
    let g = Dump::new()
        .node(
            10,
            json!({ "node.link-group": "filter-chain-12", "media.class": "Audio/Sink" }),
        )
        .audio(11, 10, "input", "playback_FL", "FL")
        .node(
            20,
            json!({ "node.link-group": "filter-chain-12", "media.class": "Stream/Output/Audio" }),
        )
        .audio(21, 20, "output", "output_FL", "FL")
        .node(30, json!({ "media.class": "Stream/Output/Audio" }))
        .audio(31, 30, "output", "output_FL", "FL")
        .link(40, (30, 31), (10, 11), "paused")
        .graph();
    let layout = Layout::afresh(&g);
    let group = layout
        .frames
        .iter()
        .find(|f| matches!(&f.kind, FrameKind::Group(k) if k == "filter-chain-12"))
        .expect("a group's frame");
    assert_eq!(group.members.len(), 2);
    assert_eq!(
        layout.arrows,
        [(10, 20)],
        "from the node that takes the sound in to the one that sends it on"
    );
}

#[test]
fn ui_engine_layout_01() {
    let layout = Layout::afresh(&small());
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
}

#[test]
fn ui_engine_layout_02() {
    for name in ["typical", "stress"] {
        let g = test_graph(name);
        let layout = Layout::afresh(&g);
        for f in layout
            .frames
            .iter()
            .filter(|f| matches!(f.kind, FrameKind::Group(_)))
        {
            for (id, p) in &layout.places {
                let inside = p.x >= f.x
                    && p.x + BLOCK_WIDTH <= f.x + f.width
                    && p.y >= f.y
                    && p.y + p.height <= f.y + f.height;
                assert!(
                    !inside || f.members.contains(id),
                    "{name}: block {id} inside a group not its own"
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
        if curve[3][0] > curve[0][0] + 40.0 {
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
    let g = a_loop();
    let layout = Layout::afresh(&g);
    let back = link_curve_of(&g, &layout, 61).unwrap();
    assert!(
        back[1][1] > back[0][1] && back[1][0] > back[0][0],
        "the return leaves to the right and swings round below"
    );
    assert_eq!(loops_just_under(&g, &layout), 1);
    // the stress graph's loops join blocks far apart in one column
    let g = test_graph("stress");
    assert!(loops_just_under(&g, &Layout::afresh(&g)) > 0);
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

#[test]
fn ui_engine_layout_06() {
    let g = small();
    let before = Layout::afresh(&g);
    // a node goes away: the others stay
    let mut fewer = g.clone();
    fewer.nodes.remove(&80);
    let after = before.update(&fewer);
    for (id, p) in &after.places {
        assert_eq!(Some(p), before.places.get(id), "node {id} kept its place");
    }
    assert!(!after.places.contains_key(&80));
}

/// A group's frame stays below its area's title line (UI-ENGINE-AREA-01, 03).
#[test]
fn ui_engine_area_03_frame_below_the_title() {
    for name in ["typical", "stress"] {
        let g = test_graph(name);
        let layout = Layout::afresh(&g);
        for f in layout
            .frames
            .iter()
            .filter(|f| matches!(f.kind, FrameKind::Group(_)))
        {
            let title = layout
                .titles
                .iter()
                .filter(|(_, y)| *y <= f.y)
                .map(|(_, y)| *y)
                .fold(f32::MIN, f32::max);
            assert!(
                f.y >= title + 20.0,
                "{name}: a group's frame at {} crosses its area's line at {}",
                f.y,
                title + 20.0
            );
        }
    }
}
