//! What the user does with Under the hood (spec/behavior/engine.md «Under the hood»).

mod common;

use common::{Dump, WINDOW, under_the_hood_on};
use patchcord::config::{Panel, State, read_state};
use patchcord::model::Objects;
use patchcord::pipewire::events::{Event, EventKind};
use patchcord::render::picture::Picture;
use patchcord::ui::under_the_hood::{Press, UnderTheHood};
use serde_json::json;
use std::collections::VecDeque;

fn draw(uth: &mut UnderTheHood, objects: &Objects) -> Picture {
    let mut pic = Picture::default();
    let place = uth.place(WINDOW, patchcord::tokens::TOOLBAR_HEIGHT);
    uth.draw(
        &mut pic,
        place,
        &patchcord::ui::under_the_hood::Contents {
            objects,
            events: &VecDeque::new(),
            said: &std::collections::VecDeque::new(),
            profile: &Default::default(),
        },
        None,
    );
    pic
}

/// Events numbered as given, each saying «event N».
fn uth_events(numbers: std::ops::Range<u32>) -> VecDeque<Event> {
    numbers
        .map(|k| Event {
            time: "12:00:00.000".into(),
            kind: EventKind::Changed,
            type_name: "Node".into(),
            id: k,
            what: format!("event {k}"),
        })
        .collect()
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
    assert_eq!(
        uth.height(WINDOW[1], patchcord::tokens::TOOLBAR_HEIGHT),
        0.0,
        "off: no room taken"
    );
    uth.toggle();
    assert_eq!(
        uth.height(WINDOW[1], patchcord::tokens::TOOLBAR_HEIGHT),
        330.0
    );
    uth.toggle();
    assert!(draw(&mut uth, &many()).labels.is_empty());

    // U, as the user presses it: the graph lower by Under the hood; U again, the room back
    let mut r = common::Running::new(Dump::new());
    let tall = r.app.graph_room();
    r.key("u", false, false);
    assert_eq!(r.app.graph_room()[3], tall[3] - 330.0);
    r.key("u", false, false);
    assert_eq!(r.app.graph_room(), tall);
}

#[test]
fn behavior_engine_uth_02() {
    let mut uth = under_the_hood_on("system");
    draw(&mut uth, &many());
    let top = WINDOW[1] - 330.0;
    assert_eq!(uth.press([600.0, top]), Press::Taken, "its top edge");
    assert!(
        uth.state.resizes([600.0, 100.0]),
        "the resize cursor while dragged"
    );
    uth.state.drag_to(
        [600.0, top - 50.0],
        WINDOW,
        patchcord::tokens::TOOLBAR_HEIGHT,
    );
    assert_eq!(
        uth.height(WINDOW[1], patchcord::tokens::TOOLBAR_HEIGHT),
        380.0
    );
    uth.state.drag_to(
        [600.0, WINDOW[1] - 20.0],
        WINDOW,
        patchcord::tokens::TOOLBAR_HEIGHT,
    );
    assert_eq!(
        uth.height(WINDOW[1], patchcord::tokens::TOOLBAR_HEIGHT),
        160.0,
        "uth-min"
    );
    uth.state
        .drag_to([600.0, 10.0], WINDOW, patchcord::tokens::TOOLBAR_HEIGHT);
    assert_eq!(
        uth.height(WINDOW[1], patchcord::tokens::TOOLBAR_HEIGHT),
        (WINDOW[1] - patchcord::tokens::TOOLBAR_HEIGHT) / 2.0,
        "uth-max: half the window under the toolbar"
    );
    // Devices a band 276 high under the toolbar: half of what is under both, whether the band
    // came after the drag or was there while it was dragged
    let top = patchcord::tokens::TOOLBAR_HEIGHT + 276.0;
    assert_eq!(
        uth.height(WINDOW[1], top),
        (WINDOW[1] - top) / 2.0,
        "uth-max: half the window under the toolbar and the band"
    );
    uth.state.drag_to([600.0, 10.0], WINDOW, top);
    assert_eq!(
        uth.height(WINDOW[1], patchcord::tokens::TOOLBAR_HEIGHT),
        (WINDOW[1] - top) / 2.0,
        "dragged as high as it went: the band gone, as high still"
    );
    assert!(uth.state.release());
}

#[test]
fn behavior_engine_uth_03() {
    let mut uth = under_the_hood_on("objects");
    let objects = many();
    draw(&mut uth, &objects);
    // the first row, under the heading: the first object by id
    let top = WINDOW[1] - 330.0 + 12.0 + 24.0;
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
        let top = WINDOW[1] - 330.0 + 12.0 + 24.0;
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
    // a port's row: the port, on the graph
    r.draw();
    r.app.pointer_moved(row(2.0));
    r.app.press();
    r.app.release();
    assert_eq!(
        r.app.selection(),
        Some(Selection::Port(41)),
        "a port: on the graph too"
    );
}

#[test]
fn behavior_engine_uth_04() {
    let mut uth = under_the_hood_on("objects");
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
    assert!(uth.state.over([600.0, 700.0]));
    uth.state.wheel(-1.0, 0.0);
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
    uth.state.wheel(-1.0, 0.0);
    assert_eq!(
        heading(&draw(&mut uth, &objects)),
        still,
        "the heading stays where it is"
    );
    // scrolled to its end, the last row is seen whole, above the sheet's bottom
    for _ in 0..100 {
        uth.state.wheel(-1.0, 0.0);
    }
    let pic = draw(&mut uth, &objects);
    let last = pic.labels.iter().find(|l| l.text == "client 99").unwrap();
    let bottom = last.clip.map(|[_, y, _, h]| y + h).unwrap();
    assert!(
        last.baseline + 4.0 <= bottom,
        "the last row's baseline {} and the content's bottom {bottom}",
        last.baseline
    );
    // EVENTS scrolled to its end stays at it as events come; scrolled up, it stays where it is
    let mut events = uth_events(0..100);
    let mut log = under_the_hood_on("events");
    let draw_events = |uth: &mut UnderTheHood, events: &VecDeque<Event>| {
        let mut pic = Picture::default();
        let place = uth.place(WINDOW, patchcord::tokens::TOOLBAR_HEIGHT);
        uth.draw(
            &mut pic,
            place,
            &patchcord::ui::under_the_hood::Contents {
                objects: &objects,
                events,
                said: &VecDeque::new(),
                profile: &Default::default(),
            },
            None,
        );
        pic
    };
    // whether a row is in sight: its words within the sheet's room
    let seen = |pic: &Picture, what: &str| {
        pic.labels.iter().any(|l| {
            l.text == what
                && l.clip
                    .is_some_and(|[_, y, _, h]| l.baseline > y && l.baseline <= y + h)
        })
    };
    draw_events(&mut log, &events);
    for _ in 0..200 {
        log.state.wheel(-1.0, 0.0);
    }
    assert!(seen(&draw_events(&mut log, &events), "event 99"));
    events.extend(uth_events(100..110));
    assert!(
        seen(&draw_events(&mut log, &events), "event 109"),
        "at its end, the newest in sight"
    );
    for _ in 0..3 {
        log.state.wheel(1.0, 0.0);
    }
    let pic = draw_events(&mut log, &events);
    let first = |pic: &Picture| {
        (0..200)
            .map(|k| format!("event {k}"))
            .find(|w| seen(pic, w))
    };
    let before = first(&pic);
    events.extend(uth_events(110..120));
    let pic = draw_events(&mut log, &events);
    assert_eq!(first(&pic), before, "scrolled up, it stays where it is");
    assert!(!seen(&pic, "event 119"));

    // MESSAGES the same: scrolled to its end, it stays at it as messages come
    use patchcord::ui::messages::Said;
    let said_of = |ks: std::ops::Range<u32>| {
        ks.map(|k| Said {
            time: "12:00:00.000".into(),
            error: false,
            text: format!("message {k}"),
        })
    };
    let mut said: VecDeque<Said> = said_of(0..100).collect();
    let mut told = under_the_hood_on("messages");
    let draw_said = |uth: &mut UnderTheHood, said: &VecDeque<Said>| {
        let mut pic = Picture::default();
        let place = uth.place(WINDOW, patchcord::tokens::TOOLBAR_HEIGHT);
        uth.draw(
            &mut pic,
            place,
            &patchcord::ui::under_the_hood::Contents {
                objects: &objects,
                events: &VecDeque::new(),
                said,
                profile: &Default::default(),
            },
            None,
        );
        pic
    };
    draw_said(&mut told, &said);
    for _ in 0..200 {
        told.state.wheel(-1.0, 0.0);
    }
    assert!(seen(&draw_said(&mut told, &said), "message 99"));
    said.extend(said_of(100..110));
    assert!(
        seen(&draw_said(&mut told, &said), "message 109"),
        "MESSAGES at its end, the newest in sight"
    );

    // in the window, past `events-kept`: the oldest go as new come; scrolled up, the rows in
    // sight stay where they are
    use patchcord::tokens::EVENTS_KEPT;
    let mut r = common::Running::new(Dump::new());
    let send = |r: &mut common::Running, k: u32| {
        r.send(patchcord::pipewire::Update::Event(Event {
            time: "12:00:00.000".into(),
            kind: EventKind::Changed,
            type_name: "Node".into(),
            id: k,
            what: format!("event {k}"),
        }))
    };
    for k in 0..EVENTS_KEPT as u32 {
        send(&mut r, k);
    }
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
    r.draw();
    r.app.pointer_moved([600.0, 700.0]);
    for _ in 0..400 {
        r.app.wheel(patchcord::ui::Wheel::Lines(-1.0));
    }
    for _ in 0..5 {
        r.app.wheel(patchcord::ui::Wheel::Lines(1.0));
    }
    let rows_of = |pic: &Picture| -> Vec<(String, f32)> {
        pic.labels
            .iter()
            .filter(|l| {
                l.text.starts_with("event ")
                    && l.clip
                        .is_some_and(|[_, y, _, h]| l.baseline > y && l.baseline <= y + h)
            })
            .map(|l| (l.text.clone(), l.baseline))
            .collect()
    };
    let before = rows_of(&r.draw());
    assert!(!before.is_empty() && !before.iter().any(|(t, _)| t == "event 999"));
    for k in 0..10 {
        send(&mut r, EVENTS_KEPT as u32 + k);
    }
    assert_eq!(
        rows_of(&r.draw()),
        before,
        "the rows in sight where they were"
    );
    // MESSAGES' oldest counted as they go, for the same (BEHAVIOR-ENGINE-UTH-04)
    let mut said = patchcord::ui::messages::Messages::default();
    for k in 0..patchcord::tokens::MESSAGES_KEPT + 5 {
        said.notice(format!("notice {k}"));
    }
    assert_eq!(said.gone(), 5);

    // the tab stays as it was when shown again
    uth.toggle();
    uth.toggle();
    draw(&mut uth, &objects);
    assert_eq!(uth.state.panel().tab, "objects");

    // as the user goes: PW-TOP shown, Under the hood hidden, shown again, on the same tab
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
    r.key("u", false, false);
    r.key("u", false, false);
    assert_eq!(
        r.app.kept_state().under_the_hood.tab,
        "pw-top",
        "the same tab"
    );
}

/// The profiler listened to only while Under the hood shows PW-TOP or PROBLEMS
/// (UI-ENGINE-UTH-04).
#[test]
fn ui_engine_uth_04_profiler() {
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
    // listened to on PW-TOP and PROBLEMS only: OBJECTS, no more; PROBLEMS, again
    r.settle();
    r.asked();
    let tab = |r: &mut common::Running, name: &str| {
        let tab = r
            .draw()
            .labels
            .into_iter()
            .find(|l| l.text.starts_with(name))
            .expect("the tab");
        r.app.pointer_moved([tab.x + 10.0, tab.baseline - 4.0]);
        r.app.press();
        r.app.release();
        r.settle();
        r.asked()
    };
    assert!(
        matches!(tab(&mut r, "OBJECTS")[..], [Command::Profiler(false)]),
        "not on OBJECTS"
    );
    assert!(
        matches!(tab(&mut r, "PROBLEMS")[..], [Command::Profiler(true)]),
        "on PROBLEMS"
    );
}

#[test]
fn behavior_engine_uth_05() {
    let dir = std::env::temp_dir().join(format!("patchcord-uth-{}", std::process::id()));
    let path = dir.join("state.toml");
    let mut state = State::default();
    let kept = Panel {
        on: true,
        size: 250.0,
        tab: "events".into(),
    };
    state.under_the_hood = kept.clone();
    state.write(&path).unwrap();
    let again = UnderTheHood::new(read_state(&path).values.under_the_hood);
    assert_eq!(again.state.panel(), &kept);
    assert_eq!(
        again.height(WINDOW[1], patchcord::tokens::TOOLBAR_HEIGHT),
        250.0
    );
    let _ = std::fs::remove_dir_all(dir);

    // with nothing kept: off, uth-height high, on SYSTEM
    let first = State::default().under_the_hood;
    assert_eq!(
        first,
        Panel {
            on: false,
            size: patchcord::tokens::UTH_HEIGHT,
            tab: "system".into(),
        }
    );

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
