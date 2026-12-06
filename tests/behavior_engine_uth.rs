//! What the user does with Under the hood (spec/behavior/engine.md «Under the hood»).

mod common;

use common::Dump;
use patchcord::config::{State, read_state};
use patchcord::model::Objects;
use patchcord::render::picture::Picture;
use patchcord::ui::under_the_hood::{Press, UnderTheHood};
use serde_json::json;
use std::collections::VecDeque;

const WINDOW: [f32; 2] = [1280.0, 800.0];

fn on(tab: &str) -> UnderTheHood {
    let mut panel = State::default().under_the_hood;
    panel.on = true;
    panel.tab = tab.into();
    UnderTheHood::new(panel)
}

fn draw(uth: &mut UnderTheHood, objects: &Objects) -> Picture {
    let mut pic = Picture::default();
    let place = uth.place(WINDOW);
    uth.draw(
        &mut pic,
        place,
        objects,
        &VecDeque::new(),
        &Default::default(),
        None,
    );
    pic
}

/// Many clients, so OBJECTS is longer than its room.
fn many() -> Objects {
    (0..100)
        .fold(Dump::new(), |d, k| {
            d.client(
                100 + k,
                json!({ "application.name": format!("client {k}") }),
            )
        })
        .objects()
}

#[test]
fn behavior_engine_uth_01() {
    let mut uth = UnderTheHood::new(State::default().under_the_hood);
    assert_eq!(uth.height(WINDOW[1]), 0.0, "off: no room taken");
    uth.toggle();
    assert_eq!(uth.height(WINDOW[1]), 330.0);
    uth.toggle();
    assert!(draw(&mut uth, &many()).labels.is_empty());

    // U, as the user presses it: the graph lower by Under the hood; U again, the room back
    let mut r = common::Running::new(Dump::new());
    let tall = r.app.graph_window();
    r.key("u", false, false);
    assert_eq!(r.app.graph_window()[1], tall[1] - 330.0);
    r.key("u", false, false);
    assert_eq!(r.app.graph_window(), tall);
}

#[test]
fn behavior_engine_uth_02() {
    let mut uth = on("system");
    draw(&mut uth, &many());
    let top = WINDOW[1] - 330.0;
    assert_eq!(uth.press([600.0, top]), Press::Taken, "its top edge");
    assert!(
        uth.frame.resizes([600.0, 100.0]),
        "the resize cursor while dragged"
    );
    uth.frame.drag_to([600.0, top - 50.0], WINDOW);
    assert_eq!(uth.height(WINDOW[1]), 380.0);
    uth.frame.drag_to([600.0, WINDOW[1] - 20.0], WINDOW);
    assert_eq!(uth.height(WINDOW[1]), 160.0, "uth-min");
    uth.frame.drag_to([600.0, 10.0], WINDOW);
    assert_eq!(
        uth.height(WINDOW[1]),
        WINDOW[1] / 2.0,
        "uth-max: half the window"
    );
    assert!(uth.frame.release());
}

#[test]
fn behavior_engine_uth_03() {
    let mut uth = on("objects");
    let objects = many();
    draw(&mut uth, &objects);
    // the first row, under the heading: the first object by id
    let top = WINDOW[1] - 330.0 + 34.0 + 24.0;
    let first_row = top + 22.0 + 17.0 - 6.0;
    assert_eq!(uth.press([200.0, first_row]), Press::Select(100));
    assert_eq!(uth.press([200.0, first_row + 17.0]), Press::Select(101));

    // as the user does it: a row of OBJECTS selects that object; a node on the graph is
    // selected there, a client, which the graph doesn't show, in the inspector only
    use patchcord::engine::select::Selection;
    let mut r = common::Running::new(
        Dump::new()
            .client(30, json!({ "application.name": "Firefox" }))
            .node(40, json!({ "media.class": "Audio/Sink", "device.id": 1 }))
            .audio(41, 40, "input", "playback_FL", "FL"),
    );
    r.key("u", false, false);
    // its OBJECTS tab, pressed where it is drawn
    let tab = r
        .draw()
        .labels
        .into_iter()
        .find(|l| l.text.starts_with("OBJECTS"))
        .unwrap_or_else(|| panic!("the OBJECTS tab"));
    r.app.pointer_moved([tab.x + 10.0, tab.baseline - 4.0]);
    r.app.press();
    r.app.release();
    r.draw();
    let row = |k: f32| {
        let top = WINDOW[1] - 330.0 + 34.0 + 24.0;
        [200.0, top + 22.0 + 17.0 - 6.0 + 17.0 * k]
    };
    r.app.pointer_moved(row(0.0));
    r.app.press();
    r.app.release();
    assert_eq!(
        r.app.selection(),
        Some(Selection::Object(30)),
        "a client: the inspector only"
    );
    r.draw();
    r.app.pointer_moved(row(1.0));
    r.app.press();
    r.app.release();
    assert_eq!(
        r.app.selection(),
        Some(Selection::Node(40)),
        "a node: on the graph too"
    );
}

#[test]
fn behavior_engine_uth_04() {
    let mut uth = on("objects");
    let objects = many();
    draw(&mut uth, &objects);
    let row = |pic: &Picture| {
        pic.labels
            .iter()
            .filter(|l| l.text.starts_with("client "))
            .map(|l| l.baseline)
            .next()
            .unwrap()
    };
    let before = row(&draw(&mut uth, &objects));
    assert!(uth.frame.over([600.0, 700.0]));
    uth.frame.wheel(-1.0, 0.0);
    let heading = |pic: &Picture| {
        pic.labels
            .iter()
            .find(|l| l.text == "SERIAL")
            .unwrap()
            .baseline
    };
    let still = heading(&draw(&mut uth, &objects));
    let after = row(&draw(&mut uth, &objects));
    assert!(after < before, "it scrolls on its own");
    uth.frame.wheel(-1.0, 0.0);
    assert_eq!(
        heading(&draw(&mut uth, &objects)),
        still,
        "the heading stays where it is"
    );
    // scrolled to its end, the last row is seen whole, above the sheet's bottom
    for _ in 0..100 {
        uth.frame.wheel(-1.0, 0.0);
    }
    let pic = draw(&mut uth, &objects);
    let last = pic.labels.iter().find(|l| l.text == "client 99").unwrap();
    let bottom = last.clip.map(|[_, y, _, h]| y + h).unwrap();
    assert!(
        last.baseline + 4.0 <= bottom,
        "the last row's baseline {} and the content's bottom {bottom}",
        last.baseline
    );
    // the tab stays as it was when shown again
    uth.toggle();
    uth.toggle();
    draw(&mut uth, &objects);
    assert_eq!(uth.frame.panel.tab, "objects");

    // as the user goes: PW-TOP shown, the profiler listened to; Under the hood hidden, no more;
    // shown again, on the same tab
    use patchcord::pipewire::Command;
    let mut r = common::Running::new(Dump::new());
    r.key("u", false, false);
    let tab = r
        .draw()
        .labels
        .into_iter()
        .find(|l| l.text.starts_with("PW-TOP"))
        .expect("the PW-TOP tab");
    r.app.pointer_moved([tab.x + 10.0, tab.baseline - 4.0]);
    r.app.press();
    r.app.release();
    r.settle();
    assert!(
        matches!(r.asked()[..], [Command::Profiler(true)]),
        "listened to"
    );
    r.key("u", false, false);
    r.settle();
    assert!(
        matches!(r.asked()[..], [Command::Profiler(false)]),
        "no more, hidden"
    );
    r.key("u", false, false);
    assert_eq!(
        r.app.kept_state().under_the_hood.tab,
        "pw-top",
        "the same tab"
    );
}

#[test]
fn behavior_engine_uth_05() {
    let dir = std::env::temp_dir().join(format!("patchcord-uth-{}", std::process::id()));
    let path = dir.join("state.toml");
    let mut state = State::default();
    let mut uth = UnderTheHood::new(state.under_the_hood.clone());
    uth.toggle();
    uth.frame.panel.size = 250.0;
    uth.frame.panel.tab = "events".into();
    state.under_the_hood = uth.frame.panel.clone();
    state.write(&path).unwrap();
    let again = UnderTheHood::new(read_state(&path).values.under_the_hood);
    assert_eq!(again.frame.panel, uth.frame.panel);
    assert_eq!(again.height(WINDOW[1]), 250.0);
    let _ = std::fs::remove_dir_all(dir);

    // as the user leaves it: on, on EVENTS; that is what is kept on quitting
    let mut r = common::Running::new(Dump::new());
    r.key("u", false, false);
    let tab = r
        .draw()
        .labels
        .into_iter()
        .find(|l| l.text.starts_with("EVENTS"))
        .expect("the EVENTS tab");
    r.app.pointer_moved([tab.x + 10.0, tab.baseline - 4.0]);
    r.app.press();
    r.app.release();
    let kept = r.app.kept_state().under_the_hood;
    assert!(kept.on);
    assert_eq!(kept.tab, "events");
}
