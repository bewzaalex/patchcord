//! The panels together (spec/behavior/engine.md, «The panels together»).

mod common;

use common::{Dump, Running, WINDOW};
use patchcord::config::{Settings, State};
use patchcord::tokens::{SMALL_HEIGHT, SMALL_WIDTH};

/// A window narrower than `small-width`, one lower than `small-height`, and one just as large.
const SMALL: [f32; 2] = [699.0, 800.0];
const LOW: [f32; 2] = [1280.0, 449.0];
const LARGE: [f32; 2] = [700.0, 450.0];

const ALL: [bool; 3] = [true; 3];
const NONE: [bool; 3] = [false; 3];
const INSPECTOR: [bool; 3] = [true, false, false];
const DEVICES: [bool; 3] = [false, false, true];

fn all_on() -> Running {
    let mut r = Running::new(Dump::new());
    for key in ["i", "u", "d"] {
        r.key(key, false, false);
    }
    assert_eq!(r.app.panels(), ALL);
    r
}

#[test]
fn behavior_engine_panels_01() {
    assert_eq!(
        [SMALL_WIDTH, SMALL_HEIGHT],
        LARGE,
        "`small-width`, `small-height`"
    );

    // all three on, made small (narrow, then low): all off; large again: all three on, each as
    // wide or high as it was
    for small in [SMALL, LOW] {
        let mut r = all_on();
        let room = r.app.graph_room();
        r.draw_in(small);
        assert_eq!(r.app.panels(), NONE, "{small:?}");
        r.draw_in(WINDOW);
        assert_eq!(r.app.panels(), ALL, "{small:?}");
        assert_eq!(r.app.graph_room(), room, "as they were");
    }
    // exactly `small-width` × `small-height` is not small
    let mut r = all_on();
    r.draw_in(LARGE);
    assert_eq!(r.app.panels(), ALL, "not small");

    // made small, D: Devices alone; I then: the inspector alone; made large: the inspector alone
    let mut r = all_on();
    r.draw_in(SMALL);
    r.key("d", false, false);
    assert_eq!(r.app.panels(), DEVICES);
    r.key("i", false, false);
    assert_eq!(r.app.panels(), INSPECTOR, "a radio button: Devices off");
    r.draw_in(WINDOW);
    assert_eq!(r.app.panels(), INSPECTOR, "one was pressed: as it is");

    // made small, D, D again: none; made large: none
    let mut r = all_on();
    r.draw_in(SMALL);
    r.key("d", false, false);
    r.key("d", false, false);
    assert_eq!(r.app.panels(), NONE);
    r.draw_in(WINDOW);
    assert_eq!(r.app.panels(), NONE);

    // small and large again many times, nothing pressed: each time as they were; small and
    // smaller still is one small window
    let mut r = all_on();
    for _ in 0..3 {
        r.draw_in(SMALL);
        r.draw_in([500.0, 300.0]);
        assert_eq!(r.app.panels(), NONE);
        r.draw_in(WINDOW);
        assert_eq!(r.app.panels(), ALL);
    }

    // quitting small, nothing pressed: what comes back is kept; once one was pressed, what is on
    let mut r = all_on();
    r.draw_in(SMALL);
    let kept = r.app.kept_state();
    assert!(kept.inspector.on && kept.under_the_hood.on && kept.devices);
    r.key("u", false, false);
    let kept = r.app.kept_state();
    assert!(!kept.inspector.on && kept.under_the_hood.on && !kept.devices);

    // started in a small window, the three kept on: as one made small, all off; then large,
    // all three on
    let mut state = State::default();
    state.inspector.on = true;
    state.under_the_hood.on = true;
    state.devices = true;
    let (_updates, receiver) = std::sync::mpsc::channel();
    let mut app = patchcord::ui::App::new(
        receiver,
        Box::new(|_| true),
        &Settings::default(),
        state,
        None,
        Vec::new(),
    );
    app.resized(SMALL, 1.0);
    assert_eq!(app.panels(), NONE, "started small");
    assert!(app.kept_state().devices, "the next start has them on");
    app.resized(WINDOW, 1.0);
    assert_eq!(app.panels(), ALL);
}
