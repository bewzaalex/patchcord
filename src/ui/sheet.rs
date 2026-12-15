//! What the inspector and Under the hood share: a panel with a caption, classic tabs joined to
//! a sheet, lines of mono text on the sheet that scroll on their own with a scrollbar at the
//! right, values written as PipeWire gives them (UI-ENGINE-INSPECT-02, 03, UTH-01). Sizes and
//! colours as the approved mockups have them (`design/ui/engine/inspector.py`, `uth.py`).

use crate::config::Panel;
pub use crate::render::picture::inside;
use crate::render::picture::{
    Face, Label, Look, Picture, Rect, circle, closed, corners, rounded_rect,
};
use crate::render::text::TRACKING;
use crate::tokens::{
    AREA_LINE, Colour, GRIP_INSET, LINE_WIDTH, SCROLLBAR, SELECTED, SHADOW, SHADOW_ALPHA,
    SHADOW_BLUR, SHEET, TAB_BEHIND, TEXT, TEXT_DIM,
};
use serde_json::Value;

/// The panel's ground (`panel-ground`, spec/tokens.md).
pub const GROUND: Colour = crate::tokens::PANEL_GROUND;

/// The sheet's text: its size, a line, the room under a key and its value.
pub const SIZE: f32 = 9.5;
pub const LINE: f32 = 14.0;
pub const ROW_GAP: f32 = 3.0;
const TAB_SIZE: f32 = 10.0;
/// The inspector's tabs, then Under the hood's, as their mockups have them.
pub const TAB_HEIGHT: f32 = 26.0;
pub const UTH_TAB_HEIGHT: f32 = 24.0;
/// A wheel's step, in lines.
const WHEEL_LINES: f32 = 3.0;

/// How wide a text of mono letters is at `size`, measured in `font-mono`.
pub fn mono_width(text: &str, size: f32) -> f32 {
    crate::render::text::mono_width(text, size)
}

/// The same, its letters spread `TRACKING` of its size.
fn tracked_width(text: &str, size: f32) -> f32 {
    mono_width(text, size) + text.chars().count() as f32 * size * TRACKING
}

/// A value as a line shows it: a string as it is, anything else as JSON, `null`, `true`.
pub fn value_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => compact(other),
    }
}

/// JSON on one line, a space after each `,` and `:`, as the approved mockups write it.
pub fn compact(v: &Value) -> String {
    match v {
        Value::Array(items) => {
            let inner: Vec<String> = items.iter().map(compact).collect();
            format!("[{}]", inner.join(", "))
        }
        Value::Object(map) => {
            let inner: Vec<String> = map
                .iter()
                .map(|(k, v)| format!("{}: {}", Value::String(k.clone()), compact(v)))
                .collect();
            format!("{{{}}}", inner.join(", "))
        }
        other => other.to_string(),
    }
}

/// A text in lines of at most `columns` letters: broken after a space where one is in the line's
/// second half, else where the line is full.
pub fn wrap(text: &str, columns: usize) -> Vec<String> {
    let columns = columns.max(1);
    let mut lines = Vec::new();
    let mut line: Vec<char> = Vec::new();
    for c in text.chars() {
        if line.len() == columns {
            match line.iter().rposition(|c| *c == ' ') {
                Some(cut) if cut > line.len() / 2 => {
                    let rest: String = line[cut + 1..].iter().collect();
                    lines.push(
                        line[..cut + 1]
                            .iter()
                            .collect::<String>()
                            .trim_end()
                            .to_string(),
                    );
                    line = rest.trim_start().chars().collect();
                }
                _ => lines.push(std::mem::take(&mut line).into_iter().collect()),
            }
        }
        line.push(c);
    }
    lines.push(line.into_iter().collect());
    lines
}

/// The letters of the sheet's text that fit in `width`, each as wide as `font-mono`'s 0.
pub fn columns(width: f32) -> usize {
    (width / mono_width("0", SIZE)).floor().max(1.0) as usize
}

/// A line of the sheet, laid out: where it starts from the sheet's text edge, its pieces, how
/// far down the next line is.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub x: f32,
    pub pieces: Vec<(String, Colour)>,
    pub advance: f32,
    /// What a click on it does, if anything.
    pub fold: Option<String>,
    /// A section's heading, in spaced capitals: SYSTEM's «CORE PROPS».
    pub heading: bool,
}

impl Line {
    pub fn text(x: f32, text: impl Into<String>, colour: Colour, advance: f32) -> Line {
        Line {
            x,
            pieces: vec![(text.into(), colour)],
            advance,
            fold: None,
            heading: false,
        }
    }

    /// A section's heading.
    pub fn heading(x: f32, text: impl Into<String>, colour: Colour, advance: f32) -> Line {
        Line {
            heading: true,
            ..Line::text(x, text, colour, advance)
        }
    }
}

/// Keys and their values, a line a key; a value too long goes on under itself
/// (UI-ENGINE-INSPECT-03).
pub fn pairs(items: &[(String, Value)], width: f32) -> Vec<Line> {
    let mut lines = Vec::new();
    for (k, v) in items {
        let key_width = mono_width(k, SIZE) + 12.0;
        let parts = wrap(&value_text(v), columns(width - key_width));
        let last = parts.len() - 1;
        for (i, part) in parts.into_iter().enumerate() {
            let advance = if i == last { LINE + ROW_GAP } else { LINE };
            let mut line = Line::text(key_width, part, TEXT, advance);
            if i == 0 {
                line.x = 0.0;
                line.pieces.insert(0, (k.clone(), TEXT_DIM));
            }
            lines.push(line);
        }
    }
    lines
}

/// How far the second piece of a line starts after the first: a key's width and its gap.
pub fn piece_x(first: &str) -> f32 {
    mono_width(first, SIZE) + 12.0
}

/// Where a panel's sheet and its content are, worked out from its rectangle and the top of its
/// tabs.
#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    /// The sheet under the tabs.
    pub sheet: Rect,
    /// What the content is held to.
    pub content: Rect,
    /// Where the content's text starts, and its first baseline before scrolling.
    pub text_x: f32,
    pub first_baseline: f32,
}

impl Sheet {
    /// Under the hood's sheet, in a panel `[x, y, w, h]` whose tabs stand at `tabs_top`.
    pub fn under_the_hood(panel: Rect, tabs_top: f32) -> Sheet {
        let [x, y, w, h] = panel;
        let top = tabs_top + UTH_TAB_HEIGHT;
        Sheet {
            sheet: [x + 10.0, top, w - 20.0, y + h - top - 10.0],
            content: [x + 11.0, top + 1.0, w - 22.0, (y + h - top - 12.0).max(0.0)],
            text_x: x + 24.0,
            first_baseline: top + 22.0,
        }
    }

    /// The inspector's sheet, in a panel `[x, y, w, h]` whose tabs stand at `tabs_top`.
    pub fn inspector(panel: Rect, tabs_top: f32) -> Sheet {
        let [x, y, w, h] = panel;
        let sheet_top = tabs_top + TAB_HEIGHT;
        let top = sheet_top + 2.0;
        Sheet {
            sheet: [x + 10.0, sheet_top, w - 20.0, y + h - sheet_top - 10.0],
            content: [x + 11.0, top, w - 22.0, (y + h - top - 11.0).max(0.0)],
            text_x: x + 24.0,
            first_baseline: top + 18.0,
        }
    }

    /// How tall the content's room is.
    pub fn seen(&self) -> f32 {
        self.content[3]
    }

    /// How far down from the content's top its first baseline is.
    fn above_first(&self) -> f32 {
        self.first_baseline - self.content[1]
    }

    /// How tall lines are on this sheet, from its content's top to under the last: the
    /// advance after the last line leaves room for its letters' tails.
    pub fn lines_height(&self, lines: &[Line]) -> f32 {
        self.above_first() + lines.iter().map(|l| l.advance).sum::<f32>()
    }

    /// How tall a table of `rows` is on this sheet, heading and all, from its content's top
    /// to under the last row.
    pub fn table_height(&self, rows: usize) -> f32 {
        let last = TABLE_FIRST + rows.saturating_sub(1) as f32 * TABLE_ROW;
        self.above_first() + if rows == 0 { 0.0 } else { last } + UNDER_LAST
    }
}

/// How far content `full` tall may scroll in a room `seen` tall.
pub fn most_scroll(full: f32, seen: f32) -> f32 {
    (full - seen).max(0.0)
}

/// The scrollbar's thumb: its least height, how far in from the content's right, how wide.
const THUMB_LEAST: f32 = 30.0;
const THUMB_IN: f32 = 7.0;
const THUMB_WIDTH: f32 = 4.0;

/// The scrollbar's thumb, where content `full` tall is scrolled by `scroll`; None when it all
/// fits.
pub fn thumb(sheet: &Sheet, full: f32, scroll: f32) -> Option<Rect> {
    let seen = sheet.seen();
    if full <= seen {
        return None;
    }
    let [x, top, w, _] = sheet.content;
    let height = (seen * seen / full).max(THUMB_LEAST);
    let y = top + (seen - height) * scroll / most_scroll(full, seen).max(1.0);
    Some([x + w - THUMB_IN, y, THUMB_WIDTH, height])
}

/// How a panel's edge that drags stands: at rest, the pointer over it, or dragged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Resting,
    Hovered,
    Dragged,
}

/// The dots that say a panel's edge drags: their radius, and from one to the next.
const GRIP_DOT: f32 = 1.4;
const GRIP_STEP: f32 = 6.0;

/// The panel's ground and one line, the edge that parts it from the graph and drags: its left
/// edge when `upright`, else its top edge; none at the window's edges. Three dots `grip-inset`
/// inside it, lighter with the pointer over it, the edge in `selected` while dragged
/// (UI-ENGINE-LINE-01).
pub fn ground(pic: &mut Picture, panel: Rect, upright: bool, edge: Edge) {
    let [x, y, w, h] = panel;
    let ground = pic.plain(Look::solid(GROUND));
    pic.fan(&corners(panel), ground);
    let (from, to) = if upright {
        ([x, y], [x, y + h])
    } else {
        ([x, y], [x + w, y])
    };
    let line = pic.plain(Look::solid(if edge == Edge::Dragged {
        SELECTED
    } else {
        AREA_LINE
    }));
    pic.line(&[from, to], LINE_WIDTH, line);
    let dot = pic.plain(Look::solid(if edge == Edge::Resting {
        TEXT_DIM
    } else {
        TEXT
    }));
    for i in [-1.0, 0.0, 1.0] {
        let at = if upright {
            [x + GRIP_INSET, y + h / 2.0 + i * GRIP_STEP]
        } else {
            [x + w / 2.0 + i * GRIP_STEP, y + GRIP_INSET]
        };
        pic.fan(&circle(at, GRIP_DOT), dot);
    }
}

/// A soft shadow under what stands over the graph: its shape, `drop` below, its corners of
/// `radius`, its edge soft as a Gaussian of deviation `shadow-blur`, worked out for each pixel
/// on the GPU (spec/tokens.md `shadow`). The panels' have no drop, and as they never overlap,
/// theirs drawn each before any panel are one shape's (UI-ENGINE-LINE-02). One quad: measured
/// on `stress` with Devices on, as fast as no shadow within noise; rings of growing alpha, tried
/// before it, took a link carried 36 to 44 ms a frame with llvmpipe, this 28 to 32 (f8ba8eb).
/// Every panel casting it, measured on `stress` with all three panels on, three runs each
/// against 08ea52a's: frames 0.3 to 1 ms slower on the GPU (carry p95 9.0 to 9.3 ms, against 7.1
/// to 8.4), 1 to 2 with llvmpipe (zoom 18.3 to 18.9, against 16.8 to 18.2), all within budget.
pub fn shadow(pic: &mut Picture, [x, y, w, h]: Rect, radius: f32, drop: f32) {
    let sigma = SHADOW_BLUR;
    let caster = [x, y + drop, w, h];
    let look = pic.plain(Look::shadow(SHADOW, SHADOW_ALPHA, caster, radius, sigma));
    // as far out as the Gaussian reaches: three sigmas
    let reach = 3.0 * sigma;
    pic.fan(
        &corners([
            caster[0] - reach,
            caster[1] - reach,
            w + 2.0 * reach,
            h + 2.0 * reach,
        ]),
        look,
    );
}

/// A label of the window's, never dimmed.
#[allow(clippy::too_many_arguments)]
pub fn label(
    pic: &mut Picture,
    text: &str,
    face: Face,
    size: f32,
    colour: Colour,
    at: [f32; 2],
    width: f32,
    clip: Option<Rect>,
) {
    if text.is_empty() {
        return;
    }
    pic.labels
        .push(Label::new(text, face, size, colour, at, width).clip(clip));
}

/// A tab's edge: up its left side, round its top, down its right side.
fn tab_edge(x: f32, top: f32, w: f32, bottom: f32) -> Vec<[f32; 2]> {
    let r = 5.0;
    let mut edge = vec![[x, bottom]];
    let corners = [([x + r, top + r], 2.0f32), ([x + w - r, top + r], 3.0)];
    for (c, quarter) in corners {
        for s in 0..=6 {
            let a = (quarter + s as f32 / 6.0) * std::f32::consts::FRAC_PI_2;
            edge.push([c[0] + a.cos() * r, c[1] + a.sin() * r]);
        }
    }
    edge.push([x + w, bottom]);
    edge
}

/// The tabs at `top` from `x`, `height` high, each with how many it holds where it has a
/// count; the shown one joined to the sheet under it, the others behind. Where each tab is, to
/// click.
pub fn tabs(
    pic: &mut Picture,
    sheet: &Sheet,
    [x, top]: [f32; 2],
    height: f32,
    tabs: &[(String, bool)],
) -> Vec<Rect> {
    let bottom = top + height;
    let baseline = bottom - 9.0;
    let mut places = Vec::new();
    let mut tx = x;
    for (text, _) in tabs {
        let w = tracked_width(text, TAB_SIZE) + 24.0;
        places.push([tx, top, w, height]);
        tx += w + 2.0;
    }
    // the tabs behind, the sheet over them, the shown tab over the sheet's top line, so no line
    // stands where it meets the sheet
    let line = pic.plain(Look::solid(AREA_LINE));
    let behind = pic.plain(Look::solid(TAB_BEHIND));
    for ((text, shown), place) in tabs.iter().zip(&places) {
        if !shown {
            let [tx, _, w, _] = *place;
            let edge = tab_edge(tx, top, w, bottom);
            pic.fan(&edge, behind);
            pic.line(&closed(edge), 1.0, line);
            tab_label(pic, text, *place, baseline, TEXT_DIM);
        }
    }
    let ground = pic.plain(Look::solid(SHEET));
    pic.fan(&corners(sheet.sheet), ground);
    pic.line(&closed(corners(sheet.sheet).to_vec()), 1.0, line);
    for ((text, shown), place) in tabs.iter().zip(&places) {
        if *shown {
            let [tx, _, w, _] = *place;
            pic.fan(&tab_edge(tx, top, w, bottom + 1.0), ground);
            pic.line(&tab_edge(tx, top, w, bottom), 1.0, line);
            tab_label(pic, text, *place, baseline, TEXT);
        }
    }
    places
}

/// A tab's word, in `colour`: the shown tab's in `text`, the others' in `text-dim`.
fn tab_label(pic: &mut Picture, text: &str, [x, _, w, _]: Rect, baseline: f32, colour: Colour) {
    label(
        pic,
        text,
        Face::MonoTracked,
        TAB_SIZE,
        colour,
        [x + 12.0, baseline],
        w,
        None,
    );
}

/// The content's lines from `scroll` down, held to the sheet; only those in sight are drawn.
pub fn content(pic: &mut Picture, sheet: &Sheet, lines: &[Line], scroll: f32) {
    let [_, top, _, seen] = sheet.content;
    let mut y = sheet.first_baseline - scroll;
    for line in lines {
        if y > top - LINE && y < top + seen + LINE {
            let mut x = sheet.text_x + line.x;
            let n = line.pieces.len();
            let (face, size) = if line.heading {
                (Face::MonoTracked, TAB_SIZE)
            } else {
                (Face::Mono, SIZE)
            };
            for (i, (text, colour)) in line.pieces.iter().enumerate() {
                label(
                    pic,
                    text,
                    face,
                    size,
                    *colour,
                    [x, y],
                    f32::MAX,
                    Some(sheet.content),
                );
                if i + 1 < n {
                    x += piece_x(text);
                }
            }
        }
        y += line.advance;
    }
}

/// The window's edge a panel stands against: the inspector at the right, Under the hood at the
/// bottom (UI-ENGINE-INSPECT-01, UI-ENGINE-UTH-01).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Right,
    Bottom,
}

/// How far from its inner edge a press still takes the edge.
const EDGE_REACH: f32 = 4.0;

/// What the inspector and Under the hood share: on or off, its size within its least and half
/// the window, dragged wider by its inner edge, its own scrolling, and where it was drawn last,
/// to answer the pointer (BEHAVIOR-ENGINE-INSPECT-01..04, BEHAVIOR-ENGINE-UTH-01..04).
#[derive(Clone, Debug)]
pub struct PanelFrame {
    /// On, size and tab: kept between runs (BEHAVIOR-ENGINE-INSPECT-06, UTH-05).
    pub(super) panel: Panel,
    pub(super) scroll: Scroll,
    side: Side,
    /// `inspector-min`, `uth-min`; the most is half the window.
    least: f32,
    /// What the window is drawn at, `font-size`'s share of 11 px: its size kept in the
    /// window's pixels, whatever it (INTEGRATION-DESKTOP-FONTS-03).
    zoom: f32,
    resizing: bool,
    /// Whether the pointer is over its edge, to light the dots there (UI-ENGINE-LINE-01).
    edge_hovered: bool,
    /// Where it was drawn last.
    pub(super) drawn_at: Rect,
}

impl PanelFrame {
    pub fn new(panel: Panel, side: Side, least: f32) -> PanelFrame {
        PanelFrame {
            panel,
            scroll: Scroll::default(),
            side,
            least,
            zoom: 1.0,
            resizing: false,
            edge_hovered: false,
            drawn_at: [0.0; 4],
        }
    }

    /// Laid out in a window drawn `zoom` times as large: its size, kept in the window's pixels,
    /// given and taken in the window's own units (INTEGRATION-DESKTOP-FONTS-03).
    pub fn zoomed(&mut self, zoom: f32) {
        self.zoom = zoom;
    }

    /// On, size and tab, as kept between runs (BEHAVIOR-ENGINE-INSPECT-06, UTH-05).
    pub fn panel(&self) -> &Panel {
        &self.panel
    }

    pub fn toggle(&mut self) {
        self.panel.on = !self.panel.on;
    }

    /// Turned on or off (BEHAVIOR-ENGINE-PANELS-01).
    pub fn set_on(&mut self, on: bool) {
        self.panel.on = on;
    }

    /// The window's length across it: its width for the right side, its height for the bottom.
    fn across(&self, window: [f32; 2]) -> f32 {
        match self.side {
            Side::Right => window[0],
            Side::Bottom => window[1],
        }
    }

    /// Its size in a window, `before` of it taken across from the far side (the toolbar and
    /// Devices' band, over Under the hood): as set, within its least and half of what is left;
    /// none when off (BEHAVIOR-ENGINE-INSPECT-02, UTH-02, `uth-max`, BEHAVIOR-CONFIG-BAD-01).
    pub fn size(&self, window: [f32; 2], before: f32) -> f32 {
        if !self.panel.on {
            return 0.0;
        }
        (self.panel.size / self.zoom)
            .max(self.least)
            .min((self.across(window) - before) / 2.0)
    }

    /// Whether a point is on it, its inner edge's reach included.
    pub fn over(&self, p: [f32; 2]) -> bool {
        let [x, y, w, h] = self.drawn_at;
        let reach = match self.side {
            Side::Right => [x - EDGE_REACH, y, w + EDGE_REACH, h],
            Side::Bottom => [x, y - EDGE_REACH, w, h + EDGE_REACH],
        };
        self.panel.on && inside(p, reach)
    }

    /// Whether a point is on its inner edge: the inspector's left, Under the hood's top.
    pub fn on_edge(&self, p: [f32; 2]) -> bool {
        let [x, y, ..] = self.drawn_at;
        let away = match self.side {
            Side::Right => (p[0] - x).abs(),
            Side::Bottom => (p[1] - y).abs(),
        };
        self.over(p) && away <= EDGE_REACH
    }

    /// Whether the pointer is to be the resize cursor: over its edge, or while that edge is
    /// dragged (INTEGRATION-DESKTOP-CURSOR-02).
    pub fn resizes(&self, p: [f32; 2]) -> bool {
        self.resizing || self.on_edge(p)
    }

    /// The pointer moved to `p`, or left the window (None): true when whether it is over the
    /// edge changed, so the edge is to be drawn again.
    pub fn hover_edge(&mut self, p: Option<[f32; 2]>) -> bool {
        let over = p.is_some_and(|p| self.on_edge(p));
        std::mem::replace(&mut self.edge_hovered, over) != over
    }

    /// How its edge stands now (UI-ENGINE-LINE-01).
    pub fn edge(&self) -> Edge {
        if self.resizing {
            Edge::Dragged
        } else if self.edge_hovered {
            Edge::Hovered
        } else {
            Edge::Resting
        }
    }

    /// A press on its edge starts dragging it; true when it did.
    pub fn press_edge(&mut self, p: [f32; 2]) -> bool {
        self.resizing = self.on_edge(p);
        self.resizing
    }

    /// The pointer moved while pressed: its edge or the thumb follows. True when it did.
    /// `before` as for its size.
    pub fn drag_to(&mut self, p: [f32; 2], window: [f32; 2], before: f32) -> bool {
        if self.resizing {
            let (at, across) = match self.side {
                Side::Right => (p[0], window[0]),
                Side::Bottom => (p[1], window[1]),
            };
            self.panel.size =
                (across - at).max(self.least).min((across - before) / 2.0) * self.zoom;
            return true;
        }
        self.scroll.drag(p)
    }

    pub fn release(&mut self) -> bool {
        std::mem::take(&mut self.resizing) | self.scroll.release()
    }

    /// The wheel over it scrolls it, not the graph (BEHAVIOR-ENGINE-INSPECT-04, UTH-04).
    pub fn wheel(&mut self, lines: f32, pixels: f32) {
        self.scroll.wheel(lines, pixels);
    }
}

/// A sheet's own scrolling (BEHAVIOR-ENGINE-INSPECT-04, UTH-04): how far it is scrolled,
/// moved by the wheel or by dragging the scrollbar's thumb.
#[derive(Clone, Debug, Default)]
pub struct Scroll {
    pub offset: f32,
    /// While the thumb is dragged: where the pointer and the offset were.
    grab: Option<(f32, f32)>,
    /// The sheet and how tall its content was, as last drawn.
    sheet: Option<Sheet>,
    full: f32,
}

impl Scroll {
    /// As drawn now: the sheet and its content's height; the offset kept within them.
    pub fn fit(&mut self, sheet: Sheet, full: f32) {
        self.sheet = Some(sheet);
        self.full = full;
        self.offset = self.offset.clamp(0.0, self.most());
    }

    /// How far it can go.
    pub fn most(&self) -> f32 {
        self.sheet.map_or(0.0, |s| most_scroll(self.full, s.seen()))
    }

    pub fn at_end(&self) -> bool {
        self.offset >= self.most() - 0.5
    }

    pub fn to_top(&mut self) {
        self.offset = 0.0;
    }

    /// The wheel: by lines of a wheel's steps, or by a touchpad's pixels.
    pub fn wheel(&mut self, lines: f32, pixels: f32) {
        let by = pixels - lines * WHEEL_LINES * LINE;
        self.offset = (self.offset + by).clamp(0.0, self.most());
    }

    /// A press on the thumb takes it.
    pub fn press(&mut self, p: [f32; 2]) -> bool {
        let Some(sheet) = &self.sheet else {
            return false;
        };
        match thumb(sheet, self.full, self.offset) {
            Some([x, y, w, h]) if inside(p, [x - 4.0, y, w + 8.0, h]) => {
                self.grab = Some((p[1], self.offset));
                true
            }
            _ => false,
        }
    }

    /// The pointer moved with the thumb taken: the content follows. True when it did.
    pub fn drag(&mut self, p: [f32; 2]) -> bool {
        let (Some((from, offset)), Some(sheet)) = (self.grab, &self.sheet) else {
            return false;
        };
        let seen = sheet.seen();
        let track = seen - thumb(sheet, self.full, offset).map_or(seen, |t| t[3]);
        if track > 0.0 {
            self.offset = (offset + (p[1] - from) * self.most() / track).clamp(0.0, self.most());
        }
        true
    }

    pub fn release(&mut self) -> bool {
        self.grab.take().is_some()
    }

    /// The scrollbar, when what is shown is taller than its room.
    pub fn draw(&self, pic: &mut Picture) {
        if let Some(sheet) = &self.sheet
            && let Some([x, y, w, h]) = thumb(sheet, self.full, self.offset)
        {
            let e = pic.plain(Look::solid(SCROLLBAR));
            pic.fan(&rounded_rect(x, y, w, h, 2.0), e);
        }
    }
}

/// A table's column: its heading and its width; the last takes what is left.
pub type Column = (&'static str, f32);

/// The first row's baseline under a table's heading, and a row's height.
const TABLE_FIRST: f32 = 22.0;
/// The line under a table's heading, from the heading's baseline: what the rows go under.
const HEADING_LINE: f32 = 7.0;
pub(crate) const TABLE_ROW: f32 = 17.0;
/// The rule under a table's heading, from the heading's baseline.
const HEADING_RULE: f32 = 6.0;
/// A row's top above its baseline; room under the last row's baseline.
const ROW_ABOVE: f32 = 12.0;
const UNDER_LAST: f32 = 8.0;
/// A table's words end this far in from the sheet's right; a cell's this far before the next.
pub const TABLE_RIGHT: f32 = 26.0;
const CELL_GAP: f32 = 10.0;
/// The selected row's mark: past the text each side; its bar at the left.
const MARK_OUT: f32 = 8.0;
const MARK_BAR: f32 = 3.0;

/// A table on the sheet from `scroll` down: a heading row, then a row each, a cell cut with
/// `…` where it is too long; the `selected` row marked. Only rows in sight are drawn. Where each
/// cell cut in sight is, and its whole text, for its tooltip (UI-ENGINE-UTH-01).
pub fn table(
    pic: &mut Picture,
    sheet: &Sheet,
    columns: &[Column],
    rows: &[Vec<String>],
    selected: Option<usize>,
    scroll: f32,
) -> Vec<(Rect, String)> {
    let [cx, top, cw, seen] = sheet.content;
    let x = sheet.text_x;
    let width = sheet.content[2] - TABLE_RIGHT;
    // the heading stays where it is; the rows scroll under it, held below its line
    let heading = sheet.first_baseline;
    let rows_top = heading + HEADING_LINE;
    let rows_clip = [cx, rows_top, cw, (top + seen - rows_top).max(0.0)];
    let mut lefts = Vec::new();
    let mut at = x;
    for (_, w) in columns {
        lefts.push(at);
        at += w;
    }
    let cell_width = |i: usize| {
        if i + 1 == columns.len() {
            (x + width - lefts[i] - CELL_GAP).max(CELL_GAP)
        } else {
            columns[i].1 - CELL_GAP
        }
    };
    let clip = Some(sheet.content);
    for (i, (name, _)) in columns.iter().enumerate() {
        label(
            pic,
            name,
            Face::MonoTracked,
            crate::tokens::SIZE_HEADING,
            TEXT_DIM,
            [lefts[i], heading],
            cell_width(i),
            clip,
        );
    }
    let line = pic.plain(Look::solid(AREA_LINE));
    pic.line(
        &[
            [x, heading + HEADING_RULE],
            [x + width, heading + HEADING_RULE],
        ],
        1.0,
        line,
    );
    let marked = pic.plain(Look::of(crate::tokens::SELECTED, 0.18, [0.0, 0.0]));
    let bar = pic.plain(Look::solid(crate::tokens::SELECTED));
    pic.clip(Some(rows_clip));
    let mut cut = Vec::new();
    for (r, row) in rows.iter().enumerate() {
        let y = heading + TABLE_FIRST + r as f32 * TABLE_ROW - scroll;
        if y < top - TABLE_ROW || y > top + seen + TABLE_ROW {
            continue;
        }
        if selected == Some(r) {
            let [rx, ry, rw, rh] = [
                x - MARK_OUT,
                y - ROW_ABOVE,
                width + 2.0 * MARK_OUT,
                TABLE_ROW,
            ];
            pic.fan(
                &[[rx, ry], [rx + rw, ry], [rx + rw, ry + rh], [rx, ry + rh]],
                marked,
            );
            pic.fan(
                &[
                    [rx, ry],
                    [rx + MARK_BAR, ry],
                    [rx + MARK_BAR, ry + rh],
                    [rx, ry + rh],
                ],
                bar,
            );
        }
        for (i, cell) in row.iter().enumerate().take(columns.len()) {
            label(
                pic,
                cell,
                Face::Mono,
                SIZE,
                TEXT,
                [lefts[i], y],
                cell_width(i),
                Some(rows_clip),
            );
            if mono_width(cell, SIZE) > cell_width(i) {
                let cell = [lefts[i], y - ROW_ABOVE, cell_width(i), TABLE_ROW];
                if let Some(seen) = overlap(cell, rows_clip) {
                    cut.push((seen, row[i].clone()));
                }
            }
        }
    }
    pic.clip(clip);
    cut
}

/// The part two rectangles share, if any.
fn overlap(a: Rect, b: Rect) -> Option<Rect> {
    let (left, top) = (a[0].max(b[0]), a[1].max(b[1]));
    let (right, bottom) = (
        (a[0] + a[2]).min(b[0] + b[2]),
        (a[1] + a[3]).min(b[1] + b[3]),
    );
    (right > left && bottom > top).then_some([left, top, right - left, bottom - top])
}

/// The row of a table under a point, if one is.
pub fn table_row(sheet: &Sheet, scroll: f32, rows: usize, p: [f32; 2]) -> Option<usize> {
    let rows_top = sheet.first_baseline + HEADING_LINE;
    if !inside(p, sheet.content) || p[1] < rows_top {
        return None;
    }
    let first_top = sheet.first_baseline - scroll + TABLE_FIRST - ROW_ABOVE;
    let r = ((p[1] - first_top) / TABLE_ROW).floor();
    (r >= 0.0 && (r as usize) < rows).then_some(r as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn values_as_a_line_shows_them() {
        assert_eq!(value_text(&json!("running")), "running");
        assert_eq!(value_text(&Value::Null), "null");
        assert_eq!(value_text(&json!(true)), "true");
        assert_eq!(value_text(&json!(["r", "w"])), r#"["r", "w"]"#);
        assert_eq!(
            value_text(&json!({ "mediaType": "audio", "rate": 48000 })),
            r#"{"mediaType": "audio", "rate": 48000}"#
        );
    }

    #[test]
    fn a_long_value_goes_on_under_itself() {
        assert_eq!(wrap("short", 10), ["short"]);
        assert_eq!(
            wrap(r#"["input-ports", "output-ports", "state"]"#, 20),
            [r#"["input-ports","#, r#""output-ports","#, r#""state"]"#]
        );
        assert_eq!(
            wrap("abcdefghij", 4),
            ["abcd", "efgh", "ij"],
            "no place to break"
        );
    }
}
