//! Under the hood: what is deeper than the graph, all PipeWire knows, as it has it, in tables,
//! at the window's bottom (spec/ui/engine.md «Under the hood», spec/behavior/engine.md «Under
//! the hood»). PW-TOP and the profiler's part of PROBLEMS come with the profiler.

use super::inspector;
use super::sheet::{self, Column, Line, Scroll, Sheet};
use crate::config::{Panel, UTH_TABS};
use crate::model::{Kind, Objects};
use crate::pipewire::events::Event;
use crate::render::picture::{Picture, Rect};
use crate::tokens::{AREA_TITLE, TEXT, TEXT_DIM};
use serde_json::Value;
use std::collections::VecDeque;

/// `uth-min`; `uth-max` is half the window.
const LOWEST: f32 = 160.0;
/// How far from its top edge a press still takes the edge.
const EDGE_REACH: f32 = 4.0;
/// SYSTEM's lines and the room under a section, as the approved mockup has them.
const SYSTEM_LINE: f32 = 15.0;
const SECTION_GAP: f32 = 12.0;

const OBJECTS: [Column; 5] = [
    ("ID", 60.0),
    ("TYPE", 250.0),
    ("VERSION", 80.0),
    ("SERIAL", 80.0),
    ("NAME", 0.0),
];
const EVENTS: [Column; 5] = [
    ("TIME", 130.0),
    ("EVENT", 90.0),
    ("TYPE", 80.0),
    ("ID", 60.0),
    ("WHAT", 0.0),
];
const PROBLEMS: [Column; 4] = [
    ("TYPE", 90.0),
    ("ID", 60.0),
    ("STATE", 80.0),
    ("PIPEWIRE SAYS", 0.0),
];

/// A section of SYSTEM: its heading, its keys and values, the column it stands in.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub title: String,
    pub items: Vec<(String, Value)>,
    pub column: usize,
}

/// A metadata's entries by its name, `settings` or `default`: a key and its value each, the
/// key after its subject where that isn't 0.
fn metadata(objects: &Objects, name: &str) -> Option<Vec<(String, Value)>> {
    let o = objects
        .of(Kind::Metadata)
        .find(|o| o.prop("metadata.name").as_deref() == Some(name))?;
    Some(
        o.raw["metadata"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|e| {
                let key = sheet::value_text(&e["key"]);
                let key = match e["subject"].as_u64() {
                    Some(0) | None => key,
                    Some(s) => format!("{s} {key}"),
                };
                (key, e["value"].clone())
            })
            .collect(),
    )
}

/// The session manager's client: WirePlumber's own, the first of them, not its export client.
fn session_manager(objects: &Objects) -> Option<&crate::model::Object> {
    objects
        .of(Kind::Client)
        .find(|c| c.prop_true("wireplumber.daemon") && !c.prop_true("wireplumber.export-core"))
}

/// SYSTEM: PipeWire's core, its fields and its properties; the `settings` and `default`
/// metadata; the session manager's client, its name and versions; nothing else
/// (UI-ENGINE-UTH-02).
pub fn system(objects: &Objects) -> Vec<Section> {
    let mut sections = Vec::new();
    if let Some(core) = objects.get(0) {
        let mut fields = vec![("id".to_string(), Value::from(0))];
        if let Value::Object(info) = core.info() {
            fields.extend(
                info.iter()
                    .filter(|(k, _)| *k != "props")
                    .map(|(k, v)| (k.clone(), v.clone())),
            );
        }
        sections.push(Section {
            title: "Core".into(),
            items: fields,
            column: 0,
        });
        sections.push(Section {
            title: "Core props".into(),
            items: inspector::props(core),
            column: 1,
        });
    }
    for (name, title) in [
        ("settings", "Metadata settings"),
        ("default", "Metadata default"),
    ] {
        if let Some(items) = metadata(objects, name) {
            sections.push(Section {
                title: title.into(),
                items,
                column: 2,
            });
        }
    }
    if let Some(client) = session_manager(objects) {
        let items = ["application.name", "application.version", "core.version"]
            .iter()
            .filter_map(|k| client.props().get(*k).map(|v| (k.to_string(), v.clone())))
            .collect();
        sections.push(Section {
            title: format!("Session manager (client {})", client.id),
            items,
            column: 0,
        });
    }
    sections
}

/// SYSTEM's sections as lines, a column at a time, each column `width` wide.
fn system_lines(sections: &[Section], width: f32) -> [Vec<Line>; 3] {
    let mut columns: [Vec<Line>; 3] = Default::default();
    for (c, lines) in columns.iter_mut().enumerate() {
        let x = c as f32 * width;
        for section in sections.iter().filter(|s| s.column == c) {
            lines.push(Line::heading(
                x,
                section.title.to_uppercase(),
                AREA_TITLE,
                18.0,
            ));
            for (k, v) in &section.items {
                let key_width = sheet::piece_x(k);
                let parts = sheet::wrap(
                    &sheet::value_text(v),
                    sheet::columns(width - key_width - 20.0),
                );
                for (i, part) in parts.into_iter().enumerate() {
                    let mut line = Line::text(x + key_width, part, TEXT, SYSTEM_LINE);
                    if i == 0 {
                        line.x = x;
                        line.pieces.insert(0, (k.clone(), TEXT_DIM));
                    }
                    lines.push(line);
                }
            }
            if let Some(last) = lines.last_mut() {
                last.advance += SECTION_GAP;
            }
        }
    }
    columns
}

/// OBJECTS: every object PipeWire lists, by id: its id, type, version, serial and name
/// (UI-ENGINE-UTH-03).
pub fn object_rows(objects: &Objects) -> Vec<(u32, Vec<String>)> {
    objects
        .all()
        .map(|o| {
            let cell = |v: &Value| match v {
                Value::Null => String::new(),
                other => sheet::value_text(other),
            };
            (
                o.id,
                vec![
                    o.id.to_string(),
                    cell(&o.raw["type"]),
                    cell(&o.raw["version"]),
                    cell(o.props().get("object.serial").unwrap_or(&Value::Null)),
                    o.listed_name().unwrap_or_default(),
                ],
            )
        })
        .collect()
}

/// PROBLEMS: only what PipeWire itself calls one: a node or a link in `error`, with its
/// reason (UI-ENGINE-UTH-06).
pub fn problem_rows(objects: &Objects) -> Vec<Vec<String>> {
    objects
        .all()
        .filter(|o| matches!(o.kind, Kind::Node | Kind::Link))
        .filter(|o| o.field("state").as_deref() == Some("error"))
        .map(|o| {
            vec![
                format!("{:?}", o.kind),
                o.id.to_string(),
                "error".into(),
                o.field("error").unwrap_or_default(),
            ]
        })
        .collect()
}

/// EVENTS: what PipeWire reported, as it came (UI-ENGINE-UTH-05).
pub fn event_rows(events: &VecDeque<Event>) -> Vec<Vec<String>> {
    events
        .iter()
        .map(|e| {
            vec![
                e.time.clone(),
                e.kind.word().into(),
                e.type_name.clone(),
                e.id.to_string(),
                e.what.clone(),
            ]
        })
        .collect()
}

/// What a press on Under the hood did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Press {
    /// Not on it.
    Missed,
    Taken,
    /// A row of OBJECTS: that object is to be selected (BEHAVIOR-ENGINE-UTH-03).
    Select(u32),
}

#[derive(Clone, Debug, Default)]
struct Drawn {
    panel: Rect,
    tabs: Vec<Rect>,
    sheet: Option<Sheet>,
    /// The objects of OBJECTS' rows, in order, while it is shown.
    rows: Vec<u32>,
}

/// Under the hood's state while Patchcord runs (BEHAVIOR-ENGINE-UTH-01..05).
pub struct UnderTheHood {
    /// On, height and tab: kept between runs (BEHAVIOR-ENGINE-UTH-05).
    pub panel: Panel,
    scroll: Scroll,
    resizing: bool,
    drawn: Drawn,
}

impl UnderTheHood {
    pub fn new(panel: Panel) -> UnderTheHood {
        UnderTheHood {
            panel,
            scroll: Scroll::default(),
            resizing: false,
            drawn: Drawn::default(),
        }
    }

    /// U (BEHAVIOR-ENGINE-UTH-01).
    pub fn toggle(&mut self) {
        self.panel.on = !self.panel.on;
    }

    /// Its height in a window `window` high: as set, within `uth-min` and half the window
    /// (BEHAVIOR-ENGINE-UTH-02).
    pub fn height(&self, window: f32) -> f32 {
        if !self.panel.on {
            return 0.0;
        }
        self.panel.size.max(LOWEST).min(window / 2.0)
    }

    /// Where it stands: the window's bottom, its whole width (UI-ENGINE-UTH-01).
    pub fn place(&self, window: [f32; 2]) -> Rect {
        let h = self.height(window[1]);
        [0.0, window[1] - h, window[0], h]
    }

    pub fn over(&self, p: [f32; 2]) -> bool {
        let [x, y, w, h] = self.drawn.panel;
        self.panel.on && sheet::inside(p, [x, y - EDGE_REACH, w, h + EDGE_REACH])
    }

    /// Whether the pointer is to be the resize cursor: over its top edge, or while that edge is
    /// dragged (INTEGRATION-DESKTOP-CURSOR-02).
    pub fn resizes(&self, p: [f32; 2]) -> bool {
        self.resizing || (self.over(p) && (p[1] - self.drawn.panel[1]).abs() <= EDGE_REACH)
    }

    pub fn press(&mut self, p: [f32; 2]) -> Press {
        if !self.over(p) {
            return Press::Missed;
        }
        let d = &self.drawn;
        if (p[1] - d.panel[1]).abs() <= EDGE_REACH {
            self.resizing = true;
        } else if let Some(i) = d.tabs.iter().position(|t| sheet::inside(p, *t)) {
            self.panel.tab = UTH_TABS[i].to_string();
            self.scroll.to_top();
        } else if self.scroll.press(p) {
        } else if let Some(sheet) = &d.sheet
            && let Some(r) = sheet::table_row(sheet, self.scroll.offset, d.rows.len(), p)
        {
            return Press::Select(d.rows[r]);
        }
        Press::Taken
    }

    /// The pointer moved while pressed: its edge or the thumb follows. True when it did.
    pub fn drag_to(&mut self, p: [f32; 2], window: [f32; 2]) -> bool {
        if self.resizing {
            self.panel.size = (window[1] - p[1]).max(LOWEST).min(window[1] / 2.0);
            return true;
        }
        self.scroll.drag(p)
    }

    pub fn release(&mut self) -> bool {
        std::mem::take(&mut self.resizing) | self.scroll.release()
    }

    /// The wheel over it scrolls it (BEHAVIOR-ENGINE-UTH-04).
    pub fn wheel(&mut self, lines: f32, pixels: f32) {
        self.scroll.wheel(lines, pixels);
    }

    /// Draws it at `panel`, from the objects and events as they are now
    /// (BEHAVIOR-ENGINE-UTH-04); the row of the `selected` object marked.
    pub fn draw(
        &mut self,
        pic: &mut Picture,
        panel: Rect,
        objects: &Objects,
        events: &VecDeque<Event>,
        selected: Option<u32>,
    ) {
        self.drawn = Drawn {
            panel,
            ..Drawn::default()
        };
        if !self.panel.on {
            return;
        }
        let [x, y, w, _] = panel;
        sheet::ground(pic, panel, false);
        sheet::caption(pic, panel, "UNDER THE HOOD");
        let objects_rows = object_rows(objects);
        let problems = problem_rows(objects);
        let tab = self.panel.tab.as_str();
        let names = [
            "SYSTEM".to_string(),
            format!("OBJECTS {}", objects_rows.len()),
            "PW-TOP".to_string(),
            format!("EVENTS {}", events.len()),
            format!("PROBLEMS {}", problems.len()),
        ];
        let tabs: Vec<(String, bool)> = names
            .into_iter()
            .zip(UTH_TABS)
            .map(|(n, t)| (n, t == tab))
            .collect();
        let top = y + 34.0;
        let sheet = Sheet::under(panel, top);
        let tab_places = sheet::tabs(pic, &sheet, [x + 12.0, top], sheet::UTH_TAB_HEIGHT, &tabs);
        let follow = self.scroll.at_end();
        let mut rows_ids = Vec::new();
        pic.clip(Some(sheet.content));
        match tab {
            "objects" => {
                let selected_row =
                    selected.and_then(|s| objects_rows.iter().position(|(id, _)| *id == s));
                let (ids, rows): (Vec<u32>, Vec<Vec<String>>) = objects_rows.into_iter().unzip();
                self.scroll.fit(sheet, sheet.table_height(rows.len()));
                sheet::table(
                    pic,
                    &sheet,
                    &OBJECTS,
                    &rows,
                    selected_row,
                    self.scroll.offset,
                );
                rows_ids = ids;
            }
            "events" => {
                let rows = event_rows(events);
                self.scroll.fit(sheet, sheet.table_height(rows.len()));
                // at the end, it stays at the end as events come
                if follow {
                    self.scroll.offset = self.scroll.most();
                }
                sheet::table(pic, &sheet, &EVENTS, &rows, None, self.scroll.offset);
            }
            "problems" => {
                self.scroll.fit(sheet, sheet.table_height(problems.len()));
                sheet::table(pic, &sheet, &PROBLEMS, &problems, None, self.scroll.offset);
            }
            "pw-top" => self.scroll.fit(sheet, 0.0),
            _ => {
                let column = (w - 48.0) / 3.0;
                let columns = system_lines(&system(objects), column);
                let full = columns
                    .iter()
                    .map(|c| sheet.lines_height(c))
                    .fold(0.0, f32::max);
                self.scroll.fit(sheet, full);
                for lines in &columns {
                    sheet::content(pic, &sheet, lines, self.scroll.offset);
                }
            }
        }
        self.scroll.draw(pic);
        pic.clip(None);
        self.drawn = Drawn {
            panel,
            tabs: tab_places,
            sheet: Some(sheet),
            rows: rows_ids,
        };
    }
}
