//! Engine's toolbar (UI-ENGINE-TOOLBAR-01..04, design/ui/engine/toolbar.png): one strip over the
//! window's top, the view, undo and redo, arrange, fit and 1:1, the zoom, the find field, the
//! panels; what each button says; how it gives up room in a narrow window.

use super::keys::{Action, key_of};
use crate::engine::geometry::on_curve;
use crate::engine::link::{Ends, Step};
use crate::render::picture::{Face, Label, Look, Picture, Rect, circle, closed, rounded_rect};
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
            Button::Find => "Find a node",
            Button::UnderTheHood => "Under the hood",
            Button::Inspector => "Inspector",
        }
    }
}

/// What the toolbar shows of the rest of Engine as it is now.
pub struct State<'a> {
    pub undo: Option<&'a Step>,
    pub redo: Option<&'a Step>,
    pub zoom: f32,
    pub zoom_min: bool,
    pub zoom_max: bool,
    pub inspector: bool,
    pub under_the_hood: bool,
    /// The find field's width, while it is open.
    pub find: Option<f32>,
}

/// What a button's tooltip says: what it does, its step for undo and redo, and its key
/// (UI-ENGINE-TOOLBAR-03).
pub fn tooltip(button: Button, state: &State) -> String {
    let does = match button {
        Button::Undo => match state.undo {
            Some(step) => format!("Undo · {}", undone(step)),
            None => "Nothing to undo".into(),
        },
        Button::Redo => match state.redo {
            Some(step) => format!("Redo · {}", done_again(step)),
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
enum Icon {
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
}

/// How far each part gives up room (UI-ENGINE-TOOLBAR-04).
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Narrow {
    None,
    /// The find field, closed, its magnifier alone.
    Find,
    /// Arrange, fit and 1:1 their icons too.
    Words,
    /// The panels their icons alone too.
    Panels,
}

const LEFT: f32 = 12.0;
/// The room an icon takes, around it, for the pointer: its ground.
const AROUND: f32 = 4.0;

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
            2.0,
            width + 2.0 * AROUND,
            TOOLBAR_HEIGHT - 4.0,
        ];
        if let Some(pic) = &mut self.pic
            && self.hover == Some(b)
        {
            let ground = pic.plain(Look::solid(SHEET));
            pic.fan(
                &rounded_rect(rect[0], rect[1], rect[2], rect[3], 4.0),
                ground,
            );
        }
        self.buttons.push((b, rect));
    }

    fn icon(&mut self, icon: Icon, colour: Colour, gap: f32, button: Option<Button>) {
        self.ground(button, TOOLBAR_ICON);
        if let Some(pic) = &mut self.pic {
            draw_icon(
                pic,
                icon,
                [self.x, (TOOLBAR_HEIGHT - TOOLBAR_ICON) / 2.0],
                colour,
            );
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
                [self.x, 16.0],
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
                    [self.x + room, 16.0],
                    room + 1.0,
                )
                .to_left(true),
            );
        }
        self.x += room + gap;
    }

    /// A line parting a group from the next.
    fn part(&mut self) {
        if let Some(pic) = &mut self.pic {
            let line = pic.plain(Look::solid(AREA_LINE));
            pic.line(
                &[[self.x - 3.0, 6.0], [self.x - 3.0, TOOLBAR_HEIGHT - 6.0]],
                1.0,
                line,
            );
        }
        self.x += 8.0;
    }
}

/// The zoom as said: a whole percent, rounded, no space.
fn percent(zoom: f32) -> String {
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
            .find(|(_, [x, y, w, h])| p[0] >= *x && p[0] <= x + w && p[1] >= *y && p[1] <= y + h)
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
            let (left, right) = Toolbar::reach(measure, width, state, narrow);
            left + 16.0 <= right
        };
        let narrow = [Narrow::None, Narrow::Find, Narrow::Words]
            .into_iter()
            .find(|n| fits(*n, measure))
            .unwrap_or(Narrow::Panels);
        // at its narrowest, the find field open at `find-min`, so it always has room to open
        let open = State {
            find: Some(FIND_MIN),
            ..*state
        };
        let (left, right) = Toolbar::reach(measure, width, &open, Narrow::Panels);
        self.least_width = left + 16.0 + (width - right);

        let ground = pic.plain(Look::solid(PANEL_GROUND));
        pic.fan(
            &[
                [0.0, 0.0],
                [width, 0.0],
                [width, TOOLBAR_HEIGHT],
                [0.0, TOOLBAR_HEIGHT],
            ],
            ground,
        );
        let line = pic.plain(Look::solid(AREA_LINE));
        pic.line(&[[0.0, TOOLBAR_HEIGHT], [width, TOOLBAR_HEIGHT]], 1.0, line);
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
            .filter(|(b, _)| matches!(b, Button::UnderTheHood | Button::Inspector))
            .map(|(_, r)| r[0])
            .fold(width, f32::min);
        self.find_room = panels - 16.0 - (self.find_at[0] + AROUND);
    }

    /// Where the left part ends and the right part begins, laid out as `narrow` says.
    fn reach(
        measure: &mut dyn FnMut(&str, Face, f32) -> f32,
        width: f32,
        state: &State,
        narrow: Narrow,
    ) -> (f32, f32) {
        let mut strip = Strip {
            pic: None,
            measure,
            x: LEFT,
            buttons: Vec::new(),
            hover: None,
        };
        Toolbar::lay(&mut strip, width, state, narrow);
        let right = strip
            .buttons
            .iter()
            .filter(|(b, _)| matches!(b, Button::UnderTheHood | Button::Inspector))
            .map(|(_, r)| r[0])
            .fold(width, f32::min);
        (strip.x, right)
    }

    /// Everything along the strip; where the find field stands. `strip.x` ends past the left
    /// part.
    fn lay(strip: &mut Strip, width: f32, state: &State, narrow: Narrow) -> [f32; 2] {
        let dim = |off: bool| if off { AREA_LINE } else { TEXT };
        // the view: Engine alone while Mixer and Rack aren't made
        let view = TOOLBAR_ICON + 5.0 + strip.word_width("ENGINE");
        strip.ground(Some(Button::View), view);
        strip.icon(Icon::Engine, SELECTED, 5.0, None);
        strip.word("ENGINE", SELECTED, 18.0, None);
        strip.part();
        strip.icon(
            Icon::Undo,
            dim(state.undo.is_none()),
            8.0,
            Some(Button::Undo),
        );
        strip.icon(
            Icon::Redo,
            dim(state.redo.is_none()),
            16.0,
            Some(Button::Redo),
        );
        strip.part();
        if narrow >= Narrow::Words {
            strip.icon(Icon::Arrange, TEXT, 8.0, Some(Button::Arrange));
            strip.icon(Icon::Fit, TEXT, 8.0, Some(Button::Fit));
            strip.icon(Icon::ActualSize, TEXT, 16.0, Some(Button::ActualSize));
        } else {
            strip.word("ARRANGE", TEXT, 14.0, Some(Button::Arrange));
            strip.word("FIT", TEXT, 14.0, Some(Button::Fit));
            strip.word("1:1", TEXT, 16.0, Some(Button::ActualSize));
        }
        strip.icon(Icon::Minus, dim(state.zoom_min), 4.0, Some(Button::ZoomOut));
        strip.zoom(state.zoom, 4.0);
        strip.icon(Icon::Plus, dim(state.zoom_max), 16.0, Some(Button::ZoomIn));
        strip.part();
        let find_at = [strip.x - AROUND, 2.0];
        match state.find {
            Some(w) => strip.x += w,
            None if narrow >= Narrow::Find => {
                strip.icon(Icon::Find, TEXT_DIM, 0.0, Some(Button::Find))
            }
            None => {
                let said = "Find a node";
                let w = TOOLBAR_ICON + 6.0 + (strip.measure)(said, Face::Sans, 11.0);
                strip.ground(Some(Button::Find), w);
                if let Some(pic) = &mut strip.pic {
                    draw_icon(
                        pic,
                        Icon::Find,
                        [strip.x, (TOOLBAR_HEIGHT - TOOLBAR_ICON) / 2.0],
                        TEXT_DIM,
                    );
                    pic.labels.push(Label::new(
                        said,
                        Face::Sans,
                        11.0,
                        TEXT_DIM,
                        [strip.x + TOOLBAR_ICON + 6.0, 16.0],
                        w,
                    ));
                }
                strip.x += w;
            }
        }
        // the panels at the right, the inspector rightmost (UI-ENGINE-TOOLBAR-01)
        let left_end = strip.x;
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
        ] {
            let colour = if on { SELECTED } else { TEXT_DIM };
            let word_w = if narrow >= Narrow::Panels {
                0.0
            } else {
                strip.word_width(word) + 5.0
            };
            let start = right - word_w - TOOLBAR_ICON;
            strip.x = start;
            strip.ground(Some(button), word_w + TOOLBAR_ICON);
            if let Some(pic) = &mut strip.pic {
                draw_icon(
                    pic,
                    icon,
                    [start, (TOOLBAR_HEIGHT - TOOLBAR_ICON) / 2.0],
                    colour,
                );
                if word_w > 0.0 {
                    pic.labels.push(Label::new(
                        word,
                        Face::MonoTracked,
                        SIZE_TOOLBAR,
                        colour,
                        [start + TOOLBAR_ICON + 5.0, 16.0],
                        word_w,
                    ));
                }
            }
            right = start - 16.0;
        }
        strip.x = left_end;
        find_at
    }
}

/// An icon drawn as the mockup draws it: its lines `1.4` wide, in a box 16 across shown
/// `toolbar-icon` across, its top left at `at`.
fn draw_icon(pic: &mut Picture, icon: Icon, at: [f32; 2], colour: Colour) {
    let s = TOOLBAR_ICON / 16.0;
    let p = |x: f32, y: f32| [at[0] + x * s, at[1] + y * s];
    let e = pic.plain(Look::solid(colour));
    let width = 1.4;
    let curve = |a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]| -> Vec<[f32; 2]> {
        (0..=12)
            .map(|k| on_curve(&[a, b, c, d], k as f32 / 12.0))
            .collect()
    };
    // a half circle from the top of a ring to its bottom, the way `side` says (1 right, -1 left)
    let half = |cx: f32, cy: f32, r: f32, side: f32| -> Vec<[f32; 2]> {
        (0..=12)
            .map(|k| {
                let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * k as f32 / 12.0;
                p(cx + side * r * a.cos(), cy + r * a.sin())
            })
            .collect()
    };
    let rect = |pic: &mut Picture, x: f32, y: f32, w: f32, h: f32, r: f32| {
        let [x0, y0] = p(x, y);
        pic.line(&closed(rounded_rect(x0, y0, w * s, h * s, r * s)), width, e);
    };
    match icon {
        Icon::Undo | Icon::Redo => {
            // a way back (or on): along, round, and back; an arrowhead at its start
            let side = if matches!(icon, Icon::Undo) {
                1.0
            } else {
                -1.0
            };
            let x = |v: f32| if side > 0.0 { v } else { 16.0 - v };
            let mut way = vec![p(x(4.0), 6.0)];
            way.extend(half(x(10.0), 10.0, 4.0, side));
            way.push(p(x(6.0), 14.0));
            pic.line(&way, width, e);
            pic.line(&[p(x(6.5), 3.0), p(x(3.5), 6.0), p(x(6.5), 9.0)], width, e);
        }
        Icon::Arrange => {
            for (bx, by) in [(1.0, 2.0), (1.0, 10.0), (10.0, 6.0)] {
                rect(pic, bx, by, 5.0, 4.5, 1.0);
            }
            pic.line(
                &curve(p(6.0, 4.2), p(8.0, 4.2), p(8.0, 8.2), p(10.0, 8.2)),
                width,
                e,
            );
            pic.line(
                &curve(p(6.0, 12.2), p(8.0, 12.2), p(8.0, 8.2), p(10.0, 8.2)),
                width,
                e,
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
                    &[p(cx, cy + 4.0 * dy), p(cx, cy), p(cx + 4.0 * dx, cy)],
                    width,
                    e,
                );
            }
            rect(pic, 5.5, 5.5, 5.0, 5.0, 1.0);
        }
        Icon::ActualSize => {
            pic.labels.push(
                Label::new(
                    "1:1",
                    Face::Mono,
                    8.5 * s,
                    colour,
                    [at[0] + 8.0 * s, at[1] + 11.5 * s],
                    TOOLBAR_ICON,
                )
                .centred(),
            );
        }
        Icon::Minus => pic.line(&[p(3.0, 8.0), p(13.0, 8.0)], width, e),
        Icon::Plus => {
            pic.line(&[p(3.0, 8.0), p(13.0, 8.0)], width, e);
            pic.line(&[p(8.0, 3.0), p(8.0, 13.0)], width, e);
        }
        Icon::Find => {
            pic.line(&closed(circle(p(7.0, 7.0), 4.6 * s)), width, e);
            pic.line(&[p(10.5, 10.5), p(14.0, 14.0)], width, e);
        }
        Icon::Inspector => {
            rect(pic, 1.5, 2.5, 13.0, 11.0, 1.5);
            pic.line(&[p(9.5, 2.5), p(9.5, 13.5)], width, e);
            pic.line(&[p(11.2, 5.5), p(13.0, 5.5)], width, e);
            pic.line(&[p(11.2, 8.0), p(13.0, 8.0)], width, e);
        }
        Icon::UnderTheHood => {
            rect(pic, 1.5, 2.5, 13.0, 11.0, 1.5);
            pic.line(&[p(1.5, 9.5), p(14.5, 9.5)], width, e);
            pic.line(&[p(4.0, 11.5), p(7.0, 11.5)], width, e);
            pic.line(&[p(8.5, 11.5), p(11.5, 11.5)], width, e);
        }
        Icon::Engine => {
            rect(pic, 1.0, 3.0, 5.0, 4.0, 1.0);
            rect(pic, 10.0, 9.0, 5.0, 4.0, 1.0);
            pic.line(
                &curve(p(6.0, 5.0), p(9.0, 5.0), p(7.0, 11.0), p(10.0, 11.0)),
                width,
                e,
            );
        }
    }
}
