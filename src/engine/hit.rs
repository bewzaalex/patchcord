//! What a click at a point of the graph is on, where it is seen there (BEHAVIOR-ENGINE-SELECT-01):
//! a port, on its pill or its dot; a node, anywhere else on its block; a link, within `link-hit`
//! of its line where the line is seen, not where it passes under a block.

use super::geometry::{
    BLOCK_FOOT, BLOCK_WIDTH, link_curve_of, on_curve, ordered_ports, pill_width, port_row_y,
};
use super::layout::Layout;
use super::select::Selection;
use crate::model::Graph;
use crate::render::picture::inside;
use crate::tokens::{LINK_HIT, PORT_DOT};

/// Samples along a link's curve, to measure how near a point is to it.
const SAMPLES: usize = 64;
/// How far above and below its row a port's pill takes a press.
const PILL_REACH: f32 = 8.0;

fn distance_to_segment(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let len2 = d[0] * d[0] + d[1] * d[1];
    let t = if len2 > 0.0 {
        (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - a[0] - d[0] * t).hypot(p[1] - a[1] - d[1] * t)
}

/// Is a point of the scene within `link-hit` of a link's line, where the line is seen?
fn near_link(graph: &Graph, layout: &Layout, link: u32, p: [f32; 2], over_blocks: bool) -> bool {
    let Some(curve) = link_curve_of(graph, layout, link) else {
        return false;
    };
    if !over_blocks && block_at(layout, p).is_some() {
        return false;
    }
    near_curve(&curve, p)
}

/// Is a point within `link-hit` of a curve, sampled `SAMPLES` times along it?
fn near_curve(curve: &[[f32; 2]; 4], p: [f32; 2]) -> bool {
    let points: Vec<[f32; 2]> = (0..=SAMPLES)
        .map(|k| on_curve(curve, k as f32 / SAMPLES as f32))
        .collect();
    points
        .windows(2)
        .any(|w| distance_to_segment(p, w[0], w[1]) <= LINK_HIT)
}

/// The group's arrow within `link-hit` of a point of the scene, if one is (UI-ENGINE-AREA-03).
pub fn arrow_at(layout: &Layout, p: [f32; 2]) -> Option<(u32, u32)> {
    layout.arrows.iter().copied().find(|(from, to)| {
        layout
            .arrow_curve(*from, *to)
            .is_some_and(|curve| near_curve(&curve, p))
    })
}

/// The node whose block is under a point of the scene, if one is.
fn block_at(layout: &Layout, p: [f32; 2]) -> Option<u32> {
    layout
        .places
        .iter()
        .find(|(_, b)| inside(p, [b.x, b.y, BLOCK_WIDTH, b.height]))
        .map(|(id, _)| *id)
}

/// The port whose pill or dot is under a point of the scene, if one is.
fn port_at(graph: &Graph, layout: &Layout, p: [f32; 2]) -> Option<u32> {
    for (id, place) in &layout.places {
        let Some(node) = graph.nodes.get(id) else {
            continue;
        };
        let (ins, outs) = ordered_ports(graph, node);
        let both = node.both_sides();
        for (input, ports) in [(true, &ins), (false, &outs)] {
            for (row, port) in ports.iter().enumerate() {
                let y = place.y + port_row_y(row);
                let edge = if input {
                    place.x
                } else {
                    place.x + BLOCK_WIDTH
                };
                let width = pill_width(&graph.ports[port].name, both);
                let (left, right) = if input {
                    (edge - PORT_DOT / 2.0, edge + width)
                } else {
                    (edge - width, edge + PORT_DOT / 2.0)
                };
                // never into the frame's rounded corner, under the last row (UI-ENGINE-BLOCK-07)
                let above_corner = p[1] <= place.y + place.height - BLOCK_FOOT;
                if p[0] >= left && p[0] <= right && (p[1] - y).abs() <= PILL_REACH && above_corner {
                    return Some(*port);
                }
            }
        }
    }
    None
}

/// What is under a point of the scene. A selected link is drawn over the blocks
/// (UI-ENGINE-SELECT-03), so a click on it there keeps it; but its line ends on its ports' dots,
/// and a press on a port at its end is on that port, to carry the end (BEHAVIOR-ENGINE-LINK-04).
pub fn hit(
    graph: &Graph,
    layout: &Layout,
    p: [f32; 2],
    selected: Option<Selection>,
) -> Option<Selection> {
    let port = port_at(graph, layout, p);
    if let Some(Selection::Link(l)) = selected {
        let ends = graph.links.get(&l).map(|l| [l.output_port, l.input_port]);
        if let (Some(port), Some(ends)) = (port, ends)
            && ends.contains(&port)
        {
            return Some(Selection::Port(port));
        }
        if near_link(graph, layout, l, p, true) {
            return Some(Selection::Link(l));
        }
    }
    if let Some(port) = port {
        return Some(Selection::Port(port));
    }
    if let Some(node) = block_at(layout, p) {
        return Some(Selection::Node(node));
    }
    graph
        .links
        .keys()
        .copied()
        .find(|l| near_link(graph, layout, *l, p, false))
        .map(Selection::Link)
}
