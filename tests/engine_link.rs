//! spec/behavior/engine.md «Linking», «Undo»: which ports take a carried link, Patchcord's own
//! links, and the steps undone and done again.

mod common;

use common::{Dump, Running, request};
use patchcord::engine::link::{Ends, History, Step, own_link, own_port, takers};
use patchcord::model::Graph;
use patchcord::pipewire::{Command, Update};
use serde_json::json;
use winit::keyboard::NamedKey;

const PATCHCORD: u32 = 9;

/// Firefox, a sink with two inputs (one linked to Firefox already), a MIDI keyboard and synth,
/// and Patchcord's own level meter.
fn graph() -> Graph {
    dump().graph_with_own(PATCHCORD)
}

fn dump() -> Dump {
    Dump::new()
        .client(
            PATCHCORD,
            json!({ "application.name": "Patchcord", "application.process.id": std::process::id().to_string() }),
        )
        .client(8, json!({ "application.name": "Firefox" }))
        .node(
            10,
            json!({ "media.class": "Stream/Output/Audio", "client.id": 8 }),
        )
        .audio(11, 10, "output", "output_FL", "FL")
        .audio(12, 10, "input", "input_FL", "FL")
        .node(20, json!({ "device.id": 1, "media.class": "Audio/Sink" }))
        .audio(21, 20, "input", "playback_FL", "FL")
        .audio(22, 20, "input", "playback_FR", "FR")
        .node(30, json!({ "device.id": 2, "media.class": "Midi/Bridge" }))
        .port(
            31,
            30,
            "output",
            "keys",
            json!({ "mediaType": "application", "mediaSubtype": "control" }),
        )
        .port(
            32,
            30,
            "input",
            "synth",
            json!({ "mediaType": "application", "mediaSubtype": "control" }),
        )
        .node(
            40,
            json!({ "media.class": "Stream/Input/Audio", "client.id": PATCHCORD }),
        )
        .audio(41, 40, "input", "input_FL", "FL")
        .link(50, (10, 11), (20, 21), "active")
        .link(51, (10, 11), (40, 41), "active")
}

/// Patchcord running on the graph, with link 50 selected and taken away by Delete.
fn deleted() -> Running {
    let mut r = Running::new(dump());
    r.click(r.link_middle(50));
    r.named(NamedKey::Delete);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(None),
    });
    r.send(Update::Remove(50));
    r
}

/// Ctrl+Z, or Ctrl+Shift+Z.
fn ctrl_z(r: &mut Running, again: bool) {
    r.key("z", true, again);
}

#[test]
fn behavior_engine_link_02() {
    let g = graph();
    let from_firefox: Vec<u32> = takers(&g, 11).into_iter().collect();
    assert_eq!(
        from_firefox,
        [12, 22],
        "audio inputs not linked to it, its own node's too; never the meter"
    );
    // the meter not linked to it yet: still never the meter, Patchcord's own
    let mut unmetered = graph();
    unmetered.links.remove(&51);
    let takers_now = takers(&unmetered, 11);
    assert!(
        !takers_now.contains(&41),
        "never the meter, linked or not: {takers_now:?}"
    );
    assert!(takers_now.contains(&22), "the others as before");
    assert_eq!(
        takers(&g, 31).into_iter().collect::<Vec<_>>(),
        [32],
        "from a MIDI output: MIDI inputs only"
    );
    // from a port of unknown media type: only inputs of unknown media type
    let g = Dump::new()
        .node(60, json!({ "node.name": "a" }))
        .port_with(
            61,
            "output",
            json!({ "node.id": 60, "port.name": "out" }),
            json!({}),
        )
        .node(70, json!({ "node.name": "b" }))
        .port_with(
            71,
            "input",
            json!({ "node.id": 70, "port.name": "in" }),
            json!({}),
        )
        .audio(72, 70, "input", "in_FL", "FL")
        .graph();
    assert_eq!(takers(&g, 61).into_iter().collect::<Vec<_>>(), [71]);
    assert_eq!(
        takers(&g, 72).into_iter().collect::<Vec<_>>(),
        Vec::<u32>::new()
    );

    // dimmed while a link is carried: the ports that can take it and the carried port's
    // links stay, the rest dimmed
    {
        use patchcord::engine::select::Focus;
        let g = common::playing_and_recorded();
        // carrying from the program's output: the sink's input is linked to it already
        let f = Focus::of_carry(&g, 21, &takers(&g, 21), None);
        assert!(!f.link_dimmed(40), "the carried port's link stays as it is");
        assert!(
            f.port_dimmed(10, 11),
            "a port linked to it already can't take it: dimmed"
        );
        assert!(!f.port_dimmed(30, 31), "a port that can take it stays");
        assert!(!f.port_dimmed(20, 21), "the carried port stays");
    }
}

/// Which ports and links are Patchcord's own (BEHAVIOR-ENGINE-LINK-05, whose test drives
/// Patchcord itself in behavior_engine.rs).
#[test]
fn own_ports_and_links() {
    let g = graph();
    assert!(own_port(&g, 41), "the meter's port starts no link");
    assert!(own_link(&g, 51), "a link to the meter is Patchcord's own");
    assert!(!own_link(&g, 50));
}

#[test]
fn behavior_engine_undo_01() {
    let g = graph();
    let ends = Ends::between(&g, 21, 11).unwrap();
    assert_eq!(
        (ends.output_port, ends.input_port),
        (11, 21),
        "whichever end was carried"
    );
    let mut h = History::default();
    h.record(Step::Made(ends.clone()));
    let undo = h.undo().unwrap().reversed();
    assert_eq!(
        undo,
        Step::Removed(ends.clone()),
        "a link made, then Ctrl+Z: it is taken away"
    );
    assert_eq!(h.redo(), Some(Step::Made(ends)), "Ctrl+Shift+Z: made again");
    // a move is one step; undone, it moves back
    let (hdmi, scarlett) = (
        Ends::between(&g, 11, 21).unwrap(),
        Ends::between(&g, 11, 22).unwrap(),
    );
    let moved = Step::Moved {
        from: hdmi.clone(),
        to: scarlett.clone(),
    };
    assert_eq!(
        moved.reversed(),
        Step::Moved {
            from: scarlett,
            to: hdmi
        }
    );

    // as the user does it: a link taken away, Ctrl+Z puts it back, Ctrl+Shift+Z takes it again
    let mut r = deleted();
    ctrl_z(&mut r, false);
    let asked = r.asked();
    assert!(
        matches!(
            asked[..],
            [Command::Link {
                output_port: 11,
                input_port: 21,
                ..
            }]
        ),
        "put back: {asked:?}"
    );
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(60)),
    });
    r.send(Update::Put(
        Dump::new()
            .link(60, (10, 11), (20, 21), "active")
            .0
            .remove(0),
    ));
    ctrl_z(&mut r, true);
    assert!(
        matches!(r.asked()[..], [Command::Unlink { link: 60, .. }]),
        "taken again"
    );
    // the connection lost: Ctrl+Z asks nothing; connected again, PipeWire's objects new ones,
    // nothing is left to undo, and nothing is selected
    let mut r = deleted();
    r.click(r.link_middle(51));
    r.send(Update::Gone("lost".into()));
    ctrl_z(&mut r, false);
    assert!(r.asked().is_empty());
    r.send(Update::Connected);
    ctrl_z(&mut r, false);
    ctrl_z(&mut r, true);
    assert!(r.asked().is_empty(), "no step left");
    assert_eq!(r.app.selection(), None);

    // a link made is a step at once, whatever its state: one from a paused program, init,
    // is undone as any other
    let mut r = Running::new(dump());
    let (from, to) = (r.dot(11), r.dot(22));
    r.drag(from, to);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(60)),
    });
    r.send(Update::Put(
        Dump::new().link(60, (10, 11), (20, 22), "init").0.remove(0),
    ));
    ctrl_z(&mut r, false);
    assert!(
        matches!(r.asked()[..], [Command::Unlink { link: 60, .. }]),
        "a step at once"
    );
    // put in error later: said, and Ctrl+Z takes it away, as Delete does
    let mut r = Running::new(dump());
    let (from, to) = (r.dot(11), r.dot(22));
    r.drag(from, to);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(60)),
    });
    let mut failed = Dump::new()
        .link(60, (10, 11), (20, 22), "error")
        .0
        .remove(0);
    failed["info"]["error"] = json!("no common format");
    r.send(Update::Put(failed));
    assert!(
        r.app
            .said()
            .iter()
            .any(|t| t.contains("but put it in error")),
        "{:?}",
        r.app.said()
    );
    ctrl_z(&mut r, false);
    assert!(
        matches!(r.asked()[..], [Command::Unlink { link: 60, .. }]),
        "in error: taken away"
    );
    // refused: no step
    let mut r = Running::new(dump());
    let (from, to) = (r.dot(11), r.dot(22));
    r.drag(from, to);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Err("no".into()),
    });
    ctrl_z(&mut r, false);
    assert!(r.asked().is_empty(), "refused: no step");

    // WirePlumber links a new stream: Ctrl+Z doesn't touch it, and has nothing more to undo
    let mut r = Running::new(dump());
    r.send(Update::Put(
        Dump::new()
            .link(70, (10, 11), (20, 22), "active")
            .0
            .remove(0),
    ));
    ctrl_z(&mut r, false);
    assert!(r.asked().is_empty(), "others' changes are not steps");

    // a link moved from the sink's left to its right, then Ctrl+Z: it plays to the left again,
    // the new link asked for first, as a move is
    let mut r = Running::new(dump());
    r.click(r.link_middle(50));
    let (end, to) = (r.dot(21), r.dot(22));
    r.drag(end, to);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(60)),
    });
    r.send(Update::Put(
        Dump::new()
            .link(60, (10, 11), (20, 22), "active")
            .0
            .remove(0),
    ));
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(None),
    });
    r.send(Update::Remove(50));
    ctrl_z(&mut r, false);
    assert!(
        matches!(
            r.asked()[..],
            [Command::Link {
                output_port: 11,
                input_port: 21,
                ..
            }]
        ),
        "moved back: the old one made again first"
    );

    // no more steps than undo.steps
    let settings = patchcord::config::Settings {
        undo_steps: 1,
        ..Default::default()
    };
    let mut r = Running::with(
        dump().link(52, (10, 11), (20, 22), "active"),
        true,
        &settings,
    );
    for link in [50, 52] {
        r.click(r.link_middle(link));
        r.named(NamedKey::Delete);
        let asked = r.asked();
        r.send(Update::Done {
            request: request(&asked[0]),
            result: Ok(None),
        });
        r.send(Update::Remove(link));
    }
    ctrl_z(&mut r, false);
    assert_eq!(r.asked().len(), 1, "the last undone");
    ctrl_z(&mut r, false);
    assert!(r.asked().is_empty(), "one step kept: the first gone");
}

#[test]
fn behavior_engine_undo_03() {
    let g = graph();
    let e = Ends::between(&g, 11, 22).unwrap();
    let mut h = History::default();
    h.record(Step::Made(e.clone()));
    h.undo();
    h.record(Step::Removed(e));
    assert_eq!(
        h.redo(),
        None,
        "a new change after an undo drops the way forward"
    );

    // as the user does it: a link taken away and put back by Ctrl+Z, then another taken away:
    // Ctrl+Shift+Z has nothing to do again
    let mut r = Running::new(dump().link(52, (10, 11), (20, 22), "active"));
    for link in [50, 52] {
        r.click(r.link_middle(link));
        r.named(NamedKey::Delete);
        let asked = r.asked();
        r.send(Update::Done {
            request: request(&asked[0]),
            result: Ok(None),
        });
        r.send(Update::Remove(link));
        if link == 50 {
            ctrl_z(&mut r, false);
            let asked = r.asked();
            r.send(Update::Done {
                request: request(&asked[0]),
                result: Ok(Some(60)),
            });
            r.send(Update::Put(
                Dump::new()
                    .link(60, (10, 11), (20, 21), "active")
                    .0
                    .remove(0),
            ));
        }
    }
    ctrl_z(&mut r, true);
    assert!(r.asked().is_empty(), "the way forward dropped");
}

#[test]
fn behavior_engine_undo_02() {
    let g = graph();
    let e = Ends::between(&g, 11, 22).unwrap();
    let mut gone = g.clone();
    gone.ports.remove(&22);
    assert_eq!(
        e.gone_in(&gone).as_deref(),
        Some("20 playback_FR"),
        "the port gone, named with its node"
    );
    assert_eq!(e.gone_in(&g), None);

    // as the user does it: the sink gone, Ctrl+Z says so, asks nothing, and drops the step
    let mut r = deleted();
    r.send(Update::Remove(21));
    ctrl_z(&mut r, false);
    assert!(r.asked().is_empty(), "nothing changed");
    assert!(
        r.app
            .said()
            .iter()
            .any(|t| t.starts_with("Can't undo the last change")
                && t.contains("20 playback_FL is no longer in PipeWire")),
        "{:?}",
        r.app.said()
    );
    ctrl_z(&mut r, true);
    assert!(r.asked().is_empty(), "the step dropped, not kept to redo");

    // a link moved, then its new port gone with the link (that channel unplugged): Ctrl+Z
    // names the port gone, not «already gone» (UI-MESSAGES-TEXT-01)
    let mut r = Running::new(dump());
    r.click(r.link_middle(50));
    let (end, to) = (r.dot(21), r.dot(22));
    r.drag(end, to);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(60)),
    });
    r.send(Update::Put(
        Dump::new()
            .link(60, (10, 11), (20, 22), "active")
            .0
            .remove(0),
    ));
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(None),
    });
    r.send(Update::Remove(50));
    r.send(Update::Remove(60));
    r.send(Update::Remove(22));
    ctrl_z(&mut r, false);
    assert!(r.asked().is_empty(), "nothing changed");
    assert!(
        r.app
            .said()
            .iter()
            .any(|t| t.starts_with("Can't undo the last change")
                && t.contains("20 playback_FR is no longer in PipeWire")),
        "{:?}",
        r.app.said()
    );

    // two undone at once, the first refused: that one dropped, the second kept
    let mut r2 = Running::new(dump().link(52, (10, 11), (20, 22), "active"));
    for link in [50, 52] {
        r2.click(r2.link_middle(link));
        r2.named(NamedKey::Delete);
        let asked = r2.asked();
        r2.send(Update::Done {
            request: request(&asked[0]),
            result: Ok(None),
        });
        r2.send(Update::Remove(link));
    }
    ctrl_z(&mut r2, false);
    ctrl_z(&mut r2, false);
    let asked = r2.asked();
    assert_eq!(asked.len(), 2, "{asked:?}");
    // the first undo (link 52 back) refused; the second (link 50 back) made
    r2.send(Update::Done {
        request: request(&asked[0]),
        result: Err("busy".into()),
    });
    r2.send(Update::Done {
        request: request(&asked[1]),
        result: Ok(Some(61)),
    });
    r2.send(Update::Put(
        Dump::new()
            .link(61, (10, 11), (20, 21), "active")
            .0
            .remove(0),
    ));
    ctrl_z(&mut r2, true);
    let asked = r2.asked();
    assert!(
        matches!(asked[..], [Command::Unlink { link: 61, .. }]),
        "the step made is kept to redo: {asked:?}"
    );

    // a link made, then taken away by another program: Ctrl+Z says it is gone already
    let mut r = Running::new(dump());
    let (from, to) = (r.dot(11), r.dot(22));
    r.drag(from, to);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(60)),
    });
    r.send(Update::Put(
        Dump::new()
            .link(60, (10, 11), (20, 22), "active")
            .0
            .remove(0),
    ));
    r.send(Update::Remove(60));
    ctrl_z(&mut r, false);
    assert!(r.asked().is_empty(), "nothing changed");
    assert!(
        r.app.said().iter().any(
            |t| t.starts_with("Can't undo the last change: the link from")
                && t.ends_with("is already gone. The change is taken off the undo list.")
        ),
        "{:?}",
        r.app.said()
    );
    ctrl_z(&mut r, true);
    assert!(r.asked().is_empty(), "the step dropped");
    // and redone: taken away, put back, taken away by another program, Ctrl+Shift+Z
    let mut r = deleted();
    ctrl_z(&mut r, false);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(61)),
    });
    r.send(Update::Put(
        Dump::new()
            .link(61, (10, 11), (20, 21), "active")
            .0
            .remove(0),
    ));
    r.send(Update::Remove(61));
    ctrl_z(&mut r, true);
    assert!(r.asked().is_empty());
    assert!(
        r.app.said().contains(
            &"Can't redo the change: the link from Firefox output_FL to 20 playback_FL is \
                already gone. The change is taken off the redo list."
        ),
        "{:?}",
        r.app.said()
    );

    // redone with a port it needs gone: taken away, put back, its sink's port gone with it,
    // Ctrl+Shift+Z (UI-MESSAGES-TEXT-02)
    let mut r = deleted();
    ctrl_z(&mut r, false);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(61)),
    });
    r.send(Update::Put(
        Dump::new()
            .link(61, (10, 11), (20, 21), "active")
            .0
            .remove(0),
    ));
    r.send(Update::Remove(61));
    r.send(Update::Remove(21));
    ctrl_z(&mut r, true);
    assert!(r.asked().is_empty(), "nothing changed");
    assert!(
        r.app.said().contains(
            &"Can't redo the change: 20 playback_FL is no longer in PipeWire. The change is \
                taken off the redo list."
        ),
        "{:?}",
        r.app.said()
    );

    // a link moved, the new one then taken away by another program: Ctrl+Z says the link is
    // gone already, and makes nothing
    let mut r = Running::new(dump());
    r.click(r.link_middle(50));
    let (end, to) = (r.dot(21), r.dot(22));
    r.drag(end, to);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(60)),
    });
    r.send(Update::Put(
        Dump::new()
            .link(60, (10, 11), (20, 22), "active")
            .0
            .remove(0),
    ));
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(None),
    });
    r.send(Update::Remove(50));
    r.send(Update::Remove(60));
    ctrl_z(&mut r, false);
    assert!(r.asked().is_empty(), "nothing made");
    assert!(
        r.app.said().iter().any(|t| t.contains("is already gone")),
        "{:?}",
        r.app.said()
    );

    // ports known by their serials: their ids given to another program's ports after they
    // went, Ctrl+Z and Ctrl+Shift+Z leave the new ports as they are, and their link
    let port = |id: u32, node: u32, direction: &str, name: &str, serial: &str| {
        Dump::new()
            .port_with(
                id,
                direction,
                json!({ "node.id": node, "port.name": name, "audio.channel": "FL", "object.serial": serial }),
                json!({ "mediaType": "audio", "mediaSubtype": "dsp" }),
            )
            .0
            .remove(0)
    };
    let one = |dump: Dump| dump.0.into_iter().next().unwrap();
    let serials = || {
        let mut d = Dump::new()
            .client(8, json!({ "application.name": "Firefox" }))
            .node(
                10,
                json!({ "media.class": "Stream/Output/Audio", "client.id": 8 }),
            )
            .node(20, json!({ "device.id": 1, "media.class": "Audio/Sink" }));
        d.0.push(port(11, 10, "output", "output_FL", "111"));
        d.0.push(port(21, 20, "input", "playback_FL", "121"));
        d.link(50, (10, 11), (20, 21), "active")
    };
    let delete = |r: &mut Running| {
        r.click(r.link_middle(50));
        r.named(NamedKey::Delete);
        let asked = r.asked();
        r.send(Update::Done {
            request: request(&asked[0]),
            result: Ok(None),
        });
        r.send(Update::Remove(50));
    };
    // both programs closed, another's ports take ids 11 and 21
    let others = |r: &mut Running| {
        for id in [11, 21, 10, 20] {
            r.send(Update::Remove(id));
        }
        r.send(Update::Put(one(Dump::new().node(
            70,
            json!({ "media.class": "Stream/Output/Audio", "client.id": 9 }),
        ))));
        r.send(Update::Put(one(Dump::new().node(
            80,
            json!({ "media.class": "Stream/Input/Audio", "client.id": 9 }),
        ))));
        r.send(Update::Put(port(11, 70, "output", "output_FL", "311")));
        r.send(Update::Put(port(21, 80, "input", "input_FL", "321")));
    };
    // undone: the link isn't made between the new ports
    let mut r = Running::new(serials());
    delete(&mut r);
    others(&mut r);
    ctrl_z(&mut r, false);
    assert!(r.asked().is_empty(), "nothing asked: {:?}", r.asked());
    assert!(
        r.app
            .said()
            .iter()
            .any(|t| t.starts_with("Can't undo the last change")
                && t.contains("output_FL is no longer in PipeWire")),
        "{:?}",
        r.app.said()
    );
    // redone: the new ports' link isn't taken away
    let mut r = Running::new(serials());
    delete(&mut r);
    ctrl_z(&mut r, false);
    let asked = r.asked();
    assert!(
        matches!(
            asked[..],
            [Command::Link {
                output_serial: Some(111),
                input_serial: Some(121),
                ..
            }]
        ),
        "asked by the ports' serials too: {asked:?}"
    );
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(61)),
    });
    r.send(Update::Put(one(Dump::new().link(
        61,
        (10, 11),
        (20, 21),
        "active",
    ))));
    r.send(Update::Remove(61));
    others(&mut r);
    r.send(Update::Put(one(Dump::new().link(
        62,
        (70, 11),
        (80, 21),
        "active",
    ))));
    ctrl_z(&mut r, true);
    assert!(
        r.asked().is_empty(),
        "the new ports' link stays: {:?}",
        r.asked()
    );
    assert!(
        r.app
            .said()
            .iter()
            .any(|t| t.starts_with("Can't redo the change")
                && t.contains("is no longer in PipeWire")),
        "{:?}",
        r.app.said()
    );
}
