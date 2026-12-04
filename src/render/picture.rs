//! The graph as something to draw: triangles in the scene's pixels, each vertex saying which
//! element it belongs to, a look for each element, and the text (UI-ENGINE-BLOCK-*, PORT-*,
//! LINK-*, AREA-*). Made again when the graph or the layout changes.

use crate::engine::geometry::{BLOCK_WIDTH, link_curve, on_curve, ordered_ports, port_row_y};
use crate::engine::layout::{Area, FrameKind, Layout};
use crate::model::{Graph, Media, Node, Origin, Port};
use crate::tokens::*;

/// A vertex: where (scene pixels), how far along its line (for dashes), whose.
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
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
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
}

/// Which face a line of text is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    Sans,
    SansBold,
    SansItalic,
    Mono,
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
    /// To the right of `x` when false; ending at `x` when true.
    pub to_left: bool,
    /// Centred on `x`.
    pub centred: bool,
}

#[derive(Default)]
pub struct Picture {
    pub vertices: Vec<Vertex>,
    pub looks: Vec<Look>,
    pub labels: Vec<Label>,
    pub size: [f32; 2],
}

type P = [f32; 2];

impl Picture {
    fn element(&mut self, look: Look) -> u32 {
        self.looks.push(look);
        (self.looks.len() - 1) as u32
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
    fn fan(&mut self, edge: &[P], e: u32) {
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
    fn line(&mut self, points: &[P], width: f32, e: u32) {
        let mut along = 0.0;
        for k in 1..points.len() {
            along += self.segment(points[k - 1], points[k], width, along, e);
        }
    }
    fn label(&mut self, text: &str, face: Face, size: f32, colour: Colour, at: P, width: f32) {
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
            });
        }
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

fn closed(mut edge: Vec<P>) -> Vec<P> {
    edge.push(edge[0]);
    edge
}

fn circle(c: P, r: f32) -> Vec<P> {
    (0..20)
        .map(|k| (k as f32 * std::f32::consts::PI / 10.0, c))
        .map(|(a, c)| [c[0] + a.cos() * r, c[1] + a.sin() * r])
        .collect()
}

/// A port's pill: square against the frame's line, round at its other end (UI-ENGINE-PORT-03).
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

/// Where a port's dot is, by node and port.
fn dot(graph: &Graph, layout: &Layout, node: u32, port: u32) -> Option<P> {
    let place = layout.places.get(&node)?;
    let (ins, outs) = ordered_ports(graph, &graph.nodes[&node]);
    if let Some(row) = ins.iter().position(|p| *p == port) {
        return Some([place.x, place.y + port_row_y(row)]);
    }
    outs.iter()
        .position(|p| *p == port)
        .map(|row| [place.x + BLOCK_WIDTH, place.y + port_row_y(row)])
}

/// A cross in a red ring, with PipeWire's reason under it on one line (UI-ENGINE-LINK-03, AREA-04).
fn error_mark(pic: &mut Picture, mid: P, reason: &str) {
    let red = pic.element(Look::solid(ERROR));
    let ground = pic.element(Look::solid(BACKGROUND));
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
    let boxed = pic.element(Look::solid(Colour([0.059, 0.063, 0.075])));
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
    });
}

fn block(pic: &mut Picture, graph: &Graph, layout: &Layout, node: &Node) {
    let Some(place) = layout.places.get(&node.id) else {
        return;
    };
    let (x, y, h, w) = (place.x, place.y, place.height, BLOCK_WIDTH);
    let ground = pic.element(Look::solid(BLOCK));
    pic.fan(&rounded(x, y, w, h, FRAME_RADIUS), ground);
    let in_error = node.state.as_deref() == Some("error");
    let frame = pic.element(Look::solid(if in_error {
        ERROR
    } else {
        origin_colour(node.origin)
    }));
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
        ),
        None => pic.label(
            &node.id.to_string(),
            Face::SansBold,
            SIZE_NAME,
            TEXT_DIM,
            [x + 12.0, y + 17.0],
            w - 24.0,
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
    );
    if let Some(carries) = &node.carries {
        pic.label(
            carries,
            Face::SansItalic,
            SIZE_CARRIES,
            TEXT_DIM,
            [x + 12.0, y + 42.0],
            w - 24.0,
        );
    }

    // ports: a pill, the name in it, a dot on the edge (UI-ENGINE-PORT-01..04)
    let (ins, outs) = ordered_ports(graph, node);
    let both = !ins.is_empty() && !outs.is_empty();
    let widest = if both {
        (w - PILL_GAP) / 2.0
    } else {
        w - PILL_FAR
    };
    for (side, ports) in [(0, &ins), (1, &outs)] {
        let edge = if side == 0 { x } else { x + w };
        for (row, id) in ports.iter().enumerate() {
            let port = &graph.ports[id];
            let py = y + port_row_y(row);
            let pill_look = pic.element(Look::solid(PILL));
            // the pill's width is set by its text, which the text system measures: the label
            // carries it, and the pill is drawn to `widest` at most
            let name_width = widest - 10.0 - PILL_PAD;
            let inside = if side == 0 {
                edge + FRAME_LINE / 2.0
            } else {
                edge - FRAME_LINE / 2.0
            };
            pic.labels.push(Label {
                text: port.name.clone(),
                face: Face::Mono,
                size: SIZE_PORT,
                colour: TEXT,
                x: if side == 0 { edge + 10.0 } else { edge - 10.0 },
                baseline: py + 3.5,
                width: name_width,
                to_left: side == 1,
                centred: false,
            });
            let width = (estimate(&port.name, SIZE_PORT) + 10.0 + PILL_PAD).min(widest);
            pic.fan(
                &pill(inside, py, width - FRAME_LINE / 2.0, side == 0),
                pill_look,
            );
            let ring = pic.element(Look::solid(PORT_DOT_RING));
            pic.fan(&circle([edge, py], PORT_DOT / 2.0 + 0.9), ring);
            let colour = pic.element(Look::solid(port_colour(port)));
            pic.fan(&circle([edge, py], PORT_DOT / 2.0 - 0.9), colour);
        }
    }
    if let (true, Some(reason)) = (in_error, &node.error) {
        error_mark(pic, [x + w / 2.0, y + h / 2.0 - 6.0], reason);
    }
}

/// A mono face's advance, a little over: the pill's room for a port's name (JetBrains Mono's
/// advance is 0.6 of its size).
fn estimate(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * size * 0.6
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
            );
            let line = pic.element(Look::solid(AREA_LINE));
            pic.segment([0.0, y + 20.0], [width, y + 20.0], 1.0, 0.0, line);
        }
        // drivers' and groups' frames (UI-ENGINE-AREA-02, 03)
        for f in &layout.frames {
            let (look, title, ink) = match &f.kind {
                FrameKind::Driver(Some(id)) => {
                    let name = graph
                        .nodes
                        .get(id)
                        .and_then(|n| n.name.clone())
                        .unwrap_or_default();
                    (
                        Look::solid(DRIVER_LINE),
                        format!("DRIVER · {id} · {name}"),
                        TEXT,
                    )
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
            let e = pic.element(look);
            pic.line(&closed(rounded(f.x, f.y, f.width, f.height, 8.0)), 1.0, e);
            pic.label(
                &title,
                Face::Mono,
                SIZE_TITLE,
                ink,
                [f.x + 10.0, f.y + 15.0],
                f.width - 20.0,
            );
        }
        // inside a group, from what takes the sound in to what sends it on
        for (from, to) in &layout.arrows {
            let (Some(a), Some(b)) = (layout.places.get(from), layout.places.get(to)) else {
                continue;
            };
            let (s, t) = (
                [a.x + BLOCK_WIDTH + 4.0, a.y + 24.0],
                [b.x - 6.0, b.y + 24.0],
            );
            let curve = [s, [s[0] + 26.0, s[1]], [t[0] - 24.0, t[1]], t];
            let e = pic.element(Look::of(TEXT_DIM, 1.0, ARROW_DASH));
            let points: Vec<P> = (0..=16)
                .map(|k| on_curve(&curve, k as f32 / 16.0))
                .collect();
            pic.line(&points, 1.0, e);
            let head = pic.element(Look::solid(TEXT_DIM));
            pic.fan(
                &[t, [t[0] - 6.0, t[1] - 3.5], [t[0] - 6.0, t[1] + 3.5]],
                head,
            );
        }
        // links, under the blocks (UI-ENGINE-LINK-01..06)
        for l in graph.links.values() {
            let (Some(a), Some(b)) = (
                dot(graph, layout, l.output_node, l.output_port),
                dot(graph, layout, l.input_node, l.input_port),
            ) else {
                continue;
            };
            let curve = link_curve(a, b, layout.sags.get(&l.id).copied().unwrap_or(0.0));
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
            let e = pic.element(look);
            pic.line(&points, LINK_WIDTH, e);
            if state == "error" {
                error_mark(
                    &mut pic,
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
}
