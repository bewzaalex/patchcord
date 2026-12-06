//! Where things are on a block and along a link, in the scene's pixels at a scale of 1
//! (spec/tokens.md).

use crate::model::{Graph, Node, Port};
use crate::tokens::LOOP_REACH;

/// `block-width`
pub const BLOCK_WIDTH: f32 = 230.0;
/// `block-head`: the name, the id and class, what it carries
pub const BLOCK_HEAD: f32 = 46.0;
/// `port-row`
pub const PORT_ROW: f32 = 17.0;
/// Room under the last row of ports: `frame-radius` (UI-ENGINE-BLOCK-07).
pub const BLOCK_FOOT: f32 = crate::tokens::FRAME_RADIUS;

/// The order of channel positions on a block's side (UI-ENGINE-BLOCK-06).
const POSITIONS: [&str; 9] = ["FL", "FR", "FC", "LFE", "RL", "RR", "SL", "SR", "MONO"];

/// Where a port stands on its side: channel positions first, then AUX0, AUX1, …, then the rest
/// by name (UI-ENGINE-BLOCK-06).
fn port_order(p: &Port) -> (u32, u32, Vec<NamePart>) {
    let channel = p.channel.as_deref().unwrap_or("");
    if let Some(i) = POSITIONS.iter().position(|c| *c == channel) {
        return (0, i as u32, Vec::new());
    }
    if let Some(n) = channel.strip_prefix("AUX").and_then(|n| n.parse().ok()) {
        return (1, n, Vec::new());
    }
    (2, 0, name_parts(&p.name))
}

/// A part of a name as ports are ordered by it: a number as a number, before words; words
/// with no difference between capital and small letters (UI-ENGINE-BLOCK-06).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum NamePart {
    Number(u64),
    Word(String),
}

fn name_parts(name: &str) -> Vec<NamePart> {
    let mut parts = Vec::new();
    let mut rest = name;
    while let Some(c) = rest.chars().next() {
        let digit = c.is_ascii_digit();
        let end = rest
            .find(|ch: char| ch.is_ascii_digit() != digit)
            .unwrap_or(rest.len());
        let (part, more) = rest.split_at(end);
        parts.push(match part.parse() {
            Ok(n) if digit => NamePart::Number(n),
            _ => NamePart::Word(part.to_lowercase()),
        });
        rest = more;
    }
    parts
}

/// A node's inputs and outputs in the order they stand.
pub fn ordered_ports(graph: &Graph, node: &Node) -> (Vec<u32>, Vec<u32>) {
    let sort = |ids: &[u32]| {
        let mut ports: Vec<&Port> = ids.iter().filter_map(|p| graph.ports.get(p)).collect();
        ports.sort_by_key(|p| (port_order(p), p.id));
        ports.into_iter().map(|p| p.id).collect::<Vec<_>>()
    };
    (sort(&node.inputs), sort(&node.outputs))
}

/// A block's height: its head, a row a port on its taller side, and the room under them
/// (UI-ENGINE-BLOCK-01, 07).
pub fn block_height(node: &Node) -> f32 {
    let rows = node.inputs.len().max(node.outputs.len()).max(1);
    BLOCK_HEAD + rows as f32 * PORT_ROW + BLOCK_FOOT
}

/// The middle of a port's row, from the block's top: a pill reaches 8 under it, so the last one
/// ends just above the frame's rounded corner (UI-ENGINE-BLOCK-07).
pub fn port_row_y(row: usize) -> f32 {
    BLOCK_HEAD + row as f32 * PORT_ROW + PORT_ROW / 2.0 + 1.0
}

/// The shortest a forward link's handles reach out of its ports: a short link still leaves to
/// the right and enters from the left (UI-ENGINE-LINK-01).
const LEAST_HANDLE: f32 = 40.0;

/// Whether a link from `from` to `to` goes back, as a loop: its input left of its output, or
/// right of it by no more than `loop-reach` (UI-ENGINE-LINK-06); drawn swinging round below,
/// and free to pass across blocks.
pub fn goes_back(from: [f32; 2], to: [f32; 2]) -> bool {
    to[0] <= from[0] + LOOP_REACH
}

/// A link's curve as a cubic: out to the right of its output, in from the left of its input,
/// its handles half the way across and at least `LEAST_HANDLE` out; going back (a loop), it
/// swings out wide, nearly half its width and at least 160, and `sag` below
/// (UI-ENGINE-LINK-01, 06).
pub fn link_curve(from: [f32; 2], to: [f32; 2], sag: f32) -> [[f32; 2]; 4] {
    let ([x1, y1], [x2, y2]) = (from, to);
    if !goes_back(from, to) {
        let dx = ((x2 - x1) / 2.0).max(LEAST_HANDLE);
        [from, [x1 + dx, y1], [x2 - dx, y2], to]
    } else {
        let dx = ((x1 - x2) * 0.45).max(160.0);
        [from, [x1 + dx, y1 + sag], [x2 - dx, y2 + sag], to]
    }
}

/// A point along a cubic.
pub fn on_curve(c: &[[f32; 2]; 4], t: f32) -> [f32; 2] {
    let u = 1.0 - t;
    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    let mut p = [0.0, 0.0];
    for (k, point) in c.iter().enumerate() {
        p[0] += w[k] * point[0];
        p[1] += w[k] * point[1];
    }
    p
}

/// The widest a port's pill may be: half the block less `pill-gap` when its node has ports on
/// both sides, else the block less `pill-far` (UI-ENGINE-PORT-04).
pub fn widest_pill(both_sides: bool) -> f32 {
    use crate::tokens::{PILL_FAR, PILL_GAP};
    if both_sides {
        (BLOCK_WIDTH - PILL_GAP) / 2.0
    } else {
        BLOCK_WIDTH - PILL_FAR
    }
}

/// From the frame to where a port's name starts in its pill.
pub const PILL_TEXT: f32 = 10.0;

/// A port's pill's width: from the frame's line to `pill-pad` past the end of its name, no
/// wider than `widest_pill` (UI-ENGINE-PORT-03, 04). JetBrains Mono's advance is 0.6 of its size.
pub fn pill_width(name: &str, both_sides: bool) -> f32 {
    use crate::tokens::{PILL_PAD, SIZE_PORT};
    let text = name.chars().count() as f32 * SIZE_PORT * 0.6;
    (PILL_TEXT + text + PILL_PAD).min(widest_pill(both_sides))
}

/// A port's dot, where its row meets its block's frame.
pub fn port_dot(graph: &Graph, layout: &super::layout::Layout, port: u32) -> Option<[f32; 2]> {
    let node = graph.ports.get(&port)?.node;
    let place = layout.places.get(&node)?;
    let (ins, outs) = ordered_ports(graph, graph.nodes.get(&node)?);
    if let Some(row) = ins.iter().position(|p| *p == port) {
        return Some([place.x, place.y + port_row_y(row)]);
    }
    outs.iter()
        .position(|p| *p == port)
        .map(|row| [place.x + BLOCK_WIDTH, place.y + port_row_y(row)])
}

/// A link's curve as laid out.
pub fn link_curve_of(
    graph: &Graph,
    layout: &super::layout::Layout,
    link: u32,
) -> Option<[[f32; 2]; 4]> {
    let l = graph.links.get(&link)?;
    let (a, b) = (
        port_dot(graph, layout, l.output_port)?,
        port_dot(graph, layout, l.input_port)?,
    );
    Some(link_curve(
        a,
        b,
        layout.sags.get(&link).copied().unwrap_or(0.0),
    ))
}
