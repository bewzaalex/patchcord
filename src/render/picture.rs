//! The graph as something to draw: triangles in the scene's pixels, each vertex saying which
//! element it belongs to, and the text (UI-ENGINE-BLOCK-*, PORT-*, LINK-*, AREA-*). Made again
//! when the graph or the layout changes. Each element knows whose it is, so its look for a
//! selection or a search is worked out without making the triangles again (UI-ENGINE-SELECT-*);
//! what turns `selected` is drawn over the rest by `Picture::chosen`.

use crate::engine::geometry::{
    BLOCK_WIDTH, PILL_TEXT, link_curve_of, on_curve, ordered_ports, pill_width, port_dot,
    port_row_y, widest_pill,
};
use crate::engine::layout::Layout;
use crate::engine::select::Focus;
use crate::model::{Graph, Media, Node, Origin, Port};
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

/// An element's look: its colour, premultiplied, and its dashes (on 0: solid); or, for a
/// shadow, how soft it is and the rounded box that casts it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Look {
    pub colour: [f32; 4],
    pub dash: [f32; 2],
    /// A shadow's Gaussian sigma and its box's corner radius; sigma 0: not a shadow.
    pub soft: [f32; 2],
    /// The box that casts it: x, y, width, height, where the triangles are.
    pub caster: [f32; 4],
    /// How much of the ground under the graph shows through it, as one opaque colour: the
    /// light where it stands, or `background` (UI-ENGINE-LIGHT-01); the rest the GPU's padding.
    pub ground: [f32; 4],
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
            ..Look::default()
        }
    }
    /// A shadow of a box `caster` with corners of `radius`, its edge soft as a Gaussian of
    /// `sigma`: the colour at `alpha` deep inside, fading out across the edge.
    pub fn shadow(c: Colour, alpha: f32, caster: Rect, radius: f32, sigma: f32) -> Look {
        Look {
            soft: [sigma, radius],
            caster,
            ..Look::of(c, alpha, [0.0, 0.0])
        }
    }
    /// The ground under the graph, where it stands: what must look like it, so nothing under
    /// it shows through (UI-ENGINE-LIGHT-01).
    pub fn ground() -> Look {
        Look {
            ground: [1.0, 0.0, 0.0, 0.0],
            ..Look::default()
        }
    }
    /// `c` at `alpha` over the ground where it stands, as one opaque colour.
    pub fn on_ground(c: Colour, alpha: f32) -> Look {
        Look {
            ground: [1.0 - alpha, 0.0, 0.0, 0.0],
            ..Look::of(c, alpha, [0.0, 0.0])
        }
    }
    /// Faded to `dim`, its colour kept.
    fn faded(self) -> Look {
        Look {
            colour: self.colour.map(|c| c * DIM),
            ground: self.ground.map(|g| g * DIM),
            ..self
        }
    }
}

/// Whose an element or a line of text is: what decides if it is dimmed.
#[derive(Clone, Debug, PartialEq)]
pub enum Owner {
    /// Never dimmed: areas' titles and lines, what the window shows over the graph.
    Nobody,
    /// A group's frame, with the nodes in it.
    GroupFrame(Vec<u32>),
    /// The arrow inside a group, from one node to another, with the nodes of its group's frame:
    /// dimmed as its frame is.
    Arrow(u32, u32, Vec<u32>),
    Link(u32),
    Node(u32),
    /// A port's pill, dot and name: (node, port).
    Port(u32, u32),
}

/// What part of what it is, for its look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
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

/// One element of a picture as drawn (`Picture::drawn`).
#[derive(Debug)]
pub struct Drawn<'a> {
    pub owner: &'a Owner,
    pub part: Part,
    pub look: Look,
    pub points: Vec<P>,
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

impl Label {
    /// A line of text whose baseline starts at `at`, cut with `…` past `width`: nobody's,
    /// with no tooltip, not wrapped, not clipped.
    pub fn new(
        text: impl Into<String>,
        face: Face,
        size: f32,
        colour: Colour,
        at: P,
        width: f32,
    ) -> Label {
        Label {
            text: text.into(),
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
            clip: None,
        }
    }
    /// Ending at its `x` when `to_left`, else starting there.
    pub fn to_left(mut self, to_left: bool) -> Label {
        self.to_left = to_left;
        self
    }
    /// Centred on its `x`.
    pub fn centred(mut self) -> Label {
        self.centred = true;
        self
    }
    pub fn owner(mut self, owner: Owner) -> Label {
        self.owner = owner;
        self
    }
    /// Shown whole in a tooltip when cut, if `tip`.
    pub fn tip(mut self, tip: bool) -> Label {
        self.tip = tip;
        self
    }
    /// Wrapped onto more lines at its width, never cut.
    pub fn wrapped(mut self) -> Label {
        self.wrap = true;
        self
    }
    /// Drawn only inside `clip`, when there is one.
    pub fn clip(mut self, clip: Option<Rect>) -> Label {
        self.clip = clip;
        self
    }
}

/// A rectangle: x, y, width, height.
pub type Rect = [f32; 4];

/// A rectangle's corners, clockwise from its top left.
pub fn corners([x, y, w, h]: Rect) -> [P; 4] {
    [[x, y], [x + w, y], [x + w, y + h], [x, y + h]]
}

/// Whether a point is in a rectangle, its edges included.
pub fn inside(p: P, [x, y, w, h]: Rect) -> bool {
    p[0] >= x && p[0] <= x + w && p[1] >= y && p[1] <= y + h
}

#[derive(Default)]
pub struct Picture {
    pub vertices: Vec<Vertex>,
    elements: Vec<Element>,
    pub labels: Vec<Label>,
    /// From which vertex on what is drawn over the graph's text: the error marks, «over
    /// everything» (UI-ENGINE-AREA-04, LINK-03); and their text, drawn after the graph's.
    pub marks_from: u32,
    pub mark_labels: Vec<Label>,
    /// The graph's: from which vertex on its blocks are drawn, its links and frames before.
    pub blocks_from: u32,
    /// What turns `selected`'s: up to which vertex it is drawn under the graph's blocks, a
    /// selected node's links (UI-ENGINE-SELECT-01); the rest over everything.
    pub under_blocks_until: u32,
    pub size: [f32; 2],
    /// Where drawing is held to a rectangle: from which vertex on, and the rectangle (None:
    /// the whole window again). Only the window's picture has these.
    pub clips: Vec<(u32, Option<Rect>)>,
    /// The window's: from which vertex and which label on what floats over all else, its own
    /// text over the rest's (a list open in Devices, a tooltip); None, nothing does.
    pub over_from: Option<(u32, usize)>,
    /// The window's: the graph's room, lit (UI-ENGINE-LIGHT-01); its ground the first
    /// `under_graph` vertices, drawn before the graph. None: `background` alone.
    pub light: Option<Rect>,
    pub under_graph: u32,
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
    /// A line along points, `width` wide; its element's look says if it is dashed. Where it
    /// bends, its edges meet: each point is pushed out along the bend's middle, so a curve or a
    /// rounded corner zoomed in has no notches between its pieces.
    pub fn line(&mut self, points: &[P], width: f32, e: u32) {
        // the points, one on top of the one before left out; each piece's length and the unit
        // normal to it, worked out once: a line's points were most of the time of `Picture::of`
        // on `stress`; worked out once, `Picture::of` went from 18 ms to 16 ms (f34774e)
        let mut kept: Vec<P> = Vec::with_capacity(points.len());
        let mut normals: Vec<P> = Vec::with_capacity(points.len());
        let mut lengths: Vec<f32> = Vec::with_capacity(points.len());
        for &p in points {
            if let Some(q) = kept.last() {
                let (dx, dy) = (p[0] - q[0], p[1] - q[1]);
                let len = dx.hypot(dy);
                if len <= 1e-4 {
                    continue;
                }
                normals.push([-dy / len, dx / len]);
                lengths.push(len);
            }
            kept.push(p);
        }
        if kept.len() < 2 {
            return;
        }
        let closed = kept.len() > 2 && kept[0] == kept[kept.len() - 1];
        let last = kept.len() - 1;
        let sides: Vec<P> = (0..kept.len())
            .map(|k| {
                let before = (k > 0).then(|| normals[k - 1]);
                let after = (k < last).then(|| normals[k]);
                let (before, after) = match (before, after) {
                    (None, Some(a)) if closed => (Some(normals[last - 1]), Some(a)),
                    (Some(b), None) if closed => (Some(b), Some(normals[0])),
                    other => other,
                };
                let n = match (before, after) {
                    (Some(b), Some(a)) => {
                        let m = [b[0] + a[0], b[1] + a[1]];
                        let len = m[0].hypot(m[1]).max(1e-6);
                        let m = [m[0] / len, m[1] / len];
                        // longer where it bends, so the edges keep the width; held for sharp bends
                        let stretch = 1.0 / (m[0] * a[0] + m[1] * a[1]).max(0.5);
                        [m[0] * stretch, m[1] * stretch]
                    }
                    (Some(n), None) | (None, Some(n)) => n,
                    (None, None) => [0.0, 0.0],
                };
                [n[0] * width / 2.0, n[1] * width / 2.0]
            })
            .collect();
        let mut along = 0.0;
        for k in 1..kept.len() {
            let (a, b) = (kept[k - 1], kept[k]);
            let len = lengths[k - 1];
            let (na, nb) = (sides[k - 1], sides[k]);
            let up = |p: P, n: P| [p[0] + n[0], p[1] + n[1]];
            let down = |p: P, n: P| [p[0] - n[0], p[1] - n[1]];
            for (p, al) in [
                (up(a, na), along),
                (up(b, nb), along + len),
                (down(b, nb), along + len),
                (up(a, na), along),
                (down(b, nb), along + len),
                (down(a, na), along),
            ] {
                self.point(p, al, e);
            }
            along += len;
        }
    }
    /// A box with rounded corners: filled with `ground`, its edge a line `width` wide with
    /// `edge`.
    pub fn rounded_box(&mut self, rect: Rect, radius: f32, ground: u32, edge: u32, width: f32) {
        let [x, y, w, h] = rect;
        let outline = rounded_rect(x, y, w, h, radius);
        self.fan(&outline, ground);
        self.line(&closed(outline), width, edge);
    }
    /// A cross: two strokes `width` wide, out `arm` from `mid` each way, corner to corner.
    pub fn cross(&mut self, mid: P, arm: f32, width: f32, e: u32) {
        let [x, y] = mid;
        self.line(&[[x - arm, y - arm], [x + arm, y + arm]], width, e);
        self.line(&[[x + arm, y - arm], [x - arm, y + arm]], width, e);
    }
    /// What is drawn from here on floats over all drawn before it, the text of what is under it
    /// included: a list open over Devices, a tooltip. Once a picture's.
    pub fn float(&mut self) {
        if self.over_from.is_none() {
            self.over_from = Some((self.vertices.len() as u32, self.labels.len()));
        }
    }

    /// The graph's room lit by `scene-light` (UI-ENGINE-LIGHT-01): its ground, drawn before the
    /// graph, so the first thing the window's picture has.
    pub fn lit(&mut self, room: Rect) {
        debug_assert!(
            self.vertices.is_empty(),
            "the room's ground before all else"
        );
        let look = self.plain(Look::ground());
        self.fan(&corners(room), look);
        self.light = Some(room);
        self.under_graph = self.vertices.len() as u32;
    }

    /// The whole picture drawn `k` times as large, about the window's top left: what the window
    /// shows over the graph, laid out at `font-size`'s share of 11 px (INTEGRATION-DESKTOP-
    /// FONTS-03). Its points, lines' lengths, text, clips, light and shadows all with it.
    pub fn zoomed(mut self, k: f32) -> Picture {
        if k == 1.0 {
            return self;
        }
        let r = |[x, y, w, h]: Rect| [x * k, y * k, w * k, h * k];
        for v in &mut self.vertices {
            v.x *= k;
            v.y *= k;
            v.along *= k;
        }
        for e in &mut self.elements {
            e.look.dash = e.look.dash.map(|d| d * k);
            e.look.soft = e.look.soft.map(|s| s * k);
            e.look.caster = r(e.look.caster);
        }
        for l in self.labels.iter_mut().chain(&mut self.mark_labels) {
            l.size *= k;
            l.x *= k;
            l.baseline *= k;
            l.width *= k;
            l.clip = l.clip.map(r);
        }
        for (_, clip) in &mut self.clips {
            *clip = clip.map(r);
        }
        self.light = self.light.map(r);
        self.size = self.size.map(|s| s * k);
        self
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
            self.labels.push(
                Label::new(text, face, size, colour, at, width)
                    .owner(owner)
                    .tip(tip),
            );
        }
    }

    /// What is drawn, element by element: whose it is, what part, its look and its triangles'
    /// points. For the tests, which check the picture against the specification.
    pub fn drawn(&self) -> Vec<Drawn<'_>> {
        let mut points = vec![Vec::new(); self.elements.len()];
        for v in &self.vertices {
            points[v.element as usize].push([v.x, v.y]);
        }
        self.elements
            .iter()
            .zip(points)
            .map(|(e, points)| Drawn {
                owner: &e.owner,
                part: e.part,
                look: e.look,
                points,
            })
            .collect()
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
        Owner::GroupFrame(members) => focus.group_frame_dimmed(members),
        Owner::Arrow(_, _, members) => focus.group_frame_dimmed(members),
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
        // a group's frame and its arrows keep their dashes, so a group dimmed still reads as
        // one; every other line dotted
        Part::Line if e.look.dash == GROUP_DASH => Look::of(TEXT_DIM, DIM, GROUP_DASH),
        Part::Line => Look::of(TEXT_DIM, DIM, DIM_DASH),
        Part::Ground => Look::on_ground(BLOCK, DIM),
        Part::Dot(_) => Look::of(TEXT_DIM, DIM, [0.0, 0.0]),
    }
}

/// Pieces a rounded corner is drawn in.
const CORNER_PIECES: f32 = 10.0;

/// An arc of a circle round `c`, `r` across, from angle `from` to `to` (radians, as `cos` and
/// `sin` turn: 0 at the right, a quarter turn down), a point every `step`, and one exactly at
/// `to`: so an arc that ends between steps still ends where it should.
pub fn arc(c: P, r: f32, from: f32, to: f32, step: f32) -> Vec<P> {
    let whole = ((to - from) / step).floor().max(0.0) as usize;
    let mut angles: Vec<f32> = (0..=whole).map(|k| from + k as f32 * step).collect();
    if angles.last().is_some_and(|a| to - a > step * 1e-3) {
        angles.push(to);
    }
    angles
        .into_iter()
        .map(|a| [c[0] + a.cos() * r, c[1] + a.sin() * r])
        .collect()
}

/// A rectangle's edge, clockwise from the top right, each corner rounded by its own radius:
/// the top right's, the bottom right's, the bottom left's, the top left's; a corner of 0 square.
pub fn rounded_corners(x: f32, y: f32, w: f32, h: f32, radii: [f32; 4]) -> Vec<P> {
    use std::f32::consts::FRAC_PI_2;
    let [tr, br, bl, tl] = radii;
    let corners = [
        ([x + w - tr, y + tr], tr),
        ([x + w - br, y + h - br], br),
        ([x + bl, y + h - bl], bl),
        ([x + tl, y + tl], tl),
    ];
    let mut edge = Vec::new();
    for (k, (c, r)) in corners.into_iter().enumerate() {
        if r == 0.0 {
            edge.push(c);
            continue;
        }
        let from = (k as f32 - 1.0) * FRAC_PI_2;
        edge.extend(arc(c, r, from, from + FRAC_PI_2, FRAC_PI_2 / CORNER_PIECES));
    }
    edge
}

/// A rectangle's edge with corners rounded `r`, clockwise from the top right.
pub fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<P> {
    rounded_corners(x, y, w, h, [r; 4])
}

/// A link carried free of any port: out of its port's side, then on to the pointer, the pull
/// half the way there, at most `carry-pull`; a short pull stays near straight, one behind the
/// port turns back in one smooth bend (BEHAVIOR-ENGINE-LINK-01).
fn carried_curve(dot: P, to: P, side: f32) -> [P; 4] {
    let way = (to[0] - dot[0]).hypot(to[1] - dot[1]);
    let pull = (way / 2.0).min(crate::tokens::CARRY_PULL);
    let handle = [dot[0] + side * pull, dot[1]];
    [
        dot,
        handle,
        [(handle[0] + to[0]) / 2.0, (handle[1] + to[1]) / 2.0],
        to,
    ]
}

/// A link's curve as points, about one every 12 px along it, 32 to 128: a long curve zoomed in
/// stays smooth. Measured on the stress graph: one every 6 px, up to 512, took the zoom's frame
/// to 20.9 ms and GPU memory to 122.5 MB; this, under 16 ms and 99.3 MB.
fn curve_points(curve: &[P; 4]) -> Vec<P> {
    let reach: f32 = curve
        .windows(2)
        .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]))
        .sum();
    let n = ((reach / 12.0) as usize).clamp(32, 128);
    (0..=n)
        .map(|k| on_curve(curve, k as f32 / n as f32))
        .collect()
}

pub fn closed(mut edge: Vec<P>) -> Vec<P> {
    edge.push(edge[0]);
    edge
}

/// Pieces a circle is drawn in.
const CIRCLE_PIECES: f32 = 20.0;

/// A circle's points, its first not repeated at its end (`closed` closes it).
pub fn circle(c: P, r: f32) -> Vec<P> {
    let step = std::f32::consts::TAU / CIRCLE_PIECES;
    let mut points = arc(c, r, 0.0, std::f32::consts::TAU, step);
    points.pop();
    points
}

/// A port's pill: square against the frame, round at its other end (UI-ENGINE-PORT-03).
fn pill(edge: f32, y: f32, width: f32, input: bool) -> Vec<P> {
    let (r, s) = (8.0, if input { 1.0 } else { -1.0 });
    let end = edge + s * (width - r);
    let mut e = vec![[edge, y - r]];
    // its round end in 20 pieces: at the most zoom, fewer show as corners
    for k in 0..=20 {
        let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 20.0;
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

/// A port's port colour, by its media type and channel position (UI-ENGINE-PORT-02).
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

/// A group's frame's title: what PipeWire tells, its maker first (UI-ENGINE-AREA-03).
pub fn group_title(maker: Option<&str>, group: &str) -> String {
    let kind = group_kind(group).to_uppercase();
    match maker {
        Some(m) => format!("{} · {kind} · INTERNALLY LINKED", m.to_uppercase()),
        None => format!("{kind} · INTERNALLY LINKED"),
    }
}

/// What the pointer over a group's arrow tells: that it is inferred, and from what
/// (UI-ENGINE-AREA-03, SHOWN-08).
pub fn arrow_tip(graph: &Graph, from: u32, to: u32) -> String {
    let said = |id: u32| {
        let class = graph.nodes.get(&id).and_then(|n| n.class.clone());
        format!("{id} · {}", class.unwrap_or_default())
    };
    format!(
        "inferred from their classes:\n{} takes the sound in,\n{} sends it on",
        said(from),
        said(to)
    )
}

/// Where a group's frame's title begins on its top line, from the frame's left.
const TITLE_INSET: f32 = 16.0;
/// The frame's line broken this far before and after its title; its corners' round, the
/// mockup's own, not `group-margin` though as many pixels (design/ui/engine/layout.py
/// `frame_box`).
const TITLE_GAP: f32 = 6.0;
const FRAME_ROUND: f32 = 8.0;
/// A group's arrowhead: this long, this far each side of its line, as the mockup's.
const ARROWHEAD: [f32; 2] = [6.0, 3.5];

/// A group's kind: its `node.link-group` without its numbers (UI-ENGINE-AREA-03).
fn group_kind(group: &str) -> String {
    group
        .split('-')
        .filter(|w| !w.chars().all(|c| c.is_ascii_digit()))
        .collect::<Vec<_>>()
        .join("-")
}

/// A reason under an error mark: no wider than a block less `REASON_MARGIN`; its baseline
/// `REASON_BELOW` under the mark's middle, a link's then a node's, and a node's box's top
/// `BOX_BELOW` under it: as the approved mockup has them (design/ui/engine/layout.py).
const REASON_MARGIN: f32 = 24.0;
const REASON_BELOW: [f32; 2] = [20.0, 27.0];
const BOX_BELOW: f32 = 15.0;

/// A cross in a red ring, with PipeWire's reason, if it gave one, under it on one line
/// (UI-ENGINE-LINK-03, AREA-04).
fn error_mark(pic: &mut Picture, mark: &Mark) {
    let Mark {
        owner,
        mid,
        reason,
        on_link,
    } = mark;
    let in_error = pic.element(owner, Part::Plain, Look::solid(ERROR));
    let ground = pic.element(owner, Part::Plain, Look::ground());
    // a link's mark small, on its line; a node's larger, ringed in the ground, as the approved
    // mockup has them (design/ui/engine/layout.png, «links», «the graph»)
    let [across, cross, stroke] = if *on_link {
        ERROR_MARK_LINK
    } else {
        ERROR_MARK_NODE
    };
    let (r, arm) = (across / 2.0, cross / 2.0);
    pic.fan(&circle(*mid, r), in_error);
    if !on_link {
        pic.line(&closed(circle(*mid, r)), ERROR_MARK_RING, ground);
    }
    let [x, y] = *mid;
    pic.cross(*mid, arm, stroke, ground);
    // PipeWire gave no reason: the cross alone
    if reason.is_empty() {
        return;
    }
    let widest = BLOCK_WIDTH - REASON_MARGIN;
    let (face, size, baseline) = if *on_link {
        (Face::Mono, SIZE_ERROR_LINK, y + REASON_BELOW[0])
    } else {
        (Face::Sans, SIZE_ERROR_NODE, y + REASON_BELOW[1])
    };
    if !on_link {
        // a node's reason in a box as wide as it, measured in the font it is drawn in
        // (INTEGRATION-DESKTOP-FONTS-01), no wider than the block
        let [high, corner, side] = ERROR_BOX;
        let width = (crate::render::text::sans_width(reason, size) + 2.0 * side).min(widest);
        let boxed = pic.element(owner, Part::Plain, Look::solid(TIP_GROUND));
        pic.rounded_box(
            [x - width / 2.0, y + BOX_BELOW, width, high],
            corner,
            boxed,
            in_error,
            1.0,
        );
    }
    pic.mark_labels.push(
        Label::new(reason, face, size, ERROR, [x, baseline], widest - 16.0)
            .centred()
            .owner(owner.clone())
            .tip(true),
    );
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
    let x = if input {
        edge + PILL_TEXT
    } else {
        edge - PILL_TEXT
    };
    Label::new(
        port.name.clone(),
        face,
        SIZE_PORT,
        colour,
        [x, y + 3.5],
        width - PILL_TEXT - PILL_PAD,
    )
    .to_left(!input)
    .owner(owner)
    .tip(true)
}

/// An error mark to be drawn over the graph: whose, where its middle is, PipeWire's reason,
/// and whether it is a link's.
struct Mark {
    owner: Owner,
    mid: P,
    reason: String,
    on_link: bool,
}

/// A block's words in from its sides; the baselines of its name, its id and class, and what it
/// carries, from its top (UI-ENGINE-BLOCK-03, 05).
const BLOCK_INSET: f32 = 12.0;
const NAME_BASELINE: f32 = 17.0;
const DETAIL_BASELINE: f32 = 31.0;
const CARRIES_BASELINE: f32 = 42.0;

/// A node's block; its error mark, if it is in error, left in `marks` to be drawn over all.
fn block(pic: &mut Picture, graph: &Graph, layout: &Layout, node: &Node, marks: &mut Vec<Mark>) {
    let Some(place) = layout.places.get(&node.id) else {
        return;
    };
    let (x, y, h, w) = (place.x, place.y, place.height, BLOCK_WIDTH);
    let owner = Owner::Node(node.id);
    let ground = pic.element(&owner, Part::Ground, Look::solid(BLOCK));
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
    pic.rounded_box([x, y, w, h], FRAME_RADIUS, ground, frame, FRAME_LINE);

    // its name, or its id where it has none; its id and class; what it carries (UI-ENGINE-BLOCK-03, 05)
    match &node.name {
        Some(name) => pic.label(
            name,
            Face::SansBold,
            SIZE_NAME,
            TEXT,
            [x + BLOCK_INSET, y + NAME_BASELINE],
            w - 2.0 * BLOCK_INSET,
            owner.clone(),
            true,
        ),
        None => pic.label(
            &node.id.to_string(),
            Face::SansBold,
            SIZE_NAME,
            TEXT_DIM,
            [x + BLOCK_INSET, y + NAME_BASELINE],
            w - 2.0 * BLOCK_INSET,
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
        [x + BLOCK_INSET, y + DETAIL_BASELINE],
        w - 2.0 * BLOCK_INSET,
        owner.clone(),
        false,
    );
    if let Some(carries) = &node.carries {
        pic.label(
            carries,
            Face::SansItalic,
            SIZE_CARRIES,
            TEXT_DIM,
            [x + BLOCK_INSET, y + CARRIES_BASELINE],
            w - 2.0 * BLOCK_INSET,
            owner.clone(),
            false,
        );
    }

    // ports: a pill, the name in it, a dot on the edge (UI-ENGINE-PORT-01..04)
    let (ins, outs) = ordered_ports(graph, node);
    let both = node.both_sides();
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
            // an opaque ground under the dot, never dimmed: a dimmed dot fades onto it, not onto
            // the links and the frame's line under it (as a dimmed block's body, UI-ENGINE-SELECT)
            let ground = pic.plain(Look::ground());
            pic.fan(&circle([edge, py], PORT_DOT / 2.0 + 0.9), ground);
            let ring = pic.element(&mine, Part::Plain, Look::solid(PORT_DOT_RING));
            pic.fan(&circle([edge, py], PORT_DOT / 2.0 + 0.9), ring);
            let dot = pic.element(&mine, Part::Dot(port.id), Look::solid(port_colour(port)));
            pic.fan(&circle([edge, py], PORT_DOT / 2.0 - 0.9), dot);
        }
    }
    // its mark over everything in it, even without PipeWire's reason (UI-ENGINE-AREA-04)
    if in_error {
        let reason = node.error.clone().unwrap_or_default();
        marks.push(Mark {
            owner,
            mid: [x + w / 2.0, y + h / 2.0 - 6.0],
            reason,
            on_link: false,
        });
    }
}

impl Picture {
    pub fn of(graph: &Graph, layout: &Layout) -> Picture {
        let mut pic = Picture {
            size: layout.size(),
            ..Picture::default()
        };
        let mut marks: Vec<Mark> = Vec::new();
        if let Some(y) = layout.not_linked {
            not_linked(&mut pic, y);
        }
        for f in &layout.group_frames {
            group_frame(&mut pic, f);
        }
        for (from, to) in &layout.arrows {
            if let Some(curve) = layout.arrow_curve(*from, *to) {
                let members = layout
                    .group_frames
                    .iter()
                    .find(|f| f.members.contains(from))
                    .map(|f| f.members.clone())
                    .unwrap_or_else(|| vec![*from, *to]);
                group_arrow(&mut pic, *from, *to, members, &curve);
            }
        }
        // links, under the blocks
        for l in graph.links.values() {
            if let Some(curve) = link_curve_of(graph, layout, l.id) {
                link(&mut pic, graph, l, &curve, &mut marks);
            }
        }
        pic.blocks_from = pic.vertices.len() as u32;
        for node in graph.nodes.values() {
            block(&mut pic, graph, layout, node, &mut marks);
        }
        // the error marks over everything, the graph's text included (UI-ENGINE-AREA-04)
        pic.marks_from = pic.vertices.len() as u32;
        for mark in &marks {
            error_mark(&mut pic, mark);
        }
        pic
    }

    /// What turns `selected`, drawn over everything else: a selected node's frame, thicker, its
    /// dots over it; the links in `selected`, thicker; selected ports' pills from the inside of
    /// the frame's line as any pill, their names in `selected-ink`, bold, and their dots over the
    /// links; every dot's ring whole (UI-ENGINE-SELECT-01..03).
    pub fn chosen(graph: &Graph, layout: &Layout, focus: &Focus) -> Picture {
        let mut pic = Picture::default();
        let selected = pic.plain(Look::solid(SELECTED));
        for l in &focus.chosen_links {
            if let Some(curve) = link_curve_of(graph, layout, *l) {
                let points = curve_points(&curve);
                pic.line(&points, LINK_WIDTH_SELECTED, selected);
            }
        }
        // a selected node's links under the blocks, as any link; a selected link over them
        // (UI-ENGINE-SELECT-01, 03)
        if focus.chosen_node.is_some() {
            pic.under_blocks_until = pic.vertices.len() as u32;
        }
        if let Some(place) = focus.chosen_node.and_then(|n| layout.places.get(&n)) {
            pic.line(
                &closed(rounded_rect(
                    place.x,
                    place.y,
                    BLOCK_WIDTH,
                    place.height,
                    FRAME_RADIUS,
                )),
                FRAME_LINE_SELECTED,
                selected,
            );
            // its dots over its frame's line, their rings whole (UI-ENGINE-SELECT-01)
            if let Some(node) = focus.chosen_node.and_then(|n| graph.nodes.get(&n)) {
                let (ins, outs) = ordered_ports(graph, node);
                for p in ins.iter().chain(&outs) {
                    if let Some(dot) = port_dot(graph, layout, *p) {
                        let ring = pic.plain(Look::solid(PORT_DOT_RING));
                        pic.fan(&circle(dot, PORT_DOT / 2.0 + 0.9), ring);
                        pic.fan(&circle(dot, PORT_DOT / 2.0 - 0.9), selected);
                    }
                }
            }
        }
        for p in &focus.chosen_ports {
            let (Some(port), Some(dot)) = (graph.ports.get(p), port_dot(graph, layout, *p)) else {
                continue;
            };
            let Some(node) = graph.nodes.get(&port.node) else {
                continue;
            };
            let both = node.both_sides();
            let input = port.direction == crate::model::Direction::Input;
            // from the inside of the frame's line, as any pill, never over it (UI-ENGINE-SELECT-02)
            let inside = if input {
                dot[0] + FRAME_LINE / 2.0
            } else {
                dot[0] - FRAME_LINE / 2.0
            };
            pic.fan(
                &pill(
                    inside,
                    dot[1],
                    pill_width(&port.name, both) - FRAME_LINE / 2.0,
                    input,
                ),
                selected,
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
            pic.fan(&circle(dot, PORT_DOT / 2.0 - 0.9), selected);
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

    /// A link carried from a port's dot to the pointer `at`, or to the dot of the port it holds
    /// to, ringed; for an end of `moving`, its old line dashed (BEHAVIOR-ENGINE-LINK-01, 03, 04).
    pub fn carried(
        graph: &Graph,
        layout: &Layout,
        from: u32,
        at: P,
        held: Option<u32>,
        moving: Option<u32>,
    ) -> Picture {
        let mut pic = Picture::default();
        let Some(dot) = port_dot(graph, layout, from) else {
            return pic;
        };
        if let Some(curve) = moving.and_then(|l| link_curve_of(graph, layout, l)) {
            let old = pic.plain(Look::of(SELECTED, 1.0, LINK_DASH));
            let points = curve_points(&curve);
            pic.line(&points, LINK_WIDTH_SELECTED, old);
        }
        let output = graph
            .ports
            .get(&from)
            .is_some_and(|p| p.direction == crate::model::Direction::Output);
        let held_dot = held.and_then(|p| Some((p, port_dot(graph, layout, p)?)));
        let to = held_dot.map_or(at, |(_, d)| d);
        let curve = match held_dot {
            // held to a port: as the link will be, a loop swung round under its blocks
            // (BEHAVIOR-ENGINE-LINK-03, UI-ENGINE-LINK-06)
            Some((port, held_at)) => {
                let (a, b) = if output {
                    (dot, held_at)
                } else {
                    (held_at, dot)
                };
                let bottom = [from, port]
                    .iter()
                    .filter_map(|p| graph.ports.get(p))
                    .filter_map(|p| layout.places.get(&p.node))
                    .map(|place| place.y + place.height)
                    .fold(f32::MIN, f32::max);
                let sag = if crate::engine::geometry::goes_back(a, b) {
                    crate::engine::layout::loop_sag(a, b, bottom)
                } else {
                    0.0
                };
                crate::engine::geometry::link_curve(a, b, sag)
            }
            // free: out of the port's side and straight on to the pointer
            None => carried_curve(dot, at, if output { 1.0 } else { -1.0 }),
        };
        let selected = pic.plain(Look::solid(SELECTED));
        let points = curve_points(&curve);
        pic.line(&points, LINK_WIDTH_SELECTED, selected);
        if held_dot.is_some() {
            // as the approved mockup has it (design/ui/engine/drag.png, «2»)
            pic.line(&closed(circle(to, 9.0)), 2.0, selected);
        }
        pic
    }
}

/// «not linked», its title and its line, at `y` (UI-ENGINE-AREA-01).
fn not_linked(pic: &mut Picture, y: f32) {
    let width = pic.size[0];
    pic.label(
        "NOT LINKED",
        Face::Mono,
        SIZE_AREA,
        AREA_TITLE,
        [0.0, y + 12.0],
        width,
        Owner::Nobody,
        false,
    );
    let line = pic.plain(Look::solid(AREA_LINE));
    let under = y + crate::engine::layout::NOT_LINKED_LINE;
    pic.line(&[[0.0, under], [width, under]], LINE_WIDTH, line);
}

/// A group's frame, dashed, its title on its top line, the line broken for it
/// (UI-ENGINE-AREA-03).
fn group_frame(pic: &mut Picture, f: &crate::engine::layout::GroupFrame) {
    let owner = Owner::GroupFrame(f.members.clone());
    let title = group_title(f.maker.as_deref(), &f.group);
    // the title's width measured in `font-mono` before it is shaped
    let room = f.width - 2.0 * TITLE_INSET;
    let wide = crate::render::text::mono_width(&title, SIZE_TITLE).min(room);
    let (gap_from, gap_to) = (
        f.x + TITLE_INSET - TITLE_GAP,
        f.x + TITLE_INSET + wide + TITLE_GAP,
    );
    let mut edge = vec![[gap_to, f.y]];
    edge.extend(rounded_rect(f.x, f.y, f.width, f.height, FRAME_ROUND));
    edge.push([gap_from, f.y]);
    let look = pic.element(&owner, Part::Line, Look::of(GROUP_LINE, 1.0, GROUP_DASH));
    pic.line(&edge, 1.0, look);
    pic.label(
        &title,
        Face::Mono,
        SIZE_TITLE,
        TEXT_DIM,
        [f.x + TITLE_INSET, f.y + SIZE_TITLE * 0.35],
        room,
        owner,
        false,
    );
}

/// The arrow inside a group, from what takes the sound in to what sends it on
/// (UI-ENGINE-AREA-03).
fn group_arrow(pic: &mut Picture, from: u32, to: u32, members: Vec<u32>, curve: &[P; 4]) {
    let owner = Owner::Arrow(from, to, members);
    let t = curve[3];
    let look = pic.element(&owner, Part::Line, Look::of(TEXT_DIM, 1.0, GROUP_DASH));
    let points: Vec<P> = (0..=16).map(|k| on_curve(curve, k as f32 / 16.0)).collect();
    pic.line(&points, 1.0, look);
    let head = pic.element(&owner, Part::Plain, Look::solid(TEXT_DIM));
    pic.fan(
        &[
            t,
            [t[0] - ARROWHEAD[0], t[1] - ARROWHEAD[1]],
            [t[0] - ARROWHEAD[0], t[1] + ARROWHEAD[1]],
        ],
        head,
    );
}

/// A link's line in its port colour, dimmed while not active, dashed when passive; one in error
/// in `error`, its mark kept to be drawn over everything (UI-ENGINE-LINK-01..04).
fn link(
    pic: &mut Picture,
    graph: &Graph,
    l: &crate::model::Link,
    curve: &[P; 4],
    marks: &mut Vec<Mark>,
) {
    let owner = Owner::Link(l.id);
    let points = curve_points(curve);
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
    let element = pic.element(&owner, Part::Line, look);
    pic.line(&points, LINK_WIDTH, element);
    if state == "error" {
        marks.push(Mark {
            owner,
            mid: on_curve(curve, 0.5),
            reason: l.error.clone().unwrap_or_default(),
            on_link: true,
        });
    }
}
