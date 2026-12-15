//! Engine's toolbar (UI-ENGINE-TOOLBAR-01..04, design/ui/engine/toolbar.png): one strip over the
//! window's top, the view, undo and redo, arrange, fit and 1:1, the zoom, the find field, the
//! panels; what each button says; how it gives up room in a narrow window.

use super::keys::{Action, key_of};
use crate::engine::geometry::on_curve;
use crate::engine::link::{Ends, Step};
use crate::render::picture::{
    Face, Label, Look, Picture, Rect, circle, closed, corners, inside, rounded_rect,
};
use crate::tokens::{
    AREA_LINE, Colour, FIND_MIN, PANEL_GROUND, SELECTED, SHEET, SIZE_TOOLBAR, TEXT, TEXT_DIM,
    TOOLBAR_HEIGHT, TOOLBAR_ICON, ZOOM_MAX,
};

/// A button of the toolbar: what a click on it asks, and what its tooltip says it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// The view shown: Engine alone while Mixer and Rack aren't made; it does nothing.
    View,
    Undo,
    Redo,
    Arrange,
    Fit,
    ActualSize,
    ZoomOut,
    ZoomIn,
    Find,
    Devices,
    UnderTheHood,
    Inspector,
}

impl Button {
    /// What a click on it does, as its key does; the view, nothing (BEHAVIOR-ENGINE-TOOLBAR-01).
    pub fn action(self) -> Option<Action> {
        Some(match self {
            Button::View => return None,
            Button::Undo => Action::Undo,
            Button::Redo => Action::Redo,
            Button::Arrange => Action::Arrange,
            Button::Fit => Action::Fit,
            Button::ActualSize => Action::ActualSize,
            Button::ZoomOut => Action::ZoomOut,
            Button::ZoomIn => Action::ZoomIn,
            Button::Find => Action::Find,
            Button::Devices => Action::Devices,
            Button::UnderTheHood => Action::UnderTheHood,
            Button::Inspector => Action::Inspector,
        })
    }

    /// What it does, as its tooltip says, before its key; undo and redo say their step
    /// themselves (UI-ENGINE-TOOLBAR-03).
    fn does(self) -> &'static str {
        match self {
            Button::View => "Engine: every node, port and link as a block diagram",
            Button::Undo => "Undo",
            Button::Redo => "Redo",
            Button::Arrange => "Arrange the graph afresh",
            Button::Fit => "Fit the whole graph in the window",
            Button::ActualSize => "Zoom 100%",
            Button::ZoomOut => "Zoom out",
            Button::ZoomIn => "Zoom in",
            Button::Find => FIND_SAID,
            Button::Devices => "Devices",
            Button::UnderTheHood => "Under the hood",
            Button::Inspector => "Inspector",
        }
    }
}

/// What the toolbar shows of the rest of Engine as it is now.
pub struct State<'a> {
    pub undo: Option<&'a Step>,
    pub redo: Option<&'a Step>,
    /// The connection to PipeWire lost: undo and redo can't be done (INTEGRATION-PIPEWIRE-LOST-02).
    pub lost: bool,
    pub zoom: f32,
    pub zoom_min: bool,
    pub zoom_max: bool,
    pub inspector: bool,
    pub under_the_hood: bool,
    pub devices: bool,
    /// The find field's width, while it is open.
    pub find: Option<f32>,
}

/// What a button's tooltip says: what it does, its step for undo and redo, and its key
/// (UI-ENGINE-TOOLBAR-03).
pub fn tooltip(button: Button, state: &State) -> String {
    let does = match button {
        Button::Undo | Button::Redo if state.lost => format!(
            "Can't {} while the connection to PipeWire is lost",
            if button == Button::Undo {
                "undo"
            } else {
                "redo"
            }
        ),
        Button::Undo => match state.undo {
            Some(step) => format!("{} · {}", button.does(), undone(step)),
            None => "Nothing to undo".into(),
        },
        Button::Redo => match state.redo {
            Some(step) => format!("{} · {}", button.does(), done_again(step)),
            None => "Nothing to redo".into(),
        },
        other => other.does().into(),
    };
    // «WHAT · KEY»; with no key, «WHAT» (UI-ENGINE-TOOLBAR-03)
    match button.action() {
        Some(action) => format!("{does} · {}", key_of(action)),
        None => does,
    }
}

fn named(node: &str, port: &str) -> String {
    format!("{node} {port}")
}

fn link(e: &Ends) -> String {
    format!(
        "{} → {}",
        named(&e.output_node_name, &e.output_port_name),
        named(&e.input_node_name, &e.input_port_name)
    )
}

/// The end of a link that a move changes, as it stands in `at`.
fn moved_end(from: &Ends, to: &Ends, at: &Ends) -> String {
    if from.input_port != to.input_port {
        named(&at.input_node_name, &at.input_port_name)
    } else {
        named(&at.output_node_name, &at.output_port_name)
    }
}

/// What undoing a step does.
fn undone(step: &Step) -> String {
    match step {
        Step::Made(e) => format!("take the link {} away", link(e)),
        Step::Removed(e) => format!("link {} again", link(e)),
        Step::Moved { from, to } => format!("move the link back to {}", moved_end(from, to, from)),
    }
}

/// What doing a step again does.
fn done_again(step: &Step) -> String {
    match step {
        Step::Made(e) => format!("link {} again", link(e)),
        Step::Removed(e) => format!("take the link {} away", link(e)),
        Step::Moved { from, to } => format!("move the link to {}", moved_end(from, to, to)),
    }
}

/// The icons, each drawn in a box 16 across and shown `toolbar-icon` across, as the mockup's.
#[derive(Clone, Copy)]
pub(super) enum Icon {
    Engine,
    Undo,
    Redo,
    Arrange,
    Fit,
    ActualSize,
    Minus,
    Plus,
    Find,
    Inspector,
    UnderTheHood,
    Devices,
}

/// How far each part gives up room (UI-ENGINE-TOOLBAR-04).
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Narrow {
    None,
    /// The find field, closed, its magnifier alone.
    Find,
    /// Arrange, fit and 1:1 their icons too.
    Words,
    /// The panels and Devices their icons alone too.
    Panels,
}

const LEFT: f32 = 12.0;
/// Where a word's baseline stands in the strip, and an icon's top.
const BASELINE: f32 = 16.0;
const ICON_TOP: f32 = (TOOLBAR_HEIGHT - TOOLBAR_ICON) / 2.0;
/// The room after things along the strip, as the mockup has it: between two icons, between two
/// words, after a group's last, after the view; an icon to its word; − and + to the zoom's
/// number; the magnifier to «Find a node».
const BETWEEN_ICONS: f32 = 8.0;
const BETWEEN_WORDS: f32 = 14.0;
const AFTER_GROUP: f32 = 16.0;
const AFTER_VIEW: f32 = 18.0;
const ICON_TO_WORD: f32 = 5.0;
const BESIDE_ZOOM: f32 = 4.0;
const ICON_TO_FIND_SAID: f32 = 6.0;
/// The line between groups: how far back into the gap it stands, how short of the strip's top
/// and bottom, and the room after it.
const PART_LINE: f32 = 3.0;
const PART_INSET: f32 = 6.0;
const PART: f32 = 8.0;
/// «Find a node» in the find field's size, as typed text is (UI-ENGINE-TOOLBAR-02).
const FIND_SAID_SIZE: f32 = super::find::TEXT_SIZE;
/// An icon's box as the mockup draws it, and its lines' width there.
const ICON_BOX: f32 = 16.0;
const ICON_LINE: f32 = 1.4;
/// The points a curve or a half circle of an icon is drawn with.
const CURVE_STEPS: u16 = 12;
/// What the find field says, closed, and its button's tooltip (UI-ENGINE-TOOLBAR-02, 03).
const FIND_SAID: &str = "Find a node";
/// The room an icon takes, around it, for the pointer: its ground.
pub(super) const AROUND: f32 = 4.0;
/// That ground's top and bottom in from the strip's; its corners.
const AROUND_INSET: f32 = 2.0;
const AROUND_RADIUS: f32 = 4.0;

/// The toolbar as last drawn: where each button is, and where the find field stands.
#[derive(Default)]
pub struct Toolbar {
    buttons: Vec<(Button, Rect)>,
    /// Where the find field is drawn, while it is open, and how wide it may be there: up to the
    /// panels, less their gap (UI-ENGINE-TOOLBAR-04).
    pub find_at: [f32; 2],
    pub find_room: f32,
    /// The least the window may be wide: the toolbar at its narrowest (UI-ENGINE-TOOLBAR-04).
    pub least_width: f32,
    /// The button under the pointer, its ground `sheet`.
    pub hover: Option<Button>,
}

/// Lays out and draws along the strip, left to right, or only measures.
struct Strip<'p, 'm> {
    pic: Option<&'p mut Picture>,
    measure: &'m mut dyn FnMut(&str, Face, f32) -> f32,
    x: f32,
    buttons: Vec<(Button, Rect)>,
    hover: Option<Button>,
}

impl Strip<'_, '_> {
    fn word_width(&mut self, t: &str) -> f32 {
        (self.measure)(t, Face::MonoTracked, SIZE_TOOLBAR)
    }

    fn ground(&mut self, button: Option<Button>, width: f32) {
        let Some(b) = button else { return };
        let rect = [
            self.x - AROUND,
            AROUND_INSET,
            width + 2.0 * AROUND,
            TOOLBAR_HEIGHT - 2.0 * AROUND_INSET,
        ];
        if let Some(pic) = &mut self.pic
            && self.hover == Some(b)
        {
            let ground = pic.plain(Look::solid(SHEET));
            pic.fan(
                &rounded_rect(rect[0], rect[1], rect[2], rect[3], AROUND_RADIUS),
                ground,
            );
        }
        self.buttons.push((b, rect));
    }

    fn icon(&mut self, icon: Icon, colour: Colour, gap: f32, button: Option<Button>) {
        self.ground(button, TOOLBAR_ICON);
        if let Some(pic) = &mut self.pic {
            draw_icon(pic, icon, [self.x, ICON_TOP], colour);
        }
        self.x += TOOLBAR_ICON + gap;
    }

    fn word(&mut self, t: &str, colour: Colour, gap: f32, button: Option<Button>) {
        let w = self.word_width(t);
        self.ground(button, w);
        if let Some(pic) = &mut self.pic {
            pic.labels.push(Label::new(
                t,
                Face::MonoTracked,
                SIZE_TOOLBAR,
                colour,
                [self.x, BASELINE],
                w + 1.0,
            ));
        }
        self.x += w + gap;
    }

    /// The zoom's number, ending at one place, room for `zoom-max` left of it
    /// (UI-ENGINE-TOOLBAR-02).
    fn zoom(&mut self, zoom: f32, gap: f32) {
        let room = self.word_width(&percent(ZOOM_MAX));
        if let Some(pic) = &mut self.pic {
            pic.labels.push(
                Label::new(
                    percent(zoom),
                    Face::MonoTracked,
                    SIZE_TOOLBAR,
                    TEXT_DIM,
                    [self.x + room, BASELINE],
                    room + 1.0,
                )
                .to_left(true),
            );
        }
        self.x += room + gap;
    }

    /// A line parting a group from the next: `PART_LINE` into the group's gap, `PART_INSET`
    /// short of the strip's top and bottom; `PART` more room after it.
    fn part(&mut self) {
        if let Some(pic) = &mut self.pic {
            let line = pic.plain(Look::solid(AREA_LINE));
            let x = self.x - PART_LINE;
            pic.line(
                &[[x, PART_INSET], [x, TOOLBAR_HEIGHT - PART_INSET]],
                crate::tokens::LINE_WIDTH,
                line,
            );
        }
        self.x += PART;
    }
}

/// The zoom as said: a whole percent, rounded, no space.
pub fn percent(zoom: f32) -> String {
    format!("{}%", (zoom * 100.0).round() as i32)
}

impl Toolbar {
    /// Where a button stands, as last drawn: its ground's rectangle.
    pub fn button(&self, button: Button) -> Option<Rect> {
        self.buttons
            .iter()
            .find(|(b, _)| *b == button)
            .map(|(_, r)| *r)
    }

    /// The button under a point of the window, if one is.
    pub fn button_at(&self, p: [f32; 2]) -> Option<Button> {
        self.buttons
            .iter()
            .find(|(_, r)| inside(p, *r))
            .map(|(b, _)| *b)
    }

    /// The toolbar drawn into the window's picture, `width` wide; `measure` says how wide a
    /// text is in a face at a size.
    pub fn draw(
        &mut self,
        pic: &mut Picture,
        measure: &mut dyn FnMut(&str, Face, f32) -> f32,
        width: f32,
        state: &State,
    ) {
        // the least it gives up that lets it fit, all it can where nothing does
        let fits = |narrow: Narrow, measure: &mut dyn FnMut(&str, Face, f32) -> f32| {
            let (left, right, _) = Toolbar::reach(measure, width, state, narrow);
            left + AFTER_GROUP <= right
        };
        let narrow = [Narrow::None, Narrow::Find, Narrow::Words]
            .into_iter()
            .find(|n| fits(*n, measure))
            .unwrap_or(Narrow::Panels);
        // at its narrowest, the find field closed; open, it stands over the panels' buttons
        // where it has no room of its own, and still fits, `find-min` wide, inside the window
        let closed = State {
            find: None,
            ..*state
        };
        let (left, right, find_x) = Toolbar::reach(measure, width, &closed, Narrow::Panels);
        self.least_width = (left + AFTER_GROUP + (width - right)).max(find_x + FIND_MIN + LEFT);

        let ground = pic.plain(Look::solid(PANEL_GROUND));
        pic.fan(&corners([0.0, 0.0, width, TOOLBAR_HEIGHT]), ground);
        let line = pic.plain(Look::solid(AREA_LINE));
        pic.line(
            &[[0.0, TOOLBAR_HEIGHT], [width, TOOLBAR_HEIGHT]],
            crate::tokens::LINE_WIDTH,
            line,
        );
        let mut strip = Strip {
            pic: Some(pic),
            measure,
            x: LEFT,
            buttons: Vec::new(),
            hover: self.hover,
        };
        self.find_at = Toolbar::lay(&mut strip, width, state, narrow);
        self.buttons = strip.buttons;
        let panels = self
            .buttons
            .iter()
            .filter(|(b, _)| {
                matches!(
                    b,
                    Button::Devices | Button::UnderTheHood | Button::Inspector
                )
            })
            .map(|(_, r)| r[0])
            .fold(width, f32::min);
        self.find_room = panels - AFTER_GROUP - (self.find_at[0] + AROUND);
    }

    /// Where the left part ends and the right part begins, laid out as `narrow` says, and
    /// where the find field, opened, would stand.
    fn reach(
        measure: &mut dyn FnMut(&str, Face, f32) -> f32,
        width: f32,
        state: &State,
        narrow: Narrow,
    ) -> (f32, f32, f32) {
        let mut strip = Strip {
            pic: None,
            measure,
            x: LEFT,
            buttons: Vec::new(),
            hover: None,
        };
        let find_at = Toolbar::lay(&mut strip, width, state, narrow);
        let right = strip
            .buttons
            .iter()
            .filter(|(b, _)| {
                matches!(
                    b,
                    Button::Devices | Button::UnderTheHood | Button::Inspector
                )
            })
            .map(|(_, r)| r[0])
            .fold(width, f32::min);
        (strip.x, right, find_at[0])
    }

    /// Everything along the strip; where the find field stands. `strip.x` ends past the left
    /// part, the find field included, for `reach` to read.
    fn lay(strip: &mut Strip, width: f32, state: &State, narrow: Narrow) -> [f32; 2] {
        Toolbar::lay_left(strip, state, narrow);
        let find_at = Toolbar::lay_find(strip, state, narrow);
        let left_end = strip.x;
        Toolbar::lay_panels(strip, width, state, narrow);
        strip.x = left_end;
        find_at
    }

    /// The view, undo and redo, arrange, fit and 1:1, the zoom (UI-ENGINE-TOOLBAR-01, 02).
    fn lay_left(strip: &mut Strip, state: &State, narrow: Narrow) {
        // undo or redo with nothing to do, − or + at the zoom's end: in `area-line`
        let ink = |nothing_to_do: bool| if nothing_to_do { AREA_LINE } else { TEXT };
        // the view: Engine alone while Mixer and Rack aren't made
        let view = TOOLBAR_ICON + ICON_TO_WORD + strip.word_width("ENGINE");
        strip.ground(Some(Button::View), view);
        strip.icon(Icon::Engine, SELECTED, ICON_TO_WORD, None);
        strip.word("ENGINE", SELECTED, AFTER_VIEW, None);
        strip.part();
        strip.icon(
            Icon::Undo,
            ink(state.undo.is_none() || state.lost),
            BETWEEN_ICONS,
            Some(Button::Undo),
        );
        strip.icon(
            Icon::Redo,
            ink(state.redo.is_none() || state.lost),
            AFTER_GROUP,
            Some(Button::Redo),
        );
        strip.part();
        if narrow >= Narrow::Words {
            strip.icon(Icon::Arrange, TEXT, BETWEEN_ICONS, Some(Button::Arrange));
            strip.icon(Icon::Fit, TEXT, BETWEEN_ICONS, Some(Button::Fit));
            strip.icon(
                Icon::ActualSize,
                TEXT,
                AFTER_GROUP,
                Some(Button::ActualSize),
            );
        } else {
            strip.word("ARRANGE", TEXT, BETWEEN_WORDS, Some(Button::Arrange));
            strip.word("FIT", TEXT, BETWEEN_WORDS, Some(Button::Fit));
            strip.word("1:1", TEXT, AFTER_GROUP, Some(Button::ActualSize));
        }
        strip.part();
        strip.icon(
            Icon::Minus,
            ink(state.zoom_min),
            BESIDE_ZOOM,
            Some(Button::ZoomOut),
        );
        strip.zoom(state.zoom, BESIDE_ZOOM);
        strip.icon(
            Icon::Plus,
            ink(state.zoom_max),
            AFTER_GROUP,
            Some(Button::ZoomIn),
        );
        strip.part();
    }

    /// The find field: open, its room kept, drawn by itself; closed, a magnifier and «Find a
    /// node», or the magnifier alone in a narrow window (UI-ENGINE-TOOLBAR-02, 04). Where the
    /// field stands, open.
    fn lay_find(strip: &mut Strip, state: &State, narrow: Narrow) -> [f32; 2] {
        let find_at = [strip.x - AROUND, 2.0];
        match state.find {
            Some(w) => strip.x += w,
            None if narrow >= Narrow::Find => {
                strip.icon(Icon::Find, TEXT_DIM, 0.0, Some(Button::Find))
            }
            None => {
                let w = TOOLBAR_ICON
                    + ICON_TO_FIND_SAID
                    + (strip.measure)(FIND_SAID, Face::Sans, FIND_SAID_SIZE);
                strip.ground(Some(Button::Find), w);
                if let Some(pic) = &mut strip.pic {
                    draw_icon(pic, Icon::Find, [strip.x, ICON_TOP], TEXT_DIM);
                    pic.labels.push(Label::new(
                        FIND_SAID,
                        Face::Sans,
                        FIND_SAID_SIZE,
                        TEXT_DIM,
                        [strip.x + TOOLBAR_ICON + ICON_TO_FIND_SAID, BASELINE],
                        w,
                    ));
                }
                strip.x += w;
            }
        }
        find_at
    }

    /// The panels and Devices at the right, the inspector rightmost; one on, in `selected`; in a
    /// narrow window their icons alone (UI-ENGINE-TOOLBAR-01, 02, 04).
    fn lay_panels(strip: &mut Strip, width: f32, state: &State, narrow: Narrow) {
        let mut right = width - LEFT;
        for (button, icon, word, on) in [
            (
                Button::Inspector,
                Icon::Inspector,
                "INSPECTOR",
                state.inspector,
            ),
            (
                Button::UnderTheHood,
                Icon::UnderTheHood,
                "UNDER THE HOOD",
                state.under_the_hood,
            ),
            (Button::Devices, Icon::Devices, "DEVICES", state.devices),
        ] {
            let colour = if on { SELECTED } else { TEXT_DIM };
            let word_w = if narrow >= Narrow::Panels {
                0.0
            } else {
                strip.word_width(word) + ICON_TO_WORD
            };
            let start = right - word_w - TOOLBAR_ICON;
            strip.x = start;
            strip.ground(Some(button), word_w + TOOLBAR_ICON);
            if let Some(pic) = &mut strip.pic {
                draw_icon(pic, icon, [start, ICON_TOP], colour);
                if word_w > 0.0 {
                    pic.labels.push(Label::new(
                        word,
                        Face::MonoTracked,
                        SIZE_TOOLBAR,
                        colour,
                        [start + TOOLBAR_ICON + ICON_TO_WORD, BASELINE],
                        word_w,
                    ));
                }
            }
            right = start - AFTER_GROUP;
        }
        // a line parting them from the find field, as far before Devices, the leftmost, as a
        // line stands before the group after it (UI-ENGINE-TOOLBAR-01)
        let devices = right + AFTER_GROUP;
        if let Some(pic) = &mut strip.pic {
            let line = pic.plain(Look::solid(AREA_LINE));
            let x = devices - PART - PART_LINE;
            pic.line(
                &[[x, PART_INSET], [x, TOOLBAR_HEIGHT - PART_INSET]],
                crate::tokens::LINE_WIDTH,
                line,
            );
        }
    }
}

/// An icon drawn as the mockup draws it: its lines `ICON_LINE` wide, in a box `ICON_BOX` across
/// shown `toolbar-icon` across, its top left at `at`.
pub(super) fn draw_icon(pic: &mut Picture, icon: Icon, at: [f32; 2], colour: Colour) {
    let scale = TOOLBAR_ICON / ICON_BOX;
    // a point of the icon's box, in the window
    let point = |x: f32, y: f32| [at[0] + x * scale, at[1] + y * scale];
    let look = pic.plain(Look::solid(colour));
    let curve = |a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]| -> Vec<[f32; 2]> {
        (0..=CURVE_STEPS)
            .map(|k| on_curve(&[a, b, c, d], k as f32 / CURVE_STEPS as f32))
            .collect()
    };
    // a half circle from the top of a ring to its bottom, the way `side` says (1 right, -1 left)
    let half = |cx: f32, cy: f32, r: f32, side: f32| -> Vec<[f32; 2]> {
        (0..=CURVE_STEPS)
            .map(|k| {
                let a = -std::f32::consts::FRAC_PI_2
                    + std::f32::consts::PI * k as f32 / CURVE_STEPS as f32;
                point(cx + side * r * a.cos(), cy + r * a.sin())
            })
            .collect()
    };
    let rect = |pic: &mut Picture, x: f32, y: f32, w: f32, h: f32, r: f32| {
        let [x0, y0] = point(x, y);
        pic.line(
            &closed(rounded_rect(x0, y0, w * scale, h * scale, r * scale)),
            ICON_LINE,
            look,
        );
    };
    match icon {
        Icon::Undo | Icon::Redo => {
            // a way back (or on): along, round, and back; an arrowhead at its start
            let side = if matches!(icon, Icon::Undo) {
                1.0
            } else {
                -1.0
            };
            let x = |v: f32| if side > 0.0 { v } else { ICON_BOX - v };
            let mut way = vec![point(x(4.0), 6.0)];
            way.extend(half(x(10.0), 10.0, 4.0, side));
            way.push(point(x(6.0), 14.0));
            pic.line(&way, ICON_LINE, look);
            pic.line(
                &[point(x(6.5), 3.0), point(x(3.5), 6.0), point(x(6.5), 9.0)],
                ICON_LINE,
                look,
            );
        }
        Icon::Arrange => {
            for (bx, by) in [(1.0, 2.0), (1.0, 10.0), (10.0, 6.0)] {
                rect(pic, bx, by, 5.0, 4.5, 1.0);
            }
            pic.line(
                &curve(
                    point(6.0, 4.2),
                    point(8.0, 4.2),
                    point(8.0, 8.2),
                    point(10.0, 8.2),
                ),
                ICON_LINE,
                look,
            );
            pic.line(
                &curve(
                    point(6.0, 12.2),
                    point(8.0, 12.2),
                    point(8.0, 8.2),
                    point(10.0, 8.2),
                ),
                ICON_LINE,
                look,
            );
        }
        Icon::Fit => {
            for (cx, cy, dx, dy) in [
                (2.0, 2.0, 1.0, 1.0),
                (14.0, 2.0, -1.0, 1.0),
                (2.0, 14.0, 1.0, -1.0),
                (14.0, 14.0, -1.0, -1.0),
            ] {
                pic.line(
                    &[
                        point(cx, cy + 4.0 * dy),
                        point(cx, cy),
                        point(cx + 4.0 * dx, cy),
                    ],
                    ICON_LINE,
                    look,
                );
            }
            rect(pic, 5.5, 5.5, 5.0, 5.0, 1.0);
        }
        Icon::ActualSize => {
            pic.labels.push(
                Label::new(
                    "1:1",
                    Face::Mono,
                    8.5 * scale,
                    colour,
                    [at[0] + 8.0 * scale, at[1] + 11.5 * scale],
                    TOOLBAR_ICON,
                )
                .centred(),
            );
        }
        Icon::Minus => pic.line(&[point(3.0, 8.0), point(13.0, 8.0)], ICON_LINE, look),
        Icon::Plus => {
            pic.line(&[point(3.0, 8.0), point(13.0, 8.0)], ICON_LINE, look);
            pic.line(&[point(8.0, 3.0), point(8.0, 13.0)], ICON_LINE, look);
        }
        Icon::Find => {
            pic.line(
                &closed(circle(point(7.0, 7.0), 4.6 * scale)),
                ICON_LINE,
                look,
            );
            pic.line(&[point(10.5, 10.5), point(14.0, 14.0)], ICON_LINE, look);
        }
        Icon::Inspector => {
            rect(pic, 1.5, 2.5, 13.0, 11.0, 1.5);
            pic.line(&[point(9.5, 2.5), point(9.5, 13.5)], ICON_LINE, look);
            pic.line(&[point(11.2, 5.5), point(13.0, 5.5)], ICON_LINE, look);
            pic.line(&[point(11.2, 8.0), point(13.0, 8.0)], ICON_LINE, look);
        }
        Icon::Devices => {
            // a sound card: its box, two sockets in it
            rect(pic, 1.0, 3.0, 14.0, 10.0, 1.5);
            for cx in [4.5, 9.5] {
                let ring: Vec<[f32; 2]> = circle([0.0, 0.0], 1.6)
                    .into_iter()
                    .map(|[x, y]| point(cx + x, 8.0 + y))
                    .collect();
                pic.line(&closed(ring), ICON_LINE, look);
            }
        }
        Icon::UnderTheHood => {
            rect(pic, 1.5, 2.5, 13.0, 11.0, 1.5);
            pic.line(&[point(1.5, 9.5), point(14.5, 9.5)], ICON_LINE, look);
            pic.line(&[point(4.0, 11.5), point(7.0, 11.5)], ICON_LINE, look);
            pic.line(&[point(8.5, 11.5), point(11.5, 11.5)], ICON_LINE, look);
        }
        Icon::Engine => {
            rect(pic, 1.0, 3.0, 5.0, 4.0, 1.0);
            rect(pic, 10.0, 9.0, 5.0, 4.0, 1.0);
            pic.line(
                &curve(
                    point(6.0, 5.0),
                    point(9.0, 5.0),
                    point(7.0, 11.0),
                    point(10.0, 11.0),
                ),
                ICON_LINE,
                look,
            );
        }
    }
}
