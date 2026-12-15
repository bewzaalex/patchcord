//! Devices (spec/ui/engine.md «Devices», spec/behavior/engine.md «Devices»), on a graph shaped on
//! a real computer's: its sound and its HDMI, both «Built-in Audio» (01-sink-rotate in the graph
//! base), and a Scarlett.

mod common;

use common::{Dump, Running, WINDOW};
use patchcord::model::{Graph, Way, devices};
use patchcord::pipewire::{Command, Update};
use patchcord::render::picture::{Label, Picture};
use patchcord::tokens::{AREA_LINE, PANEL_GROUND, SELECTED, TEXT_DIM, TOOLBAR_HEIGHT};
use patchcord::ui::TextMeasure;
use serde_json::json;
use winit::keyboard::NamedKey;

fn graph() -> Dump {
    let pch = json!({
        "params": {
            "EnumProfile": [
                { "index": 0, "name": "off", "description": "Off", "available": "yes" },
                { "index": 1, "name": "output:analog-stereo+input:analog-stereo", "description": "Analog Stereo Duplex", "available": "yes" },
                { "index": 2, "name": "output:analog-stereo", "description": "Analog Stereo Output", "available": "yes" }
            ],
            "Profile": [{ "index": 1, "name": "output:analog-stereo+input:analog-stereo", "description": "Analog Stereo Duplex", "available": "yes", "save": false }],
            "EnumRoute": [
                { "index": 0, "direction": "Input", "name": "analog-input-internal-mic", "description": "Internal Microphone", "available": "unknown", "profiles": [1], "devices": [0] },
                { "index": 1, "direction": "Input", "name": "analog-input-mic", "description": "Microphone", "available": "no", "profiles": [1], "devices": [0] },
                { "index": 2, "direction": "Output", "name": "analog-output-speaker", "description": "Speakers", "available": "unknown", "profiles": [1, 2], "devices": [4] },
                { "index": 3, "direction": "Output", "name": "analog-output-headphones", "description": "Headphones", "available": "no", "profiles": [1, 2], "devices": [4] },
                { "index": 4, "direction": "Output", "name": "analog-output-lineout", "description": "Line Out", "available": "yes", "profiles": [2], "devices": [4] }
            ],
            "Route": [
                { "index": 0, "direction": "Input", "name": "analog-input-internal-mic", "description": "Internal Microphone", "available": "unknown", "device": 0, "save": false },
                { "index": 2, "direction": "Output", "name": "analog-output-speaker", "description": "Speakers", "available": "unknown", "device": 4, "save": false }
            ]
        }
    });
    let hdmi = json!({
        "params": {
            "EnumProfile": [
                { "index": 0, "name": "off", "description": "Off", "available": "yes" },
                { "index": 1, "name": "output:hdmi-stereo", "description": "Digital Stereo (HDMI) Output", "available": "no" }
            ],
            "Profile": [{ "index": 0, "name": "off", "description": "Off", "available": "yes", "save": false }],
            "EnumRoute": [], "Route": []
        }
    });
    let mut dump = Dump::new()
        .object(43, "Device", json!({ "media.class": "Audio/Device", "device.description": "Built-in Audio", "device.nick": "HDA Intel PCH", "device.name": "alsa_card.pci-0000_00_1b.0" }), pch)
        .object(42, "Device", json!({ "media.class": "Audio/Device", "device.description": "Built-in Audio", "device.nick": "HDA Intel HDMI", "device.name": "alsa_card.pci-0000_00_03.0" }), hdmi)
        .object(52, "Device", json!({ "media.class": "Audio/Device", "device.description": "Scarlett 2i2 USB", "device.name": "alsa_card.usb-Focusrite_Scarlett_2i2_USB-00" }), json!({}))
        .object(60, "Device", json!({ "media.class": "Video/Device", "device.description": "Integrated Camera" }), json!({}))
        .node(48, json!({ "media.class": "Audio/Sink", "node.name": "alsa_output.pci-0000_00_1b.0.analog-stereo", "node.description": "Built-in Audio Analog Stereo", "device.id": 43, "card.profile.device": 4 }))
        .node(49, json!({ "media.class": "Audio/Source", "node.name": "alsa_input.pci-0000_00_1b.0.analog-stereo", "node.description": "Built-in Audio Analog Stereo", "device.id": 43, "card.profile.device": 0 }))
        .node(61, json!({ "media.class": "Video/Source", "node.name": "v4l2_input", "device.id": 60 }));
    dump.0.push(json!({
        "id": 30, "type": "PipeWire:Interface:Metadata", "props": { "metadata.name": "default" },
        "metadata": [
            { "subject": 0, "key": "default.configured.audio.sink", "type": "Spa:String:JSON", "value": { "name": "something.else" } },
            { "subject": 0, "key": "default.audio.sink", "type": "Spa:String:JSON", "value": { "name": "alsa_output.pci-0000_00_1b.0.analog-stereo" } },
            { "subject": 0, "key": "default.audio.source", "type": "Spa:String:JSON", "value": "{\"name\":\"nothing.here\"}" }
        ]
    }));
    dump
}

/// The devices as Devices lists them, its nodes named as their blocks.
fn listed(dump: &Dump) -> Vec<patchcord::model::Device> {
    let objects = dump.objects();
    devices(&objects, &Graph::from_objects(&objects, None))
}

/// Devices on, drawn.
fn shown() -> (Running, Picture) {
    let mut r = Running::new(graph());
    r.key("d", false, false);
    let pic = r.draw();
    (r, pic)
}

fn label<'a>(pic: &'a Picture, text: &str) -> &'a Label {
    pic.labels
        .iter()
        .find(|l| l.text == text)
        .unwrap_or_else(|| panic!("«{text}» not drawn"))
}

/// Where a label's words are, to click them.
fn on(l: &Label) -> [f32; 2] {
    [l.x + 4.0, l.baseline - 4.0]
}

#[test]
fn ui_engine_devices_01() {
    // audio devices only; by name, then device.name; a repeated name told apart by its nick
    let list = listed(&graph());
    let names: Vec<(&str, Option<&str>)> = list
        .iter()
        .map(|d| (d.name.as_str(), d.told.as_deref()))
        .collect();
    assert_eq!(
        names,
        [
            ("Built-in Audio", Some("HDA Intel HDMI")),
            ("Built-in Audio", Some("HDA Intel PCH")),
            ("Scarlett 2i2 USB", None),
        ]
    );
    // by name, case not counting, before device.name: «alpha» first though its device.name
    // sorts last; two of one name, by device.name
    let order = Dump::new()
        .object(1, "Device", json!({ "media.class": "Audio/Device", "device.description": "beta", "device.name": "alsa_card.a" }), json!({}))
        .object(2, "Device", json!({ "media.class": "Audio/Device", "device.description": "Alpha", "device.name": "alsa_card.z" }), json!({}))
        .object(3, "Device", json!({ "media.class": "Audio/Device", "device.description": "Card 10", "device.name": "alsa_card.m2", "device.nick": "x" }), json!({}))
        .object(4, "Device", json!({ "media.class": "Audio/Device", "device.description": "Card 9", "device.name": "alsa_card.m1", "device.nick": "x" }), json!({}));
    let names: Vec<String> = listed(&order).iter().map(|d| d.name.clone()).collect();
    assert_eq!(names, ["Alpha", "beta", "Card 9", "Card 10"]);
    // as the user sees it: a panel in the graph's upper left corner, its titles
    let (mut r, pic) = shown();
    let [x, y, _, _] = r.app.graph_room();
    assert_eq!(y, TOOLBAR_HEIGHT, "the panel takes no room from the graph");
    let title = label(&pic, "DEVICE");
    assert!(
        title.x - x > 8.0 && title.x - x < 16.0,
        "against the room's left edge, its own side room alone: {}",
        title.x - x
    );
    for t in ["PROFILE", "DEFAULT INPUT", "DEFAULT OUTPUT"] {
        assert_eq!(label(&pic, t).baseline, title.baseline);
    }
    assert!(
        title.baseline - y > 14.0 && title.baseline - y < 40.0,
        "near its top"
    );
    let order: Vec<f32> = ["Built-in Audio", "Scarlett 2i2 USB"]
        .iter()
        .map(|t| label(&pic, t).baseline)
        .collect();
    assert!(order[0] < order[1]);
    // the inspector on and the window narrower: the card's least doesn't fit beside it, so a
    // band across the top, the graph and the inspector under it
    r.key("i", false, false);
    let pic = r.draw_in([900.0, WINDOW[1]]);
    let [_, y, _, _] = r.app.graph_room();
    let title = label(&pic, "DEVICE");
    assert!(title.x < 14.0, "from the window's left: {}", title.x);
    let last = label(&pic, "Scarlett 2i2 USB").baseline;
    assert!(
        title.baseline > TOOLBAR_HEIGHT && last < y && y - last < 24.0,
        "the graph's room under its last line: {y}"
    );
    // a panel against the graph's room's left and top, its free corner rounded, one line at its
    // right and bottom; where it reaches the inspector, square, the line there the inspector's
    // Devices' own right line: an area-line from its top right that goes no lower than it
    let own_right = |pic: &Picture, b: [f32; 4]| {
        pic.drawn().into_iter().any(|d| {
            d.look == patchcord::render::picture::Look::solid(AREA_LINE)
                && d.points
                    .iter()
                    .any(|p| (p[0] - b[2]).abs() < 1.0 && (p[1] - b[1]).abs() < 1.0)
                && d.points.iter().all(|p| p[1] <= b[3] + 1.0)
        })
    };
    let mut r = Running::new(graph());
    r.key("d", false, false);
    let pic = r.draw();
    let (b, vertices) = panel(&pic);
    assert!(
        b[2] < WINDOW[0] - 1.0,
        "as wide as its columns, not the window"
    );
    // a fan: a triangle from its middle to each edge's two points; four corners alone, twelve
    assert!(
        vertices > 12,
        "its free corner rounded: {vertices} vertices"
    );
    assert!(own_right(&pic, b), "its own line at its right");
    // the inspector on, the window narrowed till the panel is as wide as the room left
    r.key("i", false, false);
    let met = (840..=1280).rev().step_by(10).find_map(|width| {
        let pic = r.draw_in([width as f32, WINDOW[1]]);
        let room = r.app.graph_room();
        let (b, vertices) = panel(&pic);
        // the inspector's line there drawn after Devices' ground, whole from the room's top, so
        // it is one line with the rest (UI-ENGINE-LINE-01)
        let drawn = pic.drawn();
        let ground = drawn
            .iter()
            .position(|d| {
                d.look == patchcord::render::picture::Look::solid(PANEL_GROUND)
                    && common::bounds(&d.points)[1] >= TOOLBAR_HEIGHT - 0.5
                    && common::bounds(&d.points)[0].abs() < 0.5
            })
            .expect("Devices' ground");
        let whole_after = drawn.iter().enumerate().any(|(k, d)| {
            let l = common::bounds(&d.points);
            k > ground
                && d.look == patchcord::render::picture::Look::solid(AREA_LINE)
                && (l[0] - room[2]).abs() < 1.0
                && (l[2] - room[2]).abs() < 1.0
                && l[1] <= TOOLBAR_HEIGHT + 0.5
                && l[3] > b[3] + 1.0
        });
        ((b[2] - room[2]).abs() < 0.5 && room[1] < TOOLBAR_HEIGHT + 0.5)
            .then(|| (width, vertices, own_right(&pic, b), whole_after))
    });
    let (width, vertices, own, whole_after) = met.expect("a window where it meets the inspector");
    assert!(
        whole_after,
        "{width}: the inspector's line whole over Devices"
    );
    assert!(
        vertices <= 12,
        "{width}: square where it meets the inspector: {vertices}"
    );
    assert!(!own, "{width}: no line of its own there: the inspector's");

    // F with the card on: every block fitted under it, none under the card (NAV-03, P-1)
    // a graph taller than wide: fitted to the whole room, its top would stand in the room's
    // top, under the card
    let mut tall = graph();
    for k in 0..2u32 {
        let n = 500 + k * 10;
        tall = tall
            .node(n, json!({ "media.class": "Audio/Sink" }))
            .audio(n + 1, n, "input", "in", "FL")
            .audio(n + 2, n, "output", "out", "FL");
        if k > 0 {
            tall = tall.link(n + 3, (n - 10, n - 8), (n, n + 1), "active");
        }
    }
    // tall: many nodes linked to nothing, in rows under the chains
    for k in 0..40u32 {
        let n = 900 + k * 10;
        tall = tall.node(n, json!({ "media.class": "Audio/Sink" })).audio(
            n + 1,
            n,
            "input",
            "in",
            "FL",
        );
    }
    let mut r = Running::new(tall);
    r.key("d", false, false);
    r.draw();
    r.key("f", false, false);
    r.draw();
    let places: Vec<_> = r.app.layout().unwrap().places.values().copied().collect();
    for p in places {
        for corner in [[p.x, p.y], [p.x + 230.0, p.y], [p.x, p.y + p.height]] {
            let at = r.in_window(corner);
            assert!(
                !r.app.over_devices(at),
                "a block fitted under the card at {at:?}"
            );
        }
    }

    // a wheel or a pinch over the card: the graph neither moved nor zoomed
    let (mut r, pic) = shown();
    let over = on(label(&pic, "Scarlett 2i2 USB"));
    r.app.pointer_moved(over);
    let view = r.app.view();
    r.app.wheel(patchcord::ui::Wheel::Lines(2.0));
    r.app.pinch(0.2);
    assert_eq!(r.app.view(), view, "nothing to the graph");

    // more lines than the room holds: the panel down to the room's bottom, meeting Under the
    // hood, square there, no line of its own at its bottom; its titles at its top; a scrollbar
    let mut r = Running::new(many());
    r.key("d", false, false);
    r.key("u", false, false);
    let pic = r.draw();
    let room = r.app.graph_room();
    let (b, vertices) = panel(&pic);
    assert!(
        (b[3] - (room[1] + room[3])).abs() < 0.5,
        "down to the room's bottom: {b:?}"
    );
    assert!(
        vertices <= 12,
        "square where it meets Under the hood: {vertices}"
    );
    assert!(
        !pic.drawn().iter().any(|d| {
            let l = common::bounds(&d.points);
            d.look == patchcord::render::picture::Look::solid(AREA_LINE)
                && (l[1] - b[3]).abs() < 1.0
                && (l[3] - b[3]).abs() < 1.0
                && (l[2] - b[2]).abs() < 1.0
        }),
        "no line of its own at its bottom"
    );
    assert!(
        label(&pic, "DEVICE").baseline < b[1] + 30.0,
        "its titles at its top"
    );
    assert!(scrollbar(&pic).is_some(), "a scrollbar");
    // a band with more lines than half the window holds: half the window high, a scrollbar
    let mut r = Running::new(many());
    r.key("d", false, false);
    r.key("i", false, false);
    let pic = r.draw_in([900.0, WINDOW[1]]);
    let room = r.app.graph_room();
    assert!(
        (room[1] - (TOOLBAR_HEIGHT + WINDOW[1] / 2.0)).abs() < 0.5,
        "the band half the window high: the room from {}",
        room[1]
    );
    assert!(scrollbar(&pic).is_some(), "the band's scrollbar");
}

/// A graph with more audio devices than a room under the toolbar and over Under the hood holds:
/// the three of `graph`, and twenty cards more, «Card 01» to «Card 20».
fn many() -> Dump {
    let mut d = graph();
    for k in 1..=20u32 {
        d = d.object(
            100 + k,
            "Device",
            json!({ "media.class": "Audio/Device", "device.description": format!("Card {k:02}"), "device.name": format!("alsa_card.{k}") }),
            json!({}),
        );
    }
    d
}

/// Devices' panel in the room's upper left corner: its bounds, and how many vertices its ground.
fn panel(pic: &Picture) -> ([f32; 4], usize) {
    pic.drawn()
        .into_iter()
        .filter(|d| d.look == patchcord::render::picture::Look::solid(PANEL_GROUND))
        .map(|d| (common::bounds(&d.points), d.points.len()))
        .find(|(b, _)| b[0].abs() < 0.5 && (b[1] - TOOLBAR_HEIGHT).abs() < 0.5)
        .expect("Devices' panel in the room's upper left corner")
}

/// The scrollbar's thumb drawn: its bounds.
fn scrollbar(pic: &Picture) -> Option<[f32; 4]> {
    pic.drawn()
        .iter()
        .find(|d| d.look == patchcord::render::picture::Look::solid(patchcord::tokens::SCROLLBAR))
        .map(|d| common::bounds(&d.points))
}

#[test]
fn behavior_engine_devices_06() {
    let mut r = Running::new(many());
    r.key("d", false, false);
    r.key("u", false, false);
    let pic = r.draw();
    let first = label(&pic, "Built-in Audio").baseline;
    let title = label(&pic, "DEVICE").baseline;
    let over = on(label(&pic, "Card 05"));
    let view = r.app.view();
    // the wheel down over it: its lines up under its titles, the graph as it was
    r.app.pointer_moved(over);
    r.app.wheel(patchcord::ui::Wheel::Lines(-1.0));
    let pic = r.draw();
    let moved = label(&pic, "Built-in Audio").baseline;
    assert!(moved < first, "its lines up: {first} to {moved}");
    assert_eq!(
        label(&pic, "DEVICE").baseline,
        title,
        "its titles where they were"
    );
    assert_eq!(r.app.view(), view, "the graph as it was");
    // the first line, now under the titles: held to its lines' room, so not drawn over them
    let clip = label(&pic, "Built-in Audio")
        .clip
        .expect("held to its lines' room");
    assert!(clip[1] > title, "its lines' room under the titles");
    // a press where a line is hidden under the titles: the titles', no list opens
    if moved < clip[1] {
        let field = [on(label(&pic, "Analog Stereo Duplex"))[0], moved - 4.0];
        r.click(field);
        let pic = r.draw();
        assert!(
            !pic.labels.iter().any(|l| l.text == "Analog Stereo Output"),
            "a hidden line's field takes no press: no list"
        );
    }
    // scrolled to its last line: the wheel down again does nothing
    for _ in 0..50 {
        r.app.wheel(patchcord::ui::Wheel::Lines(-1.0));
    }
    let pic = r.draw();
    let last = label(&pic, "Scarlett 2i2 USB");
    let room = r.app.graph_room();
    assert!(
        last.baseline <= room[1] + room[3] && last.baseline > room[1] + room[3] - 40.0,
        "its last line at the room's bottom: {}",
        last.baseline
    );
    r.app.wheel(patchcord::ui::Wheel::Lines(-1.0));
    assert_eq!(
        label(&r.draw(), "Scarlett 2i2 USB").baseline,
        last.baseline,
        "no further"
    );
    // its thumb dragged up: its lines follow
    let [x0, y0, x1, y1] = scrollbar(&pic).expect("a scrollbar");
    let grip = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
    r.press_and_move(grip, [grip[0], grip[1] - 1000.0]);
    r.app.release();
    assert_eq!(
        label(&r.draw(), "Built-in Audio").baseline,
        first,
        "dragged to its top"
    );
}

#[test]
fn behavior_engine_nav_03_beside_devices() {
    // F with Devices down to the room's bottom: the graph fitted beside it, not under it
    let mut r = Running::new(many());
    r.key("d", false, false);
    r.key("u", false, false);
    let pic = r.draw();
    let (b, _) = panel(&pic);
    r.key("f", false, false);
    let size = r.app.layout().unwrap().size();
    let left = r.in_window([0.0, 0.0])[0];
    let right = r.in_window(size)[0];
    let room = r.app.graph_room();
    assert!(
        left >= b[2] - 0.5,
        "beside the panel: from {left}, the panel to {}",
        b[2]
    );
    assert!(right <= room[0] + room[2] + 0.5);
}

#[test]
fn ui_engine_devices_02() {
    let list = listed(&graph());
    let pch = &list[1];
    assert_eq!(
        pch.profile.as_ref().unwrap().description,
        "Analog Stereo Duplex"
    );
    assert_eq!(
        pch.profiles.len(),
        3,
        "every profile it offers, Off among them"
    );
    let (input, output) = (&pch.nodes[0], &pch.nodes[1]);
    assert_eq!((input.id, input.way), (49, Way::In));
    assert_eq!((output.id, output.way), (48, Way::Out));
    // a node of its own that is no sink and no source, as a headset's loopback behind
    // `Audio/Source/Internal`: not listed
    let internal = graph().node(
        47,
        json!({ "media.class": "Audio/Source/Internal", "node.name": "bluez_capture_internal", "device.id": 43, "card.profile.device": 0 }),
    );
    let ids: Vec<u32> = listed(&internal)[1].nodes.iter().map(|n| n.id).collect();
    assert_eq!(ids, [49, 48], "only its sink and its source");
    let ports = |n: &patchcord::model::DeviceNode| {
        n.routes
            .iter()
            .map(|p| p.description.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        ports(output),
        ["Speakers", "Headphones"],
        "this profile's ports for its place on the device; Line Out not in it"
    );
    assert_eq!(ports(input), ["Internal Microphone", "Microphone"]);
    // its profile off: its name and profile dim, nothing more
    let (_, pic) = shown();
    let off = label(&pic, "Off");
    assert_eq!(off.colour, TEXT_DIM);
    // a repeated name: what tells it apart after it, dim
    assert_eq!(label(&pic, " · HDA Intel PCH").colour, TEXT_DIM);
    // the same name twice, nicks alike: told apart by device.name
    let mut twins = graph();
    for o in twins.0.iter_mut() {
        if o["id"] == 42 || o["id"] == 43 {
            o["info"]["props"]["device.nick"] = json!("HDA Intel");
        }
    }
    let list = listed(&twins);
    assert_eq!(list[0].told.as_deref(), Some("alsa_card.pci-0000_00_03.0"));
    // a device with no description: named as the inspector names it
    let mut bare = graph();
    for o in bare.0.iter_mut() {
        if o["id"] == 52 {
            o["info"]["props"]
                .as_object_mut()
                .unwrap()
                .remove("device.description");
        }
    }
    let objects = bare.objects();
    let g = Graph::from_objects(&objects, None);
    let inspector = patchcord::ui::inspector::header(&objects, &g, 52)
        .unwrap()
        .title;
    let scarlett = listed(&bare).into_iter().find(|d| d.id == 52).unwrap();
    assert_eq!(scarlett.name, inspector);
    // nodes with no port: in Pro Audio, none offered, its name as its block says it, dim; HDMI
    // with no screen, its ports all not available, a field saying its name, dim
    let scarlett = json!({
        "params": {
            "EnumProfile": [{ "index": 3, "name": "pro-audio", "description": "Pro Audio", "available": "yes" }],
            "Profile": [{ "index": 3, "name": "pro-audio", "description": "Pro Audio", "available": "yes" }],
            "EnumRoute": [
                { "index": 0, "direction": "Input", "name": "hdmi-input", "description": "HDMI In", "available": "no", "profiles": [3], "devices": [1] }
            ],
            "Route": []
        }
    });
    let mut portless = graph();
    portless.0.retain(|o| o["id"] != 52);
    let portless = portless
        .object(52, "Device", json!({ "media.class": "Audio/Device", "device.description": "Scarlett 2i2 USB", "device.name": "alsa_card.usb-Focusrite_Scarlett_2i2_USB-00" }), scarlett)
        .node(70, json!({ "media.class": "Audio/Sink", "node.name": "alsa_output.usb-Focusrite.pro-output-0", "node.description": "Scarlett 2i2 USB Pro", "device.id": 52, "card.profile.device": 0 }))
        .node(71, json!({ "media.class": "Audio/Source", "node.name": "alsa_input.usb-Focusrite.pro-input-0", "node.description": "Scarlett 2i2 USB Pro In", "device.id": 52, "card.profile.device": 1 }));
    let mut r = Running::new(portless);
    r.key("d", false, false);
    let pic = r.draw();
    let pro = label(&pic, "Scarlett 2i2 USB Pro");
    assert_eq!(pro.colour, TEXT_DIM, "no port: its name, dim");
    let arrow_after = |l: &Label| {
        pic.labels
            .iter()
            .any(|a| a.text == "▾" && a.baseline == l.baseline && a.x > l.x)
    };
    assert!(!arrow_after(pro), "nothing to choose: words, not a field");
    let hdmi = label(&pic, "Scarlett 2i2 USB Pro In");
    assert_eq!(hdmi.colour, TEXT_DIM);
    assert!(arrow_after(hdmi), "routes to choose: a field");
    r.click(on(hdmi));
    let pic = r.draw();
    assert_eq!(
        label(&pic, "HDMI In").colour,
        TEXT_DIM,
        "a field: its ports in a list, not available"
    );
    // a click closes the list; another on the name with nothing to choose opens none
    r.click(on(pro));
    r.draw();
    r.click(on(pro));
    let pic = r.draw();
    assert!(
        !pic.labels.iter().any(|l| l.text == "HDMI In"),
        "nothing to choose: no list"
    );
}

#[test]
fn ui_engine_devices_03() {
    // a longer profile chosen: no column moves (it was as wide as the longest already)
    // Line Out, offered only in the other profile, longer than any route of this one
    let mut first = graph();
    let mic = "Microphone on the front panel jack";
    for o in first.0.iter_mut() {
        if o["id"] == 43 {
            o["info"]["params"]["EnumRoute"][4]["description"] =
                json!("Line Out on the back panel");
            // an input route offered only in the other profile, longer than any here
            o["info"]["params"]["EnumRoute"][1]["description"] = json!(mic);
            o["info"]["params"]["EnumRoute"][1]["profiles"] = json!([2]);
        }
    }
    let mut r = Running::new(Dump(first.0.clone()));
    r.key("d", false, false);
    let pic = r.draw();
    let columns = |pic: &Picture| {
        (
            label(pic, "DEFAULT INPUT").x,
            label(pic, "DEFAULT OUTPUT").x,
        )
    };
    let before = columns(&pic);
    let room = common::Measure.measure(
        mic,
        patchcord::render::picture::Face::Sans,
        patchcord::tokens::SIZE_FIELD,
    );
    assert!(
        before.1 - before.0 > room,
        "DEFAULT INPUT as wide as a route offered in another profile: {} for {room}",
        before.1 - before.0
    );
    let mut changed = first;
    for o in changed.0.iter_mut() {
        if o["id"] == 43 {
            o["info"]["params"]["Profile"] = json!([{ "index": 2, "name": "output:analog-stereo", "description": "Analog Stereo Output", "available": "yes" }]);
        }
    }
    r.send(Update::Put(
        changed.0.into_iter().find(|o| o["id"] == 43).unwrap(),
    ));
    let pic = r.draw();
    assert_eq!(
        columns(&pic),
        before,
        "a profile and a route offered elsewhere: no column moves"
    );
    // a narrow window: the card no wider than the room less its margins, words cut whole under
    // the pointer; the window small, Devices alone on by D (BEHAVIOR-ENGINE-PANELS-01)
    r.draw_in([560.0, WINDOW[1]]);
    r.key("d", false, false);
    let pic = r.draw_in([560.0, WINDOW[1]]);
    let [x, _, w, _] = r.app.graph_room();
    let right = pic
        .labels
        .iter()
        .filter(|l| l.size == patchcord::tokens::SIZE_FIELD && !l.to_left)
        .map(|l| l.x)
        .fold(0.0, f32::max);
    assert!(right < x + w - 14.0, "within the room: {right}");
    // the window narrower than Devices' least: a band, each column narrower than its least,
    // nothing past the window's right edge
    let pic = r.draw_in([420.0, WINDOW[1]]);
    let output = label(&pic, "DEFAULT OUTPUT").x;
    let past = pic
        .labels
        .iter()
        .filter(|l| l.size == patchcord::tokens::SIZE_FIELD && !l.to_left)
        .map(|l| l.x + l.width)
        .fold(0.0, f32::max);
    assert!(output < 420.0 && past <= 420.0, "{output} {past}");
    // narrower still, a title cut: whole under the pointer
    let pic = r.draw_in([300.0, WINDOW[1]]);
    let title = label(&pic, "DEFAULT OUTPUT");
    assert!(
        common::Measure.measure(&title.text, title.face, title.size) > title.width,
        "cut"
    );
    r.app.pointer_moved(on(title));
    assert_eq!(r.app.tip(), Some("DEFAULT OUTPUT"));
}

#[test]
fn ui_engine_devices_04() {
    let list = listed(&graph());
    let output = &list[1].nodes[1];
    let available: Vec<bool> = output.routes.iter().map(|p| p.not_available).collect();
    assert_eq!(available, [false, true], "unknown as any; no said so");
    // a port's list open: every port, the chosen in `selected`, one not available dim, said so
    let (mut r, pic) = shown();
    r.click(on(label(&pic, "Speakers")));
    let pic = r.draw();
    let chosen: Vec<&Label> = pic.labels.iter().filter(|l| l.text == "Speakers").collect();
    assert!(
        chosen.iter().any(|l| l.colour == SELECTED),
        "the chosen, in selected"
    );
    assert_eq!(label(&pic, "Headphones").colour, TEXT_DIM);
    assert!(label(&pic, "not available").to_left);
    assert!(
        pic.over_from.is_some(),
        "the list floats over all else, its text too"
    );
    // a profile's list: one not available dim, said so, the list wide enough for both
    r.named(NamedKey::Escape);
    let pic = r.draw();
    r.click(on(label(&pic, "Off")));
    let pic = r.draw();
    let hdmi = label(&pic, "Digital Stereo (HDMI) Output");
    assert_eq!(hdmi.colour, TEXT_DIM);
    let said = label(&pic, "not available");
    assert!(said.baseline == hdmi.baseline && said.x > hdmi.x + 150.0);
    // wider than its field where a choice with «not available» beside it wouldn't fit: the
    // words apart, the field narrower than both
    let m = |l: &Label| common::Measure.measure(&l.text, l.face, l.size);
    let field = label(&pic, "Off");
    assert!(
        field.width < m(hdmi) + m(said),
        "the field narrower than both"
    );
    assert!(
        said.x - m(said) >= hdmi.x + m(hdmi),
        "«not available» clear of its words"
    );

    // the window ending under the field: the list over it
    let window = [1280.0, 150.0];
    let mut r = Running::new(graph());
    r.draw_in(window);
    r.key("d", false, false);
    let pic = r.draw_in(window);
    let field = pic
        .labels
        .iter()
        .find(|l| l.text == "Analog Stereo Duplex")
        .expect("the PCH's profile")
        .clone();
    r.click(on(&field));
    let pic = r.draw_in(window);
    let output = label(&pic, "Analog Stereo Output").baseline;
    assert!(
        output < field.baseline,
        "over the field: {output} {}",
        field.baseline
    );
    assert!(output > 0.0, "within the window");

    // the output's list near the window's right edge: moved left, whole in the window
    let size = |l: &Label| l.text.chars().count() as f32 * l.size * common::MEASURE_ADVANCE;
    for width in (600..=1280).step_by(40) {
        let window = [width as f32, 800.0];
        let mut r = Running::new(graph());
        // the window first: D in a small one turns Devices on alone (BEHAVIOR-ENGINE-PANELS-01)
        r.draw_in(window);
        r.key("d", false, false);
        let pic = r.draw_in(window);
        let route = pic
            .labels
            .iter()
            .find(|l| l.text == "Speakers")
            .expect("the output's route")
            .clone();
        r.click(on(&route));
        let pic = r.draw_in(window);
        let said = label(&pic, "not available");
        assert!(said.x <= window[0], "{width}: its right edge at {}", said.x);
        let headphones = label(&pic, "Headphones");
        assert!(
            headphones.x >= 0.0,
            "{width}: its left edge at {}",
            headphones.x
        );
    }

    // a profile longer than its narrowed column, and than any not available with its words:
    // the list as wide as it needs, the profile whole (as a real card's «Analog Surround 4.0
    // Output + Analog Stereo Input»)
    let window = [600.0, 800.0];
    let long = "Analog Surround 4.0 Output + Analog Stereo Input";
    let mut dump = graph();
    for o in dump.0.iter_mut() {
        if o["id"] == 43 {
            o["info"]["params"]["EnumProfile"]
                .as_array_mut()
                .unwrap()
                .push(
                    json!({ "index": 9, "name": "output:analog-surround-40+input:analog-stereo",
                    "description": long, "available": "yes", "priority": 1 }),
                );
        }
    }
    let mut r = Running::new(dump);
    r.draw_in(window);
    r.key("d", false, false);
    let pic = r.draw_in(window);
    let field = pic
        .labels
        .iter()
        .find(|l| l.text == "Analog Stereo Duplex")
        .expect("the PCH's profile")
        .clone();
    let long_size = long.chars().count() as f32 * field.size * common::MEASURE_ADVANCE;
    assert!(
        long_size > field.width,
        "the column narrowed, the long profile wouldn't fit it"
    );
    r.click(on(&field));
    let pic = r.draw_in(window);
    for profile in ["Analog Stereo Duplex", "Analog Stereo Output", long] {
        let line = pic
            .labels
            .iter()
            .rfind(|l| l.text == profile)
            .expect("in the list");
        assert!(
            size(line) <= line.width,
            "«{profile}» whole: {} of {}",
            size(line),
            line.width
        );
    }
}

#[test]
fn ui_engine_devices_05() {
    let list = listed(&graph());
    let pch = &list[1];
    assert!(
        pch.nodes[1].default,
        "the default sink, as default.audio.sink says"
    );
    assert!(!pch.nodes[0].default);
}

#[test]
fn behavior_engine_devices_01() {
    let mut r = Running::new(graph());
    assert!(!label_drawn(&r.draw(), "DEVICE"), "off at first");
    r.key("d", false, false);
    assert!(label_drawn(&r.draw(), "DEVICE"));
    assert!(r.app.kept_state().devices, "kept between runs");
    r.key("d", false, false);
    assert!(!label_drawn(&r.draw(), "DEVICE"));

    // on when Patchcord quits: written to its state, read from it at the next start
    let dir = std::env::temp_dir().join(format!("patchcord-devices-01-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let paths = patchcord::config::Paths {
        settings: dir.join("config.toml"),
        state: dir.join("state.toml"),
    };
    let state = paths.state.clone();
    let mut r = Running::keeping(graph(), paths);
    r.key("d", false, false);
    r.app.quit();
    assert!(patchcord::config::read_state(&state).values.devices, "on");
    let mut r = Running::keeping(
        graph(),
        patchcord::config::Paths {
            settings: dir.join("config.toml"),
            state: state.clone(),
        },
    );
    r.app.quit();
    assert!(!patchcord::config::read_state(&state).values.devices, "off");
    let _ = std::fs::remove_dir_all(&dir);
}

fn label_drawn(pic: &Picture, text: &str) -> bool {
    pic.labels.iter().any(|l| l.text == text)
}

#[test]
fn behavior_engine_devices_02() {
    let (mut r, pic) = shown();
    let field = on(label(&pic, "Analog Stereo Duplex"));
    // opened, then Esc: closed, nothing asked
    r.click(field);
    assert!(label_drawn(&r.draw(), "Analog Stereo Output"));
    r.named(NamedKey::Escape);
    assert!(!label_drawn(&r.draw(), "Analog Stereo Output"));
    // opened, a click elsewhere: closed, nothing asked
    r.click(field);
    r.draw();
    r.click([600.0, 300.0]);
    assert!(!label_drawn(&r.draw(), "Analog Stereo Output"));
    // opened, a click on the toolbar's +: closed, and zoomed in
    r.click(field);
    r.draw();
    let zoom = r.app.view().zoom;
    let [x, y, w, h] = r
        .app
        .toolbar()
        .button(patchcord::ui::toolbar::Button::ZoomIn)
        .expect("drawn");
    r.click([x + w / 2.0, y + h / 2.0]);
    assert!(!label_drawn(&r.draw(), "Analog Stereo Output"), "closed");
    assert!(r.app.view().zoom > zoom, "and zoomed in");
    // the profile it has, chosen again: nothing asked
    r.click(field);
    let pic = r.draw();
    let again = pic
        .labels
        .iter()
        .filter(|l| l.text == "Analog Stereo Duplex")
        .find(|l| l.colour == SELECTED)
        .unwrap()
        .clone();
    r.click(on(&again));
    assert!(r.asked().is_empty());
    assert!(
        !label_drawn(&r.draw(), "Analog Stereo Output"),
        "the list closed"
    );
    // a click on the card where nothing is to be chosen: nothing, nothing selected under it
    let pic = r.draw();
    r.click(on(label(&pic, "Scarlett 2i2 USB")));
    assert!(r.asked().is_empty());
    assert_eq!(r.app.selection(), None);
    // another: asked of PipeWire, the list closed
    r.click(field);
    let pic = r.draw();
    r.click(on(label(&pic, "Analog Stereo Output")));
    let asked = r.asked();
    assert!(
        matches!(
            asked[..],
            [Command::Profile {
                device: 43,
                index: 2,
                ..
            }]
        ),
        "{asked:?}"
    );
    assert!(!label_drawn(&r.draw(), "Analog Stereo Output"));
    // read back not as asked: what it has said, not a refusal (UI-MESSAGES-TEXT-18)
    r.send(Update::Has {
        request: common::request(&asked[0]),
        now: "Analog Stereo Duplex".into(),
    });
    assert_eq!(
        r.app.said(),
        [
            "Built-in Audio · HDA Intel PCH has the profile Analog Stereo Duplex, not Analog Stereo Output as asked."
        ]
    );
    // a profile not available: not on `sheet` under the pointer, nothing asked, the list open
    let pic = r.draw();
    r.click(on(label(&pic, "Off")));
    let pic = r.draw();
    let hdmi = on(label(&pic, "Digital Stereo (HDMI) Output"));
    let sheets = |pic: &Picture| {
        pic.drawn()
            .iter()
            .filter(|d| d.look == patchcord::render::picture::Look::solid(patchcord::tokens::SHEET))
            .count()
    };
    let before = sheets(&pic);
    r.app.pointer_moved(hdmi);
    assert_eq!(
        sheets(&r.draw()),
        before,
        "nothing on sheet under the pointer"
    );
    r.click(hdmi);
    assert!(r.asked().is_empty());
    assert!(
        label_drawn(&r.draw(), "Digital Stereo (HDMI) Output"),
        "the list open"
    );

    // HDMI's profile chosen while its screen was plugged in, the screen now gone, not
    // available: clicked, nothing asked, the list stays open
    let mut dump = graph();
    for o in dump.0.iter_mut() {
        if o["id"] == 42 {
            o["info"]["params"]["Profile"] = json!([{ "index": 1, "name": "output:hdmi-stereo", "description": "Digital Stereo (HDMI) Output", "available": "no", "save": false }]);
        }
    }
    let mut r = Running::new(dump);
    r.key("d", false, false);
    let pic = r.draw();
    r.click(on(label(&pic, "Digital Stereo (HDMI) Output")));
    let pic = r.draw();
    let chosen = pic
        .labels
        .iter()
        .filter(|l| l.text == "Digital Stereo (HDMI) Output")
        .find(|l| l.colour == SELECTED)
        .expect("the one chosen now, in selected")
        .clone();
    r.click(on(&chosen));
    assert!(r.asked().is_empty());
    assert!(label_drawn(&r.draw(), "Off"), "the list open");
}

#[test]
fn behavior_engine_devices_03() {
    // Line Out offered in this profile too, available
    let mut dump = graph();
    for o in dump.0.iter_mut() {
        if o["id"] == 43 {
            o["info"]["params"]["EnumRoute"][4]["profiles"] = json!([1, 2]);
        }
    }
    let mut r = Running::new(dump);
    r.key("d", false, false);
    let pic = r.draw();
    r.click(on(label(&pic, "Speakers")));
    let pic = r.draw();
    // the route it has, chosen again: nothing asked, the list closed
    let again = pic
        .labels
        .iter()
        .filter(|l| l.text == "Speakers")
        .find(|l| l.colour == SELECTED)
        .unwrap()
        .clone();
    r.click(on(&again));
    assert!(r.asked().is_empty());
    assert!(!label_drawn(&r.draw(), "Headphones"), "the list closed");
    let pic = r.draw();
    r.click(on(label(&pic, "Speakers")));
    let pic = r.draw();
    // a port not available: nothing asked, the list open
    r.click(on(label(&pic, "Headphones")));
    assert!(r.asked().is_empty());
    let pic = r.draw();
    // another: asked of PipeWire
    r.click(on(label(&pic, "Line Out")));
    let asked = r.asked();
    assert!(
        matches!(
            asked[..],
            [Command::Route {
                device: 43,
                index: 4,
                place: 4,
                ..
            }]
        ),
        "{asked:?}"
    );
    // refused: said why, the node as its block names it, the route by its description
    // (UI-MESSAGES-TEXT-16)
    r.send(Update::Done {
        request: common::request(&asked[0]),
        result: Err("no".into()),
    });
    assert_eq!(
        r.app.said(),
        ["PipeWire didn't give Built-in Audio Analog Stereo the route Line Out: no."]
    );
    // read back not as asked: what it has said (UI-MESSAGES-TEXT-19)
    let pic = r.draw();
    r.click(on(label(&pic, "Speakers")));
    let pic = r.draw();
    r.click(on(label(&pic, "Line Out")));
    let asked = r.asked();
    r.send(Update::Has {
        request: common::request(&asked[0]),
        now: "Speakers".into(),
    });
    assert_eq!(
        r.app.said().last().copied(),
        Some("Built-in Audio Analog Stereo has the route Speakers, not Line Out as asked.")
    );

    // the headphones' route chosen, the headphones then unplugged, not available: clicked,
    // nothing asked, the list stays open
    let mut dump = graph();
    for o in dump.0.iter_mut() {
        if o["id"] == 43 {
            o["info"]["params"]["Route"][1] = json!({ "index": 3, "direction": "Output", "name": "analog-output-headphones", "description": "Headphones", "available": "no", "device": 4, "save": false });
        }
    }
    let mut r = Running::new(dump);
    r.key("d", false, false);
    let pic = r.draw();
    r.click(on(label(&pic, "Headphones")));
    let pic = r.draw();
    let chosen = pic
        .labels
        .iter()
        .filter(|l| l.text == "Headphones")
        .find(|l| l.colour == SELECTED)
        .expect("the one chosen now, in selected")
        .clone();
    r.click(on(&chosen));
    assert!(r.asked().is_empty());
    assert!(label_drawn(&r.draw(), "Speakers"), "the list open");
}

#[test]
fn behavior_engine_devices_04() {
    let (mut r, pic) = shown();
    // the input's radio button, off: left of its port
    let port = label(&pic, "Internal Microphone");
    r.click([port.x - 13.0, port.baseline - 5.0]);
    let asked = r.asked();
    assert!(
        matches!(&asked[..], [Command::Default { sink: false, node_name, .. }] if node_name == "alsa_input.pci-0000_00_1b.0.analog-stereo"),
        "{asked:?}"
    );
    // refused: said why, the node as its block names it, and which default (UI-MESSAGES-TEXT-17)
    r.send(Update::Done {
        request: common::request(&asked[0]),
        result: Err("no".into()),
    });
    assert_eq!(
        r.app.said(),
        ["PipeWire didn't make Built-in Audio Analog Stereo the default input: no."]
    );
    // the output's, on already: nothing asked
    let port = label(&pic, "Speakers");
    r.click([port.x - 13.0, port.baseline - 5.0]);
    assert!(r.asked().is_empty());
}

#[test]
fn behavior_engine_devices_05() {
    // refused: said why, nothing to undo
    let (mut r, pic) = shown();
    r.click(on(label(&pic, "Analog Stereo Duplex")));
    let pic = r.draw();
    r.click(on(label(&pic, "Analog Stereo Output")));
    let request = common::request(&r.asked()[0]);
    r.send(Update::Done {
        request,
        result: Err("set param id:2 (Spa:Enum:ParamId:Profile) flags:00000000 failed".into()),
    });
    assert_eq!(
        r.app.said(),
        [
            "PipeWire didn't give Built-in Audio · HDA Intel PCH the profile Analog Stereo Output: set param id:2 (Spa:Enum:ParamId:Profile) flags:00000000 failed."
        ]
    );
    assert!(!r.key("z", true, false));
    assert!(r.asked().is_empty(), "not a step Ctrl+Z undoes");

    // a list open on a device's profiles, other devices unplugged: it stays on the same
    // device; a press before the card is drawn again chooses what was under it, of that device
    let (mut r, pic) = shown();
    r.click(on(label(&pic, "Analog Stereo Duplex")));
    let pic = r.draw();
    let output = on(label(&pic, "Analog Stereo Output"));
    r.arrives(Update::Remove(42));
    r.arrives(Update::Remove(52));
    r.settle();
    r.click(output);
    let asked = r.asked();
    assert!(
        matches!(
            asked[..],
            [Command::Profile {
                device: 43,
                index: 2,
                ..
            }]
        ),
        "{asked:?}"
    );
    // the device itself gone before the press: nothing asked, nothing else chosen
    let (mut r, pic) = shown();
    r.click(on(label(&pic, "Analog Stereo Duplex")));
    let pic = r.draw();
    let output = on(label(&pic, "Analog Stereo Output"));
    r.arrives(Update::Remove(43));
    r.settle();
    r.click(output);
    assert!(r.asked().is_empty());
    assert!(
        !label_drawn(&r.draw(), "Analog Stereo Output"),
        "the list closed"
    );

    // a list open on a node's ports, its device switched to Off elsewhere: the list closes
    let (mut r, pic) = shown();
    r.click(on(label(&pic, "Speakers")));
    assert!(label_drawn(&r.draw(), "Headphones"));
    let mut off = graph().0.into_iter().find(|o| o["id"] == 43).unwrap();
    off["info"]["params"]["Profile"] =
        json!([{ "index": 0, "name": "off", "description": "Off", "available": "yes" }]);
    r.arrives(Update::Put(off));
    r.arrives(Update::Remove(48));
    r.arrives(Update::Remove(49));
    r.settle();
    assert!(!label_drawn(&r.draw(), "Headphones"), "the list closed");
}
