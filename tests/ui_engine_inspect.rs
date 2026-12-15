//! The inspector, as it shows an object (spec/ui/engine.md «Inspector»).

mod common;

use common::Dump;
use patchcord::model::{Graph, Objects};
use patchcord::render::picture::Picture;
use patchcord::ui::inspector::{Header, Inspector, header, info, lines, params, props};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// A small graph: Firefox playing to a sink, every kind of object beside.
fn dump() -> Dump {
    Dump::new()
        .client(34, json!({ "application.name": "Firefox" }))
        .node(47, json!({ "node.description": "Scarlett 2i2 USB Analog Stereo", "media.class": "Audio/Sink" }))
        .node(71, json!({ "node.name": "Firefox", "application.name": "Firefox", "client.id": 34, "media.class": "Stream/Output/Audio" }))
        .audio(76, 71, "output", "output_FL", "FL")
        .audio(167, 47, "input", "playback_FL", "FL")
        .link(85, (71, 76), (47, 167), "active")
        .object(52, "Device", json!({ "device.description": "Scarlett 2i2 USB", "media.class": "Audio/Device" }), json!({}))
        .object(1, "Module", json!({ "module.name": "libpipewire-module-rt" }), json!({ "name": "libpipewire-module-rt" }))
        .object(14, "Factory", json!({ "factory.name": "support.node.driver" }), json!({ "type": "PipeWire:Interface:Node" }))
        .object(0, "Core", json!({ "core.name": "pipewire-0" }), json!({}))
}

fn objects_and_graph(dump: &Dump) -> (Objects, Graph) {
    let objects = dump.objects();
    let graph = Graph::from_objects(&objects, None);
    (objects, graph)
}

fn what(objects: &Objects, graph: &Graph, id: u32) -> (String, String) {
    let h = header(objects, graph, id).unwrap();
    (h.title, h.what)
}

#[test]
fn ui_engine_inspect_01() {
    let mut d = dump();
    d.0.push(json!({ "id": 30, "type": "PipeWire:Interface:Metadata", "props": { "metadata.name": "default" }, "metadata": [] }));
    let (objects, graph) = objects_and_graph(&d);
    let rows = [
        (47, "Scarlett 2i2 USB Analog Stereo", "node 47 · Audio/Sink"),
        (
            167,
            "Scarlett 2i2 USB Analog Stereo · playback_FL",
            "port 167 · input",
        ),
        (
            85,
            "Firefox → Scarlett 2i2 USB Analog Stereo",
            "link 85 · output_FL → playback_FL",
        ),
        (52, "Scarlett 2i2 USB", "device 52 · Audio/Device"),
        (34, "Firefox", "client 34"),
        (1, "libpipewire-module-rt", "module 1"),
        (
            14,
            "support.node.driver",
            "factory 14 · PipeWire:Interface:Node",
        ),
        (0, "pipewire-0", "core 0"),
        (30, "default", "metadata 30"),
    ];
    for (id, title, under) in rows {
        assert_eq!(
            what(&objects, &graph, id),
            (title.into(), under.into()),
            "{id}"
        );
    }

    // without the name its row asks for: named by its type
    let bare = Dump::new()
        .object(5, "Profiler", json!({}), json!({}))
        .object(38, "Metadata", json!({}), json!({}));
    let (objects, graph) = objects_and_graph(&bare);
    assert_eq!(
        what(&objects, &graph, 5),
        ("Profiler".into(), "profiler 5".into())
    );
    assert_eq!(
        what(&objects, &graph, 38),
        ("Metadata".into(), "metadata 38".into())
    );
}

/// Every key the object has, found in one of its tabs, as PipeWire spells it.
fn every_key_shown(objects: &Objects) {
    for o in objects.all() {
        let shown: BTreeSet<String> = info(o)
            .into_iter()
            .chain(props(o))
            .map(|(k, _)| k)
            .chain(params(o).into_iter().map(|(k, _)| k))
            .collect();
        let mut keys = BTreeSet::new();
        for (k, v) in o.raw.as_object().unwrap() {
            match k.as_str() {
                "info" => {
                    for (k, v) in v.as_object().unwrap() {
                        match k.as_str() {
                            "props" => keys.extend(v.as_object().unwrap().keys().cloned()),
                            "params" => keys.extend(v.as_object().unwrap().keys().cloned()),
                            _ => {
                                keys.insert(k.clone());
                            }
                        }
                    }
                }
                "props" => keys.extend(v.as_object().unwrap().keys().cloned()),
                _ => {
                    keys.insert(k.clone());
                }
            }
        }
        let missing: Vec<_> = keys.difference(&shown).collect();
        assert!(missing.is_empty(), "object {}: {missing:?} not shown", o.id);
    }
}

#[test]
fn ui_engine_inspect_02() {
    for name in ["typical", "stress", "showcase"] {
        every_key_shown(&common::test_objects(name));
    }
    // a value as PipeWire gives it: no error is «null», a driver «true»
    let (objects, _) = objects_and_graph(&Dump::new().object(
        9,
        "Node",
        json!({ "node.driver": true }),
        json!({ "error": null }),
    ));
    let o = objects.get(9).unwrap();
    let text = |items: Vec<(String, Value)>, key: &str| {
        let lines = patchcord::ui::sheet::pairs(&items, 400.0);
        let line = lines.iter().find(|l| l.pieces[0].0 == key).unwrap();
        line.pieces[1].0.clone()
    };
    assert_eq!(text(info(o), "error"), "null");
    assert_eq!(text(props(o), "node.driver"), "true");
}

/// A list or an object in one line, a string as it is (UI-ENGINE-INSPECT-02).
#[test]
fn ui_engine_inspect_02_in_a_line() {
    use patchcord::ui::sheet::value_text;
    assert_eq!(value_text(&json!("running")), "running");
    assert_eq!(value_text(&Value::Null), "null");
    assert_eq!(value_text(&json!(true)), "true");
    assert_eq!(value_text(&json!(["r", "w"])), r#"["r", "w"]"#);
    assert_eq!(
        value_text(&json!({ "mediaType": "audio", "rate": 48000 })),
        r#"{"mediaType": "audio", "rate": 48000}"#
    );
}

#[test]
fn ui_engine_inspect_03() {
    let dump = Dump::new().object(
        47,
        "Node",
        json!({ "media.class": "Audio/Sink" }),
        json!({
            "state": "running",
            "params": {
                "EnumFormat": [{ "mediaType": "audio", "position": ["FL", "FR"] }],
                "Props": []
            }
        }),
    );
    let (objects, _) = objects_and_graph(&dump);
    let o = objects.get(47).unwrap();
    // INFO: a line a field, key then value
    let info_lines = lines(o, "info", 400.0, &BTreeSet::new());
    assert_eq!(
        info_lines[0].pieces,
        [
            ("id".into(), info_lines[0].pieces[0].1),
            ("47".into(), info_lines[0].pieces[1].1)
        ]
    );
    // PARAMS: a folding heading a parameter, its content as JSON, indented
    let params = lines(o, "params", 400.0, &BTreeSet::new());
    let text: Vec<&str> = params.iter().map(|l| l.pieces[0].0.as_str()).collect();
    assert_eq!(text[0], "▾ EnumFormat · 1");
    assert_eq!(&text[1..4], ["[", "{", "\"mediaType\": \"audio\","]);
    assert!(text.contains(&"▾ Props · 0"));
    let folded = BTreeSet::from(["EnumFormat".to_string()]);
    let params = lines(o, "params", 400.0, &folded);
    assert_eq!(params[0].pieces[0].0, "▸ EnumFormat · 1");
    assert_eq!(
        params[1].pieces[0].0, "▾ Props · 0",
        "its content folded away"
    );
    // a value too long for a line goes on to the next
    let long = vec![("k".to_string(), json!("word ".repeat(40)))];
    assert!(patchcord::ui::sheet::pairs(&long, 200.0).len() > 1);
}

#[test]
fn ui_engine_inspect_04() {
    let dump = Dump::new()
        .client(9, json!({ "application.name": "Patchcord" }))
        .node(71, json!({ "node.name": "Firefox", "media.class": "Stream/Output/Audio" }))
        .node(100, json!({ "node.name": "Patchcord signal meter", "client.id": 9, "media.class": "Stream/Input/Audio" }))
        .audio(76, 71, "output", "output_FL", "FL")
        .audio(181, 100, "input", "input_FL", "FL")
        .link(92, (71, 76), (100, 181), "active");
    let objects = dump.objects();
    let graph = Graph::from_objects(&objects, Some(9));
    let note = |id| header(&objects, &graph, id).and_then(|h: Header| h.own);
    assert!(note(92).unwrap().starts_with("Patchcord runs this link"));
    assert!(note(100).unwrap().starts_with("Patchcord runs this node"));
    assert_eq!(note(71), None);
    assert_eq!(note(76), None);
}

#[test]
fn ui_engine_inspect_05() {
    let (objects, graph) = objects_and_graph(&dump());
    let mut panel = patchcord::config::State::default().inspector;
    panel.on = true;
    let mut inspector = Inspector::new(panel);
    let mut pic = Picture::default();
    let mut note_lines = |_: &str, _: f32| 2;
    inspector.draw(
        &mut pic,
        &mut note_lines,
        [800.0, 0.0, 460.0, 600.0],
        &objects,
        &graph,
        None,
    );
    let texts: Vec<&str> = pic.labels.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(texts, ["INSPECTOR", "Select a node, a port or a link"]);
    let (caption, nothing) = (&pic.labels[0], &pic.labels[1]);
    assert!(caption.centred && nothing.centred, "both centred");
    assert_eq!(caption.x, nothing.x, "one over the other");
    assert!(caption.baseline < nothing.baseline, "the caption above");

    // an object shown: no caption, its name at the panel's top
    let mut pic = Picture::default();
    inspector.draw(
        &mut pic,
        &mut note_lines,
        [800.0, 0.0, 460.0, 600.0],
        &objects,
        &graph,
        Some(47),
    );
    assert!(!pic.labels.iter().any(|l| l.text == "INSPECTOR"));
    assert_eq!(pic.labels[0].text, "Scarlett 2i2 USB Analog Stereo");
    assert!(
        pic.labels[0].baseline < 30.0,
        "at the top: {}",
        pic.labels[0].baseline
    );
}
