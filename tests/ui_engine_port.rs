//! A port on its block (spec/ui/engine.md, «Ports»).

mod common;

use common::{Dump, bounds, near, picture};
use patchcord::engine::geometry::{BLOCK_WIDTH, PILL_TEXT, pill_width, port_dot, widest_pill};
use patchcord::model::Graph;
use patchcord::render::picture::{Drawn, Face, Look, Owner, Part, Picture};
use patchcord::render::text::{font_system, shape};
use patchcord::tokens::*;
use serde_json::json;

/// What is drawn of a port: its pill, its ring and its dot.
fn of_port(pic: &Picture, node: u32, port: u32) -> Vec<Drawn<'_>> {
    pic.drawn()
        .into_iter()
        .filter(|d| *d.owner == Owner::Port(node, port))
        .collect()
}

fn pill(pic: &Picture, node: u32, port: u32) -> Vec<[f32; 2]> {
    of_port(pic, node, port)
        .into_iter()
        .find(|d| d.look == Look::solid(PILL))
        .expect("a pill")
        .points
}

/// A sink with two inputs, Firefox playing into it.
fn stereo() -> Graph {
    Dump::new()
        .client(8, json!({ "application.name": "Firefox" }))
        .node(
            10,
            json!({ "media.class": "Stream/Output/Audio", "client.id": 8 }),
        )
        .audio(11, 10, "output", "output_FL", "FL")
        .audio(12, 10, "output", "output_FR", "FR")
        .node(20, json!({ "device.id": 1, "media.class": "Audio/Sink" }))
        .audio(21, 20, "input", "playback_FL", "FL")
        .audio(22, 20, "input", "playback_FR", "FR")
        .graph()
}

#[test]
fn ui_engine_port_01() {
    let g = stereo();
    let (layout, pic) = picture(&g);
    for (node, port) in [(10, 11), (10, 12), (20, 21), (20, 22)] {
        let dot = port_dot(&g, &layout, port).unwrap();
        // a dot port-dot across, ringed: the ring's line on its edge, inside and out
        let ring = of_port(&pic, node, port)
            .into_iter()
            .find(|d| d.look == Look::solid(PORT_DOT_RING))
            .expect("a ring");
        let [l, t, r, b] = bounds(&ring.points);
        assert!((r - l - (PORT_DOT + 1.8)).abs() < 0.05 && (b - t - (PORT_DOT + 1.8)).abs() < 0.05);
        assert!(
            near((l + r) / 2.0, dot[0]) && near((t + b) / 2.0, dot[1]),
            "on the edge, in its row"
        );
        let fill = of_port(&pic, node, port)
            .into_iter()
            .find(|d| d.part == Part::Dot(port))
            .expect("a dot");
        let [l, _, r, _] = bounds(&fill.points);
        assert!((r - l - (PORT_DOT - 1.8)).abs() < 0.05);
        assert_eq!(
            fill.look,
            Look::solid(PORT_FRONT),
            "in its port group's colour"
        );
    }
    // the dot where the row meets the frame: left for an input, right for an output
    let place = layout.places[&20];
    assert!(near(port_dot(&g, &layout, 21).unwrap()[0], place.x));
    let place = layout.places[&10];
    assert!(near(
        port_dot(&g, &layout, 11).unwrap()[0],
        place.x + BLOCK_WIDTH
    ));
}

#[test]
fn ui_engine_port_02() {
    let midi = json!({ "mediaType": "application", "mediaSubtype": "control" });
    let video = json!({ "mediaType": "video", "mediaSubtype": "raw" });
    let audio = json!({ "mediaType": "audio", "mediaSubtype": "dsp" });
    let g = Dump::new()
        .node(1, json!({ "device.id": 1, "media.class": "Audio/Sink" }))
        .audio(10, 1, "input", "playback_FL", "FL")
        .audio(11, 1, "input", "playback_FR", "FR")
        .audio(12, 1, "input", "playback_FC", "FC")
        .audio(13, 1, "input", "playback_LFE", "LFE")
        .audio(14, 1, "input", "playback_RL", "RL")
        .audio(15, 1, "input", "playback_RR", "RR")
        .audio(16, 1, "input", "playback_SL", "SL")
        .audio(17, 1, "input", "playback_SR", "SR")
        .audio(18, 1, "output", "monitor_FL", "FL")
        .node(2, json!({ "device.id": 2, "media.class": "Audio/Source" }))
        .audio(20, 2, "output", "capture_MONO", "MONO")
        .audio(21, 2, "output", "capture_AUX0", "AUX0")
        .node(3, json!({ "node.name": "jack-client" }))
        .port(30, 3, "input", "in_1", audio)
        .port(31, 3, "input", "midi_in", midi)
        .port(32, 3, "output", "camera", video)
        .audio(33, 3, "output", "probe", "PROBE_FL")
        // formats not known yet: by its audio.channel, AUX / other with none
        .port_with(
            34,
            "input",
            json!({ "node.id": 3, "port.name": "in_FL", "audio.channel": "FL" }),
            json!({}),
        )
        .port_with(
            35,
            "output",
            json!({ "node.id": 3, "port.name": "out" }),
            json!({}),
        )
        .graph();
    assert_eq!(g.ports[&34].media, patchcord::model::Media::Unknown);
    let (_, pic) = picture(&g);
    for (node, port, colour, what) in [
        (1, 10, PORT_FRONT, "FL: front"),
        (1, 11, PORT_FRONT, "FR: front, as its pair"),
        (1, 12, PORT_CENTER, "FC: center"),
        (1, 13, PORT_LFE, "LFE"),
        (1, 14, PORT_REAR, "RL: rear"),
        (1, 15, PORT_REAR, "RR: rear"),
        (1, 16, PORT_SIDE, "SL: side"),
        (1, 17, PORT_SIDE, "SR: side"),
        (1, 18, PORT_FRONT, "a monitor of FL: front"),
        (2, 20, PORT_MONO, "MONO: mono"),
        (2, 21, PORT_OTHER, "AUX0: AUX / other"),
        (
            3,
            30,
            PORT_OTHER,
            "an audio port with no position: AUX / other",
        ),
        (3, 31, PORT_MIDI, "MIDI by its media type"),
        (3, 32, PORT_VIDEO, "video by its media type"),
        (3, 33, PORT_OTHER, "a program's own position: AUX / other"),
        (3, 34, PORT_FRONT, "unknown media type, FL: front"),
        (
            3,
            35,
            PORT_OTHER,
            "unknown media type, no position: AUX / other",
        ),
    ] {
        let dot = of_port(&pic, node, port)
            .into_iter()
            .find(|d| d.part == Part::Dot(port))
            .unwrap();
        assert_eq!(dot.look, Look::solid(colour), "{what}");
    }
}

#[test]
fn ui_engine_port_03() {
    let g = stereo();
    let (layout, pic) = picture(&g);
    // an input: from inside the frame's line, to pill-pad past its name
    let place = layout.places[&20];
    let points = pill(&pic, 20, 21);
    let [l, t, r, b] = bounds(&points);
    let y = port_dot(&g, &layout, 21).unwrap()[1];
    assert!(
        near(l, place.x + FRAME_LINE / 2.0),
        "never over the frame's line"
    );
    assert!(near(r, place.x + pill_width("playback_FL", false)));
    assert!(near(t, y - 8.0) && near(b, y + 8.0));
    // square where it meets the frame: both its corners there
    assert!(points.iter().any(|p| near(p[0], l) && near(p[1], t)));
    assert!(points.iter().any(|p| near(p[0], l) && near(p[1], b)));
    // round at its other end: only its middle reaches the end
    let at_end: Vec<_> = points.iter().filter(|p| near(p[0], r)).collect();
    assert!(
        at_end.iter().all(|p| near(p[1], y)),
        "round at its other end"
    );
    // an output, the other way round
    let place = layout.places[&10];
    let [l, _, r, _] = bounds(&pill(&pic, 10, 11));
    assert!(near(r, place.x + BLOCK_WIDTH - FRAME_LINE / 2.0));
    assert!(near(
        l,
        place.x + BLOCK_WIDTH - pill_width("output_FL", false)
    ));
}

#[test]
fn ui_engine_port_04() {
    let long = "Midi-Bridge:Keyboard 32 at usb-0000:06:00-1, MIDI 1 (capture)";
    let midi = json!({ "mediaType": "application", "mediaSubtype": "control" });
    let audio = json!({ "mediaType": "audio", "mediaSubtype": "dsp" });
    let g = Dump::new()
        .node(
            1,
            json!({ "media.class": "Midi/Bridge", "node.name": "Midi-Bridge" }),
        )
        .port(10, 1, "output", long, midi)
        .node(2, json!({ "node.name": "Bitwig Studio" }))
        .port(
            20,
            2,
            "input",
            "Bitwig Studio:audio-in-left-long",
            audio.clone(),
        )
        .port(21, 2, "output", "Bitwig Studio:audio-out-left-long", audio)
        .graph();
    let (layout, pic) = picture(&g);
    // outputs only: the long name's pill runs to pill-far from the left frame
    let place = layout.places[&1];
    let [l, _, _, _] = bounds(&pill(&pic, 1, 10));
    assert!(near(l, place.x + PILL_FAR), "one side only: to pill-far");
    // both sides: each pill at most half the block less pill-gap
    let place = layout.places[&2];
    let half = (BLOCK_WIDTH - PILL_GAP) / 2.0;
    let [_, _, r, _] = bounds(&pill(&pic, 2, 20));
    assert!(r <= place.x + half + 0.01);
    let [l, _, _, _] = bounds(&pill(&pic, 2, 21));
    assert!(l >= place.x + BLOCK_WIDTH - half - 0.01);
    // its name in the pill, in the mono face, cut to fit with `…`, whole in a tooltip
    let mut fonts = font_system();
    for (node, port, both) in [(1, 10, false), (2, 20, true), (2, 21, true)] {
        let label = pic
            .labels
            .iter()
            .find(|l| l.owner == Owner::Port(node, port))
            .expect("a name");
        assert_eq!(label.face, Face::Mono);
        assert!(label.tip);
        assert!(
            near(label.width, widest_pill(both) - PILL_TEXT - PILL_PAD),
            "in its pill"
        );
        let shaped = shape(&mut fonts, label, false);
        assert!(
            shaped.cut && shaped.buffer.lines[0].text().ends_with('…'),
            "cut, ending in …"
        );
    }
}
