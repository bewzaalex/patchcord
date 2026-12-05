//! The graph as something to draw: triangles in the scene's pixels, each vertex saying which
//! element it belongs to, and the text (UI-ENGINE-BLOCK-*, PORT-*, LINK-*, AREA-*). Made again
//! when the graph or the layout changes. Each element knows whose it is, so its look for a
//! selection or a search is worked out without making the triangles again (UI-ENGINE-SELECT-*);
//! what turns `selected` is drawn over the rest by `Picture::chosen`.

use crate::engine::geometry::{
    BLOCK_WIDTH, PILL_TEXT, link_curve_of, on_curve, ordered_ports, pill_width, port_dot,
    port_row_y, widest_pill,
};
use crate::engine::layout::{Area, FrameKind, Layout};
use crate::engine::select::Focus;
use crate::model::{DriverClock, Graph, Media, Node, Origin, Port};
use crate::tokens::*;

/// A vertex: where, how far along its line (for dashes), whose.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub x: f32,
    pub y: f32,
    pub along: f32,
    pub element: u32,
}

/// An element's look: its colour, premultiplied, and its dashes (on 0: solid).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Look {
    pub colour: [f32; 4],
    pub dash: [f32; 2],
    pub _pad: [f32; 2],
}

impl Look {
    pub fn solid(c: Colour) -> Look {
        Look::of(c, 1.0, [0.0, 0.0])
    }
    pub fn of(c: Colour, alpha: f32, dash: [f32; 2]) -> Look {
        let [r, g, b] = c.0;
        Look {
            colour: [r * alpha, g * alpha, b * alpha, alpha],
            dash,
            _pad: [0.0; 2],
        }
    }
    /// Faded to `dim`, its colour kept.
    fn faded(self) -> Look {
        Look {
            colour: self.colour.map(|c| c * DIM),
            ..self
        }
    }
}

/// Whose an element or a line of text is: what decides if it is dimmed.
#[derive(Clone, Debug, PartialEq)]
pub enum Owner {
    /// Never dimmed: areas' titles and lines, what the window shows over the graph.
    Nobody,
    /// A driver's or a group's frame, with the nodes in it.
    Frame(Vec<u32>),
    /// The arrow inside a group, from one node to another.
    Arrow(u32, u32),
    Link(u32),
    Node(u32),
    /// A port's pill, dot and name: (node, port).
    Port(u32, u32),
}

/// What part of what it is, for its look.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    Plain,
    Line,
    Ground,
    Dot(u32),
}

#[derive(Clone, Debug)]
struct Element {
    owner: Owner,
    part: Part,
    look: Look,
}

/// Which face a line of text is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    Sans,
    SansBold,
    SansItalic,
    Mono,
    MonoBold,
    /// Mono with its letters spread by a tenth of its size: a panel's caption and tabs, as
    /// the approved mockups space them.
    MonoTracked,
}

/// A line of text: where its baseline starts, how wide it may be (cut with `…` past it).
#[derive(Clone, Debug)]
pub struct Label {
    pub text: String,
    pub face: Face,
    pub size: f32,
    pub colour: Colour,
    pub x: f32,
    pub baseline: f32,
    pub width: f32,
    /// Ending at `x` when true, else starting there.
    pub to_left: bool,
    pub centred: bool,
    pub owner: Owner,
    /// When cut, shown whole in a tooltip with the pointer over it (UI-ENGINE-BLOCK-04,
    /// PORT-04, LINK-03, AREA-04).
    pub tip: bool,
    /// Wrapped onto more lines at `width`, never cut: a message's text (UI-MESSAGES-TOAST-01).
    pub wrap: bool,
    /// Drawn only inside this rectangle (x, y, width, height): a panel's scrolled content.
    pub clip: Option<Rect>,
}

/// A rectangle: x, y, width, height.
pub type Rect = [f32; 4];

#[derive(Default)]
pub struct Picture {
    pub vertices: Vec<Vertex>,
    elements: Vec<Element>,
    pub labels: Vec<Label>,
    pub size: [f32; 2],
    /// Where drawing is held to a rectangle: from which vertex on, and the rectangle (None:
    /// the whole window again). Only the window's picture has these.
    pub clips: Vec<(u32, Option<Rect>)>,
}

type P = [f32; 2];

impl Picture {
    fn element(&mut self, owner: &Owner, part: Part, look: Look) -> u32 {
        self.elements.push(Element {
            owner: owner.clone(),
            part,
            look,
        });
        (self.elements.len() - 1) as u32
    }
    fn point(&mut self, p: P, along: f32, e: u32) {
        self.vertices.push(Vertex {
            x: p[0],
            y: p[1],
            along,
            element: e,
        });
    }
    /// A convex shape filled, from its middle.
    pub fn fan(&mut self, edge: &[P], e: u32) {
        let n = edge.len() as f32;
        let mid = edge
            .iter()
            .fold([0.0, 0.0], |a, p| [a[0] + p[0] / n, a[1] + p[1] / n]);
        for i in 0..edge.len() {
            self.point(mid, 0.0, e);
            self.point(edge[i], 0.0, e);
            self.point(edge[(i + 1) % edge.len()], 0.0, e);
        }
    }
    fn segment(&mut self, a: P, b: P, width: f32, at: f32, e: u32) -> f32 {
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = d[0].hypot(d[1]);
        if len < 1e-6 {
            return 0.0;
        }
        let n = [-d[1] / len * width / 2.0, d[0] / len * width / 2.0];
        let (up, down) = (
            |p: P| [p[0] + n[0], p[1] + n[1]],
            |p: P| [p[0] - n[0], p[1] - n[1]],
        );
        for (p, al) in [
            (up(a), at),
            (up(b), at + len),
            (down(b), at + len),
            (up(a), at),
            (down(b), at + len),
            (down(a), at),
        ] {
            self.point(p, al, e);
        }
        len
    }
    /// A line along points, `width` wide; its element's look says if it is dashed.
    pub fn line(&mut self, points: &[P], width: f32, e: u32) {
        let mut along = 0.0;
        for k in 1..points.len() {
            along += self.segment(points[k - 1], points[k], width, along, e);
        }
    }
    /// What is drawn from here on is held to `rect`; None lets it go again.
    pub fn clip(&mut self, rect: Option<Rect>) {
        self.clips.push((self.vertices.len() as u32, rect));
    }

    /// An element of a fixed look, never dimmed.
    pub fn plain(&mut self, look: Look) -> u32 {
        self.element(&Owner::Nobody, Part::Plain, look)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn label(
        &mut self,
        text: &str,
        face: Face,
        size: f32,
        colour: Colour,
        at: P,
        width: f32,
        owner: Owner,
        tip: bool,
    ) {
        if !text.is_empty() {
            self.labels.push(Label {
                text: text.to_string(),
                face,
                size,
                colour,
                x: at[0],
                baseline: at[1],
                width,
                to_left: false,
                centred: false,
                owner,
                tip,
                wrap: false,
                clip: None,
            });
        }
    }

    /// Every element's look for a selection or a search.
    pub fn looks(&self, focus: &Focus) -> Vec<Look> {
        self.elements.iter().map(|e| look(e, focus)).collect()
    }

    /// The fading a line of text gets.
    pub fn label_alpha(label: &Label, focus: &Focus) -> f32 {
        if dimmed(&label.owner, focus) {
            DIM
        } else {
            1.0
        }
    }
}

fn dimmed(owner: &Owner, focus: &Focus) -> bool {
    match owner {
        Owner::Nobody => false,
        Owner::Frame(members) => focus.frame_dimmed(members),
        Owner::Arrow(a, b) => focus.dimmed(*a) && focus.dimmed(*b),
        Owner::Link(l) => focus.link_dimmed(*l),
        Owner::Node(n) => focus.dimmed(*n),
        Owner::Port(n, p) => focus.port_dimmed(*n, *p),
    }
}

/// What is dimmed is faded to `dim`, its colours turned grey, its lines dotted; a dimmed
/// block's body stays solid (UI-ENGINE-SELECT).
fn look(e: &Element, focus: &Focus) -> Look {
    if let (Owner::Port(n, _), Part::Dot(_)) = (&e.owner, e.part)
        && focus.chosen_node == Some(*n)
    {
        return Look::solid(SELECTED);
    }
    if let Part::Dot(port) = e.part
        && focus.chosen_ports.contains(&port)
    {
        return Look::solid(SELECTED);
    }
    if !dimmed(&e.owner, focus) {
        return e.look;
    }
    match e.part {
        Part::Plain => e.look.faded(),
        Part::Line => Look::of(TEXT_DIM, DIM, DIM_DASH),
        Part::Ground => Look::solid(BLOCK.over(BACKGROUND, DIM)),
        Part::Dot(_) => Look::of(TEXT_DIM, DIM, [0.0, 0.0]),
    }
}

fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<P> {
    let corners = [
        [x + w - r, y + r],
        [x + w - r, y + h - r],
        [x + r, y + h - r],
        [x + r, y + r],
    ];
    let mut edge = Vec::new();
    for (c, k) in corners.iter().enumerate() {
        for s in 0..=6 {
            let a = (c as f32 - 1.0 + s as f32 / 6.0) * std::f32::consts::FRAC_PI_2;
            edge.push([k[0] + a.cos() * r, k[1] + a.sin() * r]);
        }
    }
    edge
}

/// What a driver's title says of its clock: «48 kHz · quantum 1024 · 21.3 ms» for audio, «30 fps»
/// for video (UI-ENGINE-AREA-02).
pub fn clock_title(clock: &DriverClock, video: bool) -> String {
    let (num, denom) = clock.rate;
    let seconds = clock.quantum as f64 * num as f64 / denom.max(1) as f64;
    if video {
        let fps = if seconds > 0.0 { 1.0 / seconds } else { 0.0 };
        return format!("{} fps", trimmed(fps));
    }
    let khz = denom as f64 / num.max(1) as f64 / 1000.0;
    format!(
        "{} kHz · quantum {} · {:.1} ms",
        trimmed(khz),
        clock.quantum,
        seconds * 1000.0
    )
}

/// A number with one decimal, the decimal left out when it is 0: «48», «44.1».
fn trimmed(v: f64) -> String {
    let text = format!("{v:.1}");
    text.strip_suffix(".0").map_or(text.clone(), str::to_string)
}

pub fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<P> {
    rounded(x, y, w, h, r)
}

pub fn closed(mut edge: Vec<P>) -> Vec<P> {
    edge.push(edge[0]);
    edge
}

pub fn circle(c: P, r: f32) -> Vec<P> {
    (0..20)
        .map(|k| k as f32 * std::f32::consts::PI / 10.0)
        .map(|a| [c[0] + a.cos() * r, c[1] + a.sin() * r])
        .collect()
}

/// A port's pill: square against the frame, round at its other end (UI-ENGINE-PORT-03).
fn pill(edge: f32, y: f32, width: f32, input: bool) -> Vec<P> {
    let (r, s) = (8.0, if input { 1.0 } else { -1.0 });
    let end = edge + s * (width - r);
    let mut e = vec![[edge, y - r]];
    for k in 0..=8 {
        let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 8.0;
        e.push([end + s * a.cos() * r, y + a.sin() * r]);
    }
    e.push([edge, y + r]);
    e
}

pub fn origin_colour(o: Origin) -> Colour {
    match o {
        Origin::Hardware => ORIGIN_HARDWARE,
        Origin::Program => ORIGIN_PROGRAM,
        Origin::Virtual => ORIGIN_VIRTUAL,
        Origin::Network => ORIGIN_NETWORK,
        Origin::Internal => ORIGIN_INTERNAL,
        Origin::Patchcord => ORIGIN_PATCHCORD,
        Origin::Unknown => ORIGIN_UNKNOWN,
    }
}

/// A port's group colour (UI-ENGINE-PORT-02).
pub fn port_colour(p: &Port) -> Colour {
    match p.media {
        Media::Midi => PORT_MIDI,
        Media::Video => PORT_VIDEO,
        Media::Audio | Media::Unknown => match p.channel.as_deref() {
            Some("FL" | "FR") => PORT_FRONT,
            Some("FC") => PORT_CENTER,
            Some("LFE") => PORT_LFE,
            Some("RL" | "RR") => PORT_REAR,
            Some("SL" | "SR") => PORT_SIDE,
            Some("MONO") => PORT_MONO,
            _ => PORT_OTHER,
        },
    }
}

/// A group's kind: its `node.link-group` without its numbers (UI-ENGINE-AREA-03).
fn group_kind(group: &str) -> String {
    group
        .split('-')
        .filter(|w| !w.chars().all(|c| c.is_ascii_digit()))
        .collect::<Vec<_>>()
        .join("-")
}

/// A cross in a red ring, with PipeWire's reason under it on one line (UI-ENGINE-LINK-03, AREA-04).
fn error_mark(pic: &mut Picture, owner: &Owner, mid: P, reason: &str) {
    let red = pic.element(owner, Part::Plain, Look::solid(ERROR));
    let ground = pic.element(owner, Part::Plain, Look::solid(BACKGROUND));
    pic.fan(&circle(mid, 11.0), red);
    pic.segment(
        [mid[0] - 4.5, mid[1] - 4.5],
        [mid[0] + 4.5, mid[1] + 4.5],
        2.4,
        0.0,
        ground,
    );
    pic.segment(
        [mid[0] + 4.5, mid[1] - 4.5],
        [mid[0] - 4.5, mid[1] + 4.5],
        2.4,
        0.0,
        ground,
    );
    let width = BLOCK_WIDTH - 24.0;
    let boxed = pic.element(
        owner,
        Part::Plain,
        Look::solid(Colour([0.059, 0.063, 0.075])),
    );
    pic.fan(
        &rounded(mid[0] - width / 2.0, mid[1] + 15.0, width, 17.0, 4.0),
        boxed,
    );
    pic.line(
        &closed(rounded(
            mid[0] - width / 2.0,
            mid[1] + 15.0,
            width,
            17.0,
            4.0,
        )),
        1.0,
        red,
    );
    pic.labels.push(Label {
        text: reason.to_string(),
        face: Face::Sans,
        size: 10.0,
        colour: ERROR,
        x: mid[0],
        baseline: mid[1] + 27.0,
        width: width - 16.0,
        to_left: false,
        centred: true,
        owner: owner.clone(),
        tip: true,
        wrap: false,
        clip: None,
    });
}

/// A port's name in its pill, starting at the frame's side.
#[allow(clippy::too_many_arguments)]
fn port_label(
    edge: f32,
    y: f32,
    input: bool,
    port: &Port,
    width: f32,
    face: Face,
    colour: Colour,
    owner: Owner,
) -> Label {
    Label {
        text: port.name.clone(),
        face,
        size: SIZE_PORT,
        colour,
        x: if input {
            edge + PILL_TEXT
        } else {
            edge - PILL_TEXT
        },
        baseline: y + 3.5,
        width: width - PILL_TEXT - PILL_PAD,
        to_left: !input,
        centred: false,
        owner,
        tip: true,
        wrap: false,
        clip: None,
    }
}

fn block(pic: &mut Picture, graph: &Graph, layout: &Layout, node: &Node) {
    let Some(place) = layout.places.get(&node.id) else {
        return;
    };
    let (x, y, h, w) = (place.x, place.y, place.height, BLOCK_WIDTH);
    let owner = Owner::Node(node.id);
    let ground = pic.element(&owner, Part::Ground, Look::solid(BLOCK));
    pic.fan(&rounded(x, y, w, h, FRAME_RADIUS), ground);
    let in_error = node.state.as_deref() == Some("error");
    let frame = pic.element(
        &owner,
        Part::Line,
        Look::solid(if in_error {
            ERROR
        } else {
            origin_colour(node.origin)
        }),
    );
    pic.line(
        &closed(rounded(x, y, w, h, FRAME_RADIUS)),
        FRAME_LINE,
        frame,
    );

    // its name, or its id where it has none; its id and class; what it carries (UI-ENGINE-BLOCK-03, 05)
    match &node.name {
        Some(name) => pic.label(
            name,
            Face::SansBold,
            SIZE_NAME,
            TEXT,
            [x + 12.0, y + 17.0],
            w - 24.0,
            owner.clone(),
            true,
        ),
        None => pic.label(
            &node.id.to_string(),
            Face::SansBold,
            SIZE_NAME,
            TEXT_DIM,
            [x + 12.0, y + 17.0],
            w - 24.0,
            owner.clone(),
            false,
        ),
    }
    let class = node.class.as_deref().unwrap_or("no media class");
    pic.label(
        &format!("{} · {class}", node.id),
        Face::Mono,
        SIZE_DETAIL,
        TEXT_DIM,
        [x + 12.0, y + 31.0],
        w - 24.0,
        owner.clone(),
        false,
    );
    if let Some(carries) = &node.carries {
        pic.label(
            carries,
            Face::SansItalic,
            SIZE_CARRIES,
            TEXT_DIM,
            [x + 12.0, y + 42.0],
            w - 24.0,
            owner.clone(),
            false,
        );
    }

    // ports: a pill, the name in it, a dot on the edge (UI-ENGINE-PORT-01..04)
    let (ins, outs) = ordered_ports(graph, node);
    let both = !ins.is_empty() && !outs.is_empty();
    for (input, ports) in [(true, &ins), (false, &outs)] {
        let edge = if input { x } else { x + w };
        for (row, id) in ports.iter().enumerate() {
            let port = &graph.ports[id];
            let py = y + port_row_y(row);
            let inside = if input {
                edge + FRAME_LINE / 2.0
            } else {
                edge - FRAME_LINE / 2.0
            };
            let mine = Owner::Port(node.id, port.id);
            let pill_look = pic.element(&mine, Part::Plain, Look::solid(PILL));
            pic.fan(
                &pill(
                    inside,
                    py,
                    pill_width(&port.name, both) - FRAME_LINE / 2.0,
                    input,
                ),
                pill_look,
            );
            pic.labels.push(port_label(
                edge,
                py,
                input,
                port,
                widest_pill(both),
                Face::Mono,
                TEXT,
                mine.clone(),
            ));
            let ring = pic.element(&mine, Part::Plain, Look::solid(PORT_DOT_RING));
            pic.fan(&circle([edge, py], PORT_DOT / 2.0 + 0.9), ring);
            let dot = pic.element(&mine, Part::Dot(port.id), Look::solid(port_colour(port)));
            pic.fan(&circle([edge, py], PORT_DOT / 2.0 - 0.9), dot);
        }
    }
    if let (true, Some(reason)) = (in_error, &node.error) {
        error_mark(pic, &owner, [x + w / 2.0, y + h / 2.0 - 6.0], reason);
    }
}

impl Picture {
    pub fn of(graph: &Graph, layout: &Layout) -> Picture {
        let mut pic = Picture {
            size: layout.size(),
            ..Picture::default()
        };
        let width = pic.size[0];

        // areas' titles and their lines (UI-ENGINE-AREA-01)
        for (area, y) in &layout.titles {
            let title = match area {
                Area::Active => "ACTIVE",
                Area::Asleep => "ASLEEP",
                Area::NotLinked => "NOT LINKED",
            };
            pic.label(
                title,
                Face::Mono,
                SIZE_AREA,
                AREA_TITLE,
                [0.0, y + 12.0],
                width,
                Owner::Nobody,
                false,
            );
            let line = pic.plain(Look::solid(AREA_LINE));
            pic.segment([0.0, y + 20.0], [width, y + 20.0], 1.0, 0.0, line);
        }
        // drivers' and groups' frames (UI-ENGINE-AREA-02, 03)
        for f in &layout.frames {
            let owner = Owner::Frame(f.members.clone());
            let (look, title, ink) = match &f.kind {
                FrameKind::Driver(Some(id)) => {
                    let name = graph
                        .nodes
                        .get(id)
                        .and_then(|n| n.name.clone())
                        .unwrap_or_default();
                    let title = match graph.clocks.get(id) {
                        Some(clock) => {
                            let video = graph
                                .nodes
                                .get(id)
                                .and_then(|n| n.class.as_deref())
                                .is_some_and(|c| c.contains("Video"));
                            format!("DRIVER · {id} · {name} · {}", clock_title(clock, video))
                        }
                        None => format!("DRIVER · {id} · {name}"),
                    };
                    (Look::solid(DRIVER_LINE), title, TEXT)
                }
                FrameKind::Driver(None) => (
                    Look::solid(DRIVER_LINE),
                    "DRIVER · unknown".to_string(),
                    TEXT,
                ),
                FrameKind::Group(g) => (
                    Look::of(GROUP_LINE, 1.0, GROUP_DASH),
                    format!("GROUP · {} · SOUND PASSES INSIDE", group_kind(g)),
                    TEXT_DIM,
                ),
            };
            let e = pic.element(&owner, Part::Line, look);
            pic.line(&closed(rounded(f.x, f.y, f.width, f.height, 8.0)), 1.0, e);
            pic.label(
                &title,
                Face::Mono,
                SIZE_TITLE,
                ink,
                [f.x + 10.0, f.y + 15.0],
                f.width - 20.0,
                owner,
                false,
            );
        }
        // inside a group, from what takes the sound in to what sends it on
        for (from, to) in &layout.arrows {
            let (Some(a), Some(b)) = (layout.places.get(from), layout.places.get(to)) else {
                continue;
            };
            let owner = Owner::Arrow(*from, *to);
            let (s, t) = (
                [a.x + BLOCK_WIDTH + 4.0, a.y + 24.0],
                [b.x - 6.0, b.y + 24.0],
            );
            let curve = [s, [s[0] + 26.0, s[1]], [t[0] - 24.0, t[1]], t];
            let e = pic.element(&owner, Part::Line, Look::of(TEXT_DIM, 1.0, ARROW_DASH));
            let points: Vec<P> = (0..=16)
                .map(|k| on_curve(&curve, k as f32 / 16.0))
                .collect();
            pic.line(&points, 1.0, e);
            let head = pic.element(&owner, Part::Plain, Look::solid(TEXT_DIM));
            pic.fan(
                &[t, [t[0] - 6.0, t[1] - 3.5], [t[0] - 6.0, t[1] + 3.5]],
                head,
            );
        }
        // links, under the blocks (UI-ENGINE-LINK-01..06)
        for l in graph.links.values() {
            let Some(curve) = link_curve_of(graph, layout, l.id) else {
                continue;
            };
            let owner = Owner::Link(l.id);
            let points: Vec<P> = (0..=32)
                .map(|k| on_curve(&curve, k as f32 / 32.0))
                .collect();
            let colour = graph
                .ports
                .get(&l.output_port)
                .map_or(PORT_OTHER, port_colour);
            let state = l.state.as_deref().unwrap_or("init");
            let dash = if l.passive { LINK_DASH } else { [0.0, 0.0] };
            let look = match state {
                "active" => Look::of(colour, 1.0, dash),
                "error" => Look::of(ERROR, 1.0, dash),
                _ => Look::of(colour, LINK_PAUSED, dash),
            };
            let e = pic.element(&owner, Part::Line, look);
            pic.line(&points, LINK_WIDTH, e);
            if state == "error" {
                error_mark(
                    &mut pic,
                    &owner,
                    on_curve(&curve, 0.5),
                    l.error.as_deref().unwrap_or(""),
                );
            }
        }
        for node in graph.nodes.values() {
            block(&mut pic, graph, layout, node);
        }
        pic
    }

    /// What turns `selected`, drawn over everything else: a selected node's frame, thicker; the
    /// links in `selected`, thicker; selected ports' pills over the frame's line, their names in
    /// `selected-ink`, bold, and their dots (UI-ENGINE-SELECT-01..03).
    pub fn chosen(graph: &Graph, layout: &Layout, focus: &Focus) -> Picture {
        let mut pic = Picture::default();
        let yellow = pic.plain(Look::solid(SELECTED));
        for l in &focus.chosen_links {
            if let Some(curve) = link_curve_of(graph, layout, *l) {
                let points: Vec<P> = (0..=32)
                    .map(|k| on_curve(&curve, k as f32 / 32.0))
                    .collect();
                pic.line(&points, LINK_WIDTH_SELECTED, yellow);
            }
        }
        if let Some(place) = focus.chosen_node.and_then(|n| layout.places.get(&n)) {
            pic.line(
                &closed(rounded(
                    place.x,
                    place.y,
                    BLOCK_WIDTH,
                    place.height,
                    FRAME_RADIUS,
                )),
                FRAME_LINE_SELECTED,
                yellow,
            );
        }
        for p in &focus.chosen_ports {
            let (Some(port), Some(dot)) = (graph.ports.get(p), port_dot(graph, layout, *p)) else {
                continue;
            };
            let Some(node) = graph.nodes.get(&port.node) else {
                continue;
            };
            let both = !node.inputs.is_empty() && !node.outputs.is_empty();
            let input = port.direction == crate::model::Direction::Input;
            let over = if input {
                dot[0] - FRAME_LINE_SELECTED / 2.0
            } else {
                dot[0] + FRAME_LINE_SELECTED / 2.0
            };
            pic.fan(
                &pill(
                    over,
                    dot[1],
                    pill_width(&port.name, both) + FRAME_LINE_SELECTED / 2.0,
                    input,
                ),
                yellow,
            );
            pic.labels.push(port_label(
                dot[0],
                dot[1],
                input,
                port,
                widest_pill(both),
                Face::MonoBold,
                SELECTED_INK,
                Owner::Nobody,
            ));
            let ring = pic.plain(Look::solid(PORT_DOT_RING));
            pic.fan(&circle(dot, PORT_DOT / 2.0 + 0.9), ring);
            pic.fan(&circle(dot, PORT_DOT / 2.0 - 0.9), yellow);
        }
        pic
    }

    /// The looks of a picture drawn over another, its elements numbered after `first`.
    pub fn renumbered(mut self, first: u32) -> (Vec<Vertex>, Vec<Look>, Vec<Label>) {
        for v in &mut self.vertices {
            v.element += first;
        }
        (
            self.vertices,
            self.elements.into_iter().map(|e| e.look).collect(),
            self.labels,
        )
    }
}

impl Picture {
    /// Another picture drawn over this one, its elements numbered after this one's.
    pub fn append(&mut self, other: Picture) {
        let first = self.elements.len() as u32;
        self.vertices
            .extend(other.vertices.into_iter().map(|v| Vertex {
                element: v.element + first,
                ..v
            }));
        self.elements.extend(other.elements);
        self.labels.extend(other.labels);
    }

    /// A link carried from a port's dot to `to`, the pointer or the dot of a port it holds to,
    /// ringed; for an end of `moving`, its old line dashed (BEHAVIOR-ENGINE-LINK-01, 03, 04).
    pub fn carried(
        graph: &Graph,
        layout: &Layout,
        from: u32,
        to: P,
        held: bool,
        moving: Option<u32>,
    ) -> Picture {
        let mut pic = Picture::default();
        let Some(dot) = port_dot(graph, layout, from) else {
            return pic;
        };
        if let Some(curve) = moving.and_then(|l| link_curve_of(graph, layout, l)) {
            let old = pic.plain(Look::of(SELECTED, 1.0, LINK_DASH));
            let points: Vec<P> = (0..=32)
                .map(|k| on_curve(&curve, k as f32 / 32.0))
                .collect();
            pic.line(&points, LINK_WIDTH_SELECTED, old);
        }
        let output = graph
            .ports
            .get(&from)
            .is_some_and(|p| p.direction == crate::model::Direction::Output);
        let curve = if output {
            crate::engine::geometry::link_curve(dot, to, 0.0)
        } else {
            crate::engine::geometry::link_curve(to, dot, 0.0)
        };
        let yellow = pic.plain(Look::solid(SELECTED));
        let points: Vec<P> = (0..=32)
            .map(|k| on_curve(&curve, k as f32 / 32.0))
            .collect();
        pic.line(&points, LINK_WIDTH_SELECTED, yellow);
        if held {
            pic.line(&closed(circle(to, PORT_DOT / 2.0 + 3.5)), 1.6, yellow);
        }
        pic
    }
}
