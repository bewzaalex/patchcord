//! What the user does with the inspector (spec/behavior/engine.md «The inspector»).

mod common;

use common::{Dump, WINDOW};
use patchcord::config::{Panel, State, read_state};
use patchcord::model::{Graph, Objects};
use patchcord::render::picture::Picture;
use patchcord::ui::inspector::{Inspector, lines};
use serde_json::json;
use std::collections::BTreeSet;

fn on() -> Inspector {
    let mut panel = State::default().inspector;
    panel.on = true;
    Inspector::new(panel)
}

fn objects() -> Objects {
    Dump::new()
        .node(
            47,
            json!({ "node.description": "Sink", "media.class": "Audio/Sink" }),
        )
        .node(
            48,
            json!({ "node.description": "Source", "media.class": "Audio/Source" }),
        )
        .objects()
}

/// Draws the inspector, as a frame does, showing `id`.
fn draw(inspector: &mut Inspector, objects: &Objects, id: Option<u32>) -> Picture {
    let graph = Graph::from_objects(objects, None);
    let mut pic = Picture::default();
    let place = inspector.place(WINDOW, 0.0, WINDOW[1]);
    inspector.draw(
        &mut pic,
        &mut |_: &str, _: f32| 2,
        place,
        objects,
        &graph,
        id,
    );
    pic
}

#[test]
fn behavior_engine_inspect_01() {
    let mut inspector = Inspector::new(State::default().inspector);
    assert_eq!(inspector.width(WINDOW[0]), 0.0, "off: no room taken");
    inspector.toggle();
    assert!(inspector.frame.panel().on);
    assert_eq!(inspector.width(WINDOW[0]), 460.0);
    // while on, it shows what is selected and changes as the selection does
    let objects = objects();
    let titles = |pic: &Picture| {
        pic.labels
            .iter()
            .map(|l| l.text.clone())
            .collect::<Vec<_>>()
    };
    assert!(titles(&draw(&mut inspector, &objects, Some(47))).contains(&"Sink".to_string()));
    assert!(titles(&draw(&mut inspector, &objects, Some(48))).contains(&"Source".to_string()));
    inspector.toggle();
    assert!(
        draw(&mut inspector, &objects, Some(47)).labels.is_empty(),
        "off: nothing drawn"
    );

    // I, as the user presses it: the graph narrower by the inspector, which shows what is
    // selected; I again, the room back
    let mut r = common::Running::new(
        Dump::new()
            .node(
                47,
                json!({ "node.description": "Sink", "media.class": "Audio/Sink", "device.id": 1 }),
            )
            .audio(48, 47, "input", "playback_FL", "FL"),
    );
    let wide = r.app.graph_room();
    r.key("i", false, false);
    assert_eq!(r.app.graph_room()[2], wide[2] - 460.0);
    let p = r.app.layout().unwrap().places[&47];
    r.click(r.in_window([p.x + 100.0, p.y + 20.0]));
    let shown = r.draw();
    assert!(
        shown.labels.iter().any(|l| l.text == "Sink"),
        "it shows the selection"
    );
    r.key("i", false, false);
    assert_eq!(r.app.graph_room(), wide);
}

#[test]
fn behavior_engine_inspect_02() {
    let mut inspector = on();
    let objects = objects();
    draw(&mut inspector, &objects, Some(47));
    let edge = WINDOW[0] - 460.0;
    assert!(
        inspector.press([edge, 300.0]),
        "its left edge takes the press"
    );
    inspector.frame.drag_to([edge - 100.0, 300.0], WINDOW, 0.0);
    assert_eq!(inspector.width(WINDOW[0]), 560.0);
    inspector
        .frame
        .drag_to([WINDOW[0] - 100.0, 300.0], WINDOW, 0.0);
    assert_eq!(inspector.width(WINDOW[0]), 320.0, "inspector-min");
    inspector.frame.drag_to([10.0, 300.0], WINDOW, 0.0);
    assert_eq!(
        inspector.width(WINDOW[0]),
        WINDOW[0] / 2.0,
        "inspector-max: half the window"
    );
    assert!(inspector.frame.release());
    // a kept width under its least, as a state file may hold one (BEHAVIOR-CONFIG-BAD-01): held
    // at inspector-min, not dragged; Under the hood's kept height the same, at uth-min
    let mut narrow = State::default().inspector;
    narrow.on = true;
    narrow.size = 100.0;
    let inspector = Inspector::new(narrow);
    assert_eq!(
        inspector.width(WINDOW[0]),
        patchcord::tokens::INSPECTOR_MIN,
        "a kept width held at inspector-min"
    );
    let mut low = State::default().under_the_hood;
    low.on = true;
    low.size = 40.0;
    let uth = patchcord::ui::under_the_hood::UnderTheHood::new(low);
    assert_eq!(
        uth.frame.size(WINDOW, patchcord::tokens::TOOLBAR_HEIGHT),
        patchcord::tokens::UTH_MIN,
        "a kept height held at uth-min"
    );
}

#[test]
fn behavior_engine_inspect_03() {
    let mut inspector = on();
    let objects = objects();
    draw(&mut inspector, &objects, Some(47));
    // PROPS, the second tab, clicked: under the name, what it is and a node's origin
    let props_tab = [WINDOW[0] - 460.0 + 14.0 + 100.0, 76.0 + 13.0];
    inspector.press(props_tab);
    inspector.frame.release();
    assert_eq!(inspector.frame.panel().tab, "props");
    draw(&mut inspector, &objects, Some(48));
    assert_eq!(
        inspector.frame.panel().tab,
        "props",
        "the same tab for another object"
    );
}

#[test]
fn behavior_engine_inspect_04() {
    let mut inspector = on();
    let long: serde_json::Map<String, serde_json::Value> =
        (0..200).map(|k| (format!("key.{k}"), json!(k))).collect();
    let objects = Dump::new()
        .node(47, serde_json::Value::Object(long))
        .objects();
    draw(&mut inspector, &objects, Some(47));
    // PROPS, the second tab, clicked
    inspector.press([WINDOW[0] - 460.0 + 14.0 + 100.0, 76.0 + 13.0]);
    inspector.frame.release();
    let first = |pic: &Picture| {
        pic.labels
            .iter()
            .find(|l| l.text.starts_with("key."))
            .map(|l| (l.text.clone(), l.baseline))
            .unwrap()
    };
    let before = first(&draw(&mut inspector, &objects, Some(47)));
    assert!(
        inspector.frame.over([WINDOW[0] - 200.0, 400.0]),
        "the wheel goes to it, not the graph"
    );
    inspector.frame.wheel(-1.0, 0.0);
    let after = first(&draw(&mut inspector, &objects, Some(47)));
    assert!(after.1 < before.1, "scrolled: {before:?} then {after:?}");
    // a scrollbar at its right: a rounded thumb drawn while content is longer than its room
    for _ in 0..1000 {
        inspector.frame.wheel(-1.0, 0.0);
    }
    let last = draw(&mut inspector, &objects, Some(47));
    let end = last.labels.iter().find(|l| l.text == "key.199").unwrap();
    let bottom = end.clip.map(|[_, y, _, h]| y + h).unwrap();
    assert!(end.baseline + 4.0 <= bottom, "the last line seen whole");
    assert!(
        last.labels.iter().any(|l| l.text == "key.199"),
        "scrolls to the end, no further"
    );

    // as the user does it: the wheel over the inspector scrolls it, the graph's zoom as it was
    use patchcord::ui::Wheel;
    let mut r = common::Running::new(
        Dump::new()
            .node(
                47,
                json!({ "node.description": "Sink", "media.class": "Audio/Sink", "device.id": 1 }),
            )
            .audio(48, 47, "input", "playback_FL", "FL"),
    );
    r.key("i", false, false);
    r.draw();
    let view = r.app.view();
    r.app.pointer_moved([WINDOW[0] - 200.0, 400.0]);
    r.app.wheel(Wheel::Lines(-1.0));
    assert_eq!(r.app.view(), view, "the graph not zoomed");
}

#[test]
fn behavior_engine_inspect_05() {
    let objects = Dump::new()
        .object(47, "Node", json!({}), json!({ "state": "idle" }))
        .objects();
    let state = |objects: &Objects| {
        lines(objects.get(47).unwrap(), "info", 400.0, &BTreeSet::new())
            .iter()
            .find(|l| l.pieces[0].0 == "state")
            .map(|l| l.pieces[1].0.clone())
    };
    assert_eq!(state(&objects).as_deref(), Some("idle"));
    // PipeWire says the node runs: the next frame shows it
    let mut changed = objects.clone();
    let mut raw = changed.get(47).unwrap().raw.clone();
    raw["info"]["state"] = json!("running");
    changed.put(raw);
    assert_eq!(state(&changed).as_deref(), Some("running"));

    // as Patchcord goes: a change PipeWire reports shows in the next frame of the inspector
    use patchcord::pipewire::Update;
    let sink = |name: &str| {
        Dump::new()
            .node(
                47,
                json!({ "node.description": name, "media.class": "Audio/Sink", "device.id": 1 }),
            )
            .0
            .remove(0)
    };
    let mut r =
        common::Running::new(Dump(vec![sink("Sink")]).audio(48, 47, "input", "playback_FL", "FL"));
    r.key("i", false, false);
    let p = r.app.layout().unwrap().places[&47];
    r.click(r.in_window([p.x + 100.0, p.y + 20.0]));
    assert!(r.draw().labels.iter().any(|l| l.text == "Sink"));
    r.send(Update::Put(sink("Speakers")));
    assert!(
        r.draw().labels.iter().any(|l| l.text == "Speakers"),
        "changed as PipeWire said"
    );
}

#[test]
fn behavior_engine_inspect_06() {
    // nothing kept: off, inspector-width wide, on INFO
    let first = State::default().inspector;
    assert_eq!(
        first,
        Panel {
            on: false,
            size: 460.0,
            tab: "info".into()
        }
    );
    // kept: as it was left
    let dir = std::env::temp_dir().join(format!("patchcord-inspect-{}", std::process::id()));
    let path = dir.join("state.toml");
    let mut state = State::default();
    let kept = Panel {
        on: true,
        size: 520.0,
        tab: "params".into(),
    };
    state.inspector = kept.clone();
    state.write(&path).unwrap();
    let again = Inspector::new(read_state(&path).values.inspector);
    assert_eq!(again.frame.panel(), &kept);
    assert_eq!(again.width(WINDOW[0]), 520.0);
    let _ = std::fs::remove_dir_all(dir);

    // as the user leaves it: on, dragged wider, on PROPS; that is what is kept on quitting
    let mut r = common::Running::new(
        Dump::new()
            .node(
                47,
                json!({ "node.description": "Sink", "media.class": "Audio/Sink", "device.id": 1 }),
            )
            .audio(48, 47, "input", "playback_FL", "FL"),
    );
    r.key("i", false, false);
    let p = r.app.layout().unwrap().places[&47];
    r.click(r.in_window([p.x + 100.0, p.y + 20.0]));
    r.draw();
    let edge = WINDOW[0] - 460.0;
    r.drag([edge + 1.0, 300.0], [edge - 140.0, 300.0]);
    let tab = r
        .draw()
        .labels
        .into_iter()
        .find(|l| l.text.starts_with("PROPS"))
        .expect("the PROPS tab");
    r.app.pointer_moved([tab.x + 10.0, tab.baseline - 4.0]);
    r.app.press();
    r.app.release();
    let kept = r.app.kept_state().inspector;
    assert!(kept.on);
    assert_eq!(kept.size, 600.0);
    assert_eq!(kept.tab, "props");
}
