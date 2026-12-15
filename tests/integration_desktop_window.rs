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

    // as closing the window does: its state written, the inspector on as it was left
    let dir = std::env::temp_dir().join(format!("patchcord-window-02-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let paths = patchcord::config::Paths {
        settings: dir.join("config.toml"),
        state: dir.join("state.toml"),
    };
    let state = paths.state.clone();
    let mut r = common::Running::keeping(common::Dump::new(), paths);
    r.key("i", false, false);
    assert!(r.key("q", true, false));
    // the window, told to quit, closes, and Patchcord quits as it does
    r.app.quit();
    let read = patchcord::config::read_state(&state);
    assert!(read.values.inspector.on, "the inspector on, as left");
    assert!(!read.values.under_the_hood.on);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn integration_desktop_window_01() {
    // an X11 session: no Wayland display, an X one
    let run = std::process::Command::new(env!("CARGO_BIN_EXE_patchcord"))
        .env_remove("WAYLAND_DISPLAY")
        .env("DISPLAY", ":0")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&run.stderr);
    assert_eq!(
        run.status.code(),
        Some(1),
        "it doesn't start, exits with 1: {said}"
    );
    assert!(said.contains("needs Wayland"), "and says why: {said}");

    // a Wayland display named that can't be reached: said, exit 1, no panic
    let runtime = std::env::temp_dir().join(format!("patchcord-window-{}", std::process::id()));
    std::fs::create_dir_all(&runtime).unwrap();
    let run = std::process::Command::new(env!("CARGO_BIN_EXE_patchcord"))
        .env("WAYLAND_DISPLAY", "no-such-display")
        .env("XDG_RUNTIME_DIR", &runtime)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&runtime);
    let said = String::from_utf8_lossy(&run.stderr);
    assert_eq!(run.status.code(), Some(1), "exits with 1: {said}");
    assert!(said.contains("can't start"), "says what failed: {said}");
    assert!(!said.contains("panicked"), "no panic: {said}");
}

#[test]
fn integration_desktop_window_03() {
    use patchcord::tokens::{WINDOW_LEAST_HEIGHT, WINDOW_SIZE};
    use winit::dpi::{LogicalSize, Size};
    // it opens window-size big
    let opens = patchcord::ui::window_attributes();
    assert_eq!(
        opens.inner_size,
        Some(Size::Logical(LogicalSize::new(
            WINDOW_SIZE[0] as f64,
            WINDOW_SIZE[1] as f64
        )))
    );
    // no lower than window-least-height, no narrower than the toolbar at its narrowest
    let mut r = common::Running::new(common::Dump::new());
    r.draw();
    let [w, h] = r.app.least_size();
    assert_eq!(h, WINDOW_LEAST_HEIGHT);
    assert_eq!(w, r.app.toolbar().least_width);
}
