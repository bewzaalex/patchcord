//! What the user does in Engine, done as the window would pass it on: the mouse and the keys
//! (spec/behavior/engine.md, spec/behavior/keys.md).

mod common;

use common::{Dump, Running, near, request};
use patchcord::engine::layout::Layout;
use patchcord::engine::select::Selection;
use patchcord::engine::view::View;
use patchcord::pipewire::{Command, Update};
use patchcord::render::picture::{Face, Look, Part, Picture};
use patchcord::tokens::*;
use patchcord::ui::Wheel;
use patchcord::ui::find::Find;
use serde_json::json;
use winit::keyboard::NamedKey;

const PATCHCORD: u32 = 9;

/// Firefox playing into a sink, its left also into Patchcord's own meter; HDMI, linked to
/// nothing.
fn graph() -> Dump {
    Dump::new()
        .client(PATCHCORD, json!({ "application.name": "Patchcord" }))
        .client(8, json!({ "application.name": "Firefox" }))
        .node(
            10,
            json!({ "media.class": "Stream/Output/Audio", "client.id": 8 }),
        )
        .audio(11, 10, "output", "output_FL", "FL")
        .audio(12, 10, "output", "output_FR", "FR")
        .node(
            20,
            json!({ "device.id": 1, "media.class": "Audio/Sink", "node.description": "Speakers" }),
        )
        .audio(21, 20, "input", "playback_FL", "FL")
        .audio(22, 20, "input", "playback_FR", "FR")
        .node(
            30,
            json!({ "device.id": 2, "media.class": "Audio/Sink", "node.description": "HDMI" }),
        )
        .audio(31, 30, "input", "playback_FL", "FL")
        .audio(32, 30, "input", "playback_FR", "FR")
        .node(
            40,
            json!({ "media.class": "Stream/Input/Audio", "client.id": PATCHCORD }),
        )
        .audio(41, 40, "input", "input_MONO", "MONO")
        .link(50, (10, 11), (20, 21), "active")
        .link(51, (10, 12), (20, 22), "active")
        .link(52, (10, 11), (40, 41), "active")
}

fn running() -> Running {
    Running::owning(graph(), PATCHCORD)
}

/// A link PipeWire now lists, as its registry tells it.
fn link_object(id: u32, from: (u32, u32), to: (u32, u32)) -> serde_json::Value {
    Dump::new().link(id, from, to, "active").0.remove(0)
}

fn near_point(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01
}

#[test]
fn behavior_engine_link_01() {
    let mut r = running();
    let dot = r.dot(11);
    r.press_and_move(dot, [dot[0] + 40.0, dot[1] + 30.0]);
    let carried = r.app.carried().expect("a new link carried");
    assert_eq!((carried.from, carried.moving), (11, None));
    r.app.release();
    // from an input too
    let dot = r.dot(31);
    r.press_and_move(dot, [dot[0] - 40.0, dot[1]]);
    assert_eq!(r.app.carried().map(|c| c.from), Some(31), "from an input");
    r.named(NamedKey::Escape);
    // never from a port of Patchcord's own
    let dot = r.dot(41);
    r.press_and_move(dot, [dot[0] - 40.0, dot[1]]);
    assert_eq!(r.app.carried(), None, "Patchcord's own port starts none");
    r.app.release();

    // the line: in `selected`, link-width-selected thick, out of the port's side
    let g = r.app.graph();
    let layout = r.app.layout().unwrap();
    let from = patchcord::engine::geometry::port_dot(g, layout, 11).unwrap();
    for (to, why) in [
        ([from[0] + 30.0, from[1] + 5.0], "a short carry"),
        ([from[0] - 200.0, from[1] + 60.0], "back past the port"),
    ] {
        let pic = Picture::carried(g, layout, 11, to, None, None);
        let line = &pic.drawn()[0];
        assert_eq!(line.look, Look::solid(SELECTED), "{why}");
        let (up, down) = (line.points[0], line.points[5]);
        assert!(near(
            (up[0] - down[0]).hypot(up[1] - down[1]),
            LINK_WIDTH_SELECTED
        ));
        // it leaves the port to the right, level with it
        let next = line.points[1];
        assert!(
            next[0] > up[0] && (next[1] - up[1]).abs() < 0.5,
            "{why}: out of its side"
        );
        // and reaches the pointer
        let ends: Vec<_> = line.points.iter().rev().take(6).collect();
        assert!(
            ends.iter()
                .any(|p| (p[0] - to[0]).hypot(p[1] - to[1]) < 2.0),
            "{why}"
        );
        // pulled out no more than carry-pull past the port
        let furthest = line.points.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
        assert!(furthest <= from[0] + 80.0, "{why}: the pull held");
    }

    // a port comes while the link is carried: it can take it; the carry holds to it
    let mut r = running();
    let dot = r.dot(11);
    r.press_and_move(dot, [dot[0] + 40.0, dot[1] + 30.0]);
    r.send(Update::Put(
        Dump::new()
            .node(80, json!({ "device.id": 5, "media.class": "Audio/Sink" }))
            .0
            .remove(0),
    ));
    r.send(Update::Put(
        Dump::new()
            .audio(81, 80, "input", "playback_FL", "FL")
            .0
            .remove(0),
    ));
    let to = r.dot(81);
    r.app.pointer_moved([to[0] + 4.0, to[1]]);
    assert_eq!(
        r.app.carried().unwrap().held,
        Some(81),
        "a port come takes it"
    );
    // its port goes: nothing carried
    r.send(Update::Remove(11));
    assert_eq!(r.app.carried(), None);
    r.app.release();
    assert!(r.asked().is_empty());
}

#[test]
fn behavior_engine_link_03() {
    let mut r = running();
    // within link-snap of a port that takes it: held to it, a ring round its dot
    let (from, to) = (r.dot(11), r.dot(31));
    r.press_and_move(from, [to[0] + 6.0, to[1] + 6.0]);
    assert_eq!(r.app.carried().unwrap().held, Some(31));
    // link-snap, a size of the graph's, zoomed as it is (spec/tokens.md), is where it ends:
    // just within, held; just past, not
    let snap = LINK_SNAP * r.app.view().zoom;
    r.app.pointer_moved([to[0] + snap - 1.0, to[1]]);
    assert_eq!(r.app.carried().unwrap().held, Some(31), "just within");
    r.app.pointer_moved([to[0] + snap + 1.0, to[1]]);
    assert_eq!(r.app.carried().unwrap().held, None, "just past");
    // two ports within link-snap: held to the nearest
    let (fl, fr) = (r.dot(31), r.dot(32));
    let between = [fl[0] + (fr[0] - fl[0]) * 0.7, fl[1] + (fr[1] - fl[1]) * 0.7];
    assert!((between[1] - fl[1]).abs() < snap, "both within link-snap");
    r.app.pointer_moved(between);
    assert_eq!(r.app.carried().unwrap().held, Some(32), "the nearest");
    r.app.pointer_moved([to[0] + 6.0, to[1] + 6.0]);
    let g = r.app.graph();
    let layout = r.app.layout().unwrap();
    let dot = patchcord::engine::geometry::port_dot(g, layout, 31).unwrap();
    let pic = Picture::carried(g, layout, 11, [0.0, 0.0], Some(31), None);
    let ring = &pic.drawn()[0];
    assert!(
        ring.points.iter().any(|p| {
            let d = (p[0] - dot[0]).hypot(p[1] - dot[1]);
            (d - 9.0).abs() < 1.2
        }),
        "a ring round the dot it holds to"
    );
    // let go there: the link asked for
    r.app.release();
    let asked = r.asked();
    assert!(
        matches!(
            asked[..],
            [Command::Link {
                output_port: 11,
                input_port: 31,
                ..
            }]
        ),
        "{asked:?}"
    );
    // PipeWire refuses it: Patchcord says so
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Err("no common format".into()),
    });
    assert!(
        r.app
            .said()
            .contains(&"PipeWire didn't make the link from Firefox output_FL to HDMI playback_FL: no common format."),
        "UI-MESSAGES-TEXT-03, word for word: {:?}",
        r.app.said()
    );

    // PipeWire makes it, then puts it in error: it is there, and Patchcord says so
    r.press_and_move(from, [to[0] + 6.0, to[1] + 6.0]);
    r.app.release();
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(70)),
    });
    let mut in_error = link_object(70, (10, 11), (30, 31));
    in_error["info"]["state"] = json!("error");
    in_error["info"]["error"] = json!("no common format");
    r.send(Update::Put(in_error));
    assert!(r.app.graph().links.contains_key(&70));
    assert!(
        r.app.said().contains(
            &"PipeWire made the link from Firefox output_FL to HDMI playback_FL, but put it in \
              error: no common format. It stays, drawn in error, until you take it away."
        ),
        "UI-MESSAGES-TEXT-14, word for word: {:?}",
        r.app.said()
    );
    r.send(Update::Remove(70));

    // let go anywhere else: nothing made
    r.drag(from, [from[0] + 60.0, from[1] + 200.0]);
    assert!(r.asked().is_empty());
    // Esc: nothing made
    r.press_and_move(from, [to[0] + 6.0, to[1]]);
    r.named(NamedKey::Escape);
    assert_eq!(r.app.carried(), None);
    r.app.release();
    assert!(r.asked().is_empty());

    // a port under the toolbar: never held, the pointer over it or beside it on the graph
    let top = TOOLBAR_HEIGHT;
    r.app.pointer_moved([640.0, 400.0]);
    r.app.wheel(Wheel::Pixels([0.0, top - 6.0 - r.dot(11)[1]]));
    let (hidden, from) = (r.dot(11), r.dot(31));
    assert!(
        near(hidden[1], top - 6.0) && from[1] > top,
        "{hidden:?} {from:?}"
    );
    r.press_and_move(from, hidden);
    assert_eq!(
        r.app.carried().unwrap().held,
        None,
        "the pointer over the toolbar"
    );
    r.app.pointer_moved([hidden[0], top + 4.0]);
    assert_ne!(
        r.app.carried().unwrap().held,
        Some(11),
        "its dot under the toolbar; output_FR, in sight under it, may be"
    );
    // let go over the toolbar, over the hidden port: nothing made
    r.app.pointer_moved(hidden);
    r.app.release();
    assert!(r.asked().is_empty(), "let go there, nothing made");
    // the same port in sight: held from the same place
    r.app.pointer_moved([640.0, 400.0]);
    r.app.wheel(Wheel::Pixels([0.0, 16.0]));
    let seen = r.dot(11);
    assert!(seen[1] > top);
    r.press_and_move(r.dot(31), [seen[0], top + 4.0]);
    assert_eq!(r.app.carried().unwrap().held, Some(11));
    r.named(NamedKey::Escape);
    r.app.release();

    // Devices' panel: no port held whose dot is under it, nor with the pointer over it; tried
    // at its bottom edge, the dot and the pointer each on one side of it
    r.key("d", false, false);
    let pic = r.draw();
    let bottom = pic
        .drawn()
        .iter()
        .filter(|d| d.look == Look::solid(PANEL_GROUND))
        .filter(|d| d.points.iter().all(|p| p[1] >= TOOLBAR_HEIGHT - 0.5))
        .flat_map(|d| d.points.iter().map(|p| p[1]))
        .fold(0.0, f32::max);
    assert!(bottom > TOOLBAR_HEIGHT, "Devices' panel drawn");
    let x = pic
        .labels
        .iter()
        .find(|l| l.text == "DEVICE")
        .expect("its title")
        .x
        + 10.0;
    let at = |r: &mut Running, dot_y: f32| {
        r.app.pointer_moved([640.0, 400.0]);
        let dot = r.dot(11);
        r.app.wheel(Wheel::Pixels([x - dot[0], dot_y - dot[1]]));
        r.dot(11)
    };
    // the dot under the card, the pointer just below it, within link-snap
    let dot = at(&mut r, bottom - 2.0);
    r.press_and_move(r.dot(31), [dot[0], bottom + 2.0]);
    assert_eq!(
        r.app.carried().unwrap().held,
        None,
        "its dot under the card"
    );
    r.named(NamedKey::Escape);
    r.app.release();
    // the dot just below the card, the pointer over it
    let dot = at(&mut r, bottom + 2.0);
    r.press_and_move(r.dot(31), [dot[0], bottom - 2.0]);
    assert_eq!(
        r.app.carried().unwrap().held,
        None,
        "the pointer over the card"
    );
    // the same, both below the card: held
    r.app.pointer_moved([dot[0], bottom + 3.0]);
    assert_eq!(r.app.carried().unwrap().held, Some(11), "both in sight");
    r.named(NamedKey::Escape);
    r.app.release();
    assert!(r.asked().is_empty());
}

#[test]
fn behavior_engine_link_04() {
    let mut r = running();
    r.click(r.link_middle(50));
    assert_eq!(r.app.selection(), Some(Selection::Link(50)));
    // its Speakers end carried to HDMI: the new link asked for first
    let (end, to) = (r.dot(21), r.dot(31));
    r.press_and_move(end, to);
    let carried = r.app.carried().unwrap();
    assert_eq!(
        (carried.from, carried.held, carried.moving),
        (11, Some(31), Some(50)),
        "the end carried, the other fixed"
    );
    // both ports of the old link stay lit while its end is carried
    let g = r.app.graph();
    let focus = patchcord::engine::select::Focus::of_carry(
        g,
        carried.from,
        &patchcord::engine::link::takers(g, carried.from),
        carried.moving,
    );
    for port in [11, 21] {
        assert!(
            !focus.port_dimmed(g.ports[&port].node, port),
            "port {port} not dimmed"
        );
        assert!(
            focus.chosen_ports.contains(&port),
            "port {port} lit, in selected"
        );
    }
    r.app.release();
    let asked = r.asked();
    assert!(
        matches!(
            asked[..],
            [Command::Link {
                output_port: 11,
                input_port: 31,
                ..
            }]
        ),
        "the new one first: {asked:?}"
    );
    // made: the old one goes at once, whatever the new one's state; the new one selected
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(60)),
    });
    let asked = r.asked();
    assert!(
        matches!(asked[..], [Command::Unlink { link: 50, .. }]),
        "the old one, at once: {asked:?}"
    );
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(None),
    });
    // a paused program's link stays init: nothing more is asked
    let mut waiting = link_object(60, (10, 11), (30, 31));
    waiting["info"]["state"] = json!("init");
    r.send(Update::Put(waiting));
    r.send(Update::Put(link_object(60, (10, 11), (30, 31))));
    assert!(r.asked().is_empty(), "asked once");
    r.send(Update::Remove(50));
    assert_eq!(
        r.app.selection(),
        Some(Selection::Link(60)),
        "what was changed, in sight"
    );

    // the old link gone while the new one is made, and its id given to another link: the
    // other is not taken away; the old one, by its serial, is asked for (P-5)
    let mut r = running();
    let mut old = link_object(50, (10, 11), (20, 21));
    old["info"]["props"] = json!({ "object.serial": 500 });
    r.send(Update::Put(old));
    r.click(r.link_middle(50));
    let (end, to) = (r.dot(21), r.dot(31));
    r.drag(end, to);
    let made = r.asked();
    r.send(Update::Remove(50));
    let mut other = link_object(50, (10, 11), (20, 21));
    other["info"]["props"] = json!({ "object.serial": 900 });
    r.send(Update::Put(other));
    r.send(Update::Done {
        request: request(&made[0]),
        result: Ok(Some(60)),
    });
    let asked = r.asked();
    assert!(
        matches!(
            asked[..],
            [Command::Unlink {
                link: 50,
                serial: Some(500),
                ..
            }]
        ),
        "{asked:?}"
    );

    // made, the old one gone, then the new one put in error once sound flows: as any link in
    // error, shown and said; Ctrl+Z moves it back
    let mut r = running();
    r.click(r.link_middle(50));
    let (end, to) = (r.dot(21), r.dot(31));
    r.drag(end, to);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(60)),
    });
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(None),
    });
    r.send(Update::Remove(50));
    let mut failed = link_object(60, (10, 11), (30, 31));
    failed["info"]["state"] = json!("error");
    failed["info"]["error"] = json!("no common format");
    r.send(Update::Put(failed));
    assert!(r.asked().is_empty(), "the new one stays, in error");
    assert!(
        r.app.said().contains(
            &"PipeWire made the link from Firefox output_FL to HDMI playback_FL, but put it in error: no common format. It stays, drawn in error, until you take it away."
        ),
        "{:?}",
        r.app.said()
    );
    r.key("z", true, false);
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
        "moved back: {asked:?}"
    );

    // not made: the old one stays, and Patchcord says so
    let mut r = running();
    r.click(r.link_middle(50));
    let (end, to) = (r.dot(21), r.dot(31));
    r.drag(end, to);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Err("busy".into()),
    });
    assert!(r.asked().is_empty(), "the old link stays");
    assert!(
        r.app
            .said()
            .iter()
            .any(|t| t.contains("didn't move the link"))
    );

    // let go anywhere else: nothing changes
    r.click(r.link_middle(50));
    r.drag(end, [end[0] - 40.0, end[1] + 300.0]);
    assert!(r.asked().is_empty());

    // while an end is carried: the old line in selected, dashed; the new one solid
    let g = r.app.graph();
    let layout = r.app.layout().unwrap();
    let pic = Picture::carried(g, layout, 11, [0.0, 0.0], Some(21), Some(50));
    let looks: Vec<Look> = pic.drawn().iter().map(|d| d.look).collect();
    assert!(
        looks.contains(&Look::of(SELECTED, 1.0, LINK_DASH)),
        "the old line dashed"
    );
    assert!(looks.contains(&Look::solid(SELECTED)), "the new one solid");
}

#[test]
fn behavior_engine_unlink_01() {
    let mut r = running();
    r.click(r.link_middle(51));
    assert_eq!(r.app.selection(), Some(Selection::Link(51)));
    // Backspace does nothing
    r.named(NamedKey::Backspace);
    assert!(r.asked().is_empty());
    // Delete: taken away, nothing to confirm, the selection cleared
    r.named(NamedKey::Delete);
    let asked = r.asked();
    assert!(
        matches!(asked[..], [Command::Unlink { link: 51, .. }]),
        "{asked:?}"
    );
    assert_eq!(r.app.selection(), None);
    // PipeWire refuses: Patchcord says why
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Err("not allowed".into()),
    });
    assert!(
        r.app
            .said()
            .contains(&"PipeWire didn't take the link away: not allowed."),
        "UI-MESSAGES-TEXT-05, word for word: {:?}",
        r.app.said()
    );
    assert!(r.app.graph().links.contains_key(&51), "the link stays");

    // a link of Patchcord's own: nothing taken away
    let mut r = running();
    r.click(r.link_middle(52));
    assert_eq!(r.app.selection(), Some(Selection::Link(52)));
    r.named(NamedKey::Delete);
    assert!(r.asked().is_empty(), "Patchcord's own link stays");
    // a port or a node selected: nothing
    r.click(r.dot(21));
    assert_eq!(r.app.selection(), Some(Selection::Port(21)));
    r.named(NamedKey::Delete);
    let speakers = r.in_window({
        let p = r.app.layout().unwrap().places[&20];
        [p.x + 100.0, p.y + 20.0]
    });
    r.click(speakers);
    assert_eq!(r.app.selection(), Some(Selection::Node(20)));
    r.named(NamedKey::Delete);
    assert!(r.asked().is_empty());

    // the connection lost: Delete asks nothing, and the link stays selected
    let mut r = running();
    r.click(r.link_middle(51));
    r.send(Update::Gone("lost".into()));
    r.named(NamedKey::Delete);
    assert!(r.asked().is_empty());
    assert_eq!(r.app.selection(), Some(Selection::Link(51)));
}

#[test]
fn behavior_engine_relayout_01() {
    let mut r = running();
    // three programs come, playing to HDMI: a chain bigger than Firefox's, kept under it while
    // the graph changes (UI-ENGINE-LAYOUT-06), first once laid out afresh (UI-ENGINE-AREA-01)
    for p in [60u32, 70, 80] {
        let d = Dump::new()
            .node(p, json!({ "media.class": "Stream/Output/Audio", "node.name": format!("program {p}") }))
            .audio(p + 1, p, "output", "output_FL", "FL")
            .link(p + 2, (p, p + 1), (30, 31), "active");
        for object in d.0 {
            r.send(Update::Put(object));
        }
    }
    let same = |r: &Running| {
        let afresh = Layout::afresh(r.app.graph());
        let places = &r.app.layout().unwrap().places;
        places.len() == afresh.places.len()
            && places.iter().all(|(id, p)| {
                let q = afresh.places[id];
                near_point([p.x, p.y], [q.x, q.y])
            })
    };
    assert!(!same(&r), "kept as it stood while the graph changed");
    r.app.take_frame();
    // A: laid out afresh, nodes may move
    r.key("a", false, false);
    assert!(same(&r), "laid out afresh");
    assert!(r.app.take_frame(), "drawn again");
}

#[test]
fn behavior_engine_edge_01() {
    let mut r = running();
    let dot = r.dot(11);
    let [x, _, w, _] = r.app.graph_room();
    let right = x + w;
    r.press_and_move(dot, [right - 30.0, 400.0]);
    let before = r.app.view().pan;
    let next = r.app.settle(std::time::Instant::now());
    let moved = r.app.view().pan[0] - before[0];
    assert!(moved < 0.0, "near the right edge: the graph moves left");
    // edge-speed at the edge, nothing at edge-zone's inner end, evenly between: 30 px in, a
    // quarter of it
    use patchcord::tokens::{EDGE_SPEED, EDGE_ZONE};
    assert!(
        near(moved, -EDGE_SPEED * (EDGE_ZONE - 30.0) / EDGE_ZONE),
        "{moved}"
    );
    assert!(next.is_some(), "and goes on moving");
    r.app.pointer_moved([right - 5.0, 400.0]);
    let before = r.app.view().pan;
    r.app.settle(std::time::Instant::now());
    assert!(r.app.view().pan[0] - before[0] < moved, "faster the nearer");
    r.app.pointer_moved([20.0, 400.0]);
    let before = r.app.view().pan;
    r.app.settle(std::time::Instant::now());
    assert!(r.app.view().pan[0] > before[0], "near the left edge: right");
    let left = r.app.view().pan[0] - before[0];
    r.app.pointer_moved([x + 5.0, 400.0]);
    let before = r.app.view().pan;
    r.app.settle(std::time::Instant::now());
    assert!(
        r.app.view().pan[0] - before[0] > left,
        "faster the nearer, at the left too"
    );
    assert!(
        near(
            r.app.view().pan[0] - before[0],
            EDGE_SPEED * (EDGE_ZONE - 5.0) / EDGE_ZONE
        ),
        "edge-speed's share 5 px in, at the left"
    );
    // the top and the bottom edges: down and up
    let [_, y, _, h] = r.app.graph_room();
    r.app.pointer_moved([x + w / 2.0, y + 10.0]);
    let before = r.app.view().pan;
    r.app.settle(std::time::Instant::now());
    assert!(
        r.app.view().pan[1] > before[1],
        "near the top: the graph moves down"
    );
    r.app.pointer_moved([x + w / 2.0, y + h - 10.0]);
    let before = r.app.view().pan;
    r.app.settle(std::time::Instant::now());
    assert!(r.app.view().pan[1] < before[1], "near the bottom: up");
    // edge-zone is where it ends: just within, moving; just past, still
    r.app.pointer_moved([right - EDGE_ZONE + 1.0, y + h / 2.0]);
    let before = r.app.view().pan;
    r.app.settle(std::time::Instant::now());
    assert!(r.app.view().pan[0] < before[0], "just within edge-zone");
    r.app.pointer_moved([right - EDGE_ZONE - 1.0, y + h / 2.0]);
    let before = r.app.view();
    assert_eq!(r.app.settle(std::time::Instant::now()), None, "just past");
    assert_eq!(r.app.view(), before);
    r.app
        .pointer_moved([x + EDGE_ZONE + 1.0, y + EDGE_ZONE + 1.0]);
    let before = r.app.view();
    assert_eq!(
        r.app.settle(std::time::Instant::now()),
        None,
        "just past, at the left and the top"
    );
    assert_eq!(r.app.view(), before);
    // out of edge-zone: still
    r.app.pointer_moved([x + w / 2.0, 400.0]);
    let before = r.app.view();
    assert_eq!(r.app.settle(std::time::Instant::now()), None);
    assert_eq!(r.app.view(), before);
    // nothing carried: the graph doesn't move by the edge
    r.app.release();
    r.app.pointer_moved([right - 5.0, 400.0]);
    let before = r.app.view();
    r.app.settle(std::time::Instant::now());
    assert_eq!(r.app.view(), before);
}

/// Where a point of the window is in the scene.
fn scene(v: View, at: [f32; 2]) -> [f32; 2] {
    v.to_scene(at)
}

#[test]
fn behavior_engine_nav_01() {
    let mut r = running();
    // the wheel: about the point under the pointer
    let at = [300.0, 200.0];
    r.app.pointer_moved(at);
    let (before, under) = (r.app.view(), scene(r.app.view(), at));
    r.app.wheel(Wheel::Lines(1.0));
    assert!(
        (r.app.view().zoom / before.zoom - patchcord::tokens::ZOOM_STEP).abs() < 1e-4,
        "zoom-step a step"
    );
    let after = scene(r.app.view(), at);
    assert!((after[0] - under[0]).abs() < 0.01 && (after[1] - under[1]).abs() < 0.01);
    // a touchpad's pinch, too
    let zoom = r.app.view().zoom;
    r.app.pinch(0.1);
    assert!(r.app.view().zoom > zoom);
    // between zoom-min and zoom-max
    for _ in 0..100 {
        r.app.wheel(Wheel::Lines(5.0));
    }
    assert_eq!(r.app.view().zoom, ZOOM_MAX);
    for _ in 0..100 {
        r.app.wheel(Wheel::Lines(-5.0));
    }
    assert_eq!(r.app.view().zoom, ZOOM_MIN);
    // Ctrl+= and Ctrl+-: about the middle of the graph's room, under the toolbar
    let [x, y, w, h] = r.app.graph_room();
    let middle = [x + w / 2.0, y + h / 2.0];
    let under = scene(r.app.view(), middle);
    r.key("=", true, false);
    assert!(r.app.view().zoom > ZOOM_MIN);
    let after = scene(r.app.view(), middle);
    assert!((after[0] - under[0]).abs() < 0.01 && (after[1] - under[1]).abs() < 0.01);
    assert!(
        (r.app.view().zoom / ZOOM_MIN - patchcord::tokens::ZOOM_STEP).abs() < 1e-4,
        "Ctrl+=: zoom-step"
    );
    let zoom = r.app.view().zoom;
    r.key("-", true, false);
    assert!(r.app.view().zoom < zoom);
    // Ctrl++, «+» as typed with Shift or on the number pad: zoomed in as by Ctrl+=
    let zoom = r.app.view().zoom;
    r.key("+", true, true);
    assert!(r.app.view().zoom > zoom, "Ctrl+Shift+=, typing «+»");
    let zoom = r.app.view().zoom;
    r.key("+", true, false);
    assert!(r.app.view().zoom > zoom, "Ctrl and the number pad's +");
    // a touchpad's swipe, in pixels: moves, doesn't zoom
    let before = r.app.view();
    r.app.wheel(Wheel::Pixels([0.0, 30.0]));
    assert_eq!(r.app.view().zoom, before.zoom);
    assert_ne!(r.app.view().pan, before.pan);
}

#[test]
fn behavior_engine_nav_02() {
    let mut r = running();
    // dragging an empty place: the graph's top left corner, under the toolbar, the graph fit
    // inside its margin
    let before = r.app.view().pan;
    let top = TOOLBAR_HEIGHT + 3.0;
    r.drag([3.0, top], [43.0, top + 30.0]);
    let pan = r.app.view().pan;
    assert!(near(pan[0] - before[0], 40.0) && near(pan[1] - before[1], 30.0));
    assert_eq!(r.app.selection(), None, "nothing selected");
    // moved less than drag-from: a click, the graph still; just past it, a drag
    use patchcord::tokens::DRAG_FROM;
    let pan = r.app.view().pan;
    r.drag([3.0, top], [3.0 + DRAG_FROM - 1.0, top]);
    assert_eq!(r.app.view().pan, pan, "less than drag-from: no drag");
    r.drag([3.0, top], [3.0 + DRAG_FROM + 2.0, top]);
    assert_ne!(r.app.view().pan, pan, "past it: dragged");
    let pan = r.app.view().pan;
    // a two-finger swipe, any way
    r.app.pointer_moved([600.0, 400.0]);
    r.app.wheel(Wheel::Pixels([-25.0, 15.0]));
    let after = r.app.view().pan;
    assert!(near(after[0] - pan[0], -25.0) && near(after[1] - pan[1], 15.0));
}

#[test]
fn behavior_engine_nav_03() {
    let mut r = running();
    r.app.pointer_moved([300.0, 300.0]);
    r.app.wheel(Wheel::Lines(3.0));
    r.app.wheel(Wheel::Pixels([500.0, 300.0]));
    // F: the whole graph in the window
    r.key("f", false, false);
    let size = r.app.layout().unwrap().size();
    let [x, y, w, h] = r.app.graph_room();
    let (top_left, bottom_right) = (r.in_window([0.0, 0.0]), r.in_window(size));
    assert!(top_left[0] >= x && top_left[1] >= y, "under the toolbar");
    assert!(bottom_right[0] <= x + w && bottom_right[1] <= y + h);
    // Ctrl+0: zoom 100 %, about the middle of the graph's room
    let middle = [x + w / 2.0, y + h / 2.0];
    let there = r.app.view().to_scene(middle);
    r.key("0", true, false);
    assert_eq!(r.app.view().zoom, 1.0);
    assert!(near_point(r.in_window(there), middle), "about the middle");
    // from any zoom, exactly 1, not a hair under it; the point under it where it was
    for k in 0..400 {
        let mut view = patchcord::engine::view::View {
            zoom: 0.1 + k as f32 * 0.0067,
            ..Default::default()
        };
        let point = [400.0 + k as f32, 300.0];
        let under = view.to_scene(point);
        view.actual_size(point);
        assert_eq!(view.zoom, 1.0, "from {}", 0.1 + k as f32 * 0.0067);
        assert!(near_point(view.to_window(under), point), "about the point");
    }

    // F within zoom-min and zoom-max (NAV-01): one small node at most zoom-max; a chain far
    // wider than the window at least zoom-min
    let mut r = Running::new(
        Dump::new()
            .node(10, json!({ "media.class": "Audio/Sink" }))
            .audio(11, 10, "input", "playback_FL", "FL"),
    );
    r.key("f", false, false);
    assert_eq!(
        r.app.view().zoom,
        patchcord::tokens::ZOOM_MAX,
        "at most zoom-max"
    );
    let mut long = Dump::new();
    for k in 0..40u32 {
        let n = 100 + k * 10;
        long = long
            .node(n, json!({ "media.class": "Audio/Sink" }))
            .audio(n + 1, n, "input", "in", "FL")
            .audio(n + 2, n, "output", "out", "FL");
        if k > 0 {
            long = long.link(n + 3, (n - 10, n - 8), (n, n + 1), "active");
        }
    }
    let mut r = Running::new(long);
    r.key("f", false, false);
    assert_eq!(
        r.app.view().zoom,
        patchcord::tokens::ZOOM_MIN,
        "at least zoom-min"
    );
    // far wider than the room even so: its first column at the room's left, as text is read
    let [x, y, ..] = r.app.graph_room();
    let left = r.in_window([r.app.layout().unwrap().bounds()[0], 0.0])[0];
    assert!(
        left >= x && left < x + 40.0,
        "its left in sight: {left} in {x}.."
    );
    let first = r.app.layout().unwrap().places[&100];
    assert!(
        r.in_window([first.x, first.y])[0] >= x,
        "its first node in sight"
    );
    // far taller: its top at the room's top; a graph that fits stays centred
    let mut tall = Dump::new();
    for k in 0..60u32 {
        let n = 1000 + k * 10;
        tall = tall
            .node(n, json!({ "media.class": "Stream/Output/Audio" }))
            .audio(n + 1, n, "output", "out", "FL")
            .node(n + 5, json!({ "media.class": "Audio/Sink" }))
            .audio(n + 6, n + 5, "input", "in", "FL")
            .link(n + 7, (n, n + 1), (n + 5, n + 6), "active");
    }
    let mut r = Running::new(tall);
    r.key("f", false, false);
    let bounds = r.app.layout().unwrap().bounds();
    let top = r.in_window([0.0, bounds[1]])[1];
    assert!(
        top >= y && top < y + 40.0,
        "its top in sight: {top} in {y}.."
    );
    let mut r = running();
    r.key("f", false, false);
    let bounds = r.app.layout().unwrap().bounds();
    let (l, rt) = (
        r.in_window([bounds[0], 0.0])[0],
        r.in_window([bounds[2], 0.0])[0],
    );
    let [x, _, w, _] = r.app.graph_room();
    assert!(
        ((l - x) - (x + w - rt)).abs() < 1.0,
        "one that fits centred across: {} and {}",
        l - x,
        x + w - rt
    );

    // a big graph, then most of it gone: F fits what is left, not where the gone nodes stood
    r = Running::new(common::test_dump("showcase"));
    for id in [
        45, 50, 65, 70, 40, 55, 60, 95, 100, 105, 110, 115, 82, 84, 87, 90,
    ] {
        r.send(Update::Remove(id));
    }
    r.key("f", false, false);
    let layout = r.app.layout().unwrap();
    let mut low = [f32::MAX; 2];
    let mut high = [f32::MIN; 2];
    for p in layout.places.values() {
        low = [low[0].min(p.x), low[1].min(p.y)];
        high = [high[0].max(p.x + BLOCK_WIDTH), high[1].max(p.y + p.height)];
    }
    let (top_left, bottom_right) = (r.in_window(low), r.in_window(high));
    let [x, y, w, h] = r.app.graph_room();
    let (left, right) = (top_left[0] - x, x + w - bottom_right[0]);
    let (top, bottom) = (top_left[1] - y, y + h - bottom_right[1]);
    assert!(
        (left - right).abs() < 30.0 && (top - bottom).abs() < 30.0,
        "centred in the room: left {left}, right {right}, top {top}, bottom {bottom}"
    );
}

#[test]
fn behavior_engine_nav_04() {
    // not fit on the first objects to come: only once the graph is read whole
    let first = Dump(graph().0.into_iter().take(6).collect());
    let mut half = Running::reading(first, false);
    assert!(half.app.layout().is_some_and(|l| !l.places.is_empty()));
    assert_eq!(
        half.app.view(),
        View::default(),
        "not fit on a graph half read"
    );
    half.send(Update::Connected);
    assert_ne!(
        half.app.view(),
        View::default(),
        "fit once it is read whole"
    );
    let mut r = running();
    // the first time: laid out afresh and fit, as A then F
    let mut fit = View::default();
    fit.fit(r.app.layout().unwrap().bounds(), r.app.graph_room());
    assert_eq!(r.app.view(), fit);
    // then the zoom and the place stay as the user left them, as the graph changes
    r.app.pointer_moved([300.0, 300.0]);
    r.app.wheel(Wheel::Lines(2.0));
    let left = r.app.view();
    let places = r.app.layout().unwrap().places.clone();
    r.send(Update::Put(
        Dump::new()
            .node(70, json!({ "device.id": 3, "media.class": "Audio/Sink" }))
            .0
            .remove(0),
    ));
    r.send(Update::Put(
        Dump::new()
            .audio(71, 70, "input", "playback_FL", "FL")
            .0
            .remove(0),
    ));
    assert_eq!(r.app.view(), left);
    for (id, p) in &places {
        let q = r.app.layout().unwrap().places[id];
        assert!(
            near_point([p.x, p.y], [q.x, q.y]),
            "node {id} kept its place"
        );
    }
}

#[test]
fn behavior_engine_find_01() {
    let mut r = running();
    assert_eq!(r.app.find_text(), None);
    r.key("f", true, false);
    assert_eq!(r.app.find_text(), Some(""), "open, ready to type");
    r.key("h", false, false);
    assert_eq!(r.app.find_text(), Some("h"));
    r.named(NamedKey::Escape);
    assert_eq!(r.app.find_text(), None);

    // its magnifier the toolbar's, drawn as the closed field's is and where it stands, and what
    // is typed where «Find a node» stands: nothing moves as it opens
    let magnifier = |pic: &Picture, words: &str| {
        let at = pic
            .labels
            .iter()
            .find(|l| l.text == words)
            .unwrap_or_else(|| panic!("{words} drawn"))
            .x;
        let points: Vec<[f32; 2]> = pic
            .drawn()
            .into_iter()
            .filter(|d| d.look == Look::solid(TEXT_DIM) && d.part == Part::Plain)
            .flat_map(|d| d.points)
            .filter(|p| p[1] < TOOLBAR_HEIGHT && p[0] < at && p[0] > at - 24.0)
            .collect();
        (at, points)
    };
    let (closed_at, closed) = magnifier(&r.draw(), "Find a node");
    r.key("f", true, false);
    r.key("h", false, false);
    let (open_at, open) = magnifier(&r.draw(), "h");
    assert!(!closed.is_empty(), "a magnifier");
    assert_eq!(open, closed, "the same magnifier, where it stood");
    assert_eq!(
        open_at, closed_at,
        "what is typed where «Find a node» stood"
    );
    r.named(NamedKey::Escape);

    // a magnifier, what is typed, what is found; as wide as it needs, between find-min and
    // find-max; what doesn't fit cut at its start. Where it stands, in the toolbar, is
    // ui_engine_toolbar_01's
    let mono_wide = |text: &str, _: Face, size: f32| text.chars().count() as f32 * size * 0.6;
    let width_of = |find: &mut Find| {
        let mut pic = Picture::default();
        find.draw(
            &mut pic,
            &mut |t, f, s| mono_wide(t, f, s),
            [100.0, 2.0],
            FIND_MAX,
        );
        let ground = &pic.drawn()[0];
        let [l, t, r, _] = common::bounds(&ground.points);
        (l, t, r - l, pic)
    };
    let mut short = Find::default();
    let (left, top, width, _) = width_of(&mut short);
    assert!(
        short.over([left + 5.0, top + 5.0]),
        "a press there is the field's"
    );
    assert!(!short.over([left + width + 5.0, top + 5.0]));
    assert!(near(width, FIND_MIN), "an empty field: find-min");
    let mut long = Find::default();
    long.type_text("a very long name of something that is looked for here, and more");
    let (_, _, width, pic) = width_of(&mut long);
    // cut by whole letters, so up to one short of find-max
    assert!(
        width <= FIND_MAX && width > FIND_MAX - 9.5 * 0.6 * 2.0,
        "a long one: find-max"
    );
    let shown = &pic
        .labels
        .iter()
        .find(|l| l.face == Face::Sans)
        .unwrap()
        .text;
    assert!(
        shown.starts_with('…') && shown.ends_with("and more"),
        "cut at its start: {shown}"
    );
}

#[test]
fn behavior_keys_rules_01() {
    // no key twice in one key context of spec/behavior/keys.md
    let keys = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/spec/behavior/keys.md"
    ))
    .unwrap();
    let mut context = String::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut contexts = 0;
    for line in keys.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            context = title.to_string();
            contexts += 1;
            continue;
        }
        let Some(row) = line.strip_prefix('|') else {
            continue;
        };
        let first = row.split('|').next().unwrap().trim();
        if first == "Key" || first.starts_with("---") {
            continue;
        }
        for key in first.split(" / ") {
            assert!(
                seen.insert((context.clone(), key.to_string())),
                "{key} twice in «{context}»"
            );
        }
    }
    assert!(
        contexts >= 4 && seen.len() >= 15,
        "the tables read: {seen:?}"
    );
}

#[test]
fn behavior_keys_rules_03() {
    use winit::keyboard::KeyCode;
    let mut r = running();
    let take_away = |r: &mut Running| {
        r.click(r.link_middle(51));
        r.named(NamedKey::Delete);
        let asked = r.asked();
        r.send(Update::Done {
            request: request(&asked[0]),
            result: Ok(None),
        });
        r.send(Update::Remove(51));
    };
    // a Ukrainian layout: Ctrl and the key of «я» is Ctrl+Z, and undoes
    take_away(&mut r);
    r.key_at("я", KeyCode::KeyZ, true, false);
    let asked = r.asked();
    assert!(
        matches!(
            asked[..],
            [Command::Link {
                output_port: 12,
                input_port: 22,
                ..
            }]
        ),
        "{asked:?}"
    );
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(51)),
    });
    r.send(Update::Put(link_object(51, (10, 12), (20, 22))));
    // Ctrl and «й»: Ctrl+Q, quits
    assert!(r.key_at("й", KeyCode::KeyQ, true, false));
    // a French layout: Ctrl+Z is the key marked Z, where a US layout has W; the key where a
    // US layout has Z gives «w» there, and doesn't undo
    take_away(&mut r);
    r.key_at("w", KeyCode::KeyZ, true, false);
    assert!(r.asked().is_empty(), "Ctrl+W undoes nothing");
    r.key_at("z", KeyCode::KeyW, true, false);
    assert_eq!(r.asked().len(), 1, "Ctrl+Z undoes");
    // a Latin letter with a mark is the layout's own: on AZERTY the key where a US layout has 0
    // gives «à», so Ctrl and it is no Ctrl+0, and the zoom stays
    r.app.wheel(Wheel::Lines(1.0));
    let zoom = r.app.view().zoom;
    assert_ne!(zoom, 1.0);
    r.key_at("à", KeyCode::Digit0, true, false);
    assert_eq!(r.app.view().zoom, zoom, "Ctrl and «à»: not Ctrl+0");
    r.key_at("0", KeyCode::Digit0, true, false);
    assert_eq!(r.app.view().zoom, 1.0, "Ctrl+0: 100 %");
    // the find field open, a Ukrainian layout: «ф» typed, nothing arranged
    r.key_at("а", KeyCode::KeyF, true, false);
    assert_eq!(r.app.find_text(), Some(""), "Ctrl and «а»: Ctrl+F");
    let places = r.app.layout().unwrap().places.clone();
    r.key_at("ф", KeyCode::KeyA, false, false);
    assert_eq!(r.app.find_text(), Some("ф"));
    assert_eq!(r.app.layout().unwrap().places.len(), places.len());
    assert!(
        places.iter().all(|(id, p)| near_point([p.x, p.y], {
            let q = r.app.layout().unwrap().places[id];
            [q.x, q.y]
        })),
        "nothing arranged"
    );
}

#[test]
fn behavior_keys_rules_04() {
    use winit::keyboard::Key;
    let mut r = running();
    let char_key = |c: &str| Key::Character(c.into());
    // I held: the inspector on, not on and off
    let whole = r.app.graph_room();
    r.held(char_key("i"), false, 5);
    assert!(r.app.graph_room()[2] < whole[2], "the inspector on");
    r.key("i", false, false);
    // Delete held, a link selected: that link taken away, nothing more
    let taken_away = |r: &mut Running, link: u32| {
        r.click(r.link_middle(link));
        r.held(Key::Named(NamedKey::Delete), false, 5);
        let asked = r.asked();
        assert_eq!(asked.len(), 1, "{asked:?}");
        r.send(Update::Done {
            request: request(&asked[0]),
            result: Ok(None),
        });
        r.send(Update::Remove(link));
    };
    taken_away(&mut r, 51);
    taken_away(&mut r, 50);
    // Ctrl+Z held: one step undone of the two
    r.held(char_key("z"), true, 5);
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
        "{asked:?}"
    );
    // Ctrl+= held: zoomed in step by step, to zoom-max
    r.key("0", true, false);
    r.held(char_key("="), true, 3);
    let zoom = r.app.view().zoom;
    assert!(
        zoom > 1.197_f32.powi(3) && zoom < 1.197_f32.powi(5),
        "{zoom}"
    );
    r.held(char_key("="), true, 40);
    assert_eq!(r.app.view().zoom, ZOOM_MAX);
    // Backspace held in the find field: its letters taken away one by one
    r.key("f", true, false);
    for c in "teams".chars() {
        r.key(&c.to_string(), false, false);
    }
    r.held(Key::Named(NamedKey::Backspace), false, 2);
    assert_eq!(r.app.find_text(), Some("te"));
}

#[test]
fn behavior_keys_rules_02() {
    let mut r = running();
    // a change to links undone, so Ctrl+Shift+Z has one to do again
    r.click(r.link_middle(51));
    r.named(NamedKey::Delete);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(None),
    });
    r.send(Update::Remove(51));
    r.key("z", true, false);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(55)),
    });
    r.send(Update::Put(
        Dump::new()
            .link(55, (10, 12), (20, 22), "active")
            .0
            .remove(0),
    ));
    // the find field open: A and I are typed, not answered by the graph
    let window = r.app.graph_room();
    r.key("f", true, false);
    r.key("a", false, false);
    r.key("i", false, false);
    assert_eq!(r.app.find_text(), Some("ai"));
    assert_eq!(r.app.graph_room(), window, "the inspector not turned on");
    // Ctrl+Z: undoes typing in the field, not a link
    r.key("z", true, false);
    assert_eq!(r.app.find_text(), Some("a"));
    assert!(r.asked().is_empty(), "no link put back");
    // Ctrl+Shift+Z: nothing in the field, and never a link done again
    r.key("z", true, true);
    assert_eq!(r.app.find_text(), Some("a"));
    assert!(r.asked().is_empty(), "the link not taken away again");
    // Delete in the field: never a link
    r.named(NamedKey::Escape);
    r.click(r.link_middle(50));
    r.key("f", true, false);
    r.named(NamedKey::Delete);
    assert!(r.asked().is_empty(), "the link stays");
    assert_eq!(r.app.selection(), Some(Selection::Link(50)));
    // a key the field doesn't name goes to the graph: Ctrl+0
    r.app.pointer_moved([300.0, 300.0]);
    r.app.wheel(Wheel::Lines(2.0));
    r.key("0", true, false);
    assert_eq!(r.app.view().zoom, 1.0);

    // a link carried has the keyboard: Ctrl+= and I do nothing, Esc drops it, Ctrl+Q quits
    let mut r = running();
    let dot = r.dot(11);
    r.press_and_move(dot, [dot[0] + 40.0, dot[1] + 30.0]);
    assert!(r.app.carried().is_some());
    let (zoom, room) = (r.app.view().zoom, r.app.graph_room());
    r.key("=", true, false);
    r.key("i", false, false);
    assert_eq!(r.app.view().zoom, zoom, "not zoomed");
    assert_eq!(r.app.graph_room(), room, "the inspector not turned on");
    assert!(r.app.carried().is_some(), "still carried");
    assert!(r.key("q", true, false), "Ctrl+Q quits");
    r.named(NamedKey::Escape);
    assert_eq!(r.app.carried(), None, "Esc drops it");
}

#[test]
fn behavior_engine_find_03() {
    // Teams' two streams, far apart from the rest
    let d = graph()
        .client(7, json!({ "application.name": "Microsoft Teams" }))
        .node(
            60,
            json!({ "media.class": "Stream/Output/Audio", "client.id": 7 }),
        )
        .audio(61, 60, "output", "output_FL", "FL")
        .node(
            70,
            json!({ "media.class": "Stream/Input/Audio", "client.id": 7 }),
        )
        .audio(71, 70, "input", "input_FL", "FL");
    let mut r = Running::new(d);
    // zoomed in on the top left of the graph, under the toolbar, Teams out of sight
    r.app.pointer_moved([0.0, 30.0]);
    for _ in 0..20 {
        r.app.wheel(Wheel::Lines(1.0));
    }
    let in_sight = |r: &Running, node: u32| {
        let p = r.app.layout().unwrap().places[&node];
        let (a, b) = (
            r.in_window([p.x, p.y]),
            r.in_window([p.x + 230.0, p.y + p.height]),
        );
        let [x, y, w, h] = r.app.graph_room();
        a[0] >= x && a[1] >= y && b[0] <= x + w && b[1] <= y + h
    };
    assert!(!in_sight(&r, 60) && !in_sight(&r, 70), "Teams out of sight");
    r.key("f", true, false);
    for c in "teams".chars() {
        r.key(&c.to_string(), false, false);
    }
    assert_eq!(r.app.find_said().as_deref(), Some("2 found"));
    // Enter: the next match selected, the graph moved to show it
    r.named(NamedKey::Enter);
    assert_eq!(r.app.selection(), Some(Selection::Node(60)));
    assert!(in_sight(&r, 60), "moved to show it");
    assert_eq!(r.app.find_said().as_deref(), Some("1 of 2"));
    // a found node selected: dimmed as any selection is, the other match with the rest
    assert!(!r.app.focus().dimmed(60));
    assert!(r.app.focus().dimmed(70), "the other match dimmed");
    r.named(NamedKey::Enter);
    assert_eq!(r.app.selection(), Some(Selection::Node(70)));
    assert!(in_sight(&r, 70));
    assert_eq!(r.app.find_said().as_deref(), Some("2 of 2"));
    // round from the last to the first; Shift+Enter, the one before
    r.named(NamedKey::Enter);
    assert_eq!(r.app.selection(), Some(Selection::Node(60)));
    r.app.set_modifiers(winit::keyboard::ModifiersState::SHIFT);
    r.named(NamedKey::Enter);
    r.app
        .set_modifiers(winit::keyboard::ModifiersState::empty());
    assert_eq!(
        r.app.selection(),
        Some(Selection::Node(70)),
        "Shift+Enter: the one before"
    );
    // typing again drops the selection: what is found shows, both matches as they are
    r.named(NamedKey::Backspace);
    assert_eq!(r.app.selection(), None, "typing drops the selection");
    assert!(!r.app.focus().dimmed(60) && !r.app.focus().dimmed(70));
    // a letter typed, not only Backspace, drops it too
    r.named(NamedKey::Enter);
    assert!(r.app.selection().is_some());
    r.key("s", false, false);
    assert_eq!(
        r.app.selection(),
        None,
        "a letter typed drops the selection"
    );
    assert_eq!(r.app.find_said().as_deref(), Some("2 found"));
    // the second match goes: the field says what is left, never «2 of 1»
    r.send(Update::Remove(71));
    r.send(Update::Remove(70));
    assert_eq!(r.app.find_said().as_deref(), Some("1 found"));
    // Esc: the field closed, the node Enter selected still selected
    r.named(NamedKey::Enter);
    assert_eq!(r.app.selection(), Some(Selection::Node(60)));
    r.named(NamedKey::Escape);
    assert_eq!(r.app.find_text(), None);
    assert_eq!(r.app.selection(), Some(Selection::Node(60)));

    // the order, as text is read: two level, left then right, then the lower one, whatever their
    // ids; Shift+Enter from the first, the lower one, the last
    let d = Dump::new()
        .node(
            10,
            json!({ "media.class": "Audio/Source", "node.description": "Match lone" }),
        )
        .audio(11, 10, "output", "capture_MONO", "MONO")
        .node(
            20,
            json!({ "media.class": "Audio/Sink", "node.description": "Match sink" }),
        )
        .audio(21, 20, "input", "playback_FL", "FL")
        .node(
            30,
            json!({ "media.class": "Stream/Output/Audio", "node.description": "Match player" }),
        )
        .audio(31, 30, "output", "output_FL", "FL")
        .link(40, (30, 31), (20, 21), "active");
    let mut r = Running::new(d);
    let places = r.app.layout().unwrap().places.clone();
    let (player, sink, lone) = (places[&30], places[&20], places[&10]);
    assert!(
        player.y == sink.y && player.x < sink.x,
        "the chain's two level, the player left"
    );
    assert!(lone.y > sink.y, "the lone one lower");
    r.key("f", true, false);
    for c in "match".chars() {
        r.key(&c.to_string(), false, false);
    }
    let mut went = Vec::new();
    for _ in 0..3 {
        r.named(NamedKey::Enter);
        went.push(r.app.selection());
    }
    let node = |n| Some(Selection::Node(n));
    assert_eq!(
        went,
        [node(30), node(20), node(10)],
        "left, right, then lower"
    );
    r.named(NamedKey::Enter);
    r.app.set_modifiers(winit::keyboard::ModifiersState::SHIFT);
    r.named(NamedKey::Enter);
    r.app
        .set_modifiers(winit::keyboard::ModifiersState::empty());
    assert_eq!(
        r.app.selection(),
        node(10),
        "Shift+Enter from the first: the last"
    );
}

#[test]
fn behavior_engine_link_05() {
    let mut r = running();
    // a link of Patchcord's own: seen, and selected
    r.click(r.link_middle(52));
    assert_eq!(r.app.selection(), Some(Selection::Link(52)));
    // its ends don't move: its meter's end carries nothing, its other end only a new link
    let meter = r.dot(41);
    r.press_and_move(meter, [meter[0] - 60.0, meter[1]]);
    assert_eq!(r.app.carried(), None, "the meter's end doesn't move");
    r.app.release();
    r.click(r.link_middle(52));
    let firefox = r.dot(11);
    r.press_and_move(firefox, [firefox[0] + 60.0, firefox[1] + 40.0]);
    assert_eq!(
        r.app.carried().map(|c| c.moving),
        Some(None),
        "a new link, not its end"
    );
    r.named(NamedKey::Escape);
    r.app.release();
    // nor taken away
    r.click(r.link_middle(52));
    r.named(NamedKey::Delete);
    assert!(r.asked().is_empty());
    // a new link dragged onto the meter's input: it doesn't take it
    let firefox_fr = r.dot(12);
    r.drag(firefox_fr, meter);
    assert!(r.asked().is_empty(), "nothing made to Patchcord's own");
}

#[test]
fn behavior_engine_find_04() {
    use patchcord::ui::toolbar::Button;
    let mut r = running();
    r.draw();
    let typed = |r: &mut Running| {
        r.key("f", true, false);
        for c in "firefox".chars() {
            r.key(&c.to_string(), false, false);
        }
        r.draw();
    };
    // Ctrl+F while open: nothing, what is typed stays
    typed(&mut r);
    r.key("f", true, false);
    assert_eq!(r.app.find_text(), Some("firefox"));
    // a click on +: zoomed in, the field open, the keyboard in it
    let zoom = r.app.view().zoom;
    let [x, y, w, h] = r.app.toolbar().button(Button::ZoomIn).expect("drawn");
    r.click([x + w / 2.0, y + h / 2.0]);
    assert!(r.app.view().zoom > zoom, "zoomed in");
    assert_eq!(r.app.find_text(), Some("firefox"), "the field open");
    r.key("x", false, false);
    assert_eq!(r.app.find_text(), Some("firefoxx"), "the keyboard in it");
    r.named(NamedKey::Escape);
    // a click on an empty place of the graph: the field closes, nothing selected
    typed(&mut r);
    let [x, y, w, h] = r.app.graph_room();
    r.click([x + w - 4.0, y + h - 4.0]);
    assert_eq!(r.app.find_text(), None, "closed by a click elsewhere");
    assert_eq!(r.app.selection(), None);
    // Enter, then Esc: the field closed, Firefox selected
    typed(&mut r);
    r.named(NamedKey::Enter);
    r.named(NamedKey::Escape);
    assert_eq!(r.app.find_text(), None);
    assert_eq!(r.app.selection(), Some(Selection::Node(10)));
}

#[test]
fn behavior_engine_toolbar_01() {
    use patchcord::ui::toolbar::Button;
    let mut r = running();
    r.draw();
    let at = |r: &Running, b: Button| {
        let [x, y, w, h] = r.app.toolbar().button(b).expect("drawn");
        [x + w / 2.0, y + h / 2.0]
    };
    let press = |r: &mut Running, b: Button| {
        let p = at(r, b);
        r.click(p);
        r.draw();
    };
    // the view shown, and undo and redo with nothing to do: nothing
    let (view, window) = (r.app.view(), r.app.graph_room());
    // the graph moved up, a block under the strip: a click there never reaches it
    let p = r.app.layout().unwrap().places[&20];
    let block = r.in_window([p.x + 20.0, p.y + 20.0]);
    r.app.pointer_moved([640.0, 400.0]);
    r.app.wheel(Wheel::Pixels([0.0, 12.0 - block[1]]));
    let block = r.in_window([p.x + 20.0, p.y + 20.0]);
    assert!(near(block[1], 12.0), "{block:?}");
    r.click(block);
    assert_eq!(r.app.selection(), None, "nothing pressed under the strip");
    // fitted again, as it was
    r.key("f", false, false);
    assert_eq!(r.app.view(), view);
    r.click([20.0, 12.0]);
    assert_eq!(r.app.selection(), None);
    press(&mut r, Button::Undo);
    press(&mut r, Button::Redo);
    assert!(r.asked().is_empty());
    assert_eq!((r.app.view(), r.app.graph_room()), (view, window));
    // −, + and 1:1: as Ctrl+-, Ctrl+= and Ctrl+0
    press(&mut r, Button::ZoomIn);
    let by_click = r.app.view();
    r.key("-", true, false);
    r.key("=", true, false);
    assert_eq!(r.app.view(), by_click, "+ as Ctrl+=");
    press(&mut r, Button::ZoomOut);
    let by_click = r.app.view();
    r.key("=", true, false);
    r.key("-", true, false);
    assert_eq!(r.app.view(), by_click, "− as Ctrl+-");
    // arrange: as A, the graph laid out afresh once it changed
    for p in [60u32, 70, 80] {
        let d = Dump::new()
            .node(p, json!({ "media.class": "Stream/Output/Audio", "node.name": format!("program {p}") }))
            .audio(p + 1, p, "output", "output_FL", "FL")
            .link(p + 2, (p, p + 1), (30, 31), "active");
        for object in d.0 {
            r.send(Update::Put(object));
        }
    }
    let afresh = Layout::afresh(r.app.graph());
    let same = |r: &Running| {
        r.app.layout().unwrap().places.iter().all(|(id, p)| {
            let q = afresh.places[id];
            near_point([p.x, p.y], [q.x, q.y])
        })
    };
    assert!(!same(&r), "kept as it stood while the graph changed");
    r.draw();
    press(&mut r, Button::Arrange);
    assert!(same(&r), "laid out afresh");
    press(&mut r, Button::ActualSize);
    assert_eq!(r.app.view().zoom, 1.0);
    // fit: as F
    press(&mut r, Button::Fit);
    let by_click = r.app.view();
    r.key("0", true, false);
    r.key("f", false, false);
    assert_eq!(r.app.view(), by_click, "fit as F");
    // the panels: as I and U
    press(&mut r, Button::Inspector);
    assert!(r.app.graph_room()[2] < window[2], "the inspector on");
    press(&mut r, Button::UnderTheHood);
    assert!(r.app.graph_room()[3] < window[3], "Under the hood on");
    press(&mut r, Button::Inspector);
    press(&mut r, Button::UnderTheHood);
    assert_eq!(r.app.graph_room(), window);
    // undo and redo: as Ctrl+Z and Ctrl+Shift+Z
    r.click(r.link_middle(51));
    r.named(NamedKey::Delete);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(None),
    });
    r.send(Update::Remove(51));
    r.draw();
    press(&mut r, Button::Undo);
    let asked = r.asked();
    assert!(
        matches!(
            asked.as_slice(),
            [Command::Link {
                output_port: 12,
                input_port: 22,
                ..
            }]
        ),
        "{asked:?}"
    );
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(53)),
    });
    r.send(Update::Put(link_object(53, (10, 12), (20, 22))));
    r.draw();
    press(&mut r, Button::Redo);
    assert_eq!(r.asked().len(), 1, "taken away again");
    // the find field: a click opens it, as Ctrl+F; open, a click on another button leaves it as
    // it is, the keyboard in it
    press(&mut r, Button::Find);
    assert_eq!(r.app.find_text(), Some(""));
    r.key("h", false, false);
    let inspector = at(&r, Button::Inspector);
    r.click(inspector);
    assert_eq!(r.app.find_text(), Some("h"));
    assert!(r.app.graph_room()[2] < window[2]);
    r.key("d", false, false);
    assert_eq!(
        r.app.find_text(),
        Some("hd"),
        "the keyboard still in the field"
    );
    // a click on it, open: the keyboard stays in it
    let field = [r.app.toolbar().find_at[0] + 30.0, 12.0];
    r.click(field);
    r.key("m", false, false);
    assert_eq!(r.app.find_text(), Some("hdm"));
}
