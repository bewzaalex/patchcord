//! The find field (BEHAVIOR-ENGINE-FIND-01..03): what is typed, what it matches, which match is
//! selected, and how the field looks in the toolbar (design/ui/engine/find.png, toolbar.png «5»).

use crate::render::picture::{Face, Label, Look, Picture, circle, closed, inside};
use crate::tokens::Colour;
use crate::tokens::{FIND_MAX, FIND_MIN, SELECTED, TEXT, TEXT_DIM};

/// `field-height`, as a field to choose from in Devices.
const HEIGHT: f32 = crate::tokens::FIELD_HEIGHT;
/// Room round the magnifier and at the field's ends.
const PAD: f32 = 6.0;
/// The magnifier's box, `toolbar-icon`, as the toolbar's; what is typed starts `AFTER_ICON` past
/// it, and what is found stands `BEFORE_SAID` past the text's room.
const ICON: f32 = crate::tokens::TOOLBAR_ICON;
const AFTER_ICON: f32 = 6.0;
const TEXT_X: f32 = PAD + ICON + AFTER_ICON;
const BEFORE_SAID: f32 = 14.0;
/// `size-field`, as a field's words in Devices.
pub(super) const TEXT_SIZE: f32 = crate::tokens::SIZE_FIELD;
const SAID_SIZE: f32 = crate::tokens::SIZE_DETAIL;
/// The field's ground (`field-ground`, spec/tokens.md).
const GROUND: Colour = crate::tokens::FIELD_GROUND;

/// How the find field lays out, as it is now (BEHAVIOR-ENGINE-FIND-01).
struct Laid {
    shown: String,
    text_w: f32,
    said: String,
    said_w: f32,
    width: f32,
}

#[derive(Default)]
pub struct Find {
    pub text: String,
    /// What an input method is composing, not yet typed.
    pub preedit: String,
    /// What was typed before each change, for Ctrl+Z in the field (BEHAVIOR-KEYS-RULES-02).
    history: Vec<String>,
    /// The nodes that match, in order.
    pub matches: Vec<u32>,
    /// Which of them Enter has selected.
    pub at: Option<usize>,
    /// Where the field was drawn last: a press there is the field's, not the graph's.
    drawn: Option<[f32; 4]>,
}

impl Find {
    /// Whether a point of the window is on the field, as last drawn.
    pub fn over(&self, p: [f32; 2]) -> bool {
        self.drawn.is_some_and(|r| inside(p, r))
    }

    pub fn type_text(&mut self, s: &str) {
        self.history.push(self.text.clone());
        self.text.push_str(s);
        self.at = None;
    }

    pub fn backspace(&mut self) {
        if !self.text.is_empty() {
            self.history.push(self.text.clone());
            self.text.pop();
            self.at = None;
        }
    }

    pub fn undo(&mut self) {
        if let Some(before) = self.history.pop() {
            self.text = before;
            self.at = None;
        }
    }

    /// The next match, or the one before; round from the last to the first (BEHAVIOR-ENGINE-FIND-03).
    pub fn step(&mut self, back: bool) -> Option<u32> {
        let n = self.matches.len();
        if n == 0 {
            return None;
        }
        let at = match (self.at, back) {
            (None, false) => 0,
            (None, true) => n - 1,
            (Some(i), false) => (i + 1) % n,
            (Some(i), true) => (i + n - 1) % n,
        };
        self.at = Some(at);
        Some(self.matches[at])
    }

    /// What the field says of what it found: «2 found», «none», «1 of 2».
    pub fn said(&self) -> String {
        match (self.at, self.matches.len()) {
            (_, 0) if self.text.is_empty() => String::new(),
            (_, 0) => "none".into(),
            (Some(i), n) => format!("{} of {n}", i + 1),
            (None, n) => format!("{n} found"),
        }
    }

    /// How the field lays out, no wider than `widest`: what is shown of what is typed, cut at
    /// its start when it doesn't fit so its end stays in sight; what is found; their widths; and
    /// the field's, between `find-min` and `widest`.
    fn laid(&self, measure: &mut dyn FnMut(&str, Face, f32) -> f32, widest: f32) -> Laid {
        let said = self.said();
        let said_w = measure(&said, Face::Mono, SAID_SIZE);
        let room = widest - TEXT_X - said_w - BEFORE_SAID - PAD;
        let mut shown = format!("{}{}", self.text, self.preedit);
        while !shown.is_empty() && measure(&shown, Face::Sans, TEXT_SIZE) > room {
            let rest: String = shown.trim_start_matches('…').chars().skip(1).collect();
            shown = format!("…{rest}");
            if rest.is_empty() {
                break;
            }
        }
        let text_w = measure(&shown, Face::Sans, TEXT_SIZE);
        let width = (TEXT_X + text_w + BEFORE_SAID + said_w + PAD).clamp(FIND_MIN, widest);
        Laid {
            shown,
            text_w,
            said,
            said_w,
            width,
        }
    }

    /// How wide the field would be, room left aside, for the toolbar to find its room
    /// (UI-ENGINE-TOOLBAR-04).
    pub fn width(&self, measure: &mut dyn FnMut(&str, Face, f32) -> f32) -> f32 {
        self.laid(measure, FIND_MAX).width
    }

    /// The field drawn into the window's picture with its top left at `at`, in the toolbar, no
    /// wider than `room` the toolbar leaves it nor narrower than `find-min`
    /// (BEHAVIOR-ENGINE-FIND-01, UI-ENGINE-TOOLBAR-04): a magnifier, what is typed, a caret, what
    /// is found. `measure` says how wide a text is in a face at a size.
    pub fn draw(
        &mut self,
        pic: &mut Picture,
        measure: &mut dyn FnMut(&str, Face, f32) -> f32,
        at: [f32; 2],
        room: f32,
    ) {
        let Laid {
            shown,
            text_w,
            said,
            said_w,
            width,
        } = self.laid(measure, room.clamp(FIND_MIN, FIND_MAX));
        let [x, y] = at;
        self.drawn = Some([x, y, width, HEIGHT]);

        let ground = pic.plain(Look::solid(GROUND));
        let edge = pic.plain(Look::solid(SELECTED));
        pic.rounded_box(
            [x, y, width, HEIGHT],
            5.0,
            ground,
            edge,
            crate::tokens::FIND_EDGE,
        );
        // the magnifier: a ring and a handle, as the toolbar's icons are drawn
        let s = ICON / 16.0;
        let dim = pic.plain(Look::solid(TEXT_DIM));
        let (mx, my) = (x + PAD, y + 3.0);
        pic.line(
            &closed(circle([mx + 7.0 * s, my + 7.0 * s], 4.6 * s)),
            1.3,
            dim,
        );
        pic.line(
            &[
                [mx + 10.5 * s, my + 10.5 * s],
                [mx + 14.0 * s, my + 14.0 * s],
            ],
            1.3,
            dim,
        );
        pic.labels.push(Label::new(
            &shown,
            Face::Sans,
            TEXT_SIZE,
            TEXT,
            [x + TEXT_X, y + 14.5],
            width - TEXT_X,
        ));
        let caret = pic.plain(Look::solid(TEXT));
        let cx = x + TEXT_X + text_w + 2.0;
        pic.line(&[[cx, y + 4.0], [cx, y + HEIGHT - 4.0]], 1.2, caret);
        pic.labels.push(Label::new(
            &said,
            Face::Mono,
            SAID_SIZE,
            TEXT,
            [x + width - PAD - said_w, y + 14.0],
            said_w + 1.0,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::Find;

    /// Enter's next match, Shift+Enter's the one before, round; what the field says of them
    /// (BEHAVIOR-ENGINE-FIND-03, whose test drives Patchcord itself).
    #[test]
    fn steps_round() {
        let mut f = Find {
            text: "teams".into(),
            matches: vec![20, 30],
            ..Find::default()
        };
        assert_eq!(f.said(), "2 found");
        assert_eq!(f.step(false), Some(20));
        assert_eq!(f.said(), "1 of 2");
        assert_eq!(f.step(false), Some(30));
        assert_eq!(f.step(false), Some(20), "round from the last to the first");
        assert_eq!(f.step(true), Some(30), "Shift+Enter: the one before");
        let none = Find {
            text: "x".into(),
            ..Find::default()
        };
        assert_eq!(none.said(), "none");
    }

    /// Ctrl+Z in the field undoes typing (BEHAVIOR-KEYS-RULES-02).
    #[test]
    fn behavior_keys_rules_02_undo_in_the_field() {
        let mut f = Find::default();
        f.type_text("a");
        f.type_text("b");
        f.undo();
        assert_eq!(f.text, "a");
    }
}
