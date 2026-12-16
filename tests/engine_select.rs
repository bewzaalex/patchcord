//! Selecting and finding: spec/ui/engine.md «Selection», spec/behavior/engine.md «Selecting»
//! and «Finding», on small made-up graphs and the test graphs.

mod common;

use common::{Dump, near, test_graph};
use patchcord::engine::geometry::{BLOCK_WIDTH, link_curve_of, on_curve, port_dot};
use patchcord::engine::hit::hit;
use patchcord::engine::layout::Layout;
use patchcord::engine::select::{Focus, Selection, find};
use patchcord::render::picture::{Face, Look, Owner, Part, Picture};
use patchcord::tokens::*;
use serde_json::json;

/// Where in a picture's order the ring round the dot at `dot` is drawn, if it is.
fn ring_at(drawn: &[patchcord::render::picture::Drawn], dot: [f32; 2]) -> Option<usize> {
    drawn.iter().position(|d| {
        d.look == Look::solid(PORT_DOT_RING)
            && d.points
                .iter()
                .any(|p| near(p[0], dot[0]) && near(p[1], dot[1]))
    })
}

#[test]
fn ui_engine_select_01() {
    let g = common::playing_and_recorded();
    let f = Focus::of_selection(&g, Selection::Node(10));
    assert_eq!(f.chosen_node, Some(10));
    assert_eq!(
        f.chosen_links.iter().copied().collect::<Vec<_>>(),
        [40, 41],
        "every link of it, in and out"
    );
    assert!(
        !f.dimmed(20) && !f.dimmed(30),
        "the nodes it is linked to stay as they are"
    );
    assert!(f.dimmed(50), "everything else is dimmed");
    // its links under the blocks, as any link; a link selected itself over them
    let layout = Layout::afresh(&g);
    let node = Picture::chosen(&g, &layout, &f);
    assert!(
        node.under_blocks_until > 0,
        "the node's links drawn under the blocks"
    );
    let link = Picture::chosen(&g, &layout, &Focus::of_selection(&g, Selection::Link(40)));
    assert_eq!(link.under_blocks_until, 0, "a selected link over them");
    // drawn: its frame in `selected`, `frame-line-selected` thick, round its block
    let place = layout.places[&10];
    let drawn = node.drawn();
    // the frame at its top left, above its first port, where no link comes
    let side = place.y - 2.0..place.y + 20.0;
    let left = drawn
        .iter()
        .filter(|d| d.look == Look::solid(SELECTED))
        .flat_map(|d| d.points.iter())
        .filter(|p| side.contains(&p[1]))
        .map(|p| p[0])
        .fold(f32::MAX, f32::min);
    assert!(
        near(left, place.x - FRAME_LINE_SELECTED / 2.0),
        "{left} against {}: frame-line-selected thick",
        place.x
    );
    // its dots over its frame's line, their rings whole: each ring drawn after the frame
    let frame = drawn
        .iter()
        .position(|d| {
            d.look == Look::solid(SELECTED) && d.points.iter().any(|p| side.contains(&p[1]))
        })
        .unwrap();
    for p in [11, 12] {
        let dot = port_dot(&g, &layout, p).unwrap();
        let ring = ring_at(&drawn, dot).unwrap_or_else(|| panic!("port {p}'s ring drawn"));
        assert!(ring > frame, "port {p}'s ring over the frame");
    }
    // what is dimmed: faded, grey, dotted
    let whole = Picture::of(&g, &layout);
    let looks = whole.looks(&f);
    let dimmed_lines: Vec<Look> = whole
        .drawn()
        .iter()
        .zip(&looks)
        .filter(|(d, _)| *d.owner == Owner::Node(50) && d.part == Part::Line)
        .map(|(_, l)| *l)
        .collect();
    assert!(!dimmed_lines.is_empty());
    assert!(
        dimmed_lines
            .iter()
            .all(|l| *l == Look::of(TEXT_DIM, DIM, DIM_DASH)),
        "the microphone's frame grey, faded, dotted"
    );

    // a group's frame and its arrow: dashed group-dash; dimmed, faded and grey, their dashes
    // kept, so the group still reads as one; a link dimmed beside them dotted
    let g = Dump::new()
        .client(5, json!({ "application.name": "pipewire" }))
        .node(10, json!({ "node.link-group": "filter-chain-12", "media.class": "Audio/Sink", "client.id": 5 }))
        .audio(11, 10, "input", "playback_FL", "FL")
        .node(20, json!({ "node.link-group": "filter-chain-12", "media.class": "Stream/Output/Audio", "client.id": 5 }))
        .audio(21, 20, "output", "output_FL", "FL")
        .node(30, json!({ "media.class": "Stream/Output/Audio" }))
        .audio(31, 30, "output", "output_FL", "FL")
        .link(40, (30, 31), (10, 11), "active")
        .node(50, json!({ "device.id": 2, "media.class": "Audio/Source" }))
        .audio(51, 50, "output", "capture_MONO", "MONO")
        .graph();
    let pic = Picture::of(&g, &Layout::afresh(&g));
    let lines_of = |looks: &[Look], frame: bool| -> Vec<Look> {
        pic.drawn()
            .iter()
            .zip(looks)
            .filter(|(d, _)| d.part == Part::Line)
            .filter(|(d, _)| match d.owner {
                Owner::GroupFrame(_) => frame,
                Owner::Arrow(..) => !frame,
                _ => false,
            })
            .map(|(_, l)| *l)
            .collect()
    };
    let as_is = pic.looks(&Focus::default());
    assert_eq!(
        lines_of(&as_is, true),
        [Look::of(GROUP_LINE, 1.0, GROUP_DASH)],
        "its frame"
    );
    assert_eq!(
        lines_of(&as_is, false),
        [Look::of(TEXT_DIM, 1.0, GROUP_DASH)],
        "its arrow"
    );
    let other = Focus::of_selection(&g, Selection::Node(50));
    let dimmed = pic.looks(&other);
    for (frame, what) in [(true, "its frame"), (false, "its arrow")] {
        assert_eq!(
            lines_of(&dimmed, frame),
            [Look::of(TEXT_DIM, DIM, GROUP_DASH)],
            "{what} dimmed: faded, grey, its dashes kept"
        );
    }
    let link = pic
        .drawn()
        .iter()
        .zip(&dimmed)
        .find(|(d, _)| *d.owner == Owner::Link(40) && d.part == Part::Line)
        .map(|(_, l)| *l)
        .expect("the link");
    assert_eq!(
        link,
        Look::of(TEXT_DIM, DIM, DIM_DASH),
        "a link dimmed, dotted"
    );

    // a node of a group selected: another of its group, no link between them, dimmed; the
    // group's frame and its arrows as they are, the group holding a node left as it is
    let g = Dump::new()
        .node(
            60,
            json!({ "media.class": "Audio/Sink", "node.link-group": "filter-chain-1" }),
        )
        .audio(61, 60, "input", "playback_FL", "FL")
        .node(
            70,
            json!({ "media.class": "Stream/Output/Audio", "node.link-group": "filter-chain-1" }),
        )
        .audio(71, 70, "output", "output_FL", "FL")
        .graph();
    let f = Focus::of_selection(&g, Selection::Node(60));
    assert!(
        f.dimmed(70),
        "the other of its group, not linked to it: dimmed"
    );
    assert!(
        !f.group_frame_dimmed(&[60, 70]),
        "the group's frame as it is"
    );

    // a group of three, a program playing into one of its sinks selected: the group's other
    // two dimmed, the arrow between them too in its ends, yet as it is with its frame
    let g = Dump::new()
        .node(
            10,
            json!({ "media.class": "Audio/Sink", "node.link-group": "g" }),
        )
        .audio(11, 10, "input", "playback_FL", "FL")
        .node(
            15,
            json!({ "media.class": "Audio/Sink", "node.link-group": "g" }),
        )
        .audio(16, 15, "input", "playback_FL", "FL")
        .node(
            20,
            json!({ "media.class": "Stream/Output/Audio", "node.link-group": "g" }),
        )
        .audio(21, 20, "output", "output_FL", "FL")
        .node(30, json!({ "media.class": "Stream/Output/Audio" }))
        .audio(31, 30, "output", "output_FL", "FL")
        .link(40, (30, 31), (10, 11), "active")
        .graph();
    let layout = Layout::afresh(&g);
    assert!(layout.arrows.contains(&(15, 20)), "{:?}", layout.arrows);
    let f = Focus::of_selection(&g, Selection::Node(30));
    assert!(f.dimmed(15) && f.dimmed(20) && !f.dimmed(10));
    let pic = Picture::of(&g, &layout);
    let looks = pic.looks(&f);
    let arrows: Vec<Look> = pic
        .drawn()
        .iter()
        .zip(&looks)
        .filter(|(d, _)| matches!(d.owner, Owner::Arrow(..)) && d.part == Part::Line)
        .map(|(_, l)| *l)
        .collect();
    assert_eq!(arrows.len(), 2);
    assert!(
        arrows
            .iter()
            .all(|l| *l == Look::of(TEXT_DIM, 1.0, GROUP_DASH)),
        "every arrow as it is, with its frame: {arrows:?}"
    );
}

#[test]
fn ui_engine_select_02() {
    let g = common::playing_and_recorded();
    let f = Focus::of_selection(&g, Selection::Port(12));
    assert_eq!(
        f.chosen_ports.iter().copied().collect::<Vec<_>>(),
        [12],
        "nothing else turns selected"
    );
    assert!(f.chosen_links.is_empty() && f.chosen_node.is_none());
    assert!(
        !f.dimmed(10) && !f.dimmed(30),
        "its node and the node its link reaches stay"
    );
    assert!(!f.link_dimmed(41), "its link stays as it is");
    assert!(f.dimmed(20) && f.link_dimmed(40), "the rest is dimmed");
    // drawn: its pill and dot in `selected`, its name in `selected-ink`, bold
    let layout = Layout::afresh(&g);
    let pic = Picture::chosen(&g, &layout, &f);
    let name = pic.labels.iter().find(|l| l.text == "monitor_FL").unwrap();
    assert_eq!((name.face, name.colour), (Face::MonoBold, SELECTED_INK));
    let dot = port_dot(&g, &layout, 12).unwrap();
    assert!(
        pic.drawn().iter().any(|d| d.look == Look::solid(SELECTED)
            && d.points
                .iter()
                .any(|p| near(p[0], dot[0]) && near(p[1], dot[1]))),
        "its dot in selected"
    );
    // its pill from the inside of the frame's line, never over it: its top edge no further out
    let pill_top = pic
        .drawn()
        .iter()
        .filter(|d| d.look == Look::solid(SELECTED))
        .flat_map(|d| d.points.clone())
        .filter(|p| near(p[1], dot[1] - 8.0))
        .map(|p| p[0])
        .fold(f32::MIN, f32::max);
    assert!(
        pill_top <= dot[0] - FRAME_LINE / 2.0 + 0.01,
        "{pill_top}: inside the line, at {}",
        dot[0] - FRAME_LINE / 2.0
    );
}

#[test]
fn ui_engine_select_03() {
    let g = common::playing_and_recorded();
    let f = Focus::of_selection(&g, Selection::Link(40));
    assert_eq!(f.chosen_links.iter().copied().collect::<Vec<_>>(), [40]);
    assert_eq!(
        f.chosen_ports.iter().copied().collect::<Vec<_>>(),
        [11, 21],
        "the ports at both its ends as selected ports"
    );
    assert!(!f.dimmed(10) && !f.dimmed(20) && f.dimmed(30));
    // drawn: in `selected`, `link-width-selected` thick, round its middle
    let layout = Layout::afresh(&g);
    let pic = Picture::chosen(&g, &layout, &f);
    let curve = link_curve_of(&g, &layout, 40).unwrap();
    let middle = on_curve(&curve, 0.5);
    let drawn = pic.drawn();
    let line = drawn
        .iter()
        .find(|d| d.look == Look::solid(SELECTED))
        .unwrap();
    let across = line
        .points
        .iter()
        .filter(|p| (p[0] - middle[0]).abs() < 3.0)
        .map(|p| (p[1] - middle[1]).abs())
        .fold(0.0, f32::max);
    assert!(
        (across - LINK_WIDTH_SELECTED / 2.0).abs() < 0.5,
        "{across}: link-width-selected thick"
    );
    // under the dots at its ends, their rings whole
    let link = drawn
        .iter()
        .position(|d| d.look == Look::solid(SELECTED))
        .unwrap();
    for p in [11, 21] {
        let dot = port_dot(&g, &layout, p).unwrap();
        assert!(
            ring_at(&drawn, dot).is_some_and(|r| r > link),
            "port {p}'s ring over the link"
        );
    }
}

#[test]
fn behavior_engine_select_01() {
    let g = common::playing_and_recorded();
    let layout = Layout::afresh(&g);
    let at_dot = port_dot(&g, &layout, 11).unwrap();
    assert_eq!(
        hit(&g, &layout, [at_dot[0] + 20.0, at_dot[1]], None),
        Some(Selection::Port(11)),
        "on its pill"
    );
    assert_eq!(
        hit(&g, &layout, at_dot, None),
        Some(Selection::Port(11)),
        "on its dot"
    );
    let block = layout.places[&10];
    assert_eq!(
        hit(
            &g,
            &layout,
            [block.x + BLOCK_WIDTH / 2.0, block.y + 10.0],
            None
        ),
        Some(Selection::Node(10)),
        "anywhere else on its block"
    );
    // a link between two blocks, where it is seen
    let curve = link_curve_of(&g, &layout, 40).unwrap();
    let middle = on_curve(&curve, 0.5);
    assert_eq!(hit(&g, &layout, middle, None), Some(Selection::Link(40)));
    // within `link-hit` of its line, across it: still the link; just past it, not
    let (a, b) = (on_curve(&curve, 0.49), on_curve(&curve, 0.51));
    let along = [b[0] - a[0], b[1] - a[1]];
    let length = along[0].hypot(along[1]);
    let across = [-along[1] / length, along[0] / length];
    let off = |d: f32| [middle[0] + across[0] * d, middle[1] + across[1] * d];
    let reach = patchcord::tokens::LINK_HIT;
    for side in [1.0, -1.0] {
        assert_eq!(
            hit(&g, &layout, off(side * (reach - 0.5)), None),
            Some(Selection::Link(40)),
            "within link-hit"
        );
        assert_ne!(
            hit(&g, &layout, off(side * (reach + 0.5)), None),
            Some(Selection::Link(40)),
            "past link-hit"
        );
    }
    // a selected link: a click on its line keeps it; a press on a port at its end, its dot or
    // its pill, is on that port, to carry the end (BEHAVIOR-ENGINE-LINK-04)
    let selected = Some(Selection::Link(40));
    assert_eq!(
        hit(&g, &layout, middle, selected),
        Some(Selection::Link(40))
    );
    for end in [21, 11] {
        let dot = port_dot(&g, &layout, end).unwrap();
        assert_eq!(
            hit(&g, &layout, dot, selected),
            Some(Selection::Port(end)),
            "{end}: its dot"
        );
        let pill = if end == 11 {
            dot[0] + 20.0
        } else {
            dot[0] - 20.0
        };
        assert_eq!(
            hit(&g, &layout, [pill, dot[1]], selected),
            Some(Selection::Port(end)),
            "{end}: its pill"
        );
    }

    // a block where a link passes under it: a click there selects the node; the link
    // selected, drawn over the block, a click on it there keeps the link. The microphone's
    // block stood over the call's link, under its head
    let mut over = layout.clone();
    over.places.insert(
        50,
        patchcord::engine::layout::Place {
            x: middle[0] - BLOCK_WIDTH / 2.0,
            y: middle[1] - 10.0,
            height: layout.places[&50].height,
        },
    );
    assert_eq!(
        hit(&g, &over, middle, None),
        Some(Selection::Node(50)),
        "a click on a block where a link passes under it: the node"
    );
    assert_eq!(
        hit(&g, &over, middle, selected),
        Some(Selection::Link(40)),
        "the selected link, drawn over the block: kept"
    );
}

#[test]
fn behavior_engine_select_02() {
    let g = common::playing_and_recorded();
    let layout = Layout::afresh(&g);
    let size = layout.size();
    assert_eq!(
        hit(&g, &layout, [size[0] - 2.0, size[1] - 2.0], None),
        None,
        "an empty place: nothing"
    );
    // as the user does it: Esc, or a click on an empty place, lets it go; a click on what is
    // selected keeps it
    let mut r = common::Running::new(
        Dump::new()
            .node(10, json!({ "media.class": "Stream/Output/Audio" }))
            .audio(11, 10, "output", "output_FL", "FL")
            .node(20, json!({ "device.id": 1, "media.class": "Audio/Sink" }))
            .audio(21, 20, "input", "playback_FL", "FL")
            .link(50, (10, 11), (20, 21), "active"),
    );
    let block = {
        let p = r.app.layout().unwrap().places[&20];
        r.in_window([p.x + 100.0, p.y + 20.0])
    };
    r.click(block);
    assert_eq!(r.app.selection(), Some(Selection::Node(20)));
    r.click(block);
    assert_eq!(
        r.app.selection(),
        Some(Selection::Node(20)),
        "a click on it keeps it"
    );
    r.named(winit::keyboard::NamedKey::Escape);
    assert_eq!(r.app.selection(), None, "Esc");
    r.click(block);
    // the graph's top left corner, under the toolbar
    r.click([3.0, patchcord::tokens::TOOLBAR_HEIGHT + 3.0]);
    assert_eq!(r.app.selection(), None, "a click on an empty place");
}

#[test]
fn behavior_engine_find_02() {
    let g = common::playing_and_recorded();
    let layout = Layout::afresh(&g);
    // what matches, whatever order (BEHAVIOR-ENGINE-FIND-03 says that)
    let found = |typed: &str| {
        let mut f = find(&g, &layout.places, typed);
        f.sort_unstable();
        f
    };
    assert_eq!(found("teams"), [20, 30], "by name, whatever the case");
    assert_eq!(found("50"), [50], "by id");
    assert_eq!(found("audio/source"), [50], "by media class");
    assert_eq!(found("a call"), [20], "by what it carries");
    assert!(found("monitor_FL").is_empty(), "ports aren't found");
    // what the block shows of a node with no media class
    let bare = Dump::new()
        .node(40, json!({ "node.name": "Bitwig Studio" }))
        .audio(41, 40, "input", "in_1", "AUX0")
        .graph();
    assert_eq!(
        find(&bare, &Layout::afresh(&bare).places, "no media class"),
        [40]
    );
    // on the test graphs: what matches stays, the rest dimmed
    for name in ["typical", "stress", "showcase"] {
        let t = test_graph(name);
        let matches = find(&t, &Layout::afresh(&t).places, "audio/sink");
        let f = Focus::of_search(&matches);
        assert!(!matches.is_empty(), "{name}: a sink found");
        assert!(
            t.nodes.keys().all(|n| f.dimmed(*n) != matches.contains(n)),
            "{name}"
        );
    }

    // as the user types: what matches is counted; nothing, «none»
    let mut r = common::Running::new(
        Dump::new()
            .node(
                10,
                json!({ "media.class": "Stream/Output/Audio", "node.name": "teams" }),
            )
            .audio(11, 10, "output", "output_FL", "FL"),
    );
    r.key("f", true, false);
    r.key("t", false, false);
    assert_eq!(r.app.find_said().as_deref(), Some("1 found"));
    r.key("z", false, false);
    assert_eq!(r.app.find_said().as_deref(), Some("none"));
}

#[test]
fn ui_engine_select_04() {
    let mut r = common::Running::new(
        Dump::new()
            .node(10, json!({ "media.class": "Stream/Output/Audio" }))
            .audio(11, 10, "output", "output_FL", "FL")
            .node(20, json!({ "device.id": 1, "media.class": "Audio/Sink" }))
            .audio(21, 20, "input", "playback_FL", "FL")
            .link(50, (10, 11), (20, 21), "active"),
    );
    let block = {
        let p = r.app.layout().unwrap().places[&20];
        r.in_window([p.x + 100.0, p.y + 20.0])
    };
    for selected in [None, Some(Selection::Port(21))] {
        if let Some(Selection::Port(p)) = selected {
            r.click(r.dot(p));
        }
        r.app.take_frame();
        let (view, layout) = (r.app.view(), r.app.layout().unwrap().places.clone());
        // over a node, a port, a link, nothing pressed
        for at in [block, r.dot(11), r.link_middle(50)] {
            r.app.pointer_moved(at);
            assert_eq!(r.app.selection(), selected, "the selection as it was");
            assert_eq!(r.app.view(), view);
            assert_eq!(r.app.layout().unwrap().places, layout);
            assert!(
                !r.app.take_frame(),
                "nothing drawn again: no cut name under it"
            );
        }
    }
}
