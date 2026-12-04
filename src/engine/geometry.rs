//! Where things are on a block and along a link, in the scene's pixels at a scale of 1
//! (spec/tokens.md).

use crate::model::{Graph, Node, Port};

/// `block-width`
pub const BLOCK_WIDTH: f32 = 230.0;
/// `block-head`: the name, the id and class, what it carries
pub const BLOCK_HEAD: f32 = 46.0;
/// `port-row`
pub const PORT_ROW: f32 = 17.0;
/// Room under the last row of ports: `frame-radius` (UI-ENGINE-BLOCK-07).
pub const BLOCK_FOOT: f32 = crate::tokens::FRAME_RADIUS;
/// `link-clearance`
pub const LINK_CLEARANCE: f32 = 10.0;

/// The order of channel positions on a block's side (UI-ENGINE-BLOCK-06).
const POSITIONS: [&str; 9] = ["FL", "FR", "FC", "LFE", "RL", "RR", "SL", "SR", "MONO"];

/// Where a port stands on its side: channel positions first, then AUX0, AUX1, …, then the rest
/// by name (UI-ENGINE-BLOCK-06).
fn port_order(p: &Port) -> (u32, u32, String) {
    let channel = p.channel.as_deref().unwrap_or("");
    if let Some(i) = POSITIONS.iter().position(|c| *c == channel) {
        return (0, i as u32, String::new());
    }
    if let Some(n) = channel.strip_prefix("AUX").and_then(|n| n.parse().ok()) {
        return (1, n, String::new());
    }
    (2, 0, p.name.clone())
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

/// The middle of a port's row, from the block's top.
pub fn port_row_y(row: usize) -> f32 {
    BLOCK_HEAD + row as f32 * PORT_ROW + PORT_ROW / 2.0 + 2.0
}

/// A link's curve as a cubic: out to the right of its output, in from the left of its input;
/// going back (a loop), it swings out wide and `sag` below (UI-ENGINE-LINK-01, 06).
pub fn link_curve(from: [f32; 2], to: [f32; 2], sag: f32) -> [[f32; 2]; 4] {
    let ([x1, y1], [x2, y2]) = (from, to);
    if x2 > x1 + 40.0 {
        let dx = ((x2 - x1) / 2.0).max(40.0);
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
