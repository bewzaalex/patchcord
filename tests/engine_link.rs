//! spec/behavior/engine.md «Linking», «Undo»: which ports take a carried link, Patchcord's own
//! links, and the steps undone and done again.

mod common;

use common::Dump;
use patchcord::engine::link::{Ends, History, Step, own_link, own_port, takers};
use patchcord::model::Graph;
use serde_json::json;

const PATCHCORD: u32 = 9;

/// Firefox, a sink with two inputs (one linked to Firefox already), a MIDI keyboard and synth,
/// and Patchcord's own level meter.
fn graph() -> Graph {
    Dump::new()
        .client(PATCHCORD, json!({ "application.name": "Patchcord" }))
        .client(8, json!({ "application.name": "Firefox" }))
        .node(
            10,
            json!({ "media.class": "Stream/Output/Audio", "client.id": 8 }),
        )
        .audio(11, 10, "output", "output_FL", "FL")
        .audio(12, 10, "input", "input_FL", "FL")
        .node(20, json!({ "device.id": 1, "media.class": "Audio/Sink" }))
        .audio(21, 20, "input", "playback_FL", "FL")
        .audio(22, 20, "input", "playback_FR", "FR")
        .node(30, json!({ "device.id": 2, "media.class": "Midi/Bridge" }))
        .port(
            31,
            30,
            "output",
            "keys",
            json!({ "mediaType": "application", "mediaSubtype": "control" }),
        )
        .port(
            32,
            30,
            "input",
            "synth",
            json!({ "mediaType": "application", "mediaSubtype": "control" }),
        )
        .node(
            40,
            json!({ "media.class": "Stream/Input/Audio", "client.id": PATCHCORD }),
        )
        .audio(41, 40, "input", "input_FL", "FL")
        .link(50, (10, 11), (20, 21), "active")
        .link(51, (10, 11), (40, 41), "active")
        .graph_with_own(PATCHCORD)
}

#[test]
fn behavior_engine_link_02() {
    let g = graph();
    let from_firefox: Vec<u32> = takers(&g, 11).into_iter().collect();
    assert_eq!(
        from_firefox,
        [12, 22],
        "audio inputs not linked to it, its own node's too; never the meter"
    );
    assert_eq!(
        takers(&g, 31).into_iter().collect::<Vec<_>>(),
        [32],
        "from a MIDI output: MIDI inputs only"
    );
}

#[test]
fn behavior_engine_link_05() {
    let g = graph();
    assert!(own_port(&g, 41), "the meter's port starts no link");
    assert!(own_link(&g, 51), "a link to the meter is Patchcord's own");
    assert!(!own_link(&g, 50));
}

#[test]
fn behavior_engine_undo_01() {
    let g = graph();
    let ends = Ends::between(&g, 21, 11).unwrap();
    assert_eq!(
        (ends.output_port, ends.input_port),
        (11, 21),
        "whichever end was carried"
    );
    let mut h = History::default();
    h.record(Step::Made(ends.clone()));
    let undo = h.undo().unwrap().reversed();
    assert_eq!(
        undo,
        Step::Removed(ends.clone()),
        "a link made, then Ctrl+Z: it is taken away"
    );
    assert_eq!(h.redo(), Some(Step::Made(ends)), "Ctrl+Shift+Z: made again");
    // a move is one step; undone, it moves back
    let (hdmi, scarlett) = (
        Ends::between(&g, 11, 21).unwrap(),
        Ends::between(&g, 11, 22).unwrap(),
    );
    let moved = Step::Moved {
        from: hdmi.clone(),
        to: scarlett.clone(),
    };
    assert_eq!(
        moved.reversed(),
        Step::Moved {
            from: scarlett,
            to: hdmi
        }
    );
}

#[test]
fn behavior_engine_undo_03() {
    let g = graph();
    let e = Ends::between(&g, 11, 22).unwrap();
    let mut h = History::default();
    h.record(Step::Made(e.clone()));
    h.undo();
    h.record(Step::Removed(e));
    assert_eq!(
        h.redo(),
        None,
        "a new change after an undo drops the way forward"
    );
}

#[test]
fn behavior_engine_undo_02() {
    let g = graph();
    let e = Ends::between(&g, 11, 22).unwrap();
    let mut gone = g.clone();
    gone.ports.remove(&22);
    assert_eq!(
        e.gone_in(&gone).as_deref(),
        Some(e.input_node_name.as_str()),
        "the node whose port is gone, by name"
    );
    assert_eq!(e.gone_in(&g), None);
}
