//! Patchcord's window on the desktop (spec/integration/desktop.md «WINDOW»).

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
