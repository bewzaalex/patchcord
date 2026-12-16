//! Where each block stands (spec/ui/engine.md, «Chains and groups» and «Layout»): the graph as
//! chains, one under another; in each, columns as the sound goes and blocks at whole positions
//! where their links are shortest; nodes with no link under a line, in rows.

use super::geometry::{
    BLOCK_WIDTH, block_height, goes_back, link_curve, on_curve, ordered_ports, port_row_y,
};
use crate::model::{Graph, Node};
use crate::tokens::{
    BLOCK_GAP, CHAIN_GAP, COLUMN_PITCH, FRAME_CLEAR, GROUP_BOTTOM, GROUP_MARGIN, GROUP_TOP,
    LOOP_GAP, NOT_LINKED_COLUMNS, SLOT, SLOT_UP,
};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::time::Instant;

/// From the graph's left edge to the first column, as the approved mockup has it.
const LEFT: f32 = 30.0;
/// Room round what is drawn, when it is fit.
const PAD: f32 = 20.0;
/// From the top of «not linked» to its line, under its title.
pub const NOT_LINKED_LINE: f32 = 20.0;
/// From the top of «not linked» to its first row: its title, its line and `block-gap`
/// (UI-ENGINE-AREA-01).
const NOT_LINKED_TOP: f32 = NOT_LINKED_LINE + BLOCK_GAP;
/// How many times each column is settled, left to right and back, and how many rounds blocks
/// are then moved one by one: the same on any machine, so a graph is laid out the same
/// everywhere.
const SETTLE_PASSES: usize = 12;
const MOVE_PASSES: usize = 50;
/// What a block standing where it is wrong costs: far more than any link, so it is never chosen
/// where a right place is found (UI-ENGINE-LAYOUT-02, 03).
const WRONG: f32 = 1.0e6;
/// How much cheaper a place must be to move a block or a group there: less is a float's noise.
const CHEAPER: f32 = 1e-3;
/// The points along a link's curve that are looked at, to find where it passes.
const CURVE_SAMPLES: usize = 80;
/// A curve passes over a block's body: further in than this from its sides, nearer than this
/// above or below it.
const BODY_INSET: f32 = 2.0;
const BODY_REACH: f32 = 4.0;
/// Where the arrow inside a group meets its blocks, from their tops; and how hard it holds them
/// side by side, against the links that would pull them apart and open the frame to others
/// (UI-ENGINE-AREA-03, LAYOUT-02).
pub const ARROW_Y: f32 = 24.0;
const GROUP_PULL: f32 = 200.0;
/// The arrow leaves `ARROW_FROM` past its first block's right side and ends `ARROW_TO` short of
/// the next's left, its handles reaching `ARROW_HANDLE` out from those sides, as the approved
/// mockup has it (design/ui/engine/layout.py).
const ARROW_FROM: f32 = 4.0;
const ARROW_TO: f32 = 6.0;
const ARROW_HANDLE: f32 = 30.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub height: f32,
}

/// A group's dashed frame (UI-ENGINE-AREA-03).
#[derive(Clone, Debug, PartialEq)]
pub struct GroupFrame {
    /// The group's `node.link-group`.
    pub group: String,
    /// The program that made the group, as its client names itself (MODEL-GRAPH-REL-02).
    pub maker: Option<String>,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub members: Vec<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub places: BTreeMap<u32, Place>,
    pub columns: BTreeMap<u32, usize>,
    /// Each linked node's chain, by the lowest id in it; a node with no link has none
    /// (UI-ENGINE-AREA-01).
    pub chains: BTreeMap<u32, u32>,
    pub group_frames: Vec<GroupFrame>,
    /// Where «not linked» begins, when a node has no link.
    pub not_linked: Option<f32>,
    /// Inside a group, from the node that takes the sound in to each that sends it on.
    pub arrows: Vec<(u32, u32)>,
    /// How far below a loop's way back swings, by link (UI-ENGINE-LINK-06).
    pub sags: BTreeMap<u32, f32>,
    /// Each linked node's row's top: the rows chains stand in (UI-ENGINE-AREA-01), kept as
    /// they are while the graph changes (UI-ENGINE-LAYOUT-06).
    pub rows: BTreeMap<u32, f32>,
}

/// The nodes on the graph: those with a port (UI-ENGINE-SHOWN-01).
fn shown(graph: &Graph) -> impl Iterator<Item = &Node> {
    graph
        .nodes
        .values()
        .filter(|n| !n.inputs.is_empty() || !n.outputs.is_empty())
}

/// The groups among these nodes (`Graph::groups_among`, MODEL-GRAPH-REL-02), those of two of
/// them or more.
fn groups_of(graph: &Graph, members: &BTreeSet<u32>) -> BTreeMap<String, Vec<u32>> {
    graph
        .groups_among(members)
        .into_iter()
        .map(|(g, ms)| (g, ms.into_iter().collect::<Vec<u32>>()))
        .filter(|(_, ms)| ms.len() > 1)
        .collect()
}

/// Columns by how far the sound has come; links that close a loop left out (UI-ENGINE-LAYOUT-01).
/// Which link closes a loop depends on where the walk begins: it begins at nodes no link comes
/// into, then at nodes outside a group, so a loop through a group is closed by a link, never by
/// the group's inside, which keeps it left to right (UI-ENGINE-AREA-03); then by id.
fn columns(
    members: &BTreeSet<u32>,
    edges: &[(u32, u32)],
    grouped: &BTreeSet<u32>,
) -> BTreeMap<u32, usize> {
    let out: HashMap<u32, Vec<u32>> = edges.iter().fold(HashMap::new(), |mut m, (a, b)| {
        m.entry(*a).or_default().push(*b);
        m
    });
    // a depth-first walk: an edge back to a node still on the walk closes a loop. Its own stack,
    // each node on it with how far through its edges the walk is: a chain as long as any, never
    // the thread's stack
    let (mut on_walk, mut done, mut keep) = (BTreeSet::new(), BTreeSet::new(), Vec::new());
    fn walk(
        start: u32,
        out: &HashMap<u32, Vec<u32>>,
        on_walk: &mut BTreeSet<u32>,
        done: &mut BTreeSet<u32>,
        keep: &mut Vec<(u32, u32)>,
    ) {
        let none = Vec::new();
        let mut stack = vec![(start, 0usize)];
        on_walk.insert(start);
        while let Some((v, next)) = stack.last_mut() {
            let v = *v;
            let edges = out.get(&v).unwrap_or(&none);
            let Some(&w) = edges.get(*next) else {
                stack.pop();
                on_walk.remove(&v);
                done.insert(v);
                continue;
            };
            *next += 1;
            if on_walk.contains(&w) {
                continue;
            }
            keep.push((v, w));
            if !done.contains(&w) {
                on_walk.insert(w);
                stack.push((w, 0));
            }
        }
    }
    let fed: BTreeSet<u32> = edges.iter().map(|(_, b)| *b).collect();
    let mut starts: Vec<u32> = members.iter().copied().collect();
    starts.sort_by_key(|v| (fed.contains(v), grouped.contains(v), *v));
    for v in starts {
        if !done.contains(&v) {
            walk(v, &out, &mut on_walk, &mut done, &mut keep);
        }
    }
    let mut column: BTreeMap<u32, usize> = members.iter().map(|m| (*m, 0)).collect();
    for _ in 0..members.len() {
        let mut changed = false;
        for (a, b) in &keep {
            let want = column[a] + 1;
            if column[b] < want {
                column.insert(*b, want);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    column
}

/// Sets of nodes joined, found by following each to the one that stands for its set.
struct Sets(HashMap<u32, u32>);

impl Sets {
    fn head(&mut self, mut k: u32) -> u32 {
        while self.0[&k] != k {
            let next = self.0[&self.0[&k]];
            self.0.insert(k, next);
            k = next;
        }
        k
    }

    fn join(&mut self, a: u32, b: u32) {
        let (ha, hb) = (self.head(a), self.head(b));
        self.0.insert(ha, hb);
    }
}

/// The chains, in the order they stand: nodes joined by links, either way, a group whole; the
/// bigger first, then by the lowest id. And the nodes left, which have no link
/// (UI-ENGINE-AREA-01).
fn chains(graph: &Graph) -> (Vec<BTreeSet<u32>>, Vec<u32>) {
    let nodes: Vec<u32> = shown(graph).map(|n| n.id).collect();
    let mut sets = Sets(nodes.iter().map(|id| (*id, *id)).collect());
    let mut joined: BTreeSet<u32> = BTreeSet::new();
    for l in graph.links.values() {
        let (a, b) = (l.output_node, l.input_node);
        let on_graph = sets.0.contains_key(&a) && sets.0.contains_key(&b);
        // a node linked to itself has a link: a chain of its own
        if on_graph {
            sets.join(a, b);
            joined.extend([a, b]);
        }
    }
    // a group whole, whether or not its nodes tell how the sound passes inside
    let all: BTreeSet<u32> = nodes.iter().copied().collect();
    for members in groups_of(graph, &all).values() {
        for pair in members.windows(2) {
            sets.join(pair[0], pair[1]);
            joined.extend([pair[0], pair[1]]);
        }
    }
    let mut chains: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    for id in &joined {
        let head = sets.head(*id);
        chains.entry(head).or_default().insert(*id);
    }
    let mut chains: Vec<BTreeSet<u32>> = chains.into_values().collect();
    chains.sort_by_key(|s| (std::cmp::Reverse(s.len()), s.first().copied()));
    let alone = nodes
        .into_iter()
        .filter(|id| !joined.contains(id))
        .collect();
    (chains, alone)
}

/// Tops for blocks one under another in this order, each as near its wanted top as can be:
/// the least squares under «no two overlap» (pool-adjacent-violators).
fn nearest_tops(wanted: &[f32], heights: &[f32]) -> Vec<f32> {
    let mut shift = Vec::with_capacity(heights.len());
    let mut s = 0.0;
    for h in heights {
        shift.push(s);
        s += h + BLOCK_GAP;
    }
    let mut pools: Vec<(f32, usize)> = Vec::new();
    for (w, sh) in wanted.iter().zip(&shift) {
        pools.push((w - sh, 1));
        while pools.len() > 1 {
            let (s2, c2) = pools[pools.len() - 1];
            let (s1, c1) = pools[pools.len() - 2];
            if s1 / c1 as f32 <= s2 / c2 as f32 {
                break;
            }
            pools.pop();
            let last = pools.len() - 1;
            pools[last] = (s1 + s2, c1 + c2);
        }
    }
    let mut tops = Vec::with_capacity(wanted.len());
    for (s, c) in pools {
        tops.extend(std::iter::repeat_n(s / c as f32, c));
    }
    tops.iter().zip(&shift).map(|(t, sh)| t + sh).collect()
}

/// How many whole positions a block of this height takes (UI-ENGINE-LAYOUT-03).
fn slots_of(height: f32) -> i32 {
    ((height + BLOCK_GAP) / SLOT).ceil() as i32
}

/// A whole position's top.
fn top_of(slot: i32) -> f32 {
    slot as f32 * SLOT
}

/// Whole positions for tops, in this order, each the free one nearest its top.
fn to_slots(tops: &[f32], heights: &[f32]) -> Vec<i32> {
    let mut free = i32::MIN;
    tops.iter()
        .zip(heights)
        .map(|(t, h)| {
            let s = ((t / SLOT).round() as i32).max(free);
            free = s + slots_of(*h);
            s
        })
        .collect()
}

/// A link between two blocks of one chain, by their indexes there and its ports' rows'
/// middles from the blocks' tops.
#[derive(Clone, Copy)]
struct Tie {
    from: usize,
    from_y: f32,
    to: usize,
    to_y: f32,
    /// How hard it pulls: a group's inside holds its halves side by side, against the links
    /// that would pull them apart and open its frame to others.
    weight: f32,
    /// Drawn: a link, not a group's inside; going right, not a loop.
    drawn: bool,
}

/// Where, across a column, a link going right passes: for the points of its curve over a
/// block of that column, the least and the most share of their height that comes from its
/// input's end. Its curve's control points stand level with its ends, so a point's height is
/// its ends' heights mixed in that share, whatever the ends' heights are.
fn shares_over(from_x: f32, to_x: f32, column_x: f32) -> Option<(f32, f32)> {
    let curve = link_curve([from_x, 0.0], [to_x, 1.0], 0.0);
    let (mut lo, mut hi, mut any) = (f32::MAX, f32::MIN, false);
    for k in 1..CURVE_SAMPLES {
        let [x, share] = on_curve(&curve, k as f32 / CURVE_SAMPLES as f32);
        if x > column_x + BODY_INSET && x < column_x + BLOCK_WIDTH - BODY_INSET {
            lo = lo.min(share);
            hi = hi.max(share);
            any = true;
        }
    }
    any.then_some((lo, hi))
}

/// One chain's blocks, being placed.
struct Chain {
    ids: Vec<u32>,
    column: Vec<usize>,
    height: Vec<f32>,
    /// How many whole positions each takes.
    span: Vec<i32>,
    slot: Vec<i32>,
    ties: Vec<Tie>,
    /// For each tie, the columns it passes over when drawn, and its shares there.
    over: Vec<Vec<Crossing>>,
    /// Each group's blocks, by index.
    groups: Vec<Vec<usize>>,
    /// Each block's ties, by index: what it costs and where it wants to be come only from them.
    incident: Vec<Vec<usize>>,
    /// Each column's blocks, and the ties drawn over it with their shares there.
    in_column: Vec<Vec<usize>>,
    passing: Vec<Vec<Passing>>,
}

/// Where a drawn tie crosses a column: the least and the most share of its height that comes
/// from its input's end, over the blocks of that column (`shares_over`).
#[derive(Clone, Copy)]
struct Crossing {
    column: usize,
    lo: f32,
    hi: f32,
}

/// A drawn tie over a column, as that column sees it: which tie, and its shares there.
#[derive(Clone, Copy)]
struct Passing {
    tie: usize,
    lo: f32,
    hi: f32,
}

/// A tie as one of its blocks feels it: the block at its other end, this block's end's height,
/// the other's, and how hard it pulls.
struct Pull {
    other: usize,
    mine: f32,
    theirs: f32,
    weight: f32,
}

impl Chain {
    /// A chain's blocks before they are placed: each one's column, height and whole positions;
    /// the ties between them, links and groups' insides; which tie passes over which column.
    fn new(
        graph: &Graph,
        members: &BTreeSet<u32>,
        column: &BTreeMap<u32, usize>,
        arrows: &[(u32, u32)],
        groups: &BTreeMap<String, Vec<u32>>,
    ) -> Chain {
        let ids: Vec<u32> = members.iter().copied().collect();
        let index: HashMap<u32, usize> = ids.iter().enumerate().map(|(i, id)| (*id, i)).collect();
        let columns_of: Vec<usize> = ids.iter().map(|id| column[id]).collect();
        let mut ties = Vec::new();
        for l in graph.links.values() {
            let (Some(&a), Some(&b)) = (index.get(&l.output_node), index.get(&l.input_node)) else {
                continue;
            };
            if a != b {
                ties.push(Tie {
                    from: a,
                    from_y: port_y(graph, l.output_port),
                    to: b,
                    to_y: port_y(graph, l.input_port),
                    weight: 1.0,
                    drawn: columns_of[b] > columns_of[a],
                });
            }
        }
        for (a, b) in arrows {
            ties.push(Tie {
                from: index[a],
                from_y: ARROW_Y,
                to: index[b],
                to_y: ARROW_Y,
                weight: GROUP_PULL,
                drawn: false,
            });
        }
        let over: Vec<Vec<Crossing>> = ties
            .iter()
            .map(|t| {
                if !t.drawn {
                    return Vec::new();
                }
                let from_x = columns_of[t.from] as f32 * COLUMN_PITCH + BLOCK_WIDTH;
                let to_x = columns_of[t.to] as f32 * COLUMN_PITCH;
                (columns_of[t.from] + 1..columns_of[t.to])
                    .filter_map(|c| {
                        let (lo, hi) = shares_over(from_x, to_x, c as f32 * COLUMN_PITCH)?;
                        Some(Crossing { column: c, lo, hi })
                    })
                    .collect()
            })
            .collect();
        let widest = columns_of.iter().copied().max().unwrap_or(0);
        let mut incident = vec![Vec::new(); ids.len()];
        for (ti, t) in ties.iter().enumerate() {
            incident[t.from].push(ti);
            incident[t.to].push(ti);
        }
        let mut in_column = vec![Vec::new(); widest + 1];
        for (i, c) in columns_of.iter().enumerate() {
            in_column[*c].push(i);
        }
        let mut passing = vec![Vec::new(); widest + 1];
        for (tie, crossings) in over.iter().enumerate() {
            for &Crossing { column, lo, hi } in crossings {
                passing[column].push(Passing { tie, lo, hi });
            }
        }
        let height: Vec<f32> = ids
            .iter()
            .map(|id| block_height(&graph.nodes[id]))
            .collect();
        Chain {
            incident,
            in_column,
            passing,
            span: height.iter().map(|h| slots_of(*h)).collect(),
            height,
            slot: vec![0; ids.len()],
            column: columns_of,
            ties,
            over,
            groups: groups
                .values()
                .map(|ms| ms.iter().map(|m| index[m]).collect())
                .collect(),
            ids,
        }
    }

    /// Places found: from each column stacked by id, the columns settled left to right and back,
    /// then blocks and groups moved one at a time while it helps (UI-ENGINE-LAYOUT-03).
    fn search(&mut self, in_time: &dyn Fn() -> bool) {
        let widest = self.in_column.len() - 1;
        for c in 0..=widest {
            let mut at = 0;
            for i in 0..self.ids.len() {
                if self.column[i] == c {
                    self.slot[i] = at;
                    at += self.span[i];
                }
            }
        }
        for _ in 0..SETTLE_PASSES {
            self.settle(0..=widest);
            self.settle((0..=widest).rev());
        }
        self.compact(in_time);
    }

    /// Where block `i` stands when `k` stands at `at`.
    fn slot_with(&self, i: usize, k: usize, at: i32) -> i32 {
        if i == k { at } else { self.slot[i] }
    }

    /// The heights a drawn tie takes over a column, with block `k` at `at`.
    fn span_over(&self, t: &Tie, lo: f32, hi: f32, k: usize, at: i32) -> (f32, f32) {
        let y1 = top_of(self.slot_with(t.from, k, at)) + t.from_y;
        let y2 = top_of(self.slot_with(t.to, k, at)) + t.to_y;
        let (a, b) = (y1 + (y2 - y1) * lo, y1 + (y2 - y1) * hi);
        (a.min(b), a.max(b))
    }

    /// A group's frame, its members where they stand but `k` at `at`: left, top, right, bottom.
    fn group_frame(&self, members: &[usize], k: usize, at: i32) -> [f32; 4] {
        frame_round(members.iter().map(|i| {
            let x = self.column[*i] as f32 * COLUMN_PITCH;
            [x, top_of(self.slot_with(*i, k, at)), self.height[*i]]
        }))
    }

    /// How many wrongs block `k` at `at` makes, counted up to `enough`: a link passing under a
    /// block it doesn't end at, a block in or near a group's frame not its own
    /// (UI-ENGINE-LAYOUT-02, 03). A place is turned down at its first wrong too many, so the
    /// count stops there: measured on the stress graph, counting them all took four fifths of a
    /// layout's time.
    fn wrongs(&self, k: usize, at: i32, enough: usize) -> usize {
        let mut n = 0;
        let under = |i: usize, s: i32, (a, b): (f32, f32)| {
            let y = top_of(s);
            a < y + self.height[i] + BODY_REACH && y - BODY_REACH < b
        };
        for g in &self.groups {
            let f = self.group_frame(g, k, at);
            let near = |i: usize, s: i32| {
                let x = self.column[i] as f32 * COLUMN_PITCH;
                near_frame([x, top_of(s), self.height[i]], f)
            };
            if g.contains(&k) {
                // only the columns its frame spans can hold a block near it
                let first = g.iter().map(|i| self.column[*i]).min().unwrap_or(0);
                let last = g.iter().map(|i| self.column[*i]).max().unwrap_or(0);
                n += self.in_column[first..=last]
                    .iter()
                    .flatten()
                    .filter(|o| !g.contains(o) && near(**o, self.slot[**o]))
                    .count();
            } else if near(k, at) {
                n += 1;
            }
            if n >= enough {
                return n;
            }
        }
        // others' links under it
        for &Passing { tie, lo, hi } in &self.passing[self.column[k]] {
            let t = &self.ties[tie];
            if t.from != k && t.to != k && under(k, at, self.span_over(t, lo, hi, k, at)) {
                n += 1;
                if n >= enough {
                    return n;
                }
            }
        }
        // its links under others
        for &ti in &self.incident[k] {
            let t = &self.ties[ti];
            for &Crossing { column, lo, hi } in &self.over[ti] {
                let span = self.span_over(t, lo, hi, k, at);
                n += self.in_column[column]
                    .iter()
                    .filter(|o| **o != t.from && **o != t.to && under(**o, self.slot[**o], span))
                    .count();
                if n >= enough {
                    return n;
                }
            }
        }
        n
    }

    /// The ties of block `i`, as it feels them.
    fn pulls(&self, i: usize) -> impl Iterator<Item = Pull> + '_ {
        self.incident[i].iter().filter_map(move |ti| {
            let t = &self.ties[*ti];
            let (other, mine, theirs) = if t.from == i {
                (t.to, t.from_y, t.to_y)
            } else if t.to == i {
                (t.from, t.to_y, t.from_y)
            } else {
                return None;
            };
            Some(Pull {
                other,
                mine,
                theirs,
                weight: t.weight,
            })
        })
    }

    /// The length of block `k`'s links with it at `at`, and the room it takes up.
    fn cost(&self, k: usize, at: i32) -> f32 {
        let links: f32 = self
            .pulls(k)
            .map(|p| p.weight * (top_of(at) + p.mine - top_of(self.slot[p.other]) - p.theirs).abs())
            .sum();
        links + SLOT_UP * top_of(at)
    }

    /// The whole positions block `k` could stand at, up to `last`: none taken in its column.
    fn free_places(&self, k: usize, last: i32) -> Vec<i32> {
        let mut taken: Vec<(i32, i32)> = self.in_column[self.column[k]]
            .iter()
            .filter(|o| **o != k)
            .map(|&o| (self.slot[o], self.slot[o] + self.span[o]))
            .collect();
        taken.sort();
        let mut places = Vec::new();
        let mut at = 0;
        for (start, end) in taken
            .into_iter()
            .chain([(last + self.span[k] + 1, i32::MAX)])
        {
            while at + self.span[k] <= start && at <= last {
                places.push(at);
                at += 1;
            }
            at = at.max(end);
        }
        places
    }

    /// Each column settled in turn: its blocks in the order of where their links want them,
    /// each at the free whole position nearest that.
    fn settle(&mut self, columns: impl Iterator<Item = usize>) {
        for c in columns {
            let mut wanted: Vec<(f32, usize)> = self.in_column[c]
                .iter()
                .map(|&i| {
                    let (sum, n) = self.pulls(i).fold((0.0, 0.0), |(s, n), p| {
                        let wants = top_of(self.slot[p.other]) + p.theirs - p.mine;
                        (s + p.weight * wants, n + p.weight)
                    });
                    (
                        if n > 0.0 {
                            sum / n
                        } else {
                            top_of(self.slot[i])
                        },
                        i,
                    )
                })
                .collect();
            wanted.sort_by(|a, b| a.0.total_cmp(&b.0).then(self.ids[a.1].cmp(&self.ids[b.1])));
            let heights: Vec<f32> = wanted.iter().map(|(_, i)| self.height[*i]).collect();
            let tops = nearest_tops(
                &wanted.iter().map(|(w, _)| *w).collect::<Vec<_>>(),
                &heights,
            );
            for ((_, i), s) in wanted.iter().zip(to_slots(&tops, &heights)) {
                self.slot[*i] = s;
            }
        }
    }

    fn lift(&mut self) {
        let least = self.slot.iter().copied().min().unwrap_or(0);
        for s in &mut self.slot {
            *s -= least;
        }
    }

    /// Blocks moved one at a time to the free whole position where they cost least, until no
    /// move helps or the time is up.
    fn compact(&mut self, in_time: &dyn Fn() -> bool) {
        self.lift();
        let mut order: Vec<usize> = (0..self.ids.len()).collect();
        order.sort_by_key(|i| (self.column[*i], self.ids[*i]));
        for _ in 0..MOVE_PASSES {
            if !in_time() {
                break;
            }
            let mut moved = false;
            let last = (0..self.ids.len())
                .map(|i| self.slot[i] + self.span[i])
                .max()
                .unwrap_or(0)
                + 1;
            for &k in &order {
                let here = self.slot[k];
                let now = self.cost(k, here) + WRONG * self.wrongs(k, here, usize::MAX) as f32;
                // the cheapest places first: a wrong only adds, so the first that stays cheaper
                // than where it stands is the best
                let mut places: Vec<(f32, i32)> = self
                    .free_places(k, last)
                    .into_iter()
                    .filter(|s| *s != here)
                    .map(|s| (self.cost(k, s), s))
                    .filter(|(c, _)| *c < now - CHEAPER)
                    .collect();
                places.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
                if let Some((_, s)) = places.into_iter().find(|(c, s)| {
                    // more wrongs than this and the place costs more than where it stands
                    let enough = ((now - CHEAPER - c) / WRONG).ceil().max(1.0) as usize;
                    c + WRONG * (self.wrongs(k, *s, enough) as f32) < now - CHEAPER
                }) {
                    self.slot[k] = s;
                    moved = true;
                }
            }
            moved |= self.move_groups(last);
            if !moved {
                break;
            }
        }
        self.lift();
    }

    /// Whether block `i` could stand at `at`, its column's other blocks but `with` where they
    /// stand.
    fn free_for(&self, i: usize, at: i32, with: &[usize]) -> bool {
        at >= 0
            && self.in_column[self.column[i]].iter().all(|&o| {
                o == i
                    || with.contains(&o)
                    || at + self.span[i] <= self.slot[o]
                    || self.slot[o] + self.span[o] <= at
            })
    }

    /// How long a group's blocks' links are where they stand.
    fn group_links(&self, members: &[usize]) -> f32 {
        members.iter().map(|&i| self.cost(i, self.slot[i])).sum()
    }

    /// How many wrongs a group's blocks make where they stand, counted up to `enough`.
    fn group_wrongs(&self, members: &[usize], enough: usize) -> usize {
        let mut n = 0;
        for &i in members {
            n += self.wrongs(i, self.slot[i], enough - n.min(enough));
            if n >= enough {
                break;
            }
        }
        n
    }

    /// Each group moved whole, up or down, to the free whole positions where its blocks cost
    /// least. One block of a group moved alone would pull it apart, so a group standing too
    /// near another's frame would stay there (UI-ENGINE-LAYOUT-02): measured on the stress graph,
    /// seven blocks were left nearer than `frame-clear` so.
    fn move_groups(&mut self, last: i32) -> bool {
        let mut moved = false;
        for g in 0..self.groups.len() {
            let members = self.groups[g].clone();
            // only a group standing wrong: one standing right is where its blocks' moves left it
            let wrongs = self.group_wrongs(&members, usize::MAX);
            if wrongs == 0 {
                continue;
            }
            let here: Vec<i32> = members.iter().map(|&i| self.slot[i]).collect();
            let top = here.iter().copied().min().unwrap_or(0);
            let mut best = (self.group_links(&members) + WRONG * wrongs as f32, 0);
            for by in -top..=last - top {
                let free = members
                    .iter()
                    .zip(&here)
                    .all(|(&i, s)| self.free_for(i, s + by, &members));
                if by == 0 || !free {
                    continue;
                }
                for (&i, s) in members.iter().zip(&here) {
                    self.slot[i] = s + by;
                }
                // its wrongs counted only as far as they could keep it dearer than the best
                let links = self.group_links(&members);
                if links < best.0 - CHEAPER {
                    let enough = ((best.0 - CHEAPER - links) / WRONG).ceil().max(1.0) as usize;
                    let cost = links + WRONG * self.group_wrongs(&members, enough) as f32;
                    if cost < best.0 - CHEAPER {
                        best = (cost, by);
                    }
                }
            }
            for (&i, s) in members.iter().zip(&here) {
                self.slot[i] = s + best.1;
            }
            moved |= best.1 != 0;
        }
        moved
    }
}

/// A port's row's middle from its block's top.
fn port_y(graph: &Graph, port: u32) -> f32 {
    let node = &graph.nodes[&graph.ports[&port].node];
    let (ins, outs) = ordered_ports(graph, node);
    let row = ins
        .iter()
        .position(|p| *p == port)
        .or_else(|| outs.iter().position(|p| *p == port))
        .unwrap_or(0);
    port_row_y(row)
}

/// A chain's columns, its first 0, and the arrows inside its groups (UI-ENGINE-LAYOUT-01,
/// UI-ENGINE-AREA-03).
fn chain_columns(
    graph: &Graph,
    members: &BTreeSet<u32>,
) -> (BTreeMap<u32, usize>, Vec<(u32, u32)>) {
    let mut edges: Vec<(u32, u32)> = graph
        .links
        .values()
        .filter(|l| {
            members.contains(&l.output_node)
                && members.contains(&l.input_node)
                && l.output_node != l.input_node
        })
        .map(|l| (l.output_node, l.input_node))
        .collect();
    let arrows: Vec<(u32, u32)> = groups_of(graph, members)
        .values()
        .flat_map(|ms| graph.sound_inside(ms))
        .collect();
    edges.extend(&arrows);
    let grouped: BTreeSet<u32> = arrows.iter().flat_map(|(a, b)| [*a, *b]).collect();
    (columns(members, &edges, &grouped), arrows)
}

/// One chain laid out on its own, its highest block or frame at the top: its places, its
/// columns, its groups' frames and arrows; how low it reaches, its frames' room under it
/// counted (UI-ENGINE-LAYOUT-01..03).
fn lay_chain(
    graph: &Graph,
    members: &BTreeSet<u32>,
    in_time: &dyn Fn() -> bool,
    layout: &mut Layout,
) -> f32 {
    let groups = groups_of(graph, members);
    let (column, arrows) = chain_columns(graph, members);
    let mut chain = Chain::new(graph, members, &column, &arrows, &groups);
    chain.search(in_time);

    // a frame over the chain's highest blocks reaches above them: all moved down by as much
    let highest = chain.slot.iter().copied().min().unwrap_or(0);
    let at_top = |m: &u32| {
        let i = chain.ids.iter().position(|id| id == m);
        i.is_some_and(|i| chain.slot[i] == highest)
    };
    let frame_room = if groups.values().any(|ms| ms.iter().any(at_top)) {
        GROUP_TOP
    } else {
        0.0
    };
    for (i, id) in chain.ids.iter().enumerate() {
        let place = Place {
            x: LEFT + chain.column[i] as f32 * COLUMN_PITCH,
            y: frame_room + top_of(chain.slot[i] - highest),
            height: chain.height[i],
        };
        layout.places.insert(*id, place);
    }
    for (g, ms) in &groups {
        layout
            .group_frames
            .extend(group_frame(graph, g, ms, &layout.places));
    }
    let bottom = layout
        .places
        .values()
        .map(|p| p.y + p.height)
        .chain(layout.group_frames.iter().map(|f| f.y + f.height))
        .fold(0.0, f32::max);
    let key = members.first().copied().unwrap_or(0);
    layout.chains.extend(members.iter().map(|id| (*id, key)));
    layout.columns.extend(column);
    layout.arrows.extend(arrows);
    bottom
}

/// A group's frame round blocks, each given as its left, top and height: its left, top, right
/// and bottom, `group-margin` beside them, `group-top` above, `group-bottom` under
/// (UI-ENGINE-AREA-03).
fn frame_round(blocks: impl Iterator<Item = [f32; 3]>) -> [f32; 4] {
    let (mut left, mut top, mut right, mut bottom) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for [x, y, height] in blocks {
        left = left.min(x);
        top = top.min(y);
        right = right.max(x + BLOCK_WIDTH);
        bottom = bottom.max(y + height);
    }
    [
        left - GROUP_MARGIN,
        top - GROUP_TOP,
        right + GROUP_MARGIN,
        bottom + GROUP_BOTTOM,
    ]
}

/// Whether a block, given as its left, top and height, stands in a frame (left, top, right,
/// bottom) or nearer to it than `frame-clear` (UI-ENGINE-LAYOUT-02).
fn near_frame([x, y, height]: [f32; 3], frame: [f32; 4]) -> bool {
    x < frame[2] + FRAME_CLEAR
        && frame[0] - FRAME_CLEAR < x + BLOCK_WIDTH
        && y < frame[3] + FRAME_CLEAR
        && frame[1] - FRAME_CLEAR < y + height
}

/// A group's frame round its blocks as they stand (UI-ENGINE-AREA-03).
fn group_frame(
    graph: &Graph,
    group: &str,
    members: &[u32],
    places: &BTreeMap<u32, Place>,
) -> Option<GroupFrame> {
    let ps: Vec<&Place> = members.iter().filter_map(|m| places.get(m)).collect();
    if ps.is_empty() {
        return None;
    }
    let [x, y, right, low] = frame_round(ps.iter().map(|p| [p.x, p.y, p.height]));
    Some(GroupFrame {
        group: group.to_string(),
        maker: graph.group_maker(members),
        x,
        y,
        width: right - x,
        height: low - y,
        members: members.to_vec(),
    })
}

/// How far a loop from `a` back to `b` is pulled down so that its lowest point is `loop-gap`
/// under `bottom`. Pulled further, every point of it only goes lower, so the sag is found by
/// halving.
pub fn loop_sag(a: [f32; 2], b: [f32; 2], bottom: f32) -> f32 {
    let lowest = |sag: f32| {
        let curve = link_curve(a, b, sag);
        (0..=200)
            .map(|k| on_curve(&curve, k as f32 / 200.0)[1])
            .fold(f32::MIN, f32::max)
    };
    let goal = bottom + LOOP_GAP;
    // halfway along, a loop is down by three quarters of its sag from between its ends
    let (mut low, mut high) = (0.0, ((goal - a[1].min(b[1])) / 0.75).max(0.0));
    for _ in 0..30 {
        let mid = (low + high) / 2.0;
        if lowest(mid) < goal {
            low = mid;
        } else {
            high = mid;
        }
    }
    high
}

/// Whether two blocks stand apart: in other columns, or one `block-gap` or more under the other.
fn apart(a: &Place, b: &Place) -> bool {
    b.x != a.x || a.y + a.height + BLOCK_GAP <= b.y || b.y + b.height + BLOCK_GAP <= a.y
}

/// Where a row begins under something that reaches down to `bottom`: a whole position past it
/// and `block-gap`.
fn row_after(bottom: f32) -> f32 {
    ((bottom + BLOCK_GAP) / SLOT).ceil() * SLOT
}

/// What is looked at again and again as places are tried for a new node, worked out once: the
/// dots of the ports already placed, and the curves of the links the new node isn't on. Worked
/// out for each place tried, they took most of a change's 30 ms on `stress`, measured.
struct Seat {
    node: u32,
    row: f32,
    dots: HashMap<u32, [f32; 2]>,
    /// Links between blocks already placed, going right (a loop may pass across blocks,
    /// UI-ENGINE-LINK-06): their curves, and whether an end stands in a row under `row`.
    others: Vec<([[f32; 2]; 4], bool)>,
}

impl Seat {
    fn new(layout: &Layout, graph: &Graph, node: u32, row: f32) -> Seat {
        let dots = dots(graph, &layout.places);
        let under = |id: &u32| layout.rows.get(id).is_none_or(|r| *r > row);
        let others = graph
            .links
            .values()
            .filter(|l| l.output_node != node && l.input_node != node)
            .filter_map(|l| {
                let (a, b) = (dots.get(&l.output_port)?, dots.get(&l.input_port)?);
                (!goes_back(*a, *b)).then(|| {
                    let below = under(&l.output_node) || under(&l.input_node);
                    (link_curve(*a, *b, 0.0), below)
                })
            })
            .collect();
        Seat {
            node,
            row,
            dots,
            others,
        }
    }

    /// The node's own ports' dots, it standing at `place`.
    fn mine(&self, graph: &Graph, place: Place) -> HashMap<u32, [f32; 2]> {
        let mut places = BTreeMap::new();
        places.insert(self.node, place);
        dots(graph, &places)
    }

    /// Whether the node may stand at `place`: on no block, no link under it but its own, its
    /// links under none but their ends'. With `in_row` false, the place is past the row's end,
    /// and the rows under, which will move down, are left out.
    fn fits(&self, layout: &Layout, graph: &Graph, place: Place, in_row: bool) -> bool {
        let counts = |id: &u32| in_row || layout.rows.get(id).is_some_and(|r| *r <= self.row);
        let blocks: Vec<(u32, Place)> = layout
            .places
            .iter()
            .filter(|(id, _)| **id != self.node && counts(id))
            .map(|(id, p)| (*id, *p))
            .collect();
        if !blocks.iter().all(|(_, p)| apart(&place, p)) {
            return false;
        }
        let others_clear = self
            .others
            .iter()
            .filter(|(_, below)| in_row || !below)
            .all(|(curve, _)| !passes_under(curve, &place));
        if !others_clear {
            return false;
        }
        let mine = self.mine(graph, place);
        graph.links.values().all(|l| {
            if l.output_node != self.node && l.input_node != self.node {
                return true;
            }
            let dot = |p: &u32| mine.get(p).or_else(|| self.dots.get(p));
            let (Some(a), Some(b)) = (dot(&l.output_port), dot(&l.input_port)) else {
                return true;
            };
            if goes_back(*a, *b) {
                return true;
            }
            let curve = link_curve(*a, *b, 0.0);
            blocks.iter().all(|(id, p)| {
                *id == l.output_node || *id == l.input_node || !passes_under(&curve, p)
            })
        })
    }

    /// How long the node's links are at `place`, and how far down its chain it stands, a
    /// position worth `slot-up` of link (UI-ENGINE-LAYOUT-03).
    fn pull(&self, graph: &Graph, place: Place) -> f32 {
        let mine = self.mine(graph, place);
        let links: f32 = graph
            .links
            .values()
            .filter_map(|l| {
                let (here, there) = if l.output_node == self.node {
                    (l.output_port, l.input_port)
                } else if l.input_node == self.node {
                    (l.input_port, l.output_port)
                } else {
                    return None;
                };
                Some((mine.get(&here)?[1] - self.dots.get(&there)?[1]).abs())
            })
            .sum();
        links + SLOT_UP * (place.y - self.row)
    }
}

/// Whether a link's curve passes under a block, over its body (UI-ENGINE-LAYOUT-03).
fn passes_under(curve: &[[f32; 2]; 4], p: &Place) -> bool {
    // a curve stays between its ends' left and right: none further than the block's sides
    let (left, right) = (curve[0][0].min(curve[3][0]), curve[0][0].max(curve[3][0]));
    if right < p.x || left > p.x + BLOCK_WIDTH {
        return false;
    }
    (1..80).any(|k| {
        let [x, y] = on_curve(curve, k as f32 / CURVE_SAMPLES as f32);
        x > p.x + BODY_INSET
            && x < p.x + BLOCK_WIDTH - BODY_INSET
            && y > p.y - BODY_REACH
            && y < p.y + p.height + BODY_REACH
    })
}

/// Every port's dot, by port, for the blocks placed.
fn dots(graph: &Graph, places: &BTreeMap<u32, Place>) -> HashMap<u32, [f32; 2]> {
    let mut at = HashMap::new();
    for (id, p) in places {
        let (ins, outs) = ordered_ports(graph, &graph.nodes[id]);
        for (row, port) in ins.iter().enumerate() {
            at.insert(*port, [p.x, p.y + port_row_y(row)]);
        }
        for (row, port) in outs.iter().enumerate() {
            at.insert(*port, [p.x + BLOCK_WIDTH, p.y + port_row_y(row)]);
        }
    }
    at
}

impl Layout {
    /// The whole graph laid out afresh (UI-ENGINE-AREA-01..03, UI-ENGINE-LAYOUT-01..03, 05), its
    /// whole search, stopped only past `layout-stop`.
    pub fn afresh(graph: &Graph) -> Layout {
        let stop = Instant::now() + crate::tokens::LAYOUT_STOP;
        Layout::laid(graph, &move || Instant::now() < stop)
    }

    /// The whole graph laid out afresh with its whole search, however long it takes: what the
    /// search finds, the same under any build and any load, for the tests that judge it.
    pub fn afresh_whole(graph: &Graph) -> Layout {
        Layout::laid(graph, &|| true)
    }

    /// For the tests that judge UI-ENGINE-LAYOUT-03: each chain laid out with its whole search,
    /// the blocks that, moved alone to another free whole position of their column, would
    /// cost less there, their wrongs counted as the search counts them.
    pub fn better_alone(graph: &Graph) -> Vec<u32> {
        let mut better = Vec::new();
        for members in chains(graph).0 {
            let groups = groups_of(graph, &members);
            let (column, arrows) = chain_columns(graph, &members);
            let mut chain = Chain::new(graph, &members, &column, &arrows, &groups);
            chain.search(&|| true);
            let last = (0..chain.ids.len())
                .map(|i| chain.slot[i] + chain.span[i])
                .max()
                .unwrap_or(0)
                + 1;
            for k in 0..chain.ids.len() {
                let here = chain.slot[k];
                let now = chain.cost(k, here) + WRONG * chain.wrongs(k, here, usize::MAX) as f32;
                let cheaper = chain.free_places(k, last).into_iter().any(|s| {
                    let there = chain.cost(k, s) + WRONG * (chain.wrongs(k, s, usize::MAX) as f32);
                    s != here && there < now - CHEAPER
                });
                if cheaper {
                    better.push(chain.ids[k]);
                }
            }
        }
        better
    }

    fn laid(graph: &Graph, in_time: &dyn Fn() -> bool) -> Layout {
        let mut layout = Layout::default();
        let (chains, alone) = chains(graph);
        // each chain laid out on its own, then set in rows: beside the one before, a column
        // left empty between, while the row stays as wide as the widest chain
        let parts: Vec<(Layout, f32, usize)> = chains
            .iter()
            .map(|members| {
                let mut part = Layout::default();
                let bottom = lay_chain(graph, members, in_time, &mut part);
                let width = part.columns.values().copied().max().unwrap_or(0) + 1;
                (part, bottom, width)
            })
            .collect();
        let widest = parts.iter().map(|(_, _, w)| *w).max().unwrap_or(0);
        // the next row chain-gap under this one's lowest block or frame
        let next_row = |y: f32, tall: f32| y + tall + CHAIN_GAP;
        let (mut y, mut used, mut tall) = (0.0, 0, 0.0_f32);
        for (part, bottom, width) in parts {
            if used > 0 && used + 1 + width > widest {
                (y, used, tall) = (next_row(y, tall), 0, 0.0);
            }
            let left = if used > 0 { used + 1 } else { 0 };
            layout.take_in(part, left, y);
            (used, tall) = (left + width, tall.max(bottom));
        }
        // «not linked» block-gap under the lowest block or frame
        let y = layout
            .rows_bottom()
            .map_or(0.0, |bottom| bottom + BLOCK_GAP);
        layout.lay_not_linked(graph, &alone, y);
        layout.place_loops(graph);
        layout
    }

    /// A chain laid out on its own, taken in `left` columns right and `top` down.
    fn take_in(&mut self, part: Layout, left: usize, top: f32) {
        let dx = left as f32 * COLUMN_PITCH;
        self.rows.extend(part.places.keys().map(|id| (*id, top)));
        for (id, p) in part.places {
            let place = Place {
                x: p.x + dx,
                y: p.y + top,
                ..p
            };
            self.places.insert(id, place);
        }
        for f in part.group_frames {
            self.group_frames.push(GroupFrame {
                x: f.x + dx,
                y: f.y + top,
                ..f
            });
        }
        self.columns
            .extend(part.columns.into_iter().map(|(id, c)| (id, c + left)));
        self.chains.extend(part.chains);
        self.arrows.extend(part.arrows);
    }

    /// The nodes with no link, under a line, in rows as wide as the chains above, by id
    /// (UI-ENGINE-AREA-01).
    fn lay_not_linked(&mut self, graph: &Graph, alone: &[u32], y: f32) {
        self.not_linked = (!alone.is_empty()).then_some(y);
        let widest = self
            .columns
            .values()
            .copied()
            .max()
            .map_or(NOT_LINKED_COLUMNS, |c| c + 1);
        let mut ids = alone.to_vec();
        ids.sort();
        let (mut top, mut row) = (y + NOT_LINKED_TOP, 0.0_f32);
        for (i, id) in ids.iter().enumerate() {
            if i > 0 && i % widest == 0 {
                top += row_after(row);
                row = 0.0;
            }
            let height = block_height(&graph.nodes[id]);
            let x = LEFT + (i % widest) as f32 * COLUMN_PITCH;
            self.places.insert(*id, Place { x, y: top, height });
            row = row.max(height);
        }
    }

    /// A loop's way back swings round just under the lower of its two blocks (UI-ENGINE-LINK-06).
    fn place_loops(&mut self, graph: &Graph) {
        self.sags.clear();
        let dots = dots(graph, &self.places);
        for l in graph.links.values() {
            let (Some(a), Some(b)) = (dots.get(&l.output_port), dots.get(&l.input_port)) else {
                continue;
            };
            if !goes_back(*a, *b) {
                continue;
            }
            let bottom = |id: &u32| self.places[id].y + self.places[id].height;
            let lower = bottom(&l.output_node).max(bottom(&l.input_node));
            self.sags.insert(l.id, loop_sag(*a, *b, lower));
        }
    }

    /// The layout after the graph changed (UI-ENGINE-LAYOUT-06): what was placed keeps its place,
    /// and chains their order and rows; laid out afresh only where the rules can't be kept so.
    pub fn update(&self, graph: &Graph) -> Layout {
        let stop = Instant::now() + crate::tokens::LAYOUT_STOP;
        self.update_within(graph, &move || Instant::now() < stop)
    }

    /// The same, its search going on while `in_time` says so: `update` stops it past
    /// `layout-stop` (QUALITY-PERFORMANCE-LAYOUT-01); the tests stop it where they choose.
    pub fn update_within(&self, graph: &Graph, in_time: &dyn Fn() -> bool) -> Layout {
        self.kept(graph, in_time)
            .unwrap_or_else(|| Layout::laid(graph, in_time))
    }

    /// The places kept, the new nodes put in: None where the rules can't be kept so, when a
    /// node joins two chains into one or a chain's columns change.
    fn kept(&self, graph: &Graph, in_time: &dyn Fn() -> bool) -> Option<Layout> {
        if self.places.is_empty() {
            return None;
        }
        let (chains, alone) = chains(graph);
        let mut next = Layout {
            not_linked: self.not_linked,
            ..Layout::default()
        };
        // the nodes still in a chain, where they stood
        let linked: BTreeSet<u32> = chains.iter().flatten().copied().collect();
        for (id, row) in &self.rows {
            if linked.contains(id) {
                next.places.insert(*id, self.places[id]);
                next.rows.insert(*id, *row);
                next.columns.insert(*id, self.columns[id]);
            }
        }
        next.take_heights(graph)?;
        for members in &chains {
            next.grow_chain(self, graph, members, in_time)?;
        }
        for members in &chains {
            let key = *members.first()?;
            next.chains.extend(members.iter().map(|m| (*m, key)));
            for (g, ms) in groups_of(graph, members) {
                next.group_frames
                    .extend(group_frame(graph, &g, &ms, &next.places));
            }
        }
        // a change no nearer to a group's frame than the graph stood before
        if next.near_frames() > self.near_frames() {
            return None;
        }
        // «not linked» where it was, but at least block-gap under every chain
        let below = next.rows_bottom().map_or(0.0, |bottom| bottom + BLOCK_GAP);
        let y = next.not_linked.map_or(below, |y| y.max(below));
        next.keep_not_linked(graph, &alone, self, y);
        next.place_loops(graph);
        Some(next)
    }

    /// The kept nodes of the chains as tall as their ports make them now, from the highest down:
    /// one grown past its row's end moves the rows under down by whole positions, each as it
    /// is; None where it grows onto a block of its own row (UI-ENGINE-LAYOUT-06).
    fn take_heights(&mut self, graph: &Graph) -> Option<()> {
        let mut kept: Vec<u32> = self.rows.keys().copied().collect();
        kept.sort_by(|a, b| self.places[a].y.total_cmp(&self.places[b].y));
        for id in kept {
            let height = block_height(&graph.nodes[&id]);
            let place = self.places[&id];
            if height == place.height {
                continue;
            }
            let grown = Place { height, ..place };
            let row = self.rows[&id];
            let onto = self.rows.iter().any(|(o, r)| {
                *o != id
                    && *r == row
                    && self.places[o].y > place.y
                    && !apart(&grown, &self.places[o])
            });
            if onto {
                return None;
            }
            let end = self.row_end(row);
            let by = ((grown.y + height + BLOCK_GAP - end) / SLOT).ceil() * SLOT;
            if by > 0.0 && by.is_finite() {
                self.move_rows_under(row, by);
            }
            self.places.insert(id, grown);
        }
        Some(())
    }

    /// A chain as it is now, its nodes kept where they stood in `before` and its new ones put in;
    /// a chain all new, a row of its own. None where the rules can't be kept so: it joins two
    /// chains before, or its columns changed.
    fn grow_chain(
        &mut self,
        before: &Layout,
        graph: &Graph,
        members: &BTreeSet<u32>,
        in_time: &dyn Fn() -> bool,
    ) -> Option<()> {
        let (column, arrows) = chain_columns(graph, members);
        self.arrows.extend(arrows);
        let kept: Vec<u32> = members
            .iter()
            .filter(|m| self.places.contains_key(m))
            .copied()
            .collect();
        let Some(&anchor) = kept.first() else {
            self.new_row(graph, members, in_time);
            return Some(());
        };
        // from one chain before, its columns as they were
        let chains_before: BTreeSet<u32> = kept.iter().map(|m| before.chains[m]).collect();
        let shift: BTreeSet<i64> = kept
            .iter()
            .map(|m| before.columns[m] as i64 - column[m] as i64)
            .collect();
        if chains_before.len() > 1 || shift.len() > 1 {
            return None;
        }
        let left = *shift.first()?;
        let mut new: Vec<u32> = members
            .iter()
            .filter(|m| !self.places.contains_key(m))
            .copied()
            .collect();
        new.sort_by_key(|m| (column[m], *m));
        for n in new {
            let c = usize::try_from(left + column[&n] as i64).ok()?;
            if self.column_taken(members, self.rows[&anchor], c) {
                return None;
            }
            self.columns.insert(n, c);
            self.place_in_chain(graph, n, anchor)?;
        }
        Some(())
    }

    /// The nodes with no link, under the line at `y`: those under it before where they stood,
    /// moved with it; a new one in the first free place of its rows, left to right and down
    /// (UI-ENGINE-AREA-01, LAYOUT-06).
    fn keep_not_linked(&mut self, graph: &Graph, alone: &[u32], before: &Layout, y: f32) {
        self.not_linked = (!alone.is_empty()).then_some(y);
        let moved = y - before.not_linked.unwrap_or(y);
        let mut new = Vec::new();
        for id in alone {
            match before.places.get(id) {
                Some(p) if !before.rows.contains_key(id) && before.not_linked.is_some() => {
                    self.places.insert(
                        *id,
                        Place {
                            y: p.y + moved,
                            ..*p
                        },
                    );
                }
                _ => new.push(*id),
            }
        }
        // each as tall as its ports make it now, from the highest down: one grown onto a block
        // under it moves the rows under its own down by whole positions (UI-ENGINE-LAYOUT-06)
        let mut kept: Vec<u32> = alone
            .iter()
            .filter(|id| self.places.contains_key(id))
            .copied()
            .collect();
        kept.sort_by(|a, b| self.places[a].y.total_cmp(&self.places[b].y));
        for id in kept {
            let place = self.places[&id];
            let grown = Place {
                height: block_height(&graph.nodes[&id]),
                ..place
            };
            self.places.insert(id, grown);
            let reach = alone
                .iter()
                .filter(|o| **o != id)
                .filter_map(|o| self.places.get(o))
                .filter(|q| q.y > place.y && !apart(&grown, q))
                .map(|q| grown.y + grown.height + BLOCK_GAP - q.y)
                .fold(0.0, f32::max);
            if reach > 0.0 {
                let by = (reach / SLOT).ceil() * SLOT;
                for o in alone {
                    if let Some(q) = self.places.get_mut(o)
                        && q.y > place.y
                    {
                        q.y += by;
                    }
                }
            }
        }
        let widest = self
            .columns
            .values()
            .copied()
            .max()
            .map_or(NOT_LINKED_COLUMNS, |c| c + 1);
        let mut top = y + NOT_LINKED_TOP;
        let mut column = 0;
        for id in new {
            let height = block_height(&graph.nodes[&id]);
            loop {
                let place = Place {
                    x: LEFT + column as f32 * COLUMN_PITCH,
                    y: top,
                    height,
                };
                let free = alone
                    .iter()
                    .filter_map(|a| self.places.get(a))
                    .all(|p| apart(&place, p));
                if free {
                    self.places.insert(id, place);
                    break;
                }
                column += 1;
                if column == widest {
                    column = 0;
                    top += SLOT;
                }
            }
        }
    }

    /// The lowest a chain's block or frame reaches, if there is a chain.
    fn rows_bottom(&self) -> Option<f32> {
        self.rows
            .keys()
            .map(|id| self.places[id].y + self.places[id].height)
            .chain(self.group_frames.iter().map(|f| f.y + f.height))
            .reduce(f32::max)
    }

    /// A chain all new: laid out on its own, as a row of its own under the others, chain-gap
    /// under their lowest block or frame (UI-ENGINE-AREA-01).
    fn new_row(&mut self, graph: &Graph, members: &BTreeSet<u32>, in_time: &dyn Fn() -> bool) {
        let mut part = Layout::default();
        lay_chain(graph, members, in_time, &mut part);
        part.group_frames.clear();
        let top = self.rows_bottom().map_or(0.0, |bottom| bottom + CHAIN_GAP);
        self.take_in(part, 0, top);
    }

    /// Whether a column in a row stands in another chain's room: on it, or on the empty column
    /// beside it (UI-ENGINE-AREA-01).
    fn column_taken(&self, members: &BTreeSet<u32>, row: f32, column: usize) -> bool {
        self.rows.iter().any(|(id, r)| {
            *r == row && !members.contains(id) && self.columns[id].abs_diff(column) <= 1
        })
    }

    /// Where `row` must end, for a block in it to keep `block-gap` under it: chain-gap above
    /// the rows under it, or «not linked»; none under it, nowhere.
    fn row_end(&self, row: f32) -> f32 {
        self.rows
            .values()
            .copied()
            .filter(|r| *r > row)
            .map(|r| r - (CHAIN_GAP - BLOCK_GAP))
            .chain(self.not_linked)
            .fold(f32::INFINITY, f32::min)
    }

    /// The rows under `row`, and «not linked», moved down by `by`, each as it is.
    fn move_rows_under(&mut self, row: f32, by: f32) {
        for (id, r) in self.rows.iter_mut() {
            if *r > row {
                *r += by;
                if let Some(p) = self.places.get_mut(id) {
                    p.y += by;
                }
            }
        }
        if let Some(y) = &mut self.not_linked {
            *y += by;
        }
    }

    /// A new node of the chain `anchor` stands in, in its column: at the whole position in its
    /// row where its links are shortest and the chain highest, with no link under a block it
    /// doesn't end at (UI-ENGINE-LAYOUT-03); where its row has none, at the first under it, the
    /// rows under moved down to make room. None where that one won't do either.
    fn place_in_chain(&mut self, graph: &Graph, node: u32, anchor: u32) -> Option<()> {
        let row = self.rows[&anchor];
        let grid = (self.places[&anchor].y - row).rem_euclid(SLOT);
        let height = block_height(&graph.nodes[&node]);
        let x = LEFT + self.columns[&node] as f32 * COLUMN_PITCH;
        // the row ends where the next begins, or, the last, where what stands in it ends
        let reach = self
            .rows
            .iter()
            .filter(|(_, r)| **r == row)
            .map(|(id, _)| self.places[id].y + self.places[id].height)
            .fold(row, f32::max);
        let end = self.row_end(row).min(row_after(reach));
        let at = |k: usize| Place {
            x,
            y: row + grid + k as f32 * SLOT,
            height,
        };
        let inside = |p: &Place| p.y + height + BLOCK_GAP <= end;
        let seat = Seat::new(self, graph, node, row);
        let in_row = (0..)
            .map(at)
            .take_while(inside)
            .filter(|p| seat.fits(self, graph, *p, true))
            .min_by(|a, b| seat.pull(graph, *a).total_cmp(&seat.pull(graph, *b)));
        let place = match in_row {
            Some(place) => place,
            None => {
                let under = (0..).map(at).find(|p| !inside(p))?;
                if !seat.fits(self, graph, under, false) {
                    return None;
                }
                // the rows under, if any, moved down as far as it reaches past where they begin
                let next = self.row_end(row);
                let by = ((under.y + height + BLOCK_GAP - next) / SLOT).ceil() * SLOT;
                if by > 0.0 && by.is_finite() {
                    self.move_rows_under(row, by);
                }
                under
            }
        };
        self.places.insert(node, place);
        self.rows.insert(node, row);
        Some(())
    }

    /// How many blocks stand in a group's frame not their own, or nearer than `frame-clear` to
    /// it (UI-ENGINE-LAYOUT-02).
    fn near_frames(&self) -> usize {
        self.group_frames
            .iter()
            .map(|f| {
                self.places
                    .iter()
                    .filter(|(id, p)| {
                        let frame = [f.x, f.y, f.x + f.width, f.y + f.height];
                        !f.members.contains(id) && near_frame([p.x, p.y, p.height], frame)
                    })
                    .count()
            })
            .sum()
    }

    /// The arrow inside a group from `from` to `to`, as a curve, where both stand
    /// (UI-ENGINE-AREA-03).
    pub fn arrow_curve(&self, from: u32, to: u32) -> Option<[[f32; 2]; 4]> {
        let (a, b) = (self.places.get(&from)?, self.places.get(&to)?);
        let (s, t) = (
            [a.x + BLOCK_WIDTH + ARROW_FROM, a.y + ARROW_Y],
            [b.x - ARROW_TO, b.y + ARROW_Y],
        );
        Some([
            s,
            [a.x + BLOCK_WIDTH + ARROW_HANDLE, s[1]],
            [b.x - ARROW_HANDLE, t[1]],
            t,
        ])
    }

    /// Where what is drawn begins and ends, left, top, right, bottom, `PAD` round it: its blocks,
    /// its groups' frames, and «not linked», its title at the graph's left. Not from the
    /// graph's corner: where nodes went, the places left empty are no part of it
    /// (BEHAVIOR-ENGINE-NAV-03).
    pub fn bounds(&self) -> [f32; 4] {
        let blocks = self
            .places
            .values()
            .map(|p| [p.x, p.y, p.x + BLOCK_WIDTH, p.y + p.height]);
        let frames = self
            .group_frames
            .iter()
            .map(|f| [f.x, f.y, f.x + f.width, f.y + f.height]);
        let not_linked = self.not_linked.map(|y| [0.0, y, 0.0, y + NOT_LINKED_LINE]);
        let [left, top, right, bottom] = blocks.chain(frames).chain(not_linked).fold(
            [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
            |b, r| {
                [
                    b[0].min(r[0]),
                    b[1].min(r[1]),
                    b[2].max(r[2]),
                    b[3].max(r[3]),
                ]
            },
        );
        if left > right {
            return [0.0, 0.0, PAD, PAD];
        }
        [left - PAD, top - PAD, right + PAD, bottom + PAD]
    }

    /// The whole graph's size.
    pub fn size(&self) -> [f32; 2] {
        let right = self
            .places
            .values()
            .map(|p| p.x + BLOCK_WIDTH)
            .chain(self.group_frames.iter().map(|f| f.x + f.width))
            .fold(0.0, f32::max);
        let low = self
            .places
            .values()
            .map(|p| p.y + p.height)
            .chain(self.group_frames.iter().map(|f| f.y + f.height))
            .fold(0.0, f32::max);
        [right + 20.0, low + 20.0]
    }
}
