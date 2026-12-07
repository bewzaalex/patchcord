//! How Patchcord reads PipeWire (spec/integration/pipewire.md), what can be judged without it;
//! on the running PipeWire, in `pipewire_live.rs`.

mod common;

use common::{Dump, Running, request};
use patchcord::engine::select::Selection;
use patchcord::pipewire::Update;
use patchcord::pipewire::events::{EventKind, corrected};
use patchcord::ui::Wheel;
use serde_json::json;
use winit::keyboard::NamedKey;

#[test]
fn integration_pipewire_read_02() {
    // what PipeWire told: driver 91; what reading the node again finds: driver 374
    let told = json!({ "id": 201, "type": "PipeWire:Interface:Node", "info": {
        "change-mask": ["state"], "state": "running", "error": null, "n-input-ports": 2,
        "props": { "node.name": "patchcord-meter-507", "node.driver-id": 91 } } });
    let mut read = told.clone();
    read["info"]["props"]["node.driver-id"] = json!(374);
    let event = corrected(&told, &read).expect("a correction");
    assert_eq!(event.kind, EventKind::Corrected);
    assert_eq!(event.kind.word(), "corrected");
    assert_eq!((event.type_name.as_str(), event.id), ("Node", 201));
    assert_eq!(event.what, "node.driver-id → 374");
    assert!(corrected(&told, &told).is_none(), "the same: nothing said");

    // a port count PipeWire left as it was
    let mut read = told.clone();
    read["info"]["n-input-ports"] = json!(3);
    assert_eq!(corrected(&told, &read).unwrap().what, "n-input-ports → 3");
}

#[test]
fn integration_pipewire_lost_02() {
    // Firefox playing into a sink; HDMI linked to nothing
    let d = Dump::new()
        .client(8, json!({ "application.name": "Firefox" }))
        .node(
            10,
            json!({ "media.class": "Stream/Output/Audio", "client.id": 8 }),
        )
        .audio(11, 10, "output", "output_FL", "FL")
        .node(
            20,
            json!({ "device.id": 1, "media.class": "Audio/Sink", "node.description": "Speakers" }),
        )
        .audio(21, 20, "input", "playback_FL", "FL")
        .node(
            30,
            json!({ "device.id": 2, "media.class": "Audio/Sink", "node.description": "HDMI" }),
        )
        .audio(31, 30, "input", "playback_FL", "FL")
        .link(50, (10, 11), (20, 21), "active");
    let mut r = Running::new(d);
    // a step to undo
    r.click(r.link_middle(50));
    r.named(NamedKey::Delete);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(None),
    });
    r.send(Update::Remove(50));
    let link = Dump::new()
        .link(51, (10, 11), (30, 31), "active")
        .0
        .remove(0);
    r.send(Update::Put(link));
    // a link being carried when it is lost: dropped, nothing made
    let (from, to) = (r.dot(11), r.dot(21));
    r.press_and_move(from, [to[0] + 6.0, to[1]]);
    assert!(r.app.carried().is_some());
    r.send(Update::Gone("connection error".into()));
    assert_eq!(r.app.carried(), None);
    r.app.release();
    assert!(r.asked().is_empty());
    // pressing on a port and moving carries no link
    r.press_and_move(from, [to[0] + 6.0, to[1]]);
    assert_eq!(r.app.carried(), None);
    r.app.release();
    // Delete and undo do nothing; the link stays selected
    r.click(r.link_middle(51));
    r.named(NamedKey::Delete);
    r.key("z", true, false);
    r.key("z", true, true);
    assert!(r.asked().is_empty(), "nothing asked of PipeWire");
    assert_eq!(r.app.selection(), Some(Selection::Link(51)));
    // viewing works as ever: selecting, zooming, finding, the panels
    r.click(r.dot(31));
    assert_eq!(r.app.selection(), Some(Selection::Port(31)));
    let zoom = r.app.view().zoom;
    r.app.pointer_moved([600.0, 400.0]);
    r.app.wheel(Wheel::Lines(1.0));
    assert!(r.app.view().zoom > zoom);
    r.key("f", true, false);
    r.key("h", false, false);
    assert_eq!(r.app.find_text(), Some("h"));
    r.named(NamedKey::Escape);
    let window = r.app.graph_window();
    r.key("i", false, false);
    assert!(r.app.graph_window()[2] < window[2]);
    // connected again: the undo steps gone, nothing selected
    r.send(Update::Connected);
    assert_eq!(r.app.selection(), None);
    r.key("z", true, false);
    assert!(r.asked().is_empty(), "nothing left to undo");
}
