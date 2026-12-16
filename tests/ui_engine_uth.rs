//! Under the hood, as it shows what PipeWire has (spec/ui/engine.md «Under the hood»).

mod common;

use common::{Dump, WINDOW, under_the_hood_on};
use patchcord::pipewire::events::{Event, EventKind};
use patchcord::render::picture::Picture;
use patchcord::ui::under_the_hood::{event_rows, object_rows, problem_rows, system};
use serde_json::json;
use std::collections::VecDeque;

#[test]
fn ui_engine_uth_01() {
    let uth = under_the_hood_on("system");
    assert_eq!(
        uth.place(WINDOW, patchcord::tokens::TOOLBAR_HEIGHT),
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
    let place = uth.place(WINDOW, patchcord::tokens::TOOLBAR_HEIGHT);
    let events = VecDeque::from([Event {
        time: "12:03:41.120".into(),
        kind: EventKind::Added,
        type_name: "Node".into(),
        id: 47,
        what: "sink".into(),
    }]);
    uth.draw(
        &mut pic,
        place,
        &patchcord::ui::under_the_hood::Contents {
            objects: &objects,
            events: &events,
            said: &std::collections::VecDeque::new(),
            profile: &Default::default(),
        },
        None,
    );
    let texts: Vec<&str> = pic.labels.iter().map(|l| l.text.as_str()).collect();
    for tab in ["SYSTEM", "OBJECTS 2", "PW-TOP", "EVENTS 1", "PROBLEMS 1"] {
        assert!(texts.contains(&tab), "{tab} in {texts:?}");
    }
    // its tabs at its top, no caption over them
    assert!(!texts.contains(&"UNDER THE HOOD"), "no caption");
    let first = pic
        .labels
        .iter()
        .map(|l| l.baseline)
        .fold(f32::MAX, f32::min);
    let system = pic.labels.iter().find(|l| l.text == "SYSTEM").unwrap();
    assert_eq!(system.baseline, first, "the tabs first from the top");
    assert!(
        system.baseline - place[1] < 30.0,
        "at the top: {}",
        system.baseline - place[1]
    );

    // a table's column titles: font-mono, size-heading, text-dim
    let mut uth = under_the_hood_on("objects");
    let mut pic = Picture::default();
    uth.draw(
        &mut pic,
        place,
        &patchcord::ui::under_the_hood::Contents {
            objects: &objects,
            events: &events,
            said: &std::collections::VecDeque::new(),
            profile: &Default::default(),
        },
        None,
    );
    let title = pic
        .labels
        .iter()
        .find(|l| l.text == "TYPE")
        .expect("OBJECTS' column title");
    assert_eq!(
        (title.face, title.size, title.colour),
        (
            patchcord::render::picture::Face::MonoTracked,
            patchcord::tokens::SIZE_HEADING,
            patchcord::tokens::TEXT_DIM
        )
    );

    // a long PipeWire error in EVENTS: cut with «…» in its row, whole in a tooltip; a value
    // not cut, no tooltip
    let long = "error: Device or resource busy: the device is held by another program, \
                which opened it in exclusive mode, so PipeWire can't open it, again and again, \
                and the node goes to error each time WirePlumber tries to start it again"
        .to_string();
    let events = VecDeque::from([
        Event {
            time: "12:03:41.120".into(),
            kind: EventKind::Added,
            type_name: "Node".into(),
            id: 47,
            what: "sink".into(),
        },
        Event {
            time: "12:03:42.500".into(),
            kind: EventKind::Added,
            type_name: "Node".into(),
            id: 48,
            what: long.clone(),
        },
    ]);
    common::ready();
    let mut uth = under_the_hood_on("events");
    let mut pic = Picture::default();
    uth.draw(
        &mut pic,
        place,
        &patchcord::ui::under_the_hood::Contents {
            objects: &objects,
            events: &events,
            said: &std::collections::VecDeque::new(),
            profile: &Default::default(),
        },
        None,
    );
    let on = |text: &str| {
        let l = pic
            .labels
            .iter()
            .find(|l| l.text.contains(text))
            .unwrap_or_else(|| panic!("«{text}» drawn"));
        [l.x + 4.0, l.baseline - 4.0]
    };
    let cut = pic.labels.iter().find(|l| l.text == long).expect("its row");
    assert!(
        patchcord::render::text::mono_width(&long, cut.size) > cut.width,
        "cut in its row: {} of {}",
        patchcord::render::text::mono_width(&long, cut.size),
        cut.width
    );
    assert_eq!(
        uth.tip_at(on(&long)),
        Some(long.clone()),
        "whole in a tooltip"
    );
    assert_eq!(uth.tip_at(on("sink")), None, "not cut: no tooltip");

    // in the window: the pointer over a cut cell of OBJECTS, its tooltip whole
    let name = format!("alsa_output.{}", "very-long-name-of-a-sink-".repeat(12));
    let mut r = common::Running::new(Dump::new().node(
        40,
        json!({ "media.class": "Audio/Sink", "node.name": name }),
    ));
    r.key("u", false, false);
    let tab = r
        .draw()
        .labels
        .into_iter()
        .find(|l| l.text.starts_with("OBJECTS"))
        .expect("the OBJECTS tab");
    r.app.pointer_moved([tab.x + 10.0, tab.baseline - 4.0]);
    r.app.press();
    r.app.release();
    let cell = r
        .draw()
        .labels
        .into_iter()
        .find(|l| l.text.contains("very-long-name"))
        .expect("its row");
    r.app.pointer_moved([cell.x + 4.0, cell.baseline - 4.0]);
    assert!(
        r.app.tip().is_some_and(|t| t.contains(&name)),
        "whole in a tooltip: {:?}",
        r.app.tip()
    );
}

/// A value too long goes on under itself, broken after a comma where it can (UI-ENGINE-UTH-01).
#[test]
fn ui_engine_uth_01_a_long_value() {
    use patchcord::ui::sheet::wrap;
    assert_eq!(wrap("short", 10), ["short"]);
    assert_eq!(
        wrap(r#"["input-ports", "output-ports", "state"]"#, 20),
        [r#"["input-ports","#, r#""output-ports","#, r#""state"]"#]
    );
    assert_eq!(
        wrap("abcdefghij", 4),
        ["abcd", "efgh", "ij"],
        "no place to break"
    );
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
    // showcase too: it has the core
    for name in ["typical", "stress", "showcase"] {
        let objects = common::test_objects(name);
        let rows = object_rows(&objects);
        assert_eq!(rows.len(), objects.all().count(), "every object a row");
        let mut named = std::collections::BTreeSet::new();
        for (id, cells) in &rows {
            let o = objects.get(*id).unwrap();
            let kind = o.raw["type"].as_str().unwrap();
            let short = patchcord::model::short_type(kind);
            // its id, type, version and serial as PipeWire gives them
            assert_eq!(cells[0], id.to_string());
            assert_eq!(cells[1], kind);
            let said = |v: Option<&serde_json::Value>| match v {
                None | Some(serde_json::Value::Null) => String::new(),
                Some(v) => v.to_string().trim_matches('"').to_string(),
            };
            assert_eq!(cells[2], said(o.raw.get("version")), "object {id}");
            assert_eq!(
                cells[3],
                said(o.props().get("object.serial")),
                "object {id}"
            );
            let key = match short {
                "Node" => Some("node.name"),
                "Port" => Some("port.name"),
                "Module" => Some("module.name"),
                "Factory" => Some("factory.name"),
                "Client" => Some("application.name"),
                "Metadata" => Some("metadata.name"),
                "Device" => Some("device.name"),
                "Core" => Some("core.name"),
                _ => None,
            };
            if let Some(key) = key {
                assert_eq!(cells[4], o.prop(key).unwrap_or_default(), "object {id}");
                named.insert(short);
            }
            if short == "Link" {
                assert_eq!(cells[4], "", "a link has no name");
            }
        }
        for kind in ["Node", "Port", "Client", "Device"] {
            assert!(named.contains(kind), "{name}: a {kind} named");
        }
    }
    // kinds the test graphs have none of
    let objects = Dump::new()
        .object(
            1,
            "Module",
            json!({ "module.name": "libpipewire-module-rt" }),
            json!({}),
        )
        .object(
            2,
            "Factory",
            json!({ "factory.name": "support.node.driver" }),
            json!({}),
        )
        .object(
            3,
            "Metadata",
            json!({ "metadata.name": "default" }),
            json!({}),
        )
        .objects();
    let names: Vec<String> = object_rows(&objects)
        .into_iter()
        .map(|(_, cells)| cells[4].clone())
        .collect();
    assert_eq!(
        names,
        ["libpipewire-module-rt", "support.node.driver", "default"]
    );
    // the selected object's row marked in `selected`
    let objects = common::test_objects("typical");
    let mut uth = under_the_hood_on("objects");
    let place = uth.place(WINDOW, patchcord::tokens::TOOLBAR_HEIGHT);
    let draw_with = |uth: &mut patchcord::ui::under_the_hood::UnderTheHood, id| {
        let mut pic = Picture::default();
        uth.draw(
            &mut pic,
            place,
            &patchcord::ui::under_the_hood::Contents {
                objects: &objects,
                events: &VecDeque::new(),
                said: &std::collections::VecDeque::new(),
                profile: &Default::default(),
            },
            id,
        );
        pic
    };
    let selected = |pic: &Picture| {
        pic.drawn().iter().any(|d| {
            !d.points.is_empty()
                && d.look == patchcord::render::picture::Look::solid(patchcord::tokens::SELECTED)
        })
    };
    let first = objects.all().next().unwrap().id;
    assert!(!selected(&draw_with(&mut uth, None)));
    assert!(
        selected(&draw_with(&mut uth, Some(first))),
        "its row marked"
    );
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

    // the last `events-kept` kept: past them the oldest goes
    let mut r = common::Running::new(Dump::new());
    let total = patchcord::tokens::EVENTS_KEPT + 5;
    for k in 0..total {
        r.send(patchcord::pipewire::Update::Event(Event {
            time: "12:00:00.000".into(),
            kind: EventKind::Added,
            type_name: "Node".into(),
            id: k as u32,
            what: format!("event {k}"),
        }));
    }
    r.key("u", false, false);
    let pic = r.draw();
    let tab = pic
        .labels
        .iter()
        .find(|l| l.text.starts_with("EVENTS "))
        .unwrap();
    assert_eq!(
        tab.text,
        format!("EVENTS {}", patchcord::tokens::EVENTS_KEPT)
    );
    // on EVENTS, scrolled to its top: the oldest kept first, the five before it gone
    let at = [tab.x + 10.0, tab.baseline - 4.0];
    r.click(at);
    r.draw();
    r.app.pointer_moved([640.0, WINDOW[1] - 100.0]);
    r.app.wheel(patchcord::ui::Wheel::Lines(10_000.0));
    let pic = r.draw();
    let said = |t: &str| pic.labels.iter().any(|l| l.text == t);
    assert!(said("event 5") && !said("event 4"), "the oldest five gone");
}

/// A link added said by its ends; a node, by its name (UI-ENGINE-UTH-05).
#[test]
fn ui_engine_uth_05_a_link_added() {
    use patchcord::pipewire::events::added;
    let link = json!({ "id": 143, "type": "PipeWire:Interface:Link", "info": { "props": {
        "link.output.node": 140, "link.output.port": 141, "link.input.node": 61, "link.input.port": 62 } } });
    assert_eq!(added(&link).what, "140:141 → 61:62");
    let node = json!({ "id": 140, "type": "PipeWire:Interface:Node", "info": { "props": { "node.name": "Spotify" } } });
    assert_eq!(added(&node).what, "Spotify");
}

/// The time a clock's, to the millisecond: `12:03:41.120` (UI-ENGINE-UTH-05).
#[test]
fn ui_engine_uth_05_the_time() {
    let t = patchcord::pipewire::events::clock();
    assert_eq!(t.len(), 12, "{t}");
    assert_eq!(&t[2..3], ":");
    assert_eq!(&t[8..9], ".");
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
        problem_rows(&objects, &Default::default()),
        [
            ["Node", "66", "error", "Device or resource busy"],
            ["Link", "97", "error", "no common format"],
        ],
        "only what PipeWire calls an error"
    );

    {
        let (objects, profile) = profiled();
        assert_eq!(
            problem_rows(&objects, &profile),
            [["Driver", "47", "xruns", "3 (from the profiler, ERR)"]],
            "a driver's errors from the profiler"
        );
    }

    // its tab says how many it lists: the profiler not listened to, the nodes and links in
    // error alone; listened to, a driver's errors too
    use patchcord::ui::under_the_hood::problem_count;
    assert_eq!(problem_count(&objects, &Default::default()), 2);
    let (with_driver, profile) = profiled();
    assert_eq!(problem_count(&with_driver, &profile), 1);
    // in the window: PROBLEMS shown, the profiler listened to, a driver's xruns counted; another
    // tab, no longer listened to, they go
    let point = profile.values().next().unwrap().clone();
    let mut r = common::Running::new(
        Dump::new()
            .object(5, "Profiler", json!({}), json!({}))
            .object(
                47,
                "Node",
                json!({ "node.name": "alsa_output.usb-Scarlett" }),
                json!({ "state": "running" }),
            ),
    );
    r.key("u", false, false);
    let tab = |r: &mut common::Running, name: &str| {
        r.draw()
            .labels
            .into_iter()
            .find(|l| l.text.starts_with(name))
            .unwrap_or_else(|| panic!("the {name} tab"))
    };
    let click = |r: &mut common::Running, name: &str| {
        let t = tab(r, name);
        r.app.pointer_moved([t.x + 10.0, t.baseline - 4.0]);
        r.app.press();
        r.app.release();
    };
    click(&mut r, "PROBLEMS");
    r.settle();
    r.send(patchcord::pipewire::Update::Profile(vec![point]));
    assert_eq!(
        tab(&mut r, "PROBLEMS").text,
        "PROBLEMS 1",
        "listened to: its xruns"
    );
    click(&mut r, "OBJECTS");
    r.settle();
    assert_eq!(
        tab(&mut r, "PROBLEMS").text,
        "PROBLEMS 0",
        "no longer: they go"
    );
}

/// A driver running Firefox, as the profiler tells its cycle.
fn profiled() -> (
    patchcord::model::Objects,
    patchcord::ui::under_the_hood::Profile,
) {
    use patchcord::pipewire::profiler::{Block, Clock, Info, Point};
    let objects = Dump::new()
        .object(5, "Profiler", json!({}), json!({}))
        .object(
            47,
            "Node",
            json!({ "node.name": "alsa_output.usb-Scarlett" }),
            json!({ "state": "running", "params": { "Format": [
                { "mediaType": "audio", "mediaSubtype": "raw", "format": "S32P", "rate": 48000, "channels": 2 }
            ] } }),
        )
        .object(71, "Node", json!({ "node.name": "Firefox" }), json!({ "state": "running" }))
        .object(90, "Node", json!({ "node.name": "bluez_input" }), json!({ "state": "suspended" }))
        .objects();
    let block = |id: u32, name: &str, wait: i64, busy: i64| Block {
        id,
        name: name.into(),
        prev_signal: 0,
        signal: 1_000,
        awake: 1_000 + wait,
        finish: 1_000 + wait + busy,
        status: 0,
        latency: (1024, 48000),
        xruns: None,
        asynchronous: false,
    };
    let point = Point {
        info: Info {
            count: 1,
            cpu_load: [0.0; 3],
            xruns: 3,
        },
        clock: Clock {
            id: 47,
            name: "api.alsa.0".into(),
            rate: (1, 48000),
            duration: 1024,
            transport: None,
        },
        driver: block(47, "alsa_output.usb-Scarlett", 63_600, 11_200),
        followers: vec![block(71, "Firefox", 35_800, 4_200)],
    };
    (objects, [(47, point)].into())
}

#[test]
fn ui_engine_uth_04() {
    let (objects, profile) = profiled();
    let rows = patchcord::ui::under_the_hood::top_rows(&objects, &profile);
    assert_eq!(
        rows[0],
        [
            "R",
            "47",
            "1024",
            "48000",
            "63.6us",
            "11.2us",
            "0.00",
            "0.00",
            "3",
            "S32P 2 48000",
            "alsa_output.usb-Scarlett"
        ],
        "the driver"
    );
    assert_eq!(rows[1][10], " + Firefox", "the node it runs, under it");
    assert_eq!(rows[1][2..4], ["1024", "48000"]);
    assert_eq!(
        rows[2][0..2],
        ["S", "90"],
        "a node no driver runs, on its own"
    );
    assert_eq!(rows[2][4], "---", "not active: nothing measured");

    // with no profiler loaded, it says so
    let bare = Dump::new()
        .node(47, json!({ "node.name": "sink" }))
        .objects();
    let mut uth = under_the_hood_on("pw-top");
    let mut pic = Picture::default();
    let place = uth.place(WINDOW, patchcord::tokens::TOOLBAR_HEIGHT);
    uth.draw(
        &mut pic,
        place,
        &patchcord::ui::under_the_hood::Contents {
            objects: &bare,
            events: &VecDeque::new(),
            said: &std::collections::VecDeque::new(),
            profile: &Default::default(),
        },
        None,
    );
    assert!(pic.labels.iter().any(|l| {
        l.text
            .starts_with("PipeWire's profiler module isn't loaded")
    }));
}

/// A profiler's property: a struct of `fields`.
fn property(key: u32, fields: Vec<pipewire::spa::pod::Value>) -> pipewire::spa::pod::Property {
    use pipewire::spa::pod::{Property, PropertyFlags, Value};
    Property {
        key,
        flags: PropertyFlags::empty(),
        value: Value::Struct(fields),
    }
}

/// A node's block in a profiler's cycle: its id, name and times, then `more`.
fn block(
    id: i32,
    name: &str,
    times: [i64; 4],
    more: Vec<pipewire::spa::pod::Value>,
) -> Vec<pipewire::spa::pod::Value> {
    use pipewire::spa::pod::Value;
    use pipewire::spa::utils::Fraction;
    let mut fields = vec![Value::Int(id), Value::String(name.into())];
    fields.extend(times.map(Value::Long));
    fields.push(Value::Int(0));
    fields.push(Value::Fraction(Fraction {
        num: 1024,
        denom: 48000,
    }));
    fields.extend(more);
    fields
}

/// A profiler's cycle read as `pw-top` reads it (UI-ENGINE-UTH-04).
#[test]
fn ui_engine_uth_04_a_cycle() {
    use patchcord::pipewire::profiler::{Latest, points};
    use pipewire::spa::pod::serialize::PodSerializer;
    use pipewire::spa::pod::{Object, Value};
    use pipewire::spa::sys as spa;
    use pipewire::spa::utils::Fraction;
    use std::io::Cursor;
    let cycle = |driver: i32, xruns: i32| {
        Value::Object(Object {
            type_: spa::SPA_TYPE_OBJECT_Profiler,
            id: 0,
            properties: vec![
                property(
                    spa::SPA_PROFILER_info,
                    vec![
                        Value::Long(7),
                        Value::Float(0.1),
                        Value::Float(0.2),
                        Value::Float(0.3),
                        Value::Int(xruns),
                    ],
                ),
                property(
                    spa::SPA_PROFILER_clock,
                    vec![
                        Value::Int(0),
                        Value::Int(47),
                        Value::String("api.alsa.0".into()),
                        Value::Long(1),
                        Value::Fraction(Fraction {
                            num: 1,
                            denom: 48000,
                        }),
                        Value::Long(2),
                        Value::Long(1024),
                        Value::Long(0),
                        Value::Double(1.0),
                        Value::Long(3),
                        Value::Int(2),
                    ],
                ),
                property(
                    spa::SPA_PROFILER_driverBlock,
                    block(driver, "sink", [0, 100, 63_700, 74_900], vec![]),
                ),
                property(
                    spa::SPA_PROFILER_followerBlock,
                    block(
                        71,
                        "Firefox",
                        [0, 100, 35_900, 40_100],
                        vec![Value::Int(1), Value::Bool(true)],
                    ),
                ),
            ],
        })
    };
    let profile = |cycles: Vec<Value>| {
        PodSerializer::serialize(Cursor::new(Vec::new()), &Value::Struct(cycles))
            .unwrap()
            .0
            .into_inner()
    };
    let bytes = profile(vec![cycle(47, 3)]);
    let points = points(&bytes);
    assert_eq!(points.len(), 1);
    let p = &points[0];
    assert_eq!(p.info.xruns, 3);
    assert_eq!(
        (p.clock.rate, p.clock.duration, p.clock.transport),
        ((1, 48000), 1024, Some(2))
    );
    assert_eq!(
        (p.driver.id, p.driver.awake, p.driver.xruns),
        (47, 63_700, None)
    );
    assert_eq!(p.followers.len(), 1);
    let f = &p.followers[0];
    assert_eq!(
        (f.id, f.name.as_str(), f.xruns, f.asynchronous),
        (71, "Firefox", Some(1), true)
    );

    // PipeWire sends as many cycles as it runs: each driver's newest kept, unread, and read only
    // when it goes on to the window
    let mut latest = Latest::default();
    latest.keep(&profile(vec![cycle(47, 3), cycle(48, 1)]));
    latest.keep(&profile(vec![cycle(47, 5)]));
    let sent = latest.take();
    let xruns: Vec<(u32, u32)> = sent.iter().map(|p| (p.driver.id, p.info.xruns)).collect();
    assert_eq!(xruns, [(47, 5), (48, 1)], "the newest of each driver");
    assert!(latest.is_empty(), "none kept once sent");
}

#[test]
fn ui_engine_uth_07() {
    use patchcord::pipewire::Update;
    use patchcord::ui::messages::lost_text;
    // a notice said before the window shows, then the connection lost and found again: the lost
    // connection's toast is gone, and both are still listed, oldest first, word for word
    let mut r = common::Running::saying(
        Dump::new(),
        true,
        &Default::default(),
        vec!["a notice from the start".into()],
    );
    r.send(Update::Gone("connection error".into()));
    r.send(Update::Connected);
    assert!(
        !r.app
            .said()
            .contains(&lost_text("connection error").as_str()),
        "its toast gone"
    );
    r.key("u", false, false);
    let pic = r.draw();
    let tab = pic
        .labels
        .iter()
        .find(|l| l.text.starts_with("MESSAGES "))
        .unwrap();
    assert_eq!(tab.text, "MESSAGES 3");
    let at = [tab.x + 10.0, tab.baseline - 4.0];
    r.click(at);
    let pic = r.draw();
    let texts: Vec<&str> = pic.labels.iter().map(|l| l.text.as_str()).collect();
    let row = |text: &str| texts.iter().position(|t| *t == text);
    let lost = lost_text("connection error");
    let (first, second) = (row("a notice from the start"), row(&lost));
    assert!(first.is_some() && second.is_some(), "{texts:?}");
    assert!(first < second, "the oldest first");
    assert!(
        texts.contains(&"error") && texts.contains(&"notice"),
        "the severity said"
    );
    assert!(
        texts.contains(&"Patchcord is connected to PipeWire again. The graph is read afresh, and changes can be made."),
        "the newest last"
    );

    // the last `messages-kept`: past them the oldest goes
    let mut m = patchcord::ui::messages::Messages::default();
    for k in 0..patchcord::tokens::MESSAGES_KEPT + 5 {
        m.notice(format!("notice {k}"));
    }
    let said = m.said();
    assert_eq!(said.len(), patchcord::tokens::MESSAGES_KEPT);
    assert_eq!(said[0].text, "notice 5", "the five oldest gone");
    assert!(!said[0].error);
}
