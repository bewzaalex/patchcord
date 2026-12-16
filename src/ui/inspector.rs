//! The inspector: everything PipeWire has on the selected object, as it has it, at the graph's
//! right (spec/ui/engine.md «Inspector», spec/behavior/engine.md «The inspector»).

use super::sheet::{self, Line, PanelFrame, Sheet, Side};
use crate::config::{INSPECTOR_TABS, Panel, tab};
use crate::engine::link::own_link;
use crate::model::{Graph, Node, Object, Objects, Origin, Told};
use crate::render::picture::{Face, Label, Look, Picture, Rect};
use crate::render::text::WRAPPED_LINE;
use crate::tokens::{SELECTED, TEXT, TEXT_DIM};
use serde_json::Value;
use std::collections::BTreeSet;

const OWN_GROUND: crate::tokens::Colour = crate::tokens::OWN_NOTE;
/// The size of the note on what Patchcord runs.
pub const NOTE_SIZE: f32 = 11.0;
/// The inspector's room beside what it says; the object's name, the size of «Select a node…»,
/// the baselines of the name, of what it is and of its origin from the panel's top, and the
/// origin's line.
const PAD: f32 = 14.0;
const TITLE_SIZE: f32 = 14.0;
const NOTHING_SIZE: f32 = 12.0;
const TITLE_BASELINE: f32 = 26.0;
const WHAT_BASELINE: f32 = 44.0;
const ORIGIN_BASELINE: f32 = 60.0;
/// The caption over «Select a node…», with nothing selected: its size, and its baseline above
/// that line's.
const CAPTION_SIZE: f32 = 14.0;
const CAPTION_ABOVE: f32 = 18.0;
const ORIGIN_LINE: f32 = 16.0;
/// The note on what Patchcord runs: its text from the panel's sides, its first baseline from its
/// top, the room above and below its lines together, and the room after it.
const NOTE_PAD: f32 = 26.0;
const NOTE_BASELINE: f32 = 17.0;
const NOTE_ABOVE_BELOW: f32 = 7.0;
const NOTE_AFTER: f32 = 12.0;

/// What the inspector says first of a node or a link Patchcord runs (UI-ENGINE-INSPECT-04).
fn own_note(what: &str) -> String {
    format!(
        "Patchcord runs this {what}: it makes it and takes it away itself, so it can't be \
         changed by hand."
    )
}

/// What the inspector says of an object above its tabs (UI-ENGINE-INSPECT-01, 04).
#[derive(Clone, Debug, PartialEq)]
pub struct Header {
    pub title: String,
    pub what: String,
    /// Said first when Patchcord runs the object.
    pub own: Option<String>,
    /// A node's origin, and what decided it (UI-ENGINE-SHOWN-08).
    pub origin: Option<String>,
}

/// A node's origin as the inspector says it: inferred, and from what; Patchcord's own, a fact
/// (UI-ENGINE-INSPECT-01, SHOWN-08).
pub fn origin_said(node: &Node) -> String {
    let from = match node.origin_told {
        Told::OwnClient => return format!("origin: {}", node.origin.word()),
        Told::Nothing => return format!("origin: {} · nothing told it", node.origin.word()),
        Told::MediaClass => "media.class",
        Told::DeviceId => "device.id",
        Told::FactoryName => "factory.name",
        Told::NodeNetwork => "node.network",
        Told::SystemClient => "its client, the system",
        Told::Client => "its client",
    };
    format!("origin: {} · inferred from {from}", node.origin.word())
}

/// The header for an object, by the table of UI-ENGINE-INSPECT-01.
pub fn header(objects: &Objects, graph: &Graph, id: u32) -> Option<Header> {
    let object = objects.get(id)?;
    let kind = object.type_name();
    let named = |key: &str| object.prop(key).unwrap_or_else(|| kind.to_string());
    let field = |key: &str| object.field(key).unwrap_or_default();
    let mut own = None;
    let (title, what) = match kind {
        "Node" => {
            if graph
                .nodes
                .get(&id)
                .is_some_and(|n| n.origin == Origin::Patchcord)
            {
                own = Some(own_note("node"));
            }
            let class = object
                .prop("media.class")
                .unwrap_or_else(|| "no media class".into());
            (graph.node_name(id), format!("node {id} · {class}"))
        }
        "Port" => {
            let port = graph.ports.get(&id);
            let title = match port {
                Some(p) => format!("{} · {}", graph.node_name(p.node), p.name),
                None => named("port.name"),
            };
            (title, format!("port {id} · {}", field("direction")))
        }
        "Link" => {
            if own_link(graph, id) {
                own = Some(own_note("link"));
            }
            match graph.links.get(&id) {
                Some(l) => {
                    let port = |p: u32| graph.port_name(p);
                    (
                        format!(
                            "{} → {}",
                            graph.node_name(l.output_node),
                            graph.node_name(l.input_node)
                        ),
                        format!(
                            "link {id} · {} → {}",
                            port(l.output_port),
                            port(l.input_port)
                        ),
                    )
                }
                None => (kind.to_string(), format!("link {id}")),
            }
        }
        "Device" => {
            let what = match object.prop("media.class") {
                Some(class) => format!("device {id} · {class}"),
                None => format!("device {id}"),
            };
            (named("device.description"), what)
        }
        "Client" => (named("application.name"), format!("client {id}")),
        "Module" => (named("module.name"), format!("module {id}")),
        "Factory" => (
            named("factory.name"),
            format!("factory {id} · {}", field("type")),
        ),
        "Metadata" => (named("metadata.name"), format!("metadata {id}")),
        "Core" => (named("core.name"), format!("core {id}")),
        other => (other.to_string(), format!("{} {id}", other.to_lowercase())),
    };
    let origin = (kind == "Node")
        .then(|| graph.nodes.get(&id).map(origin_said))
        .flatten();
    Some(Header {
        title,
        what,
        own,
        origin,
    })
}

/// INFO: the object's own fields, in the order PipeWire gives them: its id, type, version and
/// permissions, then its info but for its properties and parameters (UI-ENGINE-INSPECT-03).
pub fn info(object: &Object) -> Vec<(String, Value)> {
    let mut fields = Vec::new();
    if let Value::Object(top) = &object.raw {
        for (k, v) in top {
            match k.as_str() {
                "props" => {}
                "info" => {
                    if let Value::Object(info) = v {
                        for (k, v) in info {
                            if k != "props" && k != "params" {
                                fields.push((k.clone(), v.clone()));
                            }
                        }
                    }
                }
                _ => fields.push((k.clone(), v.clone())),
            }
        }
    }
    fields
}

/// PROPS: its properties.
pub fn props(object: &Object) -> Vec<(String, Value)> {
    object
        .props()
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

/// PARAMS: each parameter and its values.
pub fn params(object: &Object) -> Vec<(String, Vec<Value>)> {
    match &object.info()["params"] {
        Value::Object(params) => params
            .iter()
            .map(|(k, v)| (k.clone(), v.as_array().cloned().unwrap_or_default()))
            .collect(),
        _ => Vec::new(),
    }
}

/// The parameters as lines: a folding heading each, «▾ EnumFormat · 1», then its values as
/// JSON, indented as `pw-dump` indents them (UI-ENGINE-INSPECT-03).
pub fn param_lines(
    params: &[(String, Vec<Value>)],
    width: f32,
    folded: &BTreeSet<String>,
) -> Vec<Line> {
    if params.is_empty() {
        return vec![Line::text(0.0, "none", TEXT_DIM, 18.0)];
    }
    let space = crate::render::text::mono_width(" ", sheet::SIZE);
    let mut lines = Vec::new();
    for (name, values) in params {
        let fold = folded.contains(name);
        let mark = if fold { "▸" } else { "▾" };
        let mut heading = Line::text(0.0, format!("{mark} {name} · {}", values.len()), TEXT, 18.0);
        heading.fold = Some(name.clone());
        lines.push(heading);
        if !fold {
            let json =
                serde_json::to_string_pretty(&Value::Array(values.clone())).unwrap_or_default();
            for text in json.lines() {
                let indent = text.len() - text.trim_start_matches(' ').len();
                let x = 12.0 + indent as f32 * space;
                let parts = sheet::wrap(
                    text.trim_start_matches(' '),
                    sheet::columns(width - 10.0 - indent as f32 * space),
                );
                for (j, part) in parts.into_iter().enumerate() {
                    let x = if j == 0 { x } else { x + 12.0 };
                    lines.push(Line::text(x, part, TEXT, sheet::LINE));
                }
            }
        }
        if let Some(last) = lines.last_mut() {
            last.advance += 8.0;
        }
    }
    lines
}

/// The lines of a tab for an object, for text `width` wide.
pub fn lines(object: &Object, tab: &str, width: f32, folded: &BTreeSet<String>) -> Vec<Line> {
    match tab {
        tab::PROPS => sheet::pairs(&props(object), width),
        tab::PARAMS => param_lines(&params(object), width, folded),
        _ => sheet::pairs(&info(object), width),
    }
}

/// The places drawn last, to answer the pointer.
#[derive(Clone, Debug, Default)]
struct Drawn {
    tabs: Vec<Rect>,
    /// Each heading that folds: where it is, and its parameter.
    folds: Vec<(Rect, String)>,
}

/// The inspector's state while Patchcord runs (BEHAVIOR-ENGINE-INSPECT-01..06).
pub struct Inspector {
    /// On, width, tab and scrolling, and its left edge dragged, as Under the hood's are.
    pub frame: PanelFrame,
    /// The object shown, to start from the top when another is.
    shown: Option<u32>,
    folded: BTreeSet<String>,
    drawn: Drawn,
}

impl Inspector {
    pub fn new(panel: Panel) -> Inspector {
        Inspector {
            frame: PanelFrame::new(panel, Side::Right, crate::tokens::INSPECTOR_MIN),
            shown: None,
            folded: BTreeSet::new(),
            drawn: Drawn::default(),
        }
    }

    /// Laid out in a window drawn `zoom` times as large, its size kept in the window's pixels
    /// (INTEGRATION-DESKTOP-FONTS-03).
    pub fn zoomed(mut self, zoom: f32) -> Inspector {
        self.frame.zoomed(zoom);
        self
    }

    /// Shows the inspector, or hides it: the I key (BEHAVIOR-ENGINE-INSPECT-01).
    pub fn toggle(&mut self) {
        self.frame.toggle();
    }

    /// Its width in a window `window` wide (BEHAVIOR-ENGINE-INSPECT-02).
    pub fn width(&self, window: f32) -> f32 {
        self.frame.size([window, 0.0], 0.0)
    }

    /// Where it stands in a window: from `top`, under the toolbar, to `bottom`, where Under the
    /// hood begins (UI-ENGINE-INSPECT-01).
    pub fn place(&self, window: [f32; 2], top: f32, bottom: f32) -> Rect {
        let w = self.width(window[0]);
        [window[0] - w, top, w, bottom - top]
    }

    /// A press on it: its edge, a tab, a heading, the scrollbar. True when it took the press.
    pub fn press(&mut self, p: [f32; 2]) -> bool {
        if !self.frame.over(p) {
            return false;
        }
        // its edge: dragged wider from here on
        if self.frame.press_edge(p) {
            return true;
        }
        if let Some(i) = self.drawn.tabs.iter().position(|t| sheet::inside(p, *t)) {
            self.frame.panel.tab = INSPECTOR_TABS[i].to_string();
            self.frame.scroll.to_top();
            return true;
        }
        // the scrollbar's thumb: dragged from here on
        if self.frame.scroll.press(p) {
            return true;
        }
        let folded = self.drawn.folds.iter().find(|(r, _)| sheet::inside(p, *r));
        if let Some((_, name)) = folded {
            let name = name.clone();
            self.fold(&name);
        }
        true
    }

    /// A parameter's heading folded, or unfolded, as a click on it does.
    pub fn fold(&mut self, name: &str) {
        if !self.folded.remove(name) {
            self.folded.insert(name.to_string());
        }
    }

    /// Draws it into the window's picture at `panel`, showing object `id` (BEHAVIOR-ENGINE-INSPECT-05:
    /// drawn from the objects as they are now, so a change shows at once). `note_lines` says
    /// how many lines a note takes at a width, as the renderer wraps it.
    pub fn draw(
        &mut self,
        pic: &mut Picture,
        note_lines: &mut dyn FnMut(&str, f32) -> usize,
        panel: Rect,
        objects: &Objects,
        graph: &Graph,
        id: Option<u32>,
    ) {
        self.frame.drawn_at = panel;
        self.drawn = Drawn::default();
        if !self.frame.panel.on {
            return;
        }
        let [x, y, w, h] = panel;
        sheet::ground(pic, panel, true, self.frame.edge());
        if id != self.shown {
            self.shown = id;
            self.frame.scroll.to_top();
        }
        let (Some(id), Some(header)) = (id, id.and_then(|id| header(objects, graph, id))) else {
            // the caption only here: with an object shown, the toolbar's button names the panel
            // (UI-ENGINE-INSPECT-05)
            pic.labels.push(
                Label::new(
                    "INSPECTOR",
                    Face::MonoTracked,
                    CAPTION_SIZE,
                    TEXT_DIM,
                    [x + w / 2.0, y + h / 2.0 - CAPTION_ABOVE],
                    w,
                )
                .centred(),
            );
            pic.labels.push(
                Label::new(
                    "Select a node, a port or a link",
                    Face::Sans,
                    NOTHING_SIZE,
                    TEXT_DIM,
                    [x + w / 2.0, y + h / 2.0],
                    w,
                )
                .centred(),
            );
            return;
        };
        let object = objects.get(id).expect("the header found it");
        let mut top = draw_header(pic, &header, panel);
        if let Some(note) = &header.own {
            top = draw_own_note(pic, note_lines, note, panel, top);
        }
        let sheet = Sheet::inspector(panel, top);
        let counts = [
            info(object).len(),
            props(object).len(),
            params(object).len(),
        ];
        let tabs: Vec<(String, bool)> = INSPECTOR_TABS
            .iter()
            .zip(counts)
            .map(|(t, n)| {
                (
                    format!("{} {n}", t.to_uppercase()),
                    *t == self.frame.panel.tab,
                )
            })
            .collect();
        let tab_places = sheet::tabs(pic, &sheet, [x + PAD, top], sheet::TAB_HEIGHT, &tabs);
        let width = sheet.content[2] - 2.0 * PAD;
        let lines = lines(object, &self.frame.panel.tab, width, &self.folded);
        self.frame.scroll.fit(sheet, sheet.lines_height(&lines));
        let folds = fold_places(&sheet, &lines, self.frame.scroll.offset);
        pic.clip(Some(sheet.content));
        sheet::content(pic, &sheet, &lines, self.frame.scroll.offset);
        self.frame.scroll.draw(pic);
        pic.clip(None);
        self.drawn = Drawn {
            tabs: tab_places,
            folds,
        };
    }
}

/// The object's name, what it is, and its origin, at the inspector's top, with no caption over
/// them (UI-ENGINE-INSPECT-01); where what follows begins.
fn draw_header(pic: &mut Picture, header: &Header, [x, y, w, _]: Rect) -> f32 {
    let line = |pic: &mut Picture, text: &str, face, size, colour, baseline| {
        sheet::label(
            pic,
            text,
            face,
            size,
            colour,
            [x + PAD, baseline],
            w - 2.0 * PAD,
            None,
        );
    };
    line(
        pic,
        &header.title,
        Face::SansBold,
        TITLE_SIZE,
        TEXT,
        y + TITLE_BASELINE,
    );
    line(
        pic,
        &header.what,
        Face::Mono,
        sheet::SIZE,
        TEXT_DIM,
        y + WHAT_BASELINE,
    );
    let mut top = y + ORIGIN_BASELINE;
    if let Some(origin) = &header.origin {
        line(pic, origin, Face::Mono, sheet::SIZE, TEXT_DIM, top);
        top += ORIGIN_LINE;
    }
    top
}

/// The note that Patchcord runs the object, on `own-note` (UI-ENGINE-INSPECT-04), from `top`;
/// where what follows begins.
fn draw_own_note(
    pic: &mut Picture,
    note_lines: &mut dyn FnMut(&str, f32) -> usize,
    note: &str,
    [x, _, w, _]: Rect,
    top: f32,
) -> f32 {
    let text_width = w - 2.0 * NOTE_PAD;
    let lines = note_lines(note, text_width) as f32;
    let height = NOTE_ABOVE_BELOW + lines * NOTE_SIZE * WRAPPED_LINE;
    let ground = pic.plain(Look::solid(OWN_GROUND));
    let edge = pic.plain(Look::of(SELECTED, 0.6, [0.0, 0.0]));
    pic.rounded_box(
        [x + PAD, top, w - 2.0 * PAD, height],
        5.0,
        ground,
        edge,
        1.0,
    );
    pic.labels.push(
        Label::new(
            note,
            Face::Sans,
            NOTE_SIZE,
            TEXT,
            [x + NOTE_PAD, top + NOTE_BASELINE],
            text_width,
        )
        .wrapped(),
    );
    top + height + NOTE_AFTER
}

/// Where each heading of PARAMS is in sight, to fold it with a click (UI-ENGINE-INSPECT-03).
fn fold_places(sheet: &Sheet, lines: &[Line], offset: f32) -> Vec<(Rect, String)> {
    let mut folds = Vec::new();
    let mut baseline = sheet.first_baseline - offset;
    for line in lines {
        if let Some(name) = &line.fold {
            folds.push((
                [
                    sheet.content[0],
                    baseline - sheet::LINE + 3.0,
                    sheet.content[2],
                    sheet::LINE,
                ],
                name.clone(),
            ));
        }
        baseline += line.advance;
    }
    folds.retain(|(r, _)| r[1] + r[3] > sheet.content[1] && r[1] < sheet.content[1] + sheet.seen());
    folds
}
