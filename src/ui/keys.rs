//! Engine's keys on the graph, as spec/behavior/keys.md gives them («Engine / the graph»), in one
//! table: a key pressed is found in it, and the toolbar's tooltips name a key from it, so the two
//! never say different things (UI-ENGINE-TOOLBAR-03).

use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};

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
    /// I, U, D (BEHAVIOR-ENGINE-INSPECT-01, UTH-01, DEVICES-01).
    Inspector,
    UnderTheHood,
    Devices,
}

/// The key itself: a named one, or a character (any of these, whatever its case).
enum Pressed {
    Named(NamedKey),
    Characters(&'static [&'static str]),
}

struct Binding {
    action: Action,
    /// The key as keys.md writes it, for a tooltip.
    written: &'static str,
    pressed: Pressed,
    ctrl: bool,
    /// None: Shift doesn't count.
    shift: Option<bool>,
}

const fn character(
    action: Action,
    written: &'static str,
    keys: &'static [&'static str],
    ctrl: bool,
    shift: Option<bool>,
) -> Binding {
    Binding {
        action,
        written,
        pressed: Pressed::Characters(keys),
        ctrl,
        shift,
    }
}

/// A named key, Ctrl and Shift not counting.
const fn named(action: Action, written: &'static str, key: NamedKey) -> Binding {
    Binding {
        action,
        written,
        pressed: Pressed::Named(key),
        ctrl: false,
        shift: None,
    }
}

/// spec/behavior/keys.md, «Engine / the graph».
const GRAPH: &[Binding] = &[
    named(Action::ClearSelection, "Esc", NamedKey::Escape),
    named(Action::Delete, "Delete", NamedKey::Delete),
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
    character(Action::Devices, "D", &["d"], false, None),
];

/// The key as it is answered (BEHAVIOR-KEYS-RULES-03): the character the layout gives it, if a
/// Latin one; else the character that key has on a US layout, so Ctrl and the key of «я» in a
/// Ukrainian layout is Ctrl+Z. What it types is left as the layout gives it.
pub fn in_any_layout(key: &Key, physical: PhysicalKey) -> Key {
    let Key::Character(c) = key else {
        return key.clone();
    };
    if c.chars().all(is_latin) {
        return key.clone();
    }
    match physical {
        PhysicalKey::Code(code) => {
            us_character(code).map_or(key.clone(), |us| Key::Character(us.into()))
        }
        PhysicalKey::Unidentified(_) => key.clone(),
    }
}

/// A Latin character: ASCII, or a Latin letter with a mark (Latin-1 Supplement and Latin
/// Extended-A and B).
fn is_latin(c: char) -> bool {
    c.is_ascii() || ('\u{00C0}'..='\u{024F}').contains(&c)
}

/// The character a key has on a US layout, unshifted.
fn us_character(code: KeyCode) -> Option<&'static str> {
    use KeyCode::*;
    Some(match code {
        KeyA => "a",
        KeyB => "b",
        KeyC => "c",
        KeyD => "d",
        KeyE => "e",
        KeyF => "f",
        KeyG => "g",
        KeyH => "h",
        KeyI => "i",
        KeyJ => "j",
        KeyK => "k",
        KeyL => "l",
        KeyM => "m",
        KeyN => "n",
        KeyO => "o",
        KeyP => "p",
        KeyQ => "q",
        KeyR => "r",
        KeyS => "s",
        KeyT => "t",
        KeyU => "u",
        KeyV => "v",
        KeyW => "w",
        KeyX => "x",
        KeyY => "y",
        KeyZ => "z",
        Digit0 => "0",
        Digit1 => "1",
        Digit2 => "2",
        Digit3 => "3",
        Digit4 => "4",
        Digit5 => "5",
        Digit6 => "6",
        Digit7 => "7",
        Digit8 => "8",
        Digit9 => "9",
        Minus => "-",
        Equal => "=",
        BracketLeft => "[",
        BracketRight => "]",
        Backslash => "\\",
        Semicolon => ";",
        Quote => "'",
        Backquote => "`",
        Comma => ",",
        Period => ".",
        Slash => "/",
        _ => return None,
    })
}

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
        .map_or("", |b| b.written)
}
