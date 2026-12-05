//! Under the hood: what is deeper than the graph, all PipeWire knows, as it has it, in tables,
//! at the window's bottom (spec/ui/engine.md «Under the hood», spec/behavior/engine.md «Under
//! the hood»).

use super::inspector;
use super::sheet::{self, Column, Line, Scroll, Sheet};
use crate::config::{Panel, UTH_TABS};
use crate::model::{Kind, Objects};
use crate::pipewire::events::Event;
use crate::pipewire::profiler::{Block, Point};
use crate::render::picture::{Picture, Rect};
use crate::tokens::{AREA_TITLE, TEXT, TEXT_DIM};
use serde_json::Value;
use std::collections::BTreeMap;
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
const TOP: [Column; 11] = [
    ("S", 30.0),
    ("ID", 50.0),
    ("QUANT", 70.0),
    ("RATE", 70.0),
    ("WAIT", 80.0),
    ("BUSY", 80.0),
    ("W/Q", 60.0),
    ("B/Q", 60.0),
    ("ERR", 50.0),
    ("FORMAT", 140.0),
    ("NAME", 0.0),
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

/// The profiler's latest cycle of each driver, by driver.
pub type Profile = BTreeMap<u32, Point>;

/// A driver's xruns, as `pw-top`'s ERR counts them: its own block's, else its cycle's.
fn driver_xruns(point: &Point) -> u32 {
    point.driver.xruns.unwrap_or(point.info.xruns)
}

/// PROBLEMS: only what PipeWire itself calls one: a node or a link in `error`, with its
/// reason; a driver's xruns from the profiler (UI-ENGINE-UTH-06).
pub fn problem_rows(objects: &Objects, profile: &Profile) -> Vec<Vec<String>> {
    let errors = objects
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
        });
    let xruns = profile.values().filter(|p| driver_xruns(p) > 0).map(|p| {
        vec![
            "Driver".into(),
            p.driver.id.to_string(),
            "xruns".into(),
            format!("{} (from the profiler, ERR)", driver_xruns(p)),
        ]
    });
    errors.chain(xruns).collect()
}

/// A time as `pw-top` prints it: `63.6us`, `1.2ms`; `---` when it isn't known, `+++` when it
/// went over the cycle.
fn time(active: bool, ns: Option<i64>) -> String {
    match ns {
        _ if !active => "---".into(),
        None => "---".into(),
        Some(-2) => "+++".into(),
        Some(v) if v < 1_000_000 => format!("{:.1}us", v as f32 / 1000.0),
        Some(v) if v < 1_000_000_000 => format!("{:.1}ms", v as f32 / 1_000_000.0),
        Some(v) => format!("{:.1}s", v as f32 / 1_000_000_000.0),
    }
}

/// A time as a part of the quantum, as `pw-top` prints it: `0.01`.
fn part(active: bool, ns: Option<i64>, quantum: f32) -> String {
    match ns {
        _ if !active => "---".into(),
        None => "---".into(),
        Some(-2) => "+++".into(),
        Some(_) if quantum == 0.0 => "???".into(),
        Some(v) => format!("{:.2}", v as f32 / 1_000_000_000.0 / quantum),
    }
}

/// How long a node waited and was busy in its cycle, as `pw-top` works them out: -2 where it
/// went over, None where nothing is known.
fn waited_and_busy(b: &Block) -> (Option<i64>, Option<i64>) {
    let wait = if b.awake >= b.signal {
        Some(b.awake - b.signal)
    } else if b.signal > b.prev_signal {
        Some(-2)
    } else {
        None
    };
    let busy = if b.finish >= b.awake {
        Some(b.finish - b.awake)
    } else if b.awake > b.prev_signal {
        Some(-2)
    } else {
        None
    };
    (wait, busy)
}

/// A node's format as `pw-top` shows it: `S32P 2 48000`, `YUY2 1280x720`, `CONTROL`.
pub fn format(object: &crate::model::Object) -> String {
    let Some(f) = object.first_param("Format") else {
        return String::new();
    };
    let text = |k: &str| f[k].as_str().unwrap_or_default().to_string();
    let number = |k: &str| f[k].as_i64().unwrap_or(0);
    let size = || {
        format!(
            "{}x{}",
            f["size"]["width"].as_i64().unwrap_or(0),
            f["size"]["height"].as_i64().unwrap_or(0)
        )
    };
    match (text("mediaType").as_str(), text("mediaSubtype").as_str()) {
        ("audio", "raw") => format!(
            "{} {} {}",
            text("format"),
            number("channels"),
            number("rate")
        ),
        ("audio", "dsd") => format!("DSD{} {}", 8 * number("rate") / 44100, number("channels")),
        ("audio", "iec958") => format!("IEC958 {} {}", text("codec"), number("rate")),
        ("video", "raw") => format!("{} {}", text("format"), size()),
        ("video", "mjpg") => format!("MJPG {}", size()),
        ("video", "h264") => format!("H264 {}", size()),
        ("application", "control") => "CONTROL".into(),
        _ => String::new(),
    }
}

/// A node's name as `pw-top` takes it: `node.name`, else its description, its program's name,
/// its media's name, else its id.
fn top_name(object: &crate::model::Object) -> String {
    [
        "node.name",
        "node.description",
        "application.name",
        "media.name",
    ]
    .iter()
    .find_map(|k| object.prop(k))
    .unwrap_or_else(|| object.id.to_string())
}

/// PW-TOP: what `pw-top` shows, from the profiler: each driver, the nodes it runs under it, and
/// every other node on its own; for each its state, id, quantum, rate, wait, busy, W/Q, B/Q,
/// errors, format and name (UI-ENGINE-UTH-04).
pub fn top_rows(objects: &Objects, profile: &Profile) -> Vec<Vec<String>> {
    let followed: BTreeMap<u32, (&Point, &Block)> = profile
        .values()
        .flat_map(|p| p.followers.iter().map(move |f| (f.id, (p, f))))
        .collect();
    let row =
        |node: &crate::model::Object, point: Option<&Point>, block: Option<&Block>, lead: &str| {
            let state = node.field("state").unwrap_or_default();
            let active = state == "running" || state == "idle";
            let transport = point.and_then(|p| p.clock.transport);
            let s = match state.as_str() {
                "error" => "E",
                "creating" => "C",
                "suspended" => "S",
                "idle" => "I",
                "running" => match transport {
                    Some(1) => "t",
                    Some(2) => "T",
                    _ => "R",
                },
                _ => "!",
            };
            let clock = point.map(|p| &p.clock);
            let (num, denom) = clock.map_or((0, 0), |c| c.rate);
            let duration = clock.map_or(0, |c| c.duration);
            let quantum = if denom == 0 {
                0.0
            } else {
                duration as f32 * num as f32 / denom as f32
            };
            let is_driver = lead.is_empty();
            let (q, r) = match block {
                _ if !active => (0, 0),
                Some(b) if !is_driver => (b.latency.0 as i64, b.latency.1),
                _ => (duration * num as i64, denom),
            };
            let measured = block.cloned().unwrap_or_default();
            let (wait, busy) = waited_and_busy(&measured);
            let err = match (block.and_then(|b| b.xruns), point) {
                (Some(x), _) => x,
                (None, Some(p)) => p.info.xruns,
                (None, None) => 0,
            };
            vec![
                s.to_string(),
                node.id.to_string(),
                q.to_string(),
                r.to_string(),
                time(active, wait),
                time(active, busy),
                part(active, wait, quantum),
                part(active, busy, quantum),
                err.to_string(),
                if active { format(node) } else { String::new() },
                format!("{lead}{}", top_name(node)),
            ]
        };
    let mut rows = Vec::new();
    for node in objects.of(Kind::Node) {
        if followed.contains_key(&node.id) {
            continue;
        }
        let point = profile.get(&node.id);
        rows.push(row(node, point, point.map(|p| &p.driver), ""));
        if let Some(p) = point {
            let mut followers: Vec<&Block> =
                p.followers.iter().filter(|f| f.id != node.id).collect();
            followers.sort_by_key(|f| f.id);
            for f in followers {
                if let Some(o) = objects.get(f.id) {
                    let lead = if f.asynchronous { " = " } else { " + " };
                    rows.push(row(o, Some(p), Some(f), lead));
                }
            }
        }
    }
    rows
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
        profile: &Profile,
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
        let problems = problem_rows(objects, profile);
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
            "pw-top" if objects.of(Kind::Profiler).next().is_none() => {
                self.scroll.fit(sheet, 0.0);
                sheet::label(
                    pic,
                    "PipeWire's profiler module isn't loaded, so there are no figures. Patchcord \
                     doesn't load it.",
                    crate::render::picture::Face::Sans,
                    12.0,
                    TEXT_DIM,
                    [sheet.text_x, sheet.first_baseline],
                    sheet.content[2] - 26.0,
                    Some(sheet.content),
                );
            }
            "pw-top" => {
                let rows = top_rows(objects, profile);
                self.scroll.fit(sheet, sheet.table_height(rows.len()));
                sheet::table(pic, &sheet, &TOP, &rows, None, self.scroll.offset);
            }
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
