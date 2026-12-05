//! spec/ui/engine.md, «What is shown», «Areas, drivers and groups», «Layout»: where blocks
//! stand, on small made-up graphs and on the test graphs.

mod common;

use common::{Dump, test_graph};
use patchcord::engine::geometry::BLOCK_WIDTH;
use patchcord::engine::layout::{Area, Band, FrameKind, Layout, links_too_near};
use patchcord::model::Graph;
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

/// Links too near a port they don't end at, recorded for each test graph: the layout may find
/// fewer, never more (UI-ENGINE-LAYOUT-04).
const TOO_NEAR: [(&str, usize); 2] = [("typical", 8), ("stress", 652)];

#[test]
fn ui_engine_layout_04() {
    for (name, recorded) in TOO_NEAR {
        let g = test_graph(name);
        // every pass of the search, so the count doesn't hang on the machine's load
        let layout = Layout::afresh_whole(&g);
        no_overlap(&layout);
        let near = links_too_near(&g, &layout).len();
        assert!(
            near <= recorded,
            "{name}: {near} links too near a port, more than {recorded}"
        );
    }
}

#[test]
fn ui_engine_link_05() {
    for (name, _) in TOO_NEAR {
        let g = test_graph(name);
        let near = links_too_near(&g, &Layout::afresh_whole(&g));
        eprintln!(
            "{name}: {} of {} links pass too near a port",
            near.len(),
            g.links.len()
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

#[test]
fn ui_engine_area_02_clock() {
    use patchcord::model::DriverClock;
    use patchcord::render::picture::clock_title;
    let clock = |denom, quantum| DriverClock {
        rate: (1, denom),
        quantum,
    };
    assert_eq!(
        clock_title(&clock(48000, 1024), false),
        "48 kHz · quantum 1024 · 21.3 ms"
    );
    assert_eq!(
        clock_title(&clock(44100, 512), false),
        "44.1 kHz · quantum 512 · 11.6 ms"
    );
}
