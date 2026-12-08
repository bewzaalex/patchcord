//! What Patchcord says: toasts at the window's bottom middle (spec/ui/messages.md) that come and
//! go as spec/behavior/messages.md says.

use crate::render::picture::{Face, Label, Look, Picture, circle, closed, inside, rounded_rect};
use crate::render::text::WRAPPED_LINE;
use crate::tokens::{
    AREA_LINE, Colour, ERROR, MESSAGE_TIME, MESSAGES_KEPT, TEXT, TEXT_DIM, TOAST_COUNT, TOAST_MAX,
    TOAST_MIN, TOAST_SHARE, TOAST_SPINE,
};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Inside a toast, round its text; the room for its close cross; as the approved mockup has them.
const PAD: f32 = 14.0;
const CLOSE: f32 = 30.0;
/// A message's text, in Inter.
pub const SIZE: f32 = 12.0;
/// Under the lowest toast, and between two.
const BOTTOM: f32 = 16.0;
const GAP: f32 = 8.0;
const GROUND: Colour = crate::tokens::FIELD_GROUND;

struct Toast {
    /// Which toast it is, so where it was drawn is found by it, not by its place in the list.
    id: u64,
    text: String,
    error: bool,
    /// Whether it has a close cross: all but the lost connection's (BEHAVIOR-MESSAGES-LIFE-03).
    closable: bool,
    /// What is left of a notice's time, and since when it runs (None: it stands still, as it
    /// does until it is first drawn: a notice said before the window is up waits for it).
    left: Duration,
    since: Option<Instant>,
    drawn: bool,
}

impl Toast {
    fn left_now(&self, now: Instant) -> Duration {
        self.since
            .map_or(self.left, |s| self.left.saturating_sub(now - s))
    }
}

/// PipeWire's connection lost (UI-MESSAGES-TEXT-10).
pub fn lost_text(reason: &str) -> String {
    let every = crate::tokens::RECONNECT_TIME.as_secs();
    format!(
        "Patchcord lost its connection to PipeWire: {reason}. What is shown is as it was then, \
         and changes can't be made until it connects again; it tries every {every} s."
    )
}

/// Connected to PipeWire again (UI-MESSAGES-TEXT-11).
pub fn connected_text() -> String {
    "Patchcord is connected to PipeWire again. The graph is read afresh, and changes can be made."
        .into()
}

/// Where a toast was drawn: all of it, and its close cross, if it has one.
#[derive(Clone, Copy)]
struct Drawn {
    toast: u64,
    area: [f32; 4],
    close: Option<[f32; 2]>,
}

/// A message as Patchcord said it, kept after its toast is gone (UI-ENGINE-UTH-07).
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    /// The local time it was said, to the millisecond.
    pub time: String,
    pub error: bool,
    pub text: String,
}

pub struct Messages {
    shown: Vec<Toast>,
    /// Every message said while Patchcord runs, the last `messages-kept`.
    said: VecDeque<Said>,
    /// The id the next toast takes.
    next: u64,
    drawn: Vec<Drawn>,
    /// How long a notice stays: `messages.time`.
    time: Duration,
}

impl Default for Messages {
    fn default() -> Messages {
        Messages::new(MESSAGE_TIME)
    }
}

impl Messages {
    /// No messages yet; a notice stays `time`.
    pub fn new(time: Duration) -> Messages {
        Messages {
            shown: Vec::new(),
            said: VecDeque::new(),
            next: 0,
            drawn: Vec::new(),
            time,
        }
    }

    /// A notice: it goes by itself (BEHAVIOR-MESSAGES-LIFE-01).
    pub fn notice(&mut self, text: String) {
        self.say(text, false);
    }

    /// A new message, at the bottom; past `toast-count` the oldest notice goes, never an error
    /// (BEHAVIOR-MESSAGES-STACK-01).
    pub fn say(&mut self, text: String, error: bool) {
        self.put(text, error, true);
    }

    fn put(&mut self, text: String, error: bool, closable: bool) {
        if self.said.len() == MESSAGES_KEPT {
            self.said.pop_front();
        }
        self.said.push_back(Said {
            time: crate::pipewire::events::clock(),
            error,
            text: text.clone(),
        });
        self.next += 1;
        self.shown.push(Toast {
            id: self.next,
            text,
            error,
            closable,
            left: self.time,
            since: None,
            drawn: false,
        });
        while self.shown.len() > TOAST_COUNT {
            match self.shown.iter().position(|t| !t.error) {
                Some(oldest) => {
                    self.shown.remove(oldest);
                }
                None => break,
            }
        }
    }

    /// Every message said while Patchcord runs, the last `messages-kept`, oldest first.
    pub fn said(&self) -> &VecDeque<Said> {
        &self.said
    }

    /// What is said now, oldest first.
    pub fn texts(&self) -> Vec<&str> {
        self.shown.iter().map(|t| t.text.as_str()).collect()
    }

    pub fn error(&mut self, text: String) {
        self.say(text, true);
    }

    /// An error with no close cross: it stays until withdrawn, as the lost connection's does
    /// while it is lost (UI-MESSAGES-TOAST-01, BEHAVIOR-MESSAGES-LIFE-03).
    pub fn lasting_error(&mut self, text: String) {
        self.put(text, true, false);
    }

    /// A message taken away, error or not, when what it says is no longer so
    /// (BEHAVIOR-MESSAGES-LIFE-02).
    pub fn withdraw(&mut self, text: &str) {
        self.shown.retain(|t| t.text != text);
        self.drawn.clear();
    }

    /// Notices whose time is up go (BEHAVIOR-MESSAGES-LIFE-01); an error stays (LIFE-02). With
    /// the pointer on a notice, its time stands still. True when one went.
    pub fn tick(&mut self, pointer: [f32; 2], now: Instant) -> bool {
        for t in self.shown.iter_mut() {
            let Some(d) = self.drawn.iter().find(|d| d.toast == t.id) else {
                continue;
            };
            if !t.drawn {
                continue;
            }
            let on = inside(pointer, d.area);
            match (on, t.since) {
                (true, Some(s)) => {
                    t.left = t.left.saturating_sub(now - s);
                    t.since = None;
                }
                (false, None) => t.since = Some(now),
                _ => {}
            }
        }
        let before = self.shown.len();
        self.shown.retain(|t| t.error || !t.left_now(now).is_zero());
        before != self.shown.len()
    }

    /// The clocks of messages on screen for the first time start now.
    fn first_shown(&mut self, now: Instant) {
        for t in self.shown.iter_mut().filter(|t| !t.drawn) {
            t.drawn = true;
            t.since = Some(now);
        }
    }

    /// Any notice whose time runs, so its ring must be drawn again as it goes; one standing
    /// still, the pointer on it, needs no frame (QUALITY-PERFORMANCE-IDLE-01).
    pub fn running(&self) -> bool {
        self.shown
            .iter()
            .any(|t| !t.error && (t.since.is_some() || !t.drawn))
    }

    /// A click on a close cross closes its message at once (BEHAVIOR-MESSAGES-LIFE-03); true
    /// when the click was on a toast at all.
    pub fn click(&mut self, p: [f32; 2]) -> bool {
        // found by the toast's id: one may have gone since the frame drew them
        for d in &self.drawn {
            if let Some(close) = d.close
                && (p[0] - close[0]).hypot(p[1] - close[1]) <= 12.0
            {
                let toast = d.toast;
                self.shown.retain(|t| t.id != toast);
                self.drawn.clear();
                return true;
            }
        }
        self.drawn.iter().any(|d| inside(p, d.area))
    }

    /// The toasts drawn into the window's picture, newest at the bottom, `window` being the room
    /// above Under the hood (UI-MESSAGES-TOAST-01, 02). `lines` says how many lines a text takes
    /// at a width, as the renderer wraps it.
    pub fn draw(
        &mut self,
        pic: &mut Picture,
        lines: &mut dyn FnMut(&str, f32) -> usize,
        window: [f32; 2],
        now: Instant,
    ) {
        self.drawn.clear();
        let width = (window[0] * TOAST_SHARE)
            .clamp(TOAST_MIN, TOAST_MAX)
            .min(window[0]);
        let x = (window[0] - width) / 2.0;
        let room = width - TOAST_SPINE - 2.0 * PAD - CLOSE;
        let mut bottom = window[1] - BOTTOM;
        let mut drawn = Vec::new();
        self.first_shown(now);
        for t in self.shown.iter().rev() {
            // with no cross, its text takes the cross's room
            let room = if t.closable { room } else { room + CLOSE };
            let height = SIZE * WRAPPED_LINE * lines(&t.text, room) as f32 + 24.0;
            let y = bottom - height;
            let spine = pic.plain(Look::solid(if t.error { ERROR } else { TEXT_DIM }));
            pic.fan(&rounded_rect(x, y, width, height, 7.0), spine);
            let ground = pic.plain(Look::solid(GROUND));
            pic.fan(
                &right_rounded(x + TOAST_SPINE, y, width - TOAST_SPINE, height, 7.0),
                ground,
            );
            pic.labels.push(
                Label::new(
                    t.text.clone(),
                    Face::Sans,
                    SIZE,
                    TEXT,
                    [x + TOAST_SPINE + PAD, y + 12.0 + 13.0],
                    room,
                )
                .wrapped(),
            );
            let close = [x + width - PAD - 6.0, y + 12.0 + 9.0];
            if t.closable {
                let cross = pic.plain(Look::solid(TEXT_DIM));
                pic.cross(close, 3.5, 1.6, cross);
            }
            if !t.error {
                let time_left = pic.plain(Look::solid(TEXT_DIM));
                // the time left: a ring round the cross, its arc shrinking as the time does
                let ring = pic.plain(Look::solid(AREA_LINE));
                pic.line(&closed(circle(close, 9.0)), 2.0, ring);
                let left = t.left_now(now).as_secs_f32() / self.time.as_secs_f32();
                // whole steps of the ring, then its end exactly where the time left puts it,
                // so the arc shrinks smoothly, not a step at a time
                let end = left * std::f32::consts::TAU;
                let steps = (40.0 * left).floor() as usize;
                let arc: Vec<[f32; 2]> = (0..=steps)
                    .map(|k| k as f32 / 40.0 * std::f32::consts::TAU)
                    // no second point where a whole step already ends
                    .chain(Some(end).filter(|e| *e > steps as f32 / 40.0 * std::f32::consts::TAU))
                    .map(|a| [close[0] + 9.0 * a.sin(), close[1] - 9.0 * a.cos()])
                    .collect();
                pic.line(&arc, 2.0, time_left);
            }
            drawn.push(Drawn {
                toast: t.id,
                area: [x, y, width, height],
                close: t.closable.then_some(close),
            });
            bottom = y - GAP;
        }
        drawn.reverse();
        self.drawn = drawn;
    }
}

/// A rectangle rounded on its right only: a toast's ground, beside its spine.
fn right_rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<[f32; 2]> {
    let mut edge = vec![[x, y]];
    let corners = [([x + w - r, y + r], -1.0f32), ([x + w - r, y + h - r], 0.0)];
    for (c, start) in corners {
        for s in 0..=6 {
            let a = (start + s as f32 / 6.0) * std::f32::consts::FRAC_PI_2;
            edge.push([c[0] + a.cos() * r, c[1] + a.sin() * r]);
        }
    }
    edge.push([x, y + h]);
    edge
}
