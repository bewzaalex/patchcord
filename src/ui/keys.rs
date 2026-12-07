//! Engine's keys on the graph, as spec/behavior/keys.md gives them («Engine / the graph»), in one
//! table: a key pressed is found in it, and the toolbar's tooltips name a key from it, so the two
//! never say different things (UI-ENGINE-TOOLBAR-03).

use winit::keyboard::{Key, NamedKey};

/// What a key on the graph, or a button of the toolbar, does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Esc: the selection cleared (BEHAVIOR-ENGINE-SELECT-02).
    ClearSelection,
    /// Delete: the selected link taken away (BEHAVIOR-ENGINE-UNLINK-01).
    Delete,
    /// Ctrl+Z, Ctrl+Shift+Z (BEHAVIOR-ENGINE-UNDO-01).
    Undo,
    Redo,
    /// A (BEHAVIOR-ENGINE-RELAYOUT-01).
    Arrange,
    /// F, Ctrl+0, Ctrl+= and Ctrl+- (BEHAVIOR-ENGINE-NAV-01, 03).
    Fit,
    ActualSize,
    ZoomIn,
    ZoomOut,
    /// Ctrl+F (BEHAVIOR-ENGINE-FIND-01).
    Find,
    /// I, U (BEHAVIOR-ENGINE-INSPECT-01, UTH-01).
    Inspector,
    UnderTheHood,
}

/// The key itself: a named one, or a character (any of these, whatever its case).
enum Pressed {
    Named(NamedKey),
    Characters(&'static [&'static str]),
}

struct Binding {
    action: Action,
    /// The key as keys.md writes it, for a tooltip.
    said: &'static str,
    pressed: Pressed,
    ctrl: bool,
    /// None: Shift doesn't count.
    shift: Option<bool>,
}

const fn character(
    action: Action,
    said: &'static str,
    keys: &'static [&'static str],
    ctrl: bool,
    shift: Option<bool>,
) -> Binding {
    Binding {
        action,
        said,
        pressed: Pressed::Characters(keys),
        ctrl,
        shift,
    }
}

/// spec/behavior/keys.md, «Engine / the graph».
const GRAPH: &[Binding] = &[
    Binding {
        action: Action::ClearSelection,
        said: "Esc",
        pressed: Pressed::Named(NamedKey::Escape),
        ctrl: false,
        shift: None,
    },
    Binding {
        action: Action::Delete,
        said: "Delete",
        pressed: Pressed::Named(NamedKey::Delete),
        ctrl: false,
        shift: None,
    },
    character(Action::Undo, "Ctrl+Z", &["z"], true, Some(false)),
    character(Action::Redo, "Ctrl+Shift+Z", &["z"], true, Some(true)),
    character(Action::Arrange, "A", &["a"], false, None),
    character(Action::Fit, "F", &["f"], false, None),
    character(Action::ActualSize, "Ctrl+0", &["0"], true, None),
    // «+» too: on most layouts «=» is «+» without Shift
    character(Action::ZoomIn, "Ctrl+=", &["=", "+"], true, None),
    character(Action::ZoomOut, "Ctrl+-", &["-"], true, None),
    character(Action::Find, "Ctrl+F", &["f"], true, None),
    character(Action::Inspector, "I", &["i"], false, None),
    character(Action::UnderTheHood, "U", &["u"], false, None),
];

/// What a key pressed on the graph does, if anything.
pub fn action(key: &Key, ctrl: bool, shift: bool) -> Option<Action> {
    GRAPH
        .iter()
        .find(|b| {
            let pressed = match (&b.pressed, key) {
                (Pressed::Named(n), Key::Named(k)) => n == k,
                (Pressed::Characters(cs), Key::Character(c)) => {
                    cs.iter().any(|k| c.eq_ignore_ascii_case(k))
                }
                _ => false,
            };
            pressed && b.ctrl == ctrl && b.shift.is_none_or(|s| s == shift)
        })
        .map(|b| b.action)
}

/// The key of an action, as keys.md writes it.
pub fn key_of(action: Action) -> &'static str {
    GRAPH
        .iter()
        .find(|b| b.action == action)
        .map_or("", |b| b.said)
}
