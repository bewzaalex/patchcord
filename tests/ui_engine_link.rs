//! A link's line (spec/ui/engine.md, «Links»). The loop, UI-ENGINE-LINK-06, is in
//! ui_engine_layout.rs with the layout it comes from.

mod common;

use common::{Dump, near, picture};
use patchcord::engine::geometry::{link_curve_of, on_curve, port_dot};
use patchcord::model::Graph;
use patchcord::render::picture::{Drawn, Look, Owner, Part, Picture};
use patchcord::tokens::*;
use serde_json::{Value, json};

/// A link's line, the one element of it that is a line.
fn line(pic: &Picture, link: u32) -> Drawn<'_> {
    let mut lines: Vec<Drawn> = pic
        .drawn()
        .into_iter()
        .filter(|d| *d.owner == Owner::Link(link) && d.part == Part::Line)
        .collect();
    assert_eq!(lines.len(), 1, "link {link}: one line");
    lines.remove(0)
}

/// A microphone recorded by OBS, and Firefox playing into a sink.
fn graph(link: impl Fn(Dump, u32, (u32, u32), (u32, u32)) -> Dump) -> Graph {
    let d = Dump::new()
        .client(8, json!({ "application.name": "Firefox" }))
        .client(9, json!({ "application.name": "OBS" }))
        .node(
            10,
            json!({ "media.class": "Stream/Output/Audio", "client.id": 8 }),
        )
        .audio(11, 10, "output", "output_FL", "FL")
        .node(20, json!({ "device.id": 1, "media.class": "Audio/Sink" }))
        .audio(21, 20, "input", "playback_FL", "FL")
        .node(30, json!({ "device.id": 2, "media.class": "Audio/Source" }))
        .audio(31, 30, "output", "capture_MONO", "MONO")
        .node(
            40,
            json!({ "media.class": "Stream/Input/Audio", "client.id": 9 }),
        )
        .audio(41, 40, "input", "input_FL", "FL")
        .audio(42, 40, "input", "input_FR", "FR");
    let d = link(d, 50, (10, 11), (20, 21));
    let d = link(d, 51, (30, 31), (40, 41));
    link(d, 52, (30, 31), (40, 42)).graph()
}

fn active(d: Dump, id: u32, from: (u32, u32), to: (u32, u32)) -> Dump {
    d.link(id, from, to, "active")
}

/// A link in a state, with a reason and properties of its own.
fn link_in_state(
    d: Dump,
    id: u32,
    from: (u32, u32),
    to: (u32, u32),
    info: Value,
    props: Value,
) -> Dump {
    let mut i = json!({ "output-node-id": from.0, "output-port-id": from.1, "input-node-id": to.0, "input-port-id": to.1 });
    for (k, v) in info.as_object().unwrap() {
        i[k] = v.clone();
    }
    d.object(id, "Link", props, i)
}

#[test]
fn ui_engine_link_01() {
    let g = graph(active);
    let (layout, pic) = picture(&g);
    let c = link_curve_of(&g, &layout, 50).unwrap();
    let (from, to) = (
        port_dot(&g, &layout, 11).unwrap(),
        port_dot(&g, &layout, 21).unwrap(),
    );
    assert_eq!(
        (c[0], c[3]),
        (from, to),
        "from its output's dot to its input's"
    );
    assert!(
        c[1][0] > c[0][0] && c[1][1] == c[0][1],
        "leaving its output to the right"
    );
    assert!(
        c[2][0] < c[3][0] && c[2][1] == c[3][1],
        "entering its input from the left"
    );
    // one smooth curve, link-width thick: its first two points are its edges at the output
    let l = line(&pic, 50);
    let (up, down) = (l.points[0], l.points[5]);
    assert!(near((up[0] - down[0]).hypot(up[1] - down[1]), LINK_WIDTH));
    assert!(near((up[0] + down[0]) / 2.0, from[0]) && near((up[1] + down[1]) / 2.0, from[1]));
}

#[test]
fn ui_engine_link_02() {
    let g = graph(active);
    let (_, pic) = picture(&g);
    assert_eq!(
        line(&pic, 50).look,
        Look::solid(PORT_FRONT),
        "Firefox's output_FL: front"
    );
    for link in [51, 52] {
        assert_eq!(
            line(&pic, link).look,
            Look::solid(PORT_MONO),
            "capture_MONO to input_FL and input_FR: mono, its output's colour"
        );
    }
}

#[test]
fn ui_engine_link_03() {
    for (state, alpha) in [
        ("active", 1.0),
        ("paused", LINK_PAUSED),
        ("init", LINK_PAUSED),
        ("negotiating", LINK_PAUSED),
        ("allocating", LINK_PAUSED),
        ("unlinked", LINK_PAUSED),
    ] {
        let g = graph(|d, id, from, to| d.link(id, from, to, state));
        let (_, pic) = picture(&g);
        assert_eq!(
            line(&pic, 50).look,
            Look::of(PORT_FRONT, alpha, [0.0, 0.0]),
            "{state}"
        );
        assert!(
            pic.mark_labels.iter().all(|l| l.owner != Owner::Link(50)),
            "{state}: no reason"
        );
    }
    // in error: the error colour, a cross at its middle, PipeWire's reason under it
    let reason = "no common format";
    let g = graph(|d, id, from, to| {
        link_in_state(
            d,
            id,
            from,
            to,
            json!({ "state": "error", "error": reason }),
            json!({}),
        )
    });
    let (layout, pic) = picture(&g);
    assert_eq!(line(&pic, 50).look, Look::solid(ERROR));
    let mid = on_curve(&link_curve_of(&g, &layout, 50).unwrap(), 0.5);
    let cross = pic
        .drawn()
        .into_iter()
        .find(|d| {
            *d.owner == Owner::Link(50) && d.look == Look::solid(ERROR) && d.part == Part::Plain
        })
        .expect("a cross");
    assert!(
        cross
            .points
            .iter()
            .any(|p| near(p[0], mid[0]) && near(p[1], mid[1])),
        "the cross's ring round its middle"
    );
    let label = pic
        .mark_labels
        .iter()
        .find(|l| l.owner == Owner::Link(50))
        .expect("the reason");
    assert_eq!(label.text, reason);
    assert!(
        label.centred && near(label.x, mid[0]) && label.baseline > mid[1],
        "under it"
    );
    assert!(label.tip, "cut to fit, whole in a tooltip");
    assert_eq!(label.colour, ERROR);
    // small, on the line, as the approved mockup has it: mono, no box under the reason
    assert_eq!(
        (label.face, label.size),
        (patchcord::render::picture::Face::Mono, 8.5)
    );
    let [l, _, r, _] = common::bounds(&cross.points);
    assert!(r - l < 16.0, "a cross r 7: {}", r - l);
    assert!(
        pic.drawn()
            .iter()
            .all(|d| d.look != Look::solid(TIP_GROUND)),
        "no box"
    );
}

#[test]
fn ui_engine_link_04() {
    // passive by `link.passive`
    for (state, look) in [
        ("active", Look::of(PORT_FRONT, 1.0, LINK_DASH)),
        ("paused", Look::of(PORT_FRONT, LINK_PAUSED, LINK_DASH)),
        ("error", Look::of(ERROR, 1.0, LINK_DASH)),
    ] {
        let g = graph(|d, id, from, to| {
            link_in_state(
                d,
                id,
                from,
                to,
                json!({ "state": state }),
                json!({ "link.passive": true }),
            )
        });
        let (_, pic) = picture(&g);
        assert_eq!(line(&pic, 50).look, look, "passive and {state}: dashed");
    }
    // passive by a passive port at either end: a sink's monitor to a recorder
    let g = Dump::new()
        .node(20, json!({ "device.id": 1, "media.class": "Audio/Sink" }))
        .port_with(
            22,
            "output",
            json!({ "node.id": 20, "port.name": "monitor_FL", "audio.channel": "FL", "port.passive": true }),
            json!({ "mediaType": "audio", "mediaSubtype": "dsp" }),
        )
        .node(40, json!({ "media.class": "Stream/Input/Audio" }))
        .audio(41, 40, "input", "input_FL", "FL")
        .link(50, (20, 22), (40, 41), "paused")
        .graph();
    let (_, pic) = picture(&g);
    assert_eq!(
        line(&pic, 50).look,
        Look::of(PORT_FRONT, LINK_PAUSED, LINK_DASH),
        "only listening: dashed, and dimmed while paused"
    );
    // a passive port at the input end: a stream whose input only listens
    let g = Dump::new()
        .node(10, json!({ "media.class": "Stream/Output/Audio" }))
        .audio(11, 10, "output", "output_FL", "FL")
        .node(40, json!({ "media.class": "Stream/Input/Audio" }))
        .port_with(
            41,
            "input",
            json!({ "node.id": 40, "port.name": "input_FL", "audio.channel": "FL", "port.passive": true }),
            json!({ "mediaType": "audio", "mediaSubtype": "dsp" }),
        )
        .link(50, (10, 11), (40, 41), "active")
        .graph();
    let (_, pic) = picture(&g);
    assert_eq!(
        line(&pic, 50).look,
        Look::of(PORT_FRONT, 1.0, LINK_DASH),
        "passive at its input: dashed"
    );
}
