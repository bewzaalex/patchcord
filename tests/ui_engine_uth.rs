//! Under the hood, as it shows what PipeWire has (spec/ui/engine.md «Under the hood»).

mod common;

use common::Dump;
use patchcord::config::State;
use patchcord::pipewire::events::{Event, EventKind};
use patchcord::render::picture::Picture;
use patchcord::ui::under_the_hood::{UnderTheHood, event_rows, object_rows, problem_rows, system};
use serde_json::json;
use std::collections::VecDeque;

const WINDOW: [f32; 2] = [1280.0, 800.0];

fn on(tab: &str) -> UnderTheHood {
    let mut panel = State::default().under_the_hood;
    panel.on = true;
    panel.tab = tab.into();
    UnderTheHood::new(panel)
}

#[test]
fn ui_engine_uth_01() {
    let uth = on("system");
    assert_eq!(
        uth.place(WINDOW),
        [0.0, 470.0, 1280.0, 330.0],
        "the window's bottom, its whole width"
    );
    let objects = Dump::new()
        .node(47, json!({ "node.name": "sink" }))
        .object(
            85,
            "Link",
            json!({}),
            json!({ "state": "error", "error": "no common format" }),
        )
        .objects();
    let mut uth = uth;
    let mut pic = Picture::default();
    let place = uth.place(WINDOW);
    let events = VecDeque::from([Event {
        time: "12:03:41.120".into(),
        kind: EventKind::Added,
        type_name: "Node".into(),
        id: 47,
        what: "sink".into(),
    }]);
    uth.draw(&mut pic, place, &objects, &events, None);
    let texts: Vec<&str> = pic.labels.iter().map(|l| l.text.as_str()).collect();
    for tab in ["SYSTEM", "OBJECTS 2", "PW-TOP", "EVENTS 1", "PROBLEMS 1"] {
        assert!(texts.contains(&tab), "{tab} in {texts:?}");
    }
}

#[test]
fn ui_engine_uth_02() {
    let objects = Dump::new()
        .object(0, "Core", json!({ "core.name": "pipewire-0", "default.clock.rate": 48000 }), json!({ "version": "1.6.9", "name": "pipewire-0" }))
        .object(39, "Metadata", json!({ "metadata.name": "settings" }), json!({}))
        .client(52, json!({ "application.name": "WirePlumber", "application.version": "0.5.15", "core.version": "1.6.9", "wireplumber.daemon": true }))
        .client(43, json!({ "application.name": "WirePlumber [export]", "wireplumber.daemon": true, "wireplumber.export-core": true }))
        .client(71, json!({ "application.name": "Firefox" }))
        .objects();
    let sections = system(&objects);
    let titles: Vec<&str> = sections.iter().map(|s| s.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Core",
            "Core props",
            "Metadata settings",
            "Session manager (client 52)"
        ],
        "nothing else of the system (P-2)"
    );
    let core = &sections[0].items;
    assert!(core.iter().any(|(k, v)| k == "version" && v == "1.6.9"));
    assert!(
        sections[1]
            .items
            .iter()
            .any(|(k, v)| k == "default.clock.rate" && *v == json!(48000))
    );
    let sm = &sections[3].items;
    assert_eq!(sm.len(), 3, "its name and versions: {sm:?}");
}

#[test]
fn ui_engine_uth_03() {
    for name in ["typical", "stress"] {
        let objects = common::test_objects(name);
        let rows = object_rows(&objects);
        assert_eq!(rows.len(), objects.all().count(), "every object a row");
        for (id, cells) in &rows {
            let o = objects.get(*id).unwrap();
            let key = match o.kind {
                patchcord::model::Kind::Node => Some("node.name"),
                patchcord::model::Kind::Port => Some("port.name"),
                patchcord::model::Kind::Client => Some("application.name"),
                _ => None,
            };
            if let Some(key) = key {
                assert_eq!(cells[4], o.prop(key).unwrap_or_default(), "object {id}");
            }
            if o.kind == patchcord::model::Kind::Link {
                assert_eq!(cells[4], "", "a link has no name");
            }
        }
    }
}

#[test]
fn ui_engine_uth_05() {
    let events = VecDeque::from([Event {
        time: "12:03:52.009".into(),
        kind: EventKind::Changed,
        type_name: "Node".into(),
        id: 66,
        what: "state → error, error → busy".into(),
    }]);
    assert_eq!(
        event_rows(&events),
        [[
            "12:03:52.009",
            "changed",
            "Node",
            "66",
            "state → error, error → busy"
        ]]
    );
}

#[test]
fn ui_engine_uth_06() {
    let objects = Dump::new()
        .object(
            66,
            "Node",
            json!({}),
            json!({ "state": "error", "error": "Device or resource busy" }),
        )
        .object(
            67,
            "Node",
            json!({}),
            json!({ "state": "running", "error": null }),
        )
        .object(
            97,
            "Link",
            json!({}),
            json!({ "state": "error", "error": "no common format" }),
        )
        .object(98, "Link", json!({}), json!({ "state": "paused" }))
        .objects();
    assert_eq!(
        problem_rows(&objects),
        [
            ["Node", "66", "error", "Device or resource busy"],
            ["Link", "97", "error", "no common format"],
        ],
        "only what PipeWire calls an error"
    );
}
