//! The inspector: everything PipeWire has on the selected object, as it has it, at the graph's
//! right (spec/ui/engine.md «Inspector», spec/behavior/engine.md «The inspector»).

use super::sheet::{self, Line, Sheet};
use crate::config::{INSPECTOR_TABS, Panel};
use crate::engine::link::own_link;
use crate::model::{Graph, Object, Objects, Origin};
use crate::render::picture::{Face, Label, Look, Owner, Picture, Rect, rounded_rect};
use crate::render::text::WRAPPED_LINE;
use crate::tokens::{SELECTED, TEXT, TEXT_DIM};
use serde_json::Value;
use std::collections::BTreeSet;

/// `inspector-min`; `inspector-max` is half the window.
const NARROWEST: f32 = 320.0;
/// How far from its left edge a press still takes the edge.
const EDGE_REACH: f32 = 4.0;
const OWN_GROUND: crate::tokens::Colour = crate::tokens::Colour([0.165, 0.149, 0.094]);
/// The size of the note on what Patchcord runs.
pub const NOTE_SIZE: f32 = 11.0;
/// A wheel's step, in lines.
const WHEEL_LINES: f32 = 3.0;

/// What the inspector says of an object above its tabs (UI-ENGINE-INSPECT-01, 04).
#[derive(Clone, Debug, PartialEq)]
pub struct Header {
    pub title: String,
    pub what: String,
    /// Said first when Patchcord runs the object.
    pub own: Option<&'static str>,
}

/// A node's name as its block shows it: its name, or its id (UI-ENGINE-BLOCK-03, 05).
fn node_name(graph: &Graph, node: u32) -> String {
    graph
        .nodes
        .get(&node)
        .and_then(|n| n.name.clone())
        .unwrap_or_else(|| node.to_string())
}

/// The last part of an object's type: `PipeWire:Interface:Node` is `Node`.
fn type_name(object: &Object) -> &str {
    let t = object.raw["type"].as_str().unwrap_or("");
    t.rsplit(':').next().unwrap_or(t)
}

/// The header for an object, by the table of UI-ENGINE-INSPECT-01.
pub fn header(objects: &Objects, graph: &Graph, id: u32) -> Option<Header> {
    let object = objects.get(id)?;
    let kind = type_name(object);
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
                own = Some(
                    "Patchcord runs this node: it makes it and takes it away itself, so it \
                     can't be changed by hand.",
                );
            }
            let class = object
                .prop("media.class")
                .unwrap_or_else(|| "no media class".into());
            (node_name(graph, id), format!("node {id} · {class}"))
        }
        "Port" => {
            let port = graph.ports.get(&id);
            let title = match port {
                Some(p) => format!("{} · {}", node_name(graph, p.node), p.name),
                None => named("port.name"),
            };
            (title, format!("port {id} · {}", field("direction")))
        }
        "Link" => {
            if own_link(graph, id) {
                own = Some(
                    "Patchcord runs this link: it makes it and takes it away itself, so it \
                     can't be changed by hand.",
                );
            }
            match graph.links.get(&id) {
                Some(l) => {
                    let port = |p: u32| {
                        graph
                            .ports
                            .get(&p)
                            .map(|p| p.name.clone())
                            .unwrap_or_default()
                    };
                    (
                        format!(
                            "{} → {}",
                            node_name(graph, l.output_node),
                            node_name(graph, l.input_node)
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
    Some(Header { title, what, own })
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
    let space = sheet::mono_width(" ", sheet::SIZE);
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
        "props" => sheet::pairs(&props(object), width),
        "params" => param_lines(&params(object), width, folded),
        _ => sheet::pairs(&info(object), width),
    }
}

/// What a press in the inspector began.
#[derive(Clone, Copy, Debug)]
enum Drag {
    /// Its left edge, to change its width.
    Edge,
    /// The scrollbar's thumb, from where the pointer and the scroll were.
    Thumb { from: f32, scroll: f32 },
}

/// The places drawn last, to answer the pointer.
#[derive(Clone, Debug, Default)]
struct Drawn {
    panel: Rect,
    tabs: Vec<Rect>,
    sheet: Option<Sheet>,
    full: f32,
    /// Each heading that folds: where it is, and its parameter.
    folds: Vec<(Rect, String)>,
}

/// The inspector's state while Patchcord runs (BEHAVIOR-ENGINE-INSPECT-01..06).
pub struct Inspector {
    /// On, width and tab: kept between runs (BEHAVIOR-ENGINE-INSPECT-06).
    pub panel: Panel,
    scroll: f32,
    /// The object shown, to start from the top when another is.
    shown: Option<u32>,
    folded: BTreeSet<String>,
    drag: Option<Drag>,
    drawn: Drawn,
}

impl Inspector {
    pub fn new(panel: Panel) -> Inspector {
        Inspector {
            panel,
            scroll: 0.0,
            shown: None,
            folded: BTreeSet::new(),
            drag: None,
            drawn: Drawn::default(),
        }
    }

    /// I (BEHAVIOR-ENGINE-INSPECT-01).
    pub fn toggle(&mut self) {
        self.panel.on = !self.panel.on;
    }

    /// Its width in a window `window` wide: as set, within `inspector-min` and half the window
    /// (BEHAVIOR-ENGINE-INSPECT-02, BEHAVIOR-CONFIG-BAD-01).
    pub fn width(&self, window: f32) -> f32 {
        if !self.panel.on {
            return 0.0;
        }
        self.panel.size.max(NARROWEST).min(window / 2.0)
    }

    /// Where it stands in a window, `bottom` being where Under the hood begins.
    pub fn place(&self, window: [f32; 2], bottom: f32) -> Rect {
        let w = self.width(window[0]);
        [window[0] - w, 0.0, w, bottom]
    }

    /// Whether a point is on it.
    pub fn over(&self, p: [f32; 2]) -> bool {
        self.panel.on
            && sheet::inside(
                p,
                [
                    self.drawn.panel[0] - EDGE_REACH,
                    self.drawn.panel[1],
                    self.drawn.panel[2] + EDGE_REACH,
                    self.drawn.panel[3],
                ],
            )
    }

    /// Whether the pointer at `p` is to be the resize cursor: over its left edge, or while
    /// that edge is dragged (INTEGRATION-DESKTOP-CURSOR-02).
    pub fn resizes(&self, p: [f32; 2]) -> bool {
        matches!(self.drag, Some(Drag::Edge))
            || (self.over(p) && (p[0] - self.drawn.panel[0]).abs() <= EDGE_REACH)
    }

    /// A press on it: its edge, a tab, a heading, the scrollbar. True when it took the press.
    pub fn press(&mut self, p: [f32; 2]) -> bool {
        if !self.over(p) {
            return false;
        }
        let d = &self.drawn;
        if (p[0] - d.panel[0]).abs() <= EDGE_REACH {
            self.drag = Some(Drag::Edge);
        } else if let Some(i) = d.tabs.iter().position(|t| sheet::inside(p, *t)) {
            self.panel.tab = INSPECTOR_TABS[i].to_string();
            self.scroll = 0.0;
        } else if let Some(sheet) = &d.sheet
            && let Some(t) = sheet::thumb(sheet, d.full, self.scroll)
            && sheet::inside(p, [t[0] - 4.0, t[1], t[2] + 8.0, t[3]])
        {
            self.drag = Some(Drag::Thumb {
                from: p[1],
                scroll: self.scroll,
            });
        } else if let Some((_, name)) = d.folds.iter().find(|(r, _)| sheet::inside(p, *r)) {
            let name = name.clone();
            self.fold(&name);
        }
        true
    }

    /// The pointer moved while pressed: its edge or the thumb follows. True when it did.
    pub fn drag_to(&mut self, p: [f32; 2], window: [f32; 2]) -> bool {
        match self.drag {
            Some(Drag::Edge) => {
                self.panel.size = (window[0] - p[0]).max(NARROWEST).min(window[0] / 2.0);
                true
            }
            Some(Drag::Thumb { from, scroll }) => {
                if let Some(sheet) = &self.drawn.sheet {
                    let full = self.drawn.full;
                    let seen = sheet.seen();
                    let track = seen - sheet::thumb(sheet, full, scroll).map_or(seen, |t| t[3]);
                    let most = sheet::most_scroll(full, seen);
                    if track > 0.0 {
                        self.scroll = (scroll + (p[1] - from) * most / track).clamp(0.0, most);
                    }
                }
                true
            }
            None => false,
        }
    }

    /// A parameter's heading folded, or unfolded, as a click on it does.
    pub fn fold(&mut self, name: &str) {
        if !self.folded.remove(name) {
            self.folded.insert(name.to_string());
        }
    }

    pub fn release(&mut self) -> bool {
        self.drag.take().is_some()
    }

    /// The wheel over it scrolls it, not the graph (BEHAVIOR-ENGINE-INSPECT-04): by lines of a
    /// wheel's steps, or by a touchpad's pixels.
    pub fn wheel(&mut self, lines: f32, pixels: f32) {
        let by = pixels - lines * WHEEL_LINES * sheet::LINE;
        let most = self
            .drawn
            .sheet
            .map_or(0.0, |s| sheet::most_scroll(self.drawn.full, s.seen()));
        self.scroll = (self.scroll + by).clamp(0.0, most);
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
        self.drawn = Drawn {
            panel,
            ..Drawn::default()
        };
        if !self.panel.on {
            return;
        }
        let [x, y, w, h] = panel;
        sheet::ground(pic, panel, true);
        sheet::caption(pic, panel, "INSPECTOR");
        if id != self.shown {
            self.shown = id;
            self.scroll = 0.0;
        }
        let (Some(id), Some(header)) = (id, id.and_then(|id| header(objects, graph, id))) else {
            pic.labels.push(Label {
                text: "Select a node, a port or a link".into(),
                face: Face::Sans,
                size: 12.0,
                colour: TEXT_DIM,
                x: x + w / 2.0,
                baseline: y + h / 2.0,
                width: w,
                to_left: false,
                centred: true,
                owner: Owner::Nobody,
                tip: false,
                wrap: false,
                clip: None,
            });
            return;
        };
        let object = objects.get(id).expect("the header found it");
        sheet::label(
            pic,
            &header.title,
            Face::SansBold,
            14.0,
            TEXT,
            [x + 14.0, y + 48.0],
            w - 28.0,
            None,
        );
        sheet::label(
            pic,
            &header.what,
            Face::Mono,
            sheet::SIZE,
            TEXT_DIM,
            [x + 14.0, y + 66.0],
            w - 28.0,
            None,
        );
        let mut top = y + 82.0;
        if let Some(note) = header.own {
            let lines = note_lines(note, w - 52.0) as f32;
            let height = 7.0 + lines * NOTE_SIZE * WRAPPED_LINE;
            let ground = pic.plain(Look::solid(OWN_GROUND));
            pic.fan(&rounded_rect(x + 14.0, top, w - 28.0, height, 5.0), ground);
            let edge = pic.plain(Look::of(SELECTED, 0.6, [0.0, 0.0]));
            pic.line(
                &crate::render::picture::closed(rounded_rect(x + 14.0, top, w - 28.0, height, 5.0)),
                1.0,
                edge,
            );
            pic.labels.push(Label {
                text: note.to_string(),
                face: Face::Sans,
                size: NOTE_SIZE,
                colour: TEXT,
                x: x + 26.0,
                baseline: top + 17.0,
                width: w - 52.0,
                to_left: false,
                centred: false,
                owner: Owner::Nobody,
                tip: false,
                wrap: true,
                clip: None,
            });
            top += height + 12.0;
        }
        let sheet = Sheet::of(panel, top);
        let counts = [
            info(object).len(),
            props(object).len(),
            params(object).len(),
        ];
        let tabs: Vec<(String, bool)> = INSPECTOR_TABS
            .iter()
            .zip(counts)
            .map(|(t, n)| (format!("{} {n}", t.to_uppercase()), *t == self.panel.tab))
            .collect();
        let tab_places = sheet::tabs(pic, &sheet, x + 14.0, top, &tabs);
        let width = sheet.content[2] - 28.0;
        let lines = lines(object, &self.panel.tab, width, &self.folded);
        let full = sheet::height(&lines);
        self.scroll = self
            .scroll
            .clamp(0.0, sheet::most_scroll(full, sheet.seen()));
        // where each heading is, to fold it
        let mut folds = Vec::new();
        let mut baseline = sheet.first_baseline - self.scroll;
        for line in &lines {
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
        folds.retain(|(r, _)| {
            r[1] + r[3] > sheet.content[1] && r[1] < sheet.content[1] + sheet.seen()
        });
        pic.clip(Some(sheet.content));
        sheet::content(pic, &sheet, &lines, self.scroll);
        sheet::scrollbar(pic, &sheet, full, self.scroll);
        pic.clip(None);
        self.drawn = Drawn {
            panel,
            tabs: tab_places,
            sheet: Some(sheet),
            full,
            folds,
        };
    }
}
