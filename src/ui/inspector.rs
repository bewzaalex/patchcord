//! The inspector: everything PipeWire has on the selected object, as it has it, at the graph's
//! right (spec/ui/engine.md «Inspector», spec/behavior/engine.md «The inspector»).

use super::sheet::{self, Line, PanelFrame, Sheet, Side};
use crate::config::{INSPECTOR_TABS, Panel};
use crate::engine::link::own_link;
use crate::model::{Graph, Node, Object, Objects, Origin, Told};
use crate::render::picture::{Face, Label, Look, Picture, Rect};
use crate::render::text::WRAPPED_LINE;
use crate::tokens::{SELECTED, TEXT, TEXT_DIM};
use serde_json::Value;
use std::collections::BTreeSet;

/// `inspector-min`; `inspector-max` is half the window.
const NARROWEST: f32 = 320.0;
const OWN_GROUND: crate::tokens::Colour = crate::tokens::OWN_NOTE;
/// The size of the note on what Patchcord runs.
pub const NOTE_SIZE: f32 = 11.0;

/// What the inspector says of an object above its tabs (UI-ENGINE-INSPECT-01, 04).
#[derive(Clone, Debug, PartialEq)]
pub struct Header {
    pub title: String,
    pub what: String,
    /// Said first when Patchcord runs the object.
    pub own: Option<&'static str>,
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
                own = Some(
                    "Patchcord runs this node: it makes it and takes it away itself, so it \
                     can't be changed by hand.",
                );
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
                own = Some(
                    "Patchcord runs this link: it makes it and takes it away itself, so it \
                     can't be changed by hand.",
                );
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
            frame: PanelFrame::new(panel, Side::Right, NARROWEST),
            shown: None,
            folded: BTreeSet::new(),
            drawn: Drawn::default(),
        }
    }

    /// I (BEHAVIOR-ENGINE-INSPECT-01).
    pub fn toggle(&mut self) {
        self.frame.toggle();
    }

    /// Its width in a window `window` wide (BEHAVIOR-ENGINE-INSPECT-02).
    pub fn width(&self, window: f32) -> f32 {
        self.frame.size([window, 0.0])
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
        sheet::ground(pic, panel, true);
        sheet::caption(pic, panel, "INSPECTOR");
        if id != self.shown {
            self.shown = id;
            self.frame.scroll.to_top();
        }
        let (Some(id), Some(header)) = (id, id.and_then(|id| header(objects, graph, id))) else {
            pic.labels.push(
                Label::new(
                    "Select a node, a port or a link",
                    Face::Sans,
                    12.0,
                    TEXT_DIM,
                    [x + w / 2.0, y + h / 2.0],
                    w,
                )
                .centred(),
            );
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
        if let Some(origin) = &header.origin {
            sheet::label(
                pic,
                origin,
                Face::Mono,
                sheet::SIZE,
                TEXT_DIM,
                [x + 14.0, top],
                w - 28.0,
                None,
            );
            top += 16.0;
        }
        if let Some(note) = header.own {
            let lines = note_lines(note, w - 52.0) as f32;
            let height = 7.0 + lines * NOTE_SIZE * WRAPPED_LINE;
            let ground = pic.plain(Look::solid(OWN_GROUND));
            let edge = pic.plain(Look::of(SELECTED, 0.6, [0.0, 0.0]));
            pic.rounded_box([x + 14.0, top, w - 28.0, height], 5.0, ground, edge, 1.0);
            pic.labels.push(
                Label::new(
                    note,
                    Face::Sans,
                    NOTE_SIZE,
                    TEXT,
                    [x + 26.0, top + 17.0],
                    w - 52.0,
                )
                .wrapped(),
            );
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
            .map(|(t, n)| {
                (
                    format!("{} {n}", t.to_uppercase()),
                    *t == self.frame.panel.tab,
                )
            })
            .collect();
        let tab_places = sheet::tabs(pic, &sheet, [x + 14.0, top], sheet::TAB_HEIGHT, &tabs);
        let width = sheet.content[2] - 28.0;
        let lines = lines(object, &self.frame.panel.tab, width, &self.folded);
        self.frame.scroll.fit(sheet, sheet.lines_height(&lines));
        // where each heading is, to fold it
        let mut folds = Vec::new();
        let mut baseline = sheet.first_baseline - self.frame.scroll.offset;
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
        sheet::content(pic, &sheet, &lines, self.frame.scroll.offset);
        self.frame.scroll.draw(pic);
        pic.clip(None);
        self.drawn = Drawn {
            tabs: tab_places,
            folds,
        };
    }
}
