//! The find field (BEHAVIOR-ENGINE-FIND-01..03): what is typed, what it matches, which match is
//! selected, and how the field looks over the graph's top left (design/ui/engine/find.png).

use crate::render::picture::{Face, Look, Picture, circle, closed, rounded_rect};
use crate::tokens::Colour;
use crate::tokens::{FIND_MAX, FIND_MIN, SELECTED, TEXT, TEXT_DIM};

/// Where the field stands in the window, while Engine has no toolbar.
const AT: [f32; 2] = [16.0, 16.0];
const HEIGHT: f32 = 30.0;
/// The magnifier's box.
const ICON: f32 = 11.0;
/// The field's ground (`field-ground`, spec/tokens.md).
const GROUND: Colour = crate::tokens::FIELD_GROUND;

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
        self.drawn
            .is_some_and(|[x, y, w, h]| p[0] >= x && p[0] <= x + w && p[1] >= y && p[1] <= y + h)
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

    /// The field drawn into the window's picture: a magnifier, what is typed (cut at its start
    /// when it doesn't fit, so its end stays in sight), a caret, what is found. `measure` says
    /// how wide a text is in a face at a size.
    pub fn draw(&mut self, pic: &mut Picture, measure: &mut dyn FnMut(&str, Face, f32) -> f32) {
        let said = self.said();
        let said_w = measure(&said, Face::Mono, 9.5);
        let pad = (HEIGHT - ICON) / 2.0;
        let text_x = pad + ICON + 8.0;
        let room = FIND_MAX - text_x - said_w - 16.0 - pad;
        let typed = format!("{}{}", self.text, self.preedit);
        let mut shown = typed.clone();
        while !shown.is_empty() && measure(&shown, Face::Sans, 12.0) > room {
            let rest: String = shown.trim_start_matches('…').chars().skip(1).collect();
            shown = format!("…{rest}");
            if rest.is_empty() {
                break;
            }
        }
        let text_w = measure(&shown, Face::Sans, 12.0);
        let width = (text_x + text_w + 16.0 + said_w + pad).clamp(FIND_MIN, FIND_MAX);
        let [x, y] = AT;
        self.drawn = Some([x, y, width, HEIGHT]);

        let ground = pic.plain(Look::solid(GROUND));
        pic.fan(&rounded_rect(x, y, width, HEIGHT, 6.0), ground);
        let edge = pic.plain(Look::solid(SELECTED));
        pic.line(&closed(rounded_rect(x, y, width, HEIGHT, 6.0)), 1.4, edge);
        // the magnifier: a ring and a handle
        let dim = pic.plain(Look::solid(TEXT_DIM));
        let (mx, my) = (x + pad, y + pad);
        pic.line(&closed(circle([mx + 4.4, my + 4.4], 3.6)), 1.4, dim);
        pic.line(
            &[[mx + 7.2, my + 7.2], [mx + ICON - 0.7, my + ICON - 0.7]],
            1.6,
            dim,
        );
        pic.label(
            &shown,
            Face::Sans,
            12.0,
            TEXT,
            [x + text_x, y + 19.5],
            room,
            crate::render::picture::Owner::Nobody,
            false,
        );
        let caret = pic.plain(Look::solid(TEXT));
        pic.line(
            &[
                [x + text_x + text_w + 2.0, y + 8.0],
                [x + text_x + text_w + 2.0, y + 22.0],
            ],
            1.2,
            caret,
        );
        pic.label(
            &said,
            Face::Mono,
            9.5,
            TEXT,
            [x + width - pad - said_w, y + 19.0],
            said_w + 1.0,
            crate::render::picture::Owner::Nobody,
            false,
        );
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
