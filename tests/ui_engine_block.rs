//! A node's block (spec/ui/engine.md, «Blocks»).

mod common;

use common::Dump;
use patchcord::engine::geometry::ordered_ports;
use serde_json::json;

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
}
