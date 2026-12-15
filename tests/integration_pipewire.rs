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
fn integration_pipewire_lost_01() {
    // Firefox and Spotify each playing to a sink; then a program more, placed as it came
    let d = Dump::new()
        .node(
            10,
            json!({ "media.class": "Stream/Output/Audio", "node.name": "firefox" }),
        )
        .audio(11, 10, "output", "output_FL", "FL")
        .node(
            20,
            json!({ "media.class": "Audio/Sink", "node.description": "Speakers" }),
        )
        .audio(21, 20, "input", "playback_FL", "FL")
        .node(
            30,
            json!({ "media.class": "Stream/Output/Audio", "node.name": "spotify" }),
        )
        .audio(31, 30, "output", "output_FL", "FL")
        .node(
            40,
            json!({ "media.class": "Audio/Sink", "node.description": "HDMI" }),
        )
        .audio(41, 40, "input", "playback_FL", "FL")
        .link(50, (10, 11), (20, 21), "active")
        .link(51, (30, 31), (40, 41), "active");
    let mut r = Running::new(d);
    let more = Dump::new()
        .node(
            5,
            json!({ "media.class": "Stream/Output/Audio", "node.name": "mpv" }),
        )
        .audio(6, 5, "output", "output_FL", "FL")
        .link(62, (5, 6), (40, 41), "active");
    for o in more.0 {
        r.send(Update::Put(o));
    }
    r.click(r.dot(11));
    assert!(r.app.selection().is_some());
    // lost: the graph shown as it was
    let before = r.app.layout().unwrap().places.clone();
    assert_ne!(
        before,
        patchcord::engine::layout::Layout::afresh(r.app.graph()).places,
        "placed as it came, not as A would"
    );
    r.send(Update::Gone("connection error".into()));
    assert_eq!(r.app.layout().unwrap().places, before, "as it was");
    // PipeWire restarted: its objects new, their ids given out again, Spotify given Firefox's
    for id in [5, 6, 10, 11, 20, 21, 30, 31, 40, 41, 50, 51, 62] {
        r.send(Update::Remove(id));
    }
    let again = Dump::new()
        .node(
            10,
            json!({ "media.class": "Stream/Output/Audio", "node.name": "spotify" }),
        )
        .audio(11, 10, "output", "output_FL", "FL")
        .node(
            20,
            json!({ "media.class": "Audio/Sink", "node.description": "HDMI" }),
        )
        .audio(21, 20, "input", "playback_FL", "FL")
        .node(
            30,
            json!({ "media.class": "Audio/Sink", "node.description": "Speakers" }),
        )
        .audio(31, 30, "input", "playback_FL", "FL")
        .node(
            70,
            json!({ "media.class": "Stream/Output/Audio", "node.name": "firefox" }),
        )
        .audio(71, 70, "output", "output_FL", "FL")
        .node(
            80,
            json!({ "media.class": "Stream/Output/Audio", "node.name": "mpv" }),
        )
        .audio(81, 80, "output", "output_FL", "FL")
        .link(50, (10, 11), (20, 21), "active")
        .link(72, (70, 71), (30, 31), "active")
        .link(82, (80, 81), (30, 31), "active");
    for o in again.0 {
        r.send(Update::Put(o));
    }
    r.send(Update::Connected);
    // laid out afresh, as A does; nothing selected
    let afresh = patchcord::engine::layout::Layout::afresh(r.app.graph());
    assert_eq!(
        r.app.layout().unwrap().places,
        afresh.places,
        "laid out afresh"
    );
    assert_eq!(r.app.selection(), None);

    // the thread that talks to PipeWire gone, a link taken away: Patchcord's own reason
    // (spec/ui/messages.md)
    let mut r = Running::cut_off(
        Dump::new()
            .node(10, json!({ "media.class": "Stream/Output/Audio" }))
            .audio(11, 10, "output", "output_FL", "FL")
            .node(20, json!({ "media.class": "Audio/Sink" }))
            .audio(21, 20, "input", "playback_FL", "FL")
            .link(50, (10, 11), (20, 21), "active"),
    );
    r.click(r.link_middle(50));
    r.named(winit::keyboard::NamedKey::Delete);
    assert!(
        r.app.said().iter().any(|t| t.starts_with(
            "Patchcord lost its connection to PipeWire: Patchcord's PipeWire thread stopped."
        )),
        "{:?}",
        r.app.said()
    );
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
        .object(
            2,
            "Device",
            json!({ "media.class": "Audio/Device", "device.description": "HDMI card" }),
            json!({}),
        )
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
    // undo and redo in area-line, as with nothing to undo, their tooltips saying why
    use patchcord::render::picture::Look;
    use patchcord::ui::toolbar::Button;
    let in_area_line = |r: &mut Running, button: Button| {
        let [x, y, w, h] = r.app.toolbar().button(button).expect("drawn");
        let pic = r.draw();
        let looks: Vec<Look> = pic
            .drawn()
            .into_iter()
            .filter(|d| {
                !d.points.is_empty()
                    && d.points.iter().all(|p| {
                        p[0] >= x - 0.01
                            && p[0] <= x + w + 0.01
                            && p[1] >= y - 0.01
                            && p[1] <= y + h + 0.01
                    })
            })
            .map(|d| d.look)
            .collect();
        !looks.is_empty()
            && looks
                .iter()
                .all(|l| *l == Look::solid(patchcord::tokens::AREA_LINE))
    };
    r.draw();
    assert!(
        in_area_line(&mut r, Button::Undo),
        "undo dim, a step there to undo"
    );
    assert!(in_area_line(&mut r, Button::Redo));
    for (button, what) in [
        (Button::Undo, "undo · Ctrl+Z"),
        (Button::Redo, "redo · Ctrl+Shift+Z"),
    ] {
        let [x, y, w, h] = r.app.toolbar().button(button).expect("drawn");
        r.app.pointer_moved([x + w / 2.0, y + h / 2.0]);
        let (verb, key) = what.split_once(" · ").unwrap();
        assert_eq!(
            r.app.tip(),
            Some(format!("Can't {verb} while the connection to PipeWire is lost · {key}").as_str())
        );
    }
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
    let window = r.app.graph_room();
    r.key("i", false, false);
    assert!(r.app.graph_room()[2] < window[2]);
    // Devices: shown, but a default clicked asks nothing
    r.key("d", false, false);
    let pic = r.draw();
    let hdmi = pic
        .labels
        .iter()
        .find(|l| l.text == "HDMI")
        .expect("HDMI's node in Devices");
    r.click([hdmi.x - 13.0, hdmi.baseline - 5.0]);
    assert!(r.asked().is_empty(), "no default asked");
    // connected again: the undo steps gone, nothing selected
    r.send(Update::Connected);
    assert_eq!(r.app.selection(), None);
    let [x, y, w, h] = r.app.toolbar().button(Button::Undo).expect("drawn");
    r.app.pointer_moved([x + w / 2.0, y + h / 2.0]);
    assert_eq!(
        r.app.tip(),
        Some("Nothing to undo · Ctrl+Z"),
        "as ever once connected"
    );
    r.key("z", true, false);
    assert!(r.asked().is_empty(), "nothing left to undo");
}
