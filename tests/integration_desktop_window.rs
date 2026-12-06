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
