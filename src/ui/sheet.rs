//! What the inspector and Under the hood share: a panel with a caption, classic tabs joined to
//! a sheet, lines of mono text on the sheet that scroll on their own with a scrollbar at the
//! right, values written as PipeWire gives them (UI-ENGINE-INSPECT-02, 03, UTH-01). Sizes and
//! colours as the approved mockups have them (`design/ui/engine/inspector.py`, `uth.py`).

use crate::render::picture::{
    Face, Label, Look, Owner, Picture, Rect, circle, closed, rounded_rect,
};
use crate::render::text::{MONO_ADVANCE, TRACKING};
use crate::tokens::{AREA_LINE, Colour, TEXT, TEXT_DIM};
use serde_json::Value;

/// The panel's ground, the sheet's and a tab's behind it; the scrollbar.
pub const GROUND: Colour = Colour([0.125, 0.133, 0.149]);
pub const SHEET: Colour = Colour([0.165, 0.176, 0.2]);
const TAB_BEHIND: Colour = Colour([0.11, 0.118, 0.133]);
const THUMB: Colour = Colour([0.29, 0.306, 0.337]);

/// The sheet's text: its size, a line, the room under a key and its value.
pub const SIZE: f32 = 9.5;
pub const LINE: f32 = 14.0;
pub const ROW_GAP: f32 = 3.0;
const TAB_SIZE: f32 = 10.0;
const TAB_HEIGHT: f32 = 26.0;
const CAPTION_SIZE: f32 = 9.0;

/// How wide a text of mono letters is at `size`.
pub fn mono_width(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * size * MONO_ADVANCE
}

fn tracked_width(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * size * (MONO_ADVANCE + TRACKING)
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

/// A text in lines of at most `columns` letters: broken after a `, ` or a space where one is
/// in the line's second half, else where the line is full.
pub fn wrap(text: &str, columns: usize) -> Vec<String> {
    let columns = columns.max(1);
    let mut lines = Vec::new();
    let mut line: Vec<char> = Vec::new();
    for c in text.chars() {
        if line.len() == columns {
            let s: String = line.iter().collect();
            let cut = s
                .rfind(", ")
                .max(s.rfind(' '))
                .map(|b| s[..b].chars().count());
            match cut {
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

/// The letters of the sheet's text that fit in `width`.
pub fn columns(width: f32) -> usize {
    (width / (SIZE * MONO_ADVANCE)).floor().max(1.0) as usize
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
}

impl Line {
    pub fn text(x: f32, text: impl Into<String>, colour: Colour, advance: f32) -> Line {
        Line {
            x,
            pieces: vec![(text.into(), colour)],
            advance,
            fold: None,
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
    /// The sheet of a panel `[x, y, w, h]` whose tabs stand at `tabs_top`.
    pub fn of(panel: Rect, tabs_top: f32) -> Sheet {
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
}

/// How far content `full` tall may scroll in a room `seen` tall.
pub fn most_scroll(full: f32, seen: f32) -> f32 {
    (full - seen).max(0.0)
}

/// The scrollbar's thumb, where content `full` tall is scrolled by `scroll`; None when it all
/// fits.
pub fn thumb(sheet: &Sheet, full: f32, scroll: f32) -> Option<Rect> {
    let seen = sheet.seen();
    if full <= seen {
        return None;
    }
    let [x, top, w, _] = sheet.content;
    let height = (seen * seen / full).max(30.0);
    let y = top + (seen - height) * scroll / most_scroll(full, seen).max(1.0);
    Some([x + w - 7.0, y, 4.0, height])
}

/// The panel's ground, its border, and the edge that drags at its side (at `edge_x`, running
/// the panel's height when `upright`, else its width).
pub fn ground(pic: &mut Picture, panel: Rect, upright: bool) {
    let [x, y, w, h] = panel;
    let ground = pic.plain(Look::solid(GROUND));
    pic.fan(&[[x, y], [x + w, y], [x + w, y + h], [x, y + h]], ground);
    let line = pic.plain(Look::solid(AREA_LINE));
    pic.line(
        &closed(vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]]),
        1.0,
        line,
    );
    let strip = pic.plain(Look::solid(SHEET));
    let dot = pic.plain(Look::solid(TEXT_DIM));
    if upright {
        pic.fan(
            &[
                [x - 3.0, y],
                [x + 3.0, y],
                [x + 3.0, y + h],
                [x - 3.0, y + h],
            ],
            strip,
        );
        for i in 0..3 {
            pic.fan(&circle([x, y + h / 2.0 - 8.0 + i as f32 * 8.0], 1.6), dot);
        }
    } else {
        pic.fan(
            &[
                [x, y - 3.0],
                [x + w, y - 3.0],
                [x + w, y + 3.0],
                [x, y + 3.0],
            ],
            strip,
        );
        for i in 0..3 {
            pic.fan(&circle([x + w / 2.0 - 8.0 + i as f32 * 8.0, y], 1.6), dot);
        }
    }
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
    pic.labels.push(Label {
        text: text.to_string(),
        face,
        size,
        colour,
        x: at[0],
        baseline: at[1],
        width,
        to_left: false,
        centred: false,
        owner: Owner::Nobody,
        tip: false,
        wrap: false,
        clip,
    });
}

/// The panel's caption: «INSPECTOR», «UNDER THE HOOD».
pub fn caption(pic: &mut Picture, panel: Rect, text: &str) {
    let [x, y, w, _] = panel;
    label(
        pic,
        text,
        Face::MonoTracked,
        CAPTION_SIZE,
        TEXT_DIM,
        [x + 14.0, y + 22.0],
        w - 28.0,
        None,
    );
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

/// The tabs at `top` from `x`, each with how many it holds where it has a count; the shown one
/// joined to the sheet under it, the others behind. Where each tab is, to click.
pub fn tabs(
    pic: &mut Picture,
    sheet: &Sheet,
    x: f32,
    top: f32,
    tabs: &[(String, bool)],
) -> Vec<Rect> {
    let bottom = top + TAB_HEIGHT;
    let mut places = Vec::new();
    let mut tx = x;
    for (text, _) in tabs {
        let w = tracked_width(text, TAB_SIZE) + 24.0;
        places.push([tx, top, w, TAB_HEIGHT]);
        tx += w + 2.0;
    }
    let line = pic.plain(Look::solid(AREA_LINE));
    let behind = pic.plain(Look::solid(TAB_BEHIND));
    for ((text, shown), [tx, _, w, _]) in tabs.iter().zip(&places) {
        if !shown {
            let edge = tab_edge(*tx, top, *w, bottom);
            pic.fan(&edge, behind);
            pic.line(&closed(edge), 1.0, line);
            label(
                pic,
                text,
                Face::MonoTracked,
                TAB_SIZE,
                TEXT_DIM,
                [tx + 12.0, top + 17.0],
                *w,
                None,
            );
        }
    }
    let [sx, sy, sw, sh] = sheet.sheet;
    let ground = pic.plain(Look::solid(SHEET));
    pic.fan(
        &[[sx, sy], [sx + sw, sy], [sx + sw, sy + sh], [sx, sy + sh]],
        ground,
    );
    pic.line(
        &closed(vec![
            [sx, sy],
            [sx + sw, sy],
            [sx + sw, sy + sh],
            [sx, sy + sh],
        ]),
        1.0,
        line,
    );
    for ((text, shown), [tx, _, w, _]) in tabs.iter().zip(&places) {
        if *shown {
            // over the sheet's top line: no line where the tab meets the sheet
            let edge = tab_edge(*tx, top, *w, bottom + 1.0);
            pic.fan(&edge, ground);
            pic.line(&tab_edge(*tx, top, *w, bottom), 1.0, line);
            label(
                pic,
                text,
                Face::MonoTracked,
                TAB_SIZE,
                TEXT,
                [tx + 12.0, top + 17.0],
                *w,
                None,
            );
        }
    }
    places
}

/// The content's lines from `scroll` down, held to the sheet; only those in sight are drawn.
pub fn content(pic: &mut Picture, sheet: &Sheet, lines: &[Line], scroll: f32) {
    let [_, top, _, seen] = sheet.content;
    let mut y = sheet.first_baseline - scroll;
    for line in lines {
        if y > top - LINE && y < top + seen + LINE {
            let mut x = sheet.text_x + line.x;
            let n = line.pieces.len();
            for (i, (text, colour)) in line.pieces.iter().enumerate() {
                label(
                    pic,
                    text,
                    Face::Mono,
                    SIZE,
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

/// The scrollbar, when what is shown is taller than its room.
pub fn scrollbar(pic: &mut Picture, sheet: &Sheet, full: f32, scroll: f32) {
    if let Some([x, y, w, h]) = thumb(sheet, full, scroll) {
        let e = pic.plain(Look::solid(THUMB));
        pic.fan(&rounded_rect(x, y, w, h, 2.0), e);
    }
}

/// How tall the lines are, from the first baseline to under the last, as `content` counts it.
pub fn height(lines: &[Line]) -> f32 {
    lines.iter().map(|l| l.advance).sum::<f32>() + 18.0
}

pub fn inside(p: [f32; 2], [x, y, w, h]: Rect) -> bool {
    p[0] >= x && p[0] <= x + w && p[1] >= y && p[1] <= y + h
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
