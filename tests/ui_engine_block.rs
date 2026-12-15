//! A node's block (spec/ui/engine.md, «The block»).

mod common;

use common::{Dump, bounds, near, picture, test_graph};
use patchcord::engine::geometry::{BLOCK_HEAD, BLOCK_WIDTH, PORT_ROW, block_height, ordered_ports};
use patchcord::engine::hit::hit;
use patchcord::engine::layout::Layout;
use patchcord::engine::select::Selection;
use patchcord::render::picture::{Face, Label, Look, Owner, Part, Picture};
use patchcord::render::text::shape;
use patchcord::tokens::*;
use serde_json::json;

/// A block's lines of text, top to bottom.
fn texts(pic: &Picture, node: u32) -> Vec<&Label> {
    let mut lines: Vec<&Label> = pic
        .labels
        .iter()
        .filter(|l| l.owner == Owner::Node(node))
        .collect();
    lines.sort_by(|a, b| a.baseline.total_cmp(&b.baseline));
    lines
}

/// A block's frame: the line round it, owned by its node.
fn frame(pic: &Picture, node: u32) -> (Look, Vec<[f32; 2]>) {
    pic.drawn()
        .into_iter()
        .find(|d| *d.owner == Owner::Node(node) && d.part == Part::Line)
        .map(|d| (d.look, d.points))
        .expect("a frame")
}

#[test]
fn ui_engine_block_01() {
    for name in ["typical", "stress", "showcase"] {
        let g = test_graph(name);
        let (layout, pic) = picture(&g);
        let grounds: Vec<_> = pic
            .drawn()
            .into_iter()
            .filter(|d| d.part == Part::Ground)
            .collect();
        assert_eq!(
            grounds.len(),
            layout.places.len(),
            "{name}: one block a node"
        );
        for d in grounds {
            let Owner::Node(id) = *d.owner else {
                panic!("a block's body is its node's")
            };
            let [l, t, r, b] = bounds(&d.points);
            assert!(
                near(r - l, BLOCK_WIDTH),
                "{name}: node {id} is block-width wide"
            );
            assert!(
                near(b - t, block_height(&g.nodes[&id])),
                "{name}: node {id} as tall as its rows need"
            );
        }
    }
}

#[test]
fn ui_engine_block_02() {
    let g = Dump::new()
        .client(8, json!({ "application.name": "EasyEffects" }))
        .node(10, json!({ "device.id": 1, "media.class": "Audio/Sink" }))
        .audio(11, 10, "input", "playback_FL", "FL")
        .node(
            20,
            json!({ "node.name": "ee_soe_equalizer", "client.id": 8 }),
        )
        .audio(21, 20, "input", "input_FL", "FL")
        .node(
            30,
            json!({ "node.name": "easyeffects_sink", "media.class": "Audio/Sink", "client.id": 8 }),
        )
        .audio(31, 30, "input", "playback_FL", "FL")
        .graph();
    let (layout, pic) = picture(&g);
    for (node, colour, what) in [
        (10, ORIGIN_HARDWARE, "a sound card's sink: hardware"),
        (20, ORIGIN_PROGRAM, "an effect of EasyEffects: program"),
        (30, ORIGIN_VIRTUAL, "EasyEffects' sink: virtual"),
    ] {
        let (look, points) = frame(&pic, node);
        assert_eq!(look, Look::solid(colour), "{what}");
        // frame-line thick: the line's outside is half of it past the block
        let place = layout.places[&node];
        let [l, t, r, _] = bounds(&points);
        assert!(
            (l - (place.x - FRAME_LINE / 2.0)).abs() < 0.05,
            "{what}: frame-line"
        );
        assert!((r - (place.x + BLOCK_WIDTH + FRAME_LINE / 2.0)).abs() < 0.05);
        assert!((t - (place.y - FRAME_LINE / 2.0)).abs() < 0.05);
        // corners of frame-radius: the body's edge leaves the corner frame-radius from it
        let body = pic
            .drawn()
            .into_iter()
            .find(|d| *d.owner == Owner::Node(node) && d.part == Part::Ground)
            .unwrap()
            .points;
        let on_body = |p: [f32; 2]| body.iter().any(|q| near(q[0], p[0]) && near(q[1], p[1]));
        assert!(
            on_body([place.x, place.y + FRAME_RADIUS]),
            "{what}: frame-radius"
        );
        assert!(on_body([place.x + FRAME_RADIUS, place.y]));
        assert!(!on_body([place.x, place.y]), "{what}: no square corner");
    }
}

#[test]
fn ui_engine_block_03() {
    let g = Dump::new()
        .client(8, json!({ "application.name": "OBS Studio" }))
        .client(9, json!({ "application.name": "Bitwig Studio" }))
        .node(
            120,
            json!({ "media.class": "Stream/Input/Audio", "client.id": 8, "media.name": "OBS Audio Capture" }),
        )
        .audio(121, 120, "input", "input_FL", "FL")
        .node(130, json!({ "node.name": "Bitwig Studio", "client.id": 9 }))
        .audio(131, 130, "input", "in_1", "")
        .graph();
    let (_, pic) = picture(&g);
    let said = |node| {
        texts(&pic, node)
            .iter()
            .map(|l| (l.text.clone(), l.face))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        said(120),
        [
            ("OBS Studio".to_string(), Face::SansBold),
            ("120 · Stream/Input/Audio".to_string(), Face::Mono),
            ("OBS Audio Capture".to_string(), Face::SansItalic),
        ],
        "name; id and class; what it carries"
    );
    assert_eq!(
        said(130),
        [
            ("Bitwig Studio".to_string(), Face::SansBold),
            ("130 · no media class".to_string(), Face::Mono),
        ],
        "a JACK client: no media class, nothing carried"
    );
}

#[test]
fn ui_engine_block_04() {
    let long = "Scarlett 18i20 USB Pro Audio Multichannel Analog Surround 7.1 Output";
    let g = Dump::new()
        .node(
            10,
            json!({ "device.id": 1, "media.class": "Audio/Sink", "node.description": long }),
        )
        .audio(11, 10, "input", "playback_FL", "FL")
        .node(
            20,
            json!({ "device.id": 2, "media.class": "Audio/Sink", "node.description": "HDMI" }),
        )
        .audio(21, 20, "input", "playback_FL", "FL")
        .graph();
    let (_, pic) = picture(&g);
    let mut fonts = common::font_system();
    let name = |node| texts(&pic, node)[0].clone();
    let cut = shape(&mut fonts, &name(10), false);
    assert!(name(10).tip, "the whole name in a tooltip");
    assert!(
        cut.cut && cut.width <= name(10).width,
        "cut to fit the block"
    );
    let shown = cut.buffer.lines[0].text().to_string();
    assert!(shown.ends_with('…') && long.starts_with(shown.trim_end_matches('…')));
    assert!(
        !shape(&mut fonts, &name(20), false).cut,
        "a name that fits: whole"
    );
    assert!(name(10).width <= BLOCK_WIDTH, "no wider than the block");
}

#[test]
fn ui_engine_block_05() {
    let g = Dump::new()
        .node(40, json!({ "media.class": "Audio/Sink" }))
        .audio(41, 40, "input", "playback_FL", "FL")
        .graph();
    assert_eq!(g.nodes[&40].name, None);
    let (_, pic) = picture(&g);
    let first = texts(&pic, 40)[0];
    assert_eq!(first.text, "40", "its id where the name would be");
    assert_eq!(first.colour, TEXT_DIM);
}

#[test]
fn ui_engine_block_06() {
    // past the channels, by name: capital and small letters alike, numbers as numbers
    let midi = json!({ "mediaType": "application", "mediaSubtype": "control" });
    let audio = json!({ "mediaType": "audio", "mediaSubtype": "dsp" });
    let g = Dump::new()
        .node(1, json!({ "node.name": "REAPER" }))
        .port(10, 1, "input", "MIDI Input 2", midi)
        .port(11, 1, "input", "in10", audio.clone())
        .port(12, 1, "input", "in2", audio.clone())
        .port(13, 1, "input", "in1", audio.clone())
        .audio(14, 1, "input", "playback_FR", "FR")
        .audio(15, 1, "input", "aux", "AUX1")
        .graph();
    let (ins, _) = ordered_ports(&g, &g.nodes[&1]);
    let names: Vec<&str> = ins.iter().map(|p| g.ports[p].name.as_str()).collect();
    assert_eq!(
        names,
        ["playback_FR", "aux", "in1", "in2", "in10", "MIDI Input 2"]
    );
    // a 7.1 sink, its ports listed in no order: eight inputs by channel, its eight monitors in
    // the same order on the right, MONO and AUX0 after them
    let order = ["FL", "FR", "FC", "LFE", "RL", "RR", "SL", "SR"];
    let mut d = Dump::new().node(2, json!({ "device.id": 1, "media.class": "Audio/Sink" }));
    for (k, ch) in order.iter().enumerate().rev() {
        d = d
            .audio(20 + k as u32, 2, "input", &format!("playback_{ch}"), ch)
            .audio(40 + k as u32, 2, "output", &format!("monitor_{ch}"), ch);
    }
    let g = d
        .audio(60, 2, "input", "playback_AUX0", "AUX0")
        .audio(61, 2, "input", "playback_MONO", "MONO")
        .graph();
    let (ins, outs) = ordered_ports(&g, &g.nodes[&2]);
    let channels = |ids: &[u32]| -> Vec<String> {
        ids.iter()
            .map(|p| g.ports[p].channel.clone().unwrap_or_default())
            .collect()
    };
    let mut wanted: Vec<String> = order.iter().map(|c| c.to_string()).collect();
    assert_eq!(channels(&outs), wanted, "the monitors in the same order");
    wanted.extend(["MONO".to_string(), "AUX0".to_string()]);
    assert_eq!(channels(&ins), wanted);
    // AUX ports by their number, as numbers, whatever their names, before the rest by name:
    // their names sort against their numbers and after «in1»
    let g = Dump::new()
        .node(3, json!({ "node.name": "Bitwig" }))
        .port(30, 3, "input", "in1", audio)
        .audio(31, 3, "input", "zz", "AUX10")
        .audio(32, 3, "input", "zzz", "AUX2")
        .audio(33, 3, "input", "zzzz", "AUX0")
        .graph();
    let (ins, _) = ordered_ports(&g, &g.nodes[&3]);
    let names: Vec<&str> = ins.iter().map(|p| g.ports[p].name.as_str()).collect();
    assert_eq!(
        names,
        ["zzzz", "zzz", "zz", "in1"],
        "AUX0, AUX2, AUX10, then by name"
    );
}

#[test]
fn ui_engine_block_07() {
    for name in ["typical", "stress"] {
        let g = test_graph(name);
        for node in g.nodes.values() {
            let rows = node.inputs.len().max(node.outputs.len()).max(1);
            let room = block_height(node) - BLOCK_HEAD - rows as f32 * PORT_ROW;
            assert!(
                near(room, FRAME_RADIUS),
                "{name}: frame-radius under node {}",
                node.id
            );
        }
    }
    // the last port's click area stops above the frame's rounded corner
    let g = Dump::new()
        .node(10, json!({ "device.id": 1, "media.class": "Audio/Sink" }))
        .audio(11, 10, "input", "playback_FL", "FL")
        .audio(12, 10, "input", "playback_FR", "FR")
        .graph();
    let layout = Layout::afresh_whole(&g);
    let place = layout.places[&10];
    let bottom = place.y + place.height;
    for y in [bottom - FRAME_RADIUS + 0.25, bottom - 1.0] {
        assert_eq!(
            hit(&g, &layout, [place.x + 2.0, y], None),
            Some(Selection::Node(10)),
            "{} px over the bottom: the corner, not a port",
            bottom - y
        );
    }
}
