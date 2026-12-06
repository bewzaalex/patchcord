//! Patchcord's window on the desktop (spec/integration/desktop.md «WINDOW»).

mod common;

use patchcord::ui::quits;
use winit::keyboard::{Key, ModifiersState};

#[test]
fn integration_desktop_window_02() {
    let key = |c: &str| Key::Character(c.into());
    assert!(quits(&key("q"), ModifiersState::CONTROL), "Ctrl+Q");
    assert!(
        quits(&key("Q"), ModifiersState::CONTROL | ModifiersState::SHIFT),
        "with Shift too"
    );
    assert!(
        !quits(&key("q"), ModifiersState::empty()),
        "Q alone types or does nothing"
    );
    assert!(!quits(&key("w"), ModifiersState::CONTROL));

    // wherever the keyboard is: a link carried (nothing made), the find field open
    let mut r = common::Running::new(
        common::Dump::new()
            .node(
                10,
                serde_json::json!({ "media.class": "Stream/Output/Audio" }),
            )
            .audio(11, 10, "output", "output_FL", "FL")
            .node(
                20,
                serde_json::json!({ "device.id": 1, "media.class": "Audio/Sink" }),
            )
            .audio(21, 20, "input", "playback_FL", "FL"),
    );
    let (from, to) = (r.dot(11), r.dot(21));
    r.press_and_move(from, to);
    assert!(r.app.carried().is_some());
    assert!(r.key("q", true, false), "quits with a link carried");
    assert!(r.asked().is_empty(), "nothing made");
    let mut r = common::Running::new(common::Dump::new());
    r.key("f", true, false);
    assert!(r.key("q", true, false), "quits with the find field open");
}

#[test]
fn integration_desktop_window_01() {
    // an X11 session: no Wayland display, an X one
    let run = std::process::Command::new(env!("CARGO_BIN_EXE_patchcord"))
        .env_remove("WAYLAND_DISPLAY")
        .env("DISPLAY", ":0")
        .output()
        .unwrap();
    assert!(!run.status.success(), "it doesn't start");
    let said = String::from_utf8_lossy(&run.stderr);
    assert!(said.contains("needs Wayland"), "and says why: {said}");
}
