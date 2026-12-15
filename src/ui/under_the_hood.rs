//! Under the hood: what is deeper than the graph, all PipeWire knows, as it has it, in tables,
//! at the window's bottom (spec/ui/engine.md «Under the hood», spec/behavior/engine.md «Under
//! the hood»).

use super::inspector;
use super::sheet::{self, Column, Line, PanelFrame, Sheet, Side};
use crate::config::{Panel, UTH_TABS, tab};
use crate::model::{Kind, Objects};
use crate::pipewire::events::Event;
use crate::pipewire::profiler::{Block, Point};
use crate::render::picture::{Picture, Rect};
use crate::tokens::{AREA_TITLE, TEXT, TEXT_DIM};
use crate::ui::messages::Said;
use serde_json::Value;
use std::collections::BTreeMap;
use std::collections::VecDeque;

/// SYSTEM's lines and the room under a section, as the approved mockup has them.
const SYSTEM_LINE: f32 = 15.0;
const SECTION_GAP: f32 = 12.0;
/// Its tabs' top, from the panel's; their left, from its.
const TABS_TOP: f32 = 12.0;
const TABS_LEFT: f32 = 12.0;
/// SYSTEM's three columns share the panel less this, its margins.
const SYSTEM_MARGINS: f32 = 48.0;
/// PW-TOP's words with no profiler, in Inter.
const NOTE_SIZE: f32 = 12.0;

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
const MESSAGES: [Column; 3] = [("TIME", 130.0), ("SEVERITY", 100.0), ("MESSAGE", 0.0)];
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
    let errors = in_error(objects).map(|o| {
        vec![
            format!("{:?}", o.kind),
            o.id.to_string(),
            "error".into(),
            o.field("error").unwrap_or_default(),
        ]
    });
    let xruns = with_xruns(profile).map(|p| {
        vec![
            "Driver".into(),
            p.driver.id.to_string(),
            "xruns".into(),
            format!("{} (from the profiler, ERR)", driver_xruns(p)),
        ]
    });
    errors.chain(xruns).collect()
}

/// How many PROBLEMS holds, its rows not made: counted on every frame its tab's name is drawn.
pub fn problem_count(objects: &Objects, profile: &Profile) -> usize {
    in_error(objects).count() + with_xruns(profile).count()
}

/// The nodes and links PipeWire puts in error.
fn in_error(objects: &Objects) -> impl Iterator<Item = &crate::model::Object> {
    objects
        .all()
        .filter(|o| matches!(o.kind, Kind::Node | Kind::Link))
        .filter(|o| o.field("state").as_deref() == Some("error"))
}

/// The drivers the profiler tells of xruns for.
fn with_xruns(profile: &Profile) -> impl Iterator<Item = &Point> {
    profile.values().filter(|p| driver_xruns(p) > 0)
}

/// How long a node waited or was busy in a cycle, as the profiler tells it: so many
/// nanoseconds, or over the cycle.
#[derive(Clone, Copy)]
enum Took {
    Nanoseconds(i64),
    Over,
}

/// A time as `pw-top` prints it: `63.6us`, `1.2ms`; `---` when it isn't known, `+++` when it
/// went over the cycle.
fn time_said(active: bool, took: Option<Took>) -> String {
    match took {
        _ if !active => "---".into(),
        None => "---".into(),
        Some(Took::Over) => "+++".into(),
        Some(Took::Nanoseconds(v)) if v < 1_000_000 => format!("{:.1}us", v as f32 / 1000.0),
        Some(Took::Nanoseconds(v)) if v < 1_000_000_000 => {
            format!("{:.1}ms", v as f32 / 1_000_000.0)
        }
        Some(Took::Nanoseconds(v)) => format!("{:.1}s", v as f32 / 1_000_000_000.0),
    }
}

/// A time as a part of the quantum, as `pw-top` prints it: `0.01`.
fn share_of_quantum(active: bool, took: Option<Took>, quantum: f32) -> String {
    match took {
        _ if !active => "---".into(),
        None => "---".into(),
        Some(Took::Over) => "+++".into(),
        Some(_) if quantum == 0.0 => "???".into(),
        Some(Took::Nanoseconds(v)) => format!("{:.2}", v as f32 / 1_000_000_000.0 / quantum),
    }
}

/// How long a node waited and was busy in its cycle, as `pw-top` works them out: -2 where it
/// went over, None where nothing is known.
fn waited_and_busy(b: &Block) -> (Option<Took>, Option<Took>) {
    let wait = if b.awake >= b.signal {
        Some(Took::Nanoseconds(b.awake - b.signal))
    } else if b.signal > b.prev_signal {
        Some(Took::Over)
    } else {
        None
    };
    let busy = if b.finish >= b.awake {
        Some(Took::Nanoseconds(b.finish - b.awake))
    } else if b.awake > b.prev_signal {
        Some(Took::Over)
    } else {
        None
    };
    (wait, busy)
}

/// A node's format as `pw-top` shows it: `S32P 2 48000`, `YUY2 1280x720`, `CONTROL`.
pub fn format_said(object: &crate::model::Object) -> String {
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
    let mut rows = Vec::new();
    for node in objects.of(Kind::Node) {
        if followed.contains_key(&node.id) {
            continue;
        }
        let point = profile.get(&node.id);
        let block = point.map(|p| &p.driver);
        rows.push(top_row(node, point, block, Follows::Nothing));
        if let Some(p) = point {
            let mut followers: Vec<&Block> =
                p.followers.iter().filter(|f| f.id != node.id).collect();
            followers.sort_by_key(|f| f.id);
            for f in followers {
                if let Some(o) = objects.get(f.id) {
                    let follows = if f.asynchronous {
                        Follows::OnItsOwn
                    } else {
                        Follows::InStep
                    };
                    rows.push(top_row(o, Some(p), Some(f), follows));
                }
            }
        }
    }
    rows
}

/// How a row of PW-TOP follows its driver: a driver, or a node not run by one, follows
/// nothing; a node runs in its driver's cycle, or asynchronously, `pw-top`'s «+» and «=».
#[derive(Clone, Copy, PartialEq)]
enum Follows {
    Nothing,
    InStep,
    OnItsOwn,
}

/// A row of PW-TOP for a node, from its driver's latest cycle `point` and its own `block` in it.
fn top_row(
    node: &crate::model::Object,
    point: Option<&Point>,
    block: Option<&Block>,
    follows: Follows,
) -> Vec<String> {
    let state = node.field("state").unwrap_or_default();
    let active = state == "running" || state == "idle";
    let clock = point.map(|p| &p.clock);
    let (num, denom) = clock.map_or((0, 0), |c| c.rate);
    let duration = clock.map_or(0, |c| c.duration);
    let quantum = if denom == 0 {
        0.0
    } else {
        duration as f32 * num as f32 / denom as f32
    };
    let (q, r) = match block {
        _ if !active => (0, 0),
        Some(b) if follows != Follows::Nothing => (b.latency.0 as i64, b.latency.1),
        _ => (duration * num as i64, denom),
    };
    let measured = block.cloned().unwrap_or_default();
    let (wait, busy) = waited_and_busy(&measured);
    let err = match (block.and_then(|b| b.xruns), point) {
        (Some(x), _) => x,
        (None, Some(p)) => p.info.xruns,
        (None, None) => 0,
    };
    let lead = match follows {
        Follows::Nothing => "",
        Follows::InStep => " + ",
        Follows::OnItsOwn => " = ",
    };
    vec![
        state_letter(&state, point.and_then(|p| p.clock.transport)).to_string(),
        node.id.to_string(),
        q.to_string(),
        r.to_string(),
        time_said(active, wait),
        time_said(active, busy),
        share_of_quantum(active, wait, quantum),
        share_of_quantum(active, busy, quantum),
        err.to_string(),
        if active {
            format_said(node)
        } else {
            String::new()
        },
        format!("{lead}{}", top_name(node)),
    ]
}

/// A node's state as `pw-top`'s S column says it; a running driver's transport too.
fn state_letter(state: &str, transport: Option<u32>) -> &'static str {
    match state {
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
    }
}

/// What Under the hood shows: PipeWire's objects, the events it reported, its profiler's
/// figures, and what Patchcord said.
#[derive(Clone, Copy)]
pub struct Contents<'a> {
    pub objects: &'a Objects,
    pub events: &'a VecDeque<Event>,
    pub said: &'a VecDeque<Said>,
    pub profile: &'a Profile,
}

/// MESSAGES: what Patchcord said, as it said it, oldest first (UI-ENGINE-UTH-07).
pub fn message_rows(said: &VecDeque<Said>) -> Vec<Vec<String>> {
    said.iter()
        .map(|s| {
            let severity = if s.error { "error" } else { "notice" };
            vec![s.time.clone(), severity.into(), s.text.clone()]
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
    tabs: Vec<Rect>,
    sheet: Option<Sheet>,
    /// The objects of OBJECTS' rows, in order, while it is shown.
    rows: Vec<u32>,
    /// The table's cells cut in sight, each whole, for its tooltip (UI-ENGINE-UTH-01).
    cut: Vec<(Rect, String)>,
}

/// Under the hood's state while Patchcord runs (BEHAVIOR-ENGINE-UTH-01..05).
pub struct UnderTheHood {
    /// On, height, tab and scrolling, and its top edge dragged, as the inspector's are.
    pub frame: PanelFrame,
    drawn: Drawn,
    /// How many of EVENTS' and of MESSAGES' rows had gone at the last look.
    gone: [u64; 2],
}

impl UnderTheHood {
    pub fn new(panel: Panel) -> UnderTheHood {
        UnderTheHood {
            frame: PanelFrame::new(panel, Side::Bottom, crate::tokens::UTH_MIN),
            drawn: Drawn::default(),
            gone: [0, 0],
        }
    }

    /// Laid out in a window drawn `zoom` times as large, its size kept in the window's pixels
    /// (INTEGRATION-DESKTOP-FONTS-03).
    pub fn zoomed(mut self, zoom: f32) -> UnderTheHood {
        self.frame.zoomed(zoom);
        self
    }

    /// U (BEHAVIOR-ENGINE-UTH-01).
    pub fn toggle(&mut self) {
        self.frame.toggle();
    }

    /// Its height in a window `window` high, `top` of it the toolbar's and Devices' band's
    /// (BEHAVIOR-ENGINE-UTH-02, `uth-max`).
    pub fn height(&self, window: f32, top: f32) -> f32 {
        self.frame.size([0.0, window], top)
    }

    /// Where it stands: the window's bottom, its whole width (UI-ENGINE-UTH-01).
    pub fn place(&self, window: [f32; 2], top: f32) -> Rect {
        let h = self.height(window[1], top);
        [0.0, window[1] - h, window[0], h]
    }

    pub fn press(&mut self, p: [f32; 2]) -> Press {
        if !self.frame.over(p) {
            return Press::Missed;
        }
        // its edge: dragged taller from here on
        if self.frame.press_edge(p) {
            return Press::Taken;
        }
        let d = &self.drawn;
        if let Some(i) = d.tabs.iter().position(|t| sheet::inside(p, *t)) {
            self.frame.panel.tab = UTH_TABS[i].to_string();
            self.frame.scroll.to_top();
            return Press::Taken;
        }
        // the scrollbar's thumb: dragged from here on
        if self.frame.scroll.press(p) {
            return Press::Taken;
        }
        let d = &self.drawn;
        if let Some(sheet) = &d.sheet
            && let Some(r) = sheet::table_row(sheet, self.frame.scroll.offset, d.rows.len(), p)
        {
            return Press::Select(d.rows[r]);
        }
        Press::Taken
    }

    /// How many of EVENTS' and of MESSAGES' oldest rows have gone since Patchcord started: the
    /// one shown, scrolled up, scrolled up as many rows, so the rows in sight stay where they
    /// are (BEHAVIOR-ENGINE-UTH-04).
    pub fn rows_gone(&mut self, events: u64, said: u64) {
        let shown = self.frame.panel.tab.clone();
        for (k, (tab, count)) in [(tab::EVENTS, events), (tab::MESSAGES, said)]
            .into_iter()
            .enumerate()
        {
            let new = count.saturating_sub(self.gone[k]);
            self.gone[k] = count;
            if new > 0 && shown == tab && !self.frame.scroll.at_end() {
                let scroll = &mut self.frame.scroll;
                scroll.offset = (scroll.offset - new as f32 * sheet::TABLE_ROW).max(0.0);
            }
        }
    }

    /// The whole of a table's cell cut, under the pointer (UI-ENGINE-UTH-01).
    pub fn tip_at(&self, at: [f32; 2]) -> Option<String> {
        self.drawn
            .cut
            .iter()
            .find(|(r, _)| crate::render::picture::inside(at, *r))
            .map(|(_, t)| t.clone())
    }

    /// Draws it at `panel`, from what it shows as it is now (BEHAVIOR-ENGINE-UTH-04); the row
    /// of the `selected` object marked.
    pub fn draw(
        &mut self,
        pic: &mut Picture,
        panel: Rect,
        contents: &Contents,
        selected: Option<u32>,
    ) {
        let Contents {
            objects,
            events,
            said,
            profile,
        } = *contents;
        self.frame.drawn_at = panel;
        self.drawn = Drawn::default();
        if !self.frame.panel.on {
            return;
        }
        let [x, y, w, _] = panel;
        sheet::ground(pic, panel, false, self.frame.edge());
        // the tabs' counts on every frame; a tab's rows made only while it is shown
        let shown = self.frame.panel.tab.as_str();
        let names = [
            "SYSTEM".to_string(),
            format!("OBJECTS {}", objects.all().count()),
            "PW-TOP".to_string(),
            format!("EVENTS {}", events.len()),
            format!("PROBLEMS {}", problem_count(objects, profile)),
            format!("MESSAGES {}", said.len()),
        ];
        let tabs: Vec<(String, bool)> = names
            .into_iter()
            .zip(UTH_TABS)
            .map(|(n, t)| (n, t == shown))
            .collect();
        // its tabs at its top, no caption over them (UI-ENGINE-UTH-01)
        let top = y + TABS_TOP;
        let sheet = Sheet::under_the_hood(panel, top);
        let tab_places = sheet::tabs(
            pic,
            &sheet,
            [x + TABS_LEFT, top],
            sheet::UTH_TAB_HEIGHT,
            &tabs,
        );
        let follow = self.frame.scroll.at_end();
        let mut rows_ids = Vec::new();
        pic.clip(Some(sheet.content));
        match shown {
            tab::OBJECTS => {
                let objects_rows = object_rows(objects);
                let selected_row =
                    selected.and_then(|s| objects_rows.iter().position(|(id, _)| *id == s));
                let (ids, rows): (Vec<u32>, Vec<Vec<String>>) = objects_rows.into_iter().unzip();
                self.frame.scroll.fit(sheet, sheet.table_height(rows.len()));
                self.drawn.cut = sheet::table(
                    pic,
                    &sheet,
                    &OBJECTS,
                    &rows,
                    selected_row,
                    self.frame.scroll.offset,
                );
                rows_ids = ids;
            }
            tab::EVENTS => {
                let rows = event_rows(events);
                self.frame.scroll.fit(sheet, sheet.table_height(rows.len()));
                // at the end, it stays at the end as events come
                if follow {
                    self.frame.scroll.offset = self.frame.scroll.most();
                }
                self.drawn.cut =
                    sheet::table(pic, &sheet, &EVENTS, &rows, None, self.frame.scroll.offset);
            }
            tab::MESSAGES => {
                let rows = message_rows(said);
                self.frame.scroll.fit(sheet, sheet.table_height(rows.len()));
                // at the end, it stays at the end as messages come, as EVENTS does
                if follow {
                    self.frame.scroll.offset = self.frame.scroll.most();
                }
                self.drawn.cut = sheet::table(
                    pic,
                    &sheet,
                    &MESSAGES,
                    &rows,
                    None,
                    self.frame.scroll.offset,
                );
            }
            tab::PROBLEMS => {
                let problems = problem_rows(objects, profile);
                self.frame
                    .scroll
                    .fit(sheet, sheet.table_height(problems.len()));
                self.drawn.cut = sheet::table(
                    pic,
                    &sheet,
                    &PROBLEMS,
                    &problems,
                    None,
                    self.frame.scroll.offset,
                );
            }
            tab::PW_TOP if objects.of(Kind::Profiler).next().is_none() => {
                self.frame.scroll.fit(sheet, 0.0);
                sheet::label(
                    pic,
                    "PipeWire's profiler module isn't loaded, so there are no figures. Patchcord \
                     doesn't load it.",
                    crate::render::picture::Face::Sans,
                    NOTE_SIZE,
                    TEXT_DIM,
                    [sheet.text_x, sheet.first_baseline],
                    sheet.content[2] - sheet::TABLE_RIGHT,
                    Some(sheet.content),
                );
            }
            tab::PW_TOP => {
                let rows = top_rows(objects, profile);
                self.frame.scroll.fit(sheet, sheet.table_height(rows.len()));
                self.drawn.cut =
                    sheet::table(pic, &sheet, &TOP, &rows, None, self.frame.scroll.offset);
            }
            _ => {
                let column = (w - SYSTEM_MARGINS) / 3.0;
                let columns = system_lines(&system(objects), column);
                let full = columns
                    .iter()
                    .map(|c| sheet.lines_height(c))
                    .fold(0.0, f32::max);
                self.frame.scroll.fit(sheet, full);
                for lines in &columns {
                    sheet::content(pic, &sheet, lines, self.frame.scroll.offset);
                }
            }
        }
        self.frame.scroll.draw(pic);
        pic.clip(None);
        self.drawn = Drawn {
            tabs: tab_places,
            sheet: Some(sheet),
            rows: rows_ids,
            cut: std::mem::take(&mut self.drawn.cut),
        };
    }
}
