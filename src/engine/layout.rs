//! Where each block stands (spec/ui/engine.md, «Areas, drivers and groups» and «Layout»).

use super::geometry::{
    BLOCK_WIDTH, LINK_CLEARANCE, block_height, link_curve, on_curve, ordered_ports, port_row_y,
};
use crate::model::{Graph, Node};
use crate::tokens::{
    AREA_TITLE_HEIGHT, BLOCK_GAP, COLUMN_PITCH, DRIVER_BOTTOM, DRIVER_GAP, DRIVER_TOP,
    GROUP_BOTTOM, GROUP_MARGIN, GROUP_TOP, MOST_MOVED,
};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::time::{Duration, Instant};

/// From the graph's left edge to the first column, as the approved mockup has it.
const LEFT: f32 = 30.0;
/// `layout-time`
const LAYOUT_TIME: Duration = Duration::from_millis(50);
/// How many passes the order is looked for, and blocks moved down: the same on any machine, so a
/// graph is laid out the same everywhere. In the window, `layout-time` past by SAFETY stops them
/// even so, so a graph too big for them never holds the window up.
const ORDER_PASSES: usize = 8;
const MOVE_PASSES: usize = 8;
const SAFETY: Duration = Duration::from_secs(2);

/// The three areas, top to bottom (UI-ENGINE-AREA-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Area {
    Active,
    Asleep,
    NotLinked,
}

/// Where a node belongs: a driver's frame (None: a driver PipeWire doesn't name), or one of
/// the other two areas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Band {
    Driver(Option<u32>),
    Asleep,
    NotLinked,
}

impl Band {
    pub fn area(self) -> Area {
        match self {
            Band::Driver(_) => Area::Active,
            Band::Asleep => Area::Asleep,
            Band::NotLinked => Area::NotLinked,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub height: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FrameKind {
    /// A driver's frame (UI-ENGINE-AREA-02); None: «DRIVER · unknown».
    Driver(Option<u32>),
    /// A group's dashed frame, by its `node.link-group` (UI-ENGINE-AREA-03).
    Group(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub kind: FrameKind,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub members: Vec<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub places: BTreeMap<u32, Place>,
    pub bands: BTreeMap<u32, Band>,
    pub columns: BTreeMap<u32, usize>,
    pub frames: Vec<Frame>,
    /// Each area's title, at its top.
    pub titles: Vec<(Area, f32)>,
    /// Inside a group, from the node that takes the sound in to each that sends it on.
    pub arrows: Vec<(u32, u32)>,
    /// How far below a loop's way back swings, by link (UI-ENGINE-LINK-06).
    pub sags: BTreeMap<u32, f32>,
}

/// The nodes on the graph: those with a port (UI-ENGINE-SHOWN-01).
fn shown(graph: &Graph) -> impl Iterator<Item = &Node> {
    graph
        .nodes
        .values()
        .filter(|n| !n.inputs.is_empty() || !n.outputs.is_empty())
}

/// A node's band (UI-ENGINE-AREA-01, 02). Sound passing inside a group counts as a link
/// (as in UI-ENGINE-LAYOUT-01), so a group's nodes stay in one area.
pub fn band_of(graph: &Graph, node: &Node) -> Band {
    let linked = |id: u32| {
        graph
            .links
            .values()
            .any(|l| l.output_node == id || l.input_node == id)
    };
    let mates = graph
        .nodes
        .values()
        .filter(|m| m.group.is_some() && m.group == node.group);
    if node.state.as_deref() == Some("running") {
        // PipeWire names a driver in its followers' node.driver-id, not always in its own
        let drives_others = graph.nodes.values().any(|n| n.driver == Some(node.id));
        Band::Driver(node.driver.or(drives_others.then_some(node.id)))
    } else if linked(node.id) || mates.into_iter().any(|m| m.id != node.id) {
        Band::Asleep
    } else {
        Band::NotLinked
    }
}

/// Bands top to bottom: the active area's drivers by id, the one not named last; then asleep;
/// then not linked.
fn band_order(b: &Band) -> (Area, bool, u32) {
    match b {
        Band::Driver(id) => (Area::Active, id.is_none(), id.unwrap_or(0)),
        other => (other.area(), false, 0),
    }
}

/// Inside a group, the node that takes the sound in (inputs only) to each that sends it on
/// (outputs only); none where they don't tell (UI-ENGINE-AREA-03).
fn group_arrows(graph: &Graph, members: &[u32]) -> Vec<(u32, u32)> {
    let node = |id: &u32| &graph.nodes[id];
    let takers: Vec<u32> = members
        .iter()
        .filter(|m| !node(m).inputs.is_empty() && node(m).outputs.is_empty())
        .copied()
        .collect();
    let senders: Vec<u32> = members
        .iter()
        .filter(|m| node(m).inputs.is_empty() && !node(m).outputs.is_empty())
        .copied()
        .collect();
    takers
        .iter()
        .flat_map(|t| senders.iter().map(move |s| (*t, *s)))
        .collect()
}

/// Columns by how far the sound has come; links that close a loop left out (UI-ENGINE-LAYOUT-01).
fn columns(members: &BTreeSet<u32>, edges: &[(u32, u32)]) -> BTreeMap<u32, usize> {
    let out: HashMap<u32, Vec<u32>> = edges.iter().fold(HashMap::new(), |mut m, (a, b)| {
        m.entry(*a).or_default().push(*b);
        m
    });
    // a depth-first walk: an edge back to a node still on the walk closes a loop
    let (mut on_walk, mut done, mut keep) = (BTreeSet::new(), BTreeSet::new(), Vec::new());
    fn walk(
        v: u32,
        out: &HashMap<u32, Vec<u32>>,
        on_walk: &mut BTreeSet<u32>,
        done: &mut BTreeSet<u32>,
        keep: &mut Vec<(u32, u32)>,
    ) {
        on_walk.insert(v);
        for &w in out.get(&v).into_iter().flatten() {
            if on_walk.contains(&w) {
                continue;
            }
            keep.push((v, w));
            if !done.contains(&w) {
                walk(w, out, on_walk, done, keep);
            }
        }
        on_walk.remove(&v);
        done.insert(v);
    }
    for &v in members {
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

/// Blocks that stand together as one: a group's nodes, or a node alone (UI-ENGINE-LAYOUT-02).
#[derive(Clone, Debug)]
struct Unit {
    members: Vec<u32>,
    first: usize,
    last: usize,
}

/// The ports' dots of placed blocks, and every link's two ends.
struct Dots {
    at: HashMap<u32, [f32; 2]>,
}

impl Dots {
    fn of(graph: &Graph, places: &BTreeMap<u32, Place>) -> Dots {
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
        Dots { at }
    }
}

/// Links that pass nearer than `link-clearance` to a dot they don't end at, and the blocks
/// whose dots they pass (UI-ENGINE-LINK-05).
fn too_near(
    graph: &Graph,
    places: &BTreeMap<u32, Place>,
    sags: &BTreeMap<u32, f32>,
    only: Option<&BTreeSet<u32>>,
) -> Vec<(u32, u32)> {
    let dots = Dots::of(graph, places);
    let cell = 2.0 * LINK_CLEARANCE;
    // the dots by the cell of a grid they fall in, so a sample looks only at those near it
    type Grid = HashMap<(i32, i32), Vec<(u32, [f32; 2])>>;
    let mut grid: Grid = HashMap::new();
    for (port, p) in &dots.at {
        grid.entry(((p[0] / cell) as i32, (p[1] / cell) as i32))
            .or_default()
            .push((*port, *p));
    }
    let mut found = Vec::new();
    for l in graph.links.values() {
        if only.is_some_and(|o| !o.contains(&l.output_node) || !o.contains(&l.input_node)) {
            continue;
        }
        let (Some(a), Some(b)) = (dots.at.get(&l.output_port), dots.at.get(&l.input_port)) else {
            continue;
        };
        let curve = link_curve(*a, *b, sags.get(&l.id).copied().unwrap_or(0.0));
        'samples: for k in 0..=60 {
            let p = on_curve(&curve, k as f32 / 60.0);
            let (cx, cy) = ((p[0] / cell) as i32, (p[1] / cell) as i32);
            for gx in cx - 1..=cx + 1 {
                for gy in cy - 1..=cy + 1 {
                    for (port, d) in grid.get(&(gx, gy)).into_iter().flatten() {
                        if *port == l.output_port || *port == l.input_port {
                            continue;
                        }
                        if (p[0] - d[0]).hypot(p[1] - d[1]) < LINK_CLEARANCE {
                            found.push((l.id, graph.ports[port].node));
                            break 'samples;
                        }
                    }
                }
            }
        }
    }
    found
}

/// How many pairs of links cross, their ends joined straight: what ordering in a column lowers
/// (UI-ENGINE-LAYOUT-03).
fn crossings(graph: &Graph, places: &BTreeMap<u32, Place>, members: &BTreeSet<u32>) -> usize {
    let dots = Dots::of(graph, places);
    let segments: Vec<([f32; 2], [f32; 2])> = graph
        .links
        .values()
        .filter(|l| members.contains(&l.output_node) && members.contains(&l.input_node))
        .filter_map(|l| Some((*dots.at.get(&l.output_port)?, *dots.at.get(&l.input_port)?)))
        .collect();
    let cross = |(a, b): ([f32; 2], [f32; 2]), (c, d): ([f32; 2], [f32; 2])| {
        let side = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| {
            (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
        };
        side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
    };
    let mut n = 0;
    for i in 0..segments.len() {
        for j in i + 1..segments.len() {
            if cross(segments[i], segments[j]) {
                n += 1;
            }
        }
    }
    n
}

/// One band's blocks: its units, in an order, each where the columns it spans are free, with
/// `pad` more room above some (UI-ENGINE-LAYOUT-02, 04).
fn pack(
    graph: &Graph,
    units: &[Unit],
    order: &[usize],
    column: &BTreeMap<u32, usize>,
    pad: &HashMap<usize, f32>,
    top: f32,
) -> BTreeMap<u32, Place> {
    let mut bottom: BTreeMap<usize, f32> = BTreeMap::new();
    let mut places = BTreeMap::new();
    for &u in order {
        let unit = &units[u];
        let start = (unit.first..=unit.last)
            .map(|c| bottom.get(&c).copied().unwrap_or(top))
            .fold(top, f32::max)
            + pad.get(&u).copied().unwrap_or(0.0);
        // a group's nodes in one column stand one under another
        let mut ends: BTreeMap<usize, f32> = BTreeMap::new();
        for m in &unit.members {
            let c = column[m];
            let y = *ends.get(&c).unwrap_or(&start);
            let height = block_height(&graph.nodes[m]);
            places.insert(
                *m,
                Place {
                    x: LEFT + c as f32 * COLUMN_PITCH,
                    y,
                    height,
                },
            );
            ends.insert(c, y + height + BLOCK_GAP);
        }
        let end = ends.values().copied().fold(start, f32::max);
        for c in unit.first..=unit.last {
            bottom.insert(c, end);
        }
    }
    places
}

/// The order of units by where the blocks they link with stand: a pass that lowers crossings.
fn reorder(
    graph: &Graph,
    units: &[Unit],
    order: &[usize],
    places: &BTreeMap<u32, Place>,
) -> Vec<usize> {
    let unit_of: HashMap<u32, usize> = units
        .iter()
        .enumerate()
        .flat_map(|(u, unit)| unit.members.iter().map(move |m| (*m, u)))
        .collect();
    let mut sum: HashMap<usize, (f32, f32)> = HashMap::new();
    for l in graph.links.values() {
        for (me, other) in [(l.output_node, l.input_node), (l.input_node, l.output_node)] {
            let (Some(u), Some(p)) = (unit_of.get(&me), places.get(&other)) else {
                continue;
            };
            if unit_of.get(&other) == Some(u) {
                continue;
            }
            let e = sum.entry(*u).or_default();
            e.0 += p.y;
            e.1 += 1.0;
        }
    }
    let at = |u: usize| {
        let own = places[&units[u].members[0]].y;
        sum.get(&u).map_or(own, |(s, n)| s / n)
    };
    let mut next = order.to_vec();
    next.sort_by(|a, b| at(*a).total_cmp(&at(*b)).then(a.cmp(b)));
    next
}

/// One band laid out from `top`: its places and its bottom.
fn lay_band(
    graph: &Graph,
    members: &BTreeSet<u32>,
    top: f32,
    stop: Option<Instant>,
    layout: &mut Layout,
) -> f32 {
    // the band's links, and each group's inside, as edges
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
    let mut groups: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    for m in members {
        if let Some(g) = &graph.nodes[m].group {
            groups.entry(g.clone()).or_default().push(*m);
        }
    }
    groups.retain(|_, ms| ms.len() > 1);
    for ms in groups.values() {
        let arrows = group_arrows(graph, ms);
        edges.extend(&arrows);
        layout.arrows.extend(arrows);
    }
    let column = columns(members, &edges);
    // units: each group whole, every other node alone, in an order to start from
    let mut units: Vec<Unit> = Vec::new();
    let mut grouped = BTreeSet::new();
    for ms in groups.values() {
        let cs: Vec<usize> = ms.iter().map(|m| column[m]).collect();
        let mut ms = ms.clone();
        ms.sort_by_key(|m| (column[m], *m));
        units.push(Unit {
            members: ms.clone(),
            first: *cs.iter().min().unwrap(),
            last: *cs.iter().max().unwrap(),
        });
        grouped.extend(ms);
    }
    for m in members.iter().filter(|m| !grouped.contains(m)) {
        units.push(Unit {
            members: vec![*m],
            first: column[m],
            last: column[m],
        });
    }
    let mut order: Vec<usize> = (0..units.len()).collect();
    order.sort_by_key(|u| (units[*u].first, units[*u].members[0]));

    // the order with the fewest links too near a port, then the fewest crossings, found in time
    let none = HashMap::new();
    let cost = |places: &BTreeMap<u32, Place>| {
        (
            too_near(graph, places, &BTreeMap::new(), Some(members)).len(),
            crossings(graph, places, members),
        )
    };
    let mut places = pack(graph, &units, &order, &column, &none, top);
    let mut best = (cost(&places), order.clone(), places.clone());
    let mut passes = 0;
    let in_time = || stop.is_none_or(|s| Instant::now() < s);
    while passes < ORDER_PASSES && in_time() {
        passes += 1;
        let next = reorder(graph, &units, &order, &places);
        if next == order {
            break;
        }
        order = next;
        places = pack(graph, &units, &order, &column, &none, top);
        let c = cost(&places);
        if c < best.0 {
            best = (c, order.clone(), places.clone());
        }
    }
    let (_, order, mut places) = best;

    // still too near: the block passed moves down, the least it takes (UI-ENGINE-LAYOUT-04)
    let mut pad: HashMap<usize, f32> = HashMap::new();
    let unit_of: HashMap<u32, usize> = units
        .iter()
        .enumerate()
        .flat_map(|(u, unit)| unit.members.iter().map(move |m| (*m, u)))
        .collect();
    let mut best = (
        too_near(graph, &places, &BTreeMap::new(), Some(members)).len(),
        places.clone(),
    );
    let mut moves = 0;
    while best.0 > 0 && moves < MOVE_PASSES && in_time() {
        moves += 1;
        let near = too_near(graph, &places, &BTreeMap::new(), Some(members));
        if near.len() < best.0 {
            best = (near.len(), places.clone());
        }
        if near.is_empty() {
            break;
        }
        // every block passed moves at once, at most MOST_MOVED, then all is looked at again
        let passed: BTreeSet<usize> = near.iter().map(|(_, block)| unit_of[block]).collect();
        let mut moved = false;
        for u in passed {
            let p = pad.entry(u).or_default();
            if *p < MOST_MOVED {
                *p += LINK_CLEARANCE;
                moved = true;
            }
        }
        if !moved {
            break;
        }
        places = pack(graph, &units, &order, &column, &pad, top);
    }
    let places = if too_near(graph, &places, &BTreeMap::new(), Some(members)).len() <= best.0 {
        places
    } else {
        best.1
    };

    let bottom = places.values().map(|p| p.y + p.height).fold(top, f32::max);
    for (g, ms) in &groups {
        let ps: Vec<&Place> = ms.iter().map(|m| &places[m]).collect();
        let x = ps.iter().map(|p| p.x).fold(f32::MAX, f32::min) - GROUP_MARGIN;
        let y = ps.iter().map(|p| p.y).fold(f32::MAX, f32::min) - GROUP_TOP;
        let right = ps
            .iter()
            .map(|p| p.x + BLOCK_WIDTH)
            .fold(f32::MIN, f32::max)
            + GROUP_MARGIN;
        let low = ps.iter().map(|p| p.y + p.height).fold(f32::MIN, f32::max) + GROUP_BOTTOM;
        layout.frames.push(Frame {
            kind: FrameKind::Group(g.clone()),
            x,
            y,
            width: right - x,
            height: low - y,
            members: ms.clone(),
        });
    }
    layout.columns.extend(column);
    layout.places.extend(places);
    bottom
}

impl Layout {
    /// The whole graph laid out afresh (UI-ENGINE-AREA-*, UI-ENGINE-LAYOUT-01..05), its search
    /// stopped if it runs past `layout-time` by SAFETY.
    pub fn afresh(graph: &Graph) -> Layout {
        Layout::laid(graph, Some(Instant::now() + LAYOUT_TIME + SAFETY))
    }

    /// The whole graph laid out afresh with every pass of its search, however long they take:
    /// what the search finds, the same on any machine under any load, for the tests that judge
    /// it (UI-ENGINE-LAYOUT-04).
    pub fn afresh_whole(graph: &Graph) -> Layout {
        Layout::laid(graph, None)
    }

    fn laid(graph: &Graph, stop: Option<Instant>) -> Layout {
        let mut layout = Layout::default();
        let mut bands: BTreeMap<Band, BTreeSet<u32>> = BTreeMap::new();
        for n in shown(graph) {
            let band = band_of(graph, n);
            bands.entry(band).or_default().insert(n.id);
            layout.bands.insert(n.id, band);
        }
        let mut y = 0.0;
        let mut area = None;
        let mut bands: Vec<(Band, BTreeSet<u32>)> = bands.into_iter().collect();
        bands.sort_by_key(|(b, _)| band_order(b));
        for (band, members) in &bands {
            if area != Some(band.area()) {
                if area == Some(Area::Active) {
                    y += 12.0;
                }
                area = Some(band.area());
                layout.titles.push((band.area(), y));
                y += AREA_TITLE_HEIGHT;
            }
            match band {
                Band::Driver(id) => {
                    let has_group = members.iter().any(|m| graph.nodes[m].group.is_some());
                    let top = y + DRIVER_TOP + if has_group { GROUP_TOP } else { 0.0 };
                    let bottom = lay_band(graph, members, top, stop, &mut layout) + DRIVER_BOTTOM;
                    let columns = members.iter().map(|m| layout.columns[m]).max().unwrap_or(0) + 1;
                    let width = LEFT + columns as f32 * COLUMN_PITCH - (COLUMN_PITCH - BLOCK_WIDTH)
                        + LEFT
                        - 20.0;
                    layout.frames.push(Frame {
                        kind: FrameKind::Driver(*id),
                        x: 10.0,
                        y,
                        width,
                        height: bottom - y,
                        members: members.iter().copied().collect(),
                    });
                    y = bottom + DRIVER_GAP;
                }
                Band::Asleep | Band::NotLinked => {
                    // room for a group's frame and its title above the first blocks
                    let has_group = members.iter().any(|m| graph.nodes[m].group.is_some());
                    let top = y + 4.0 + if has_group { GROUP_TOP } else { 0.0 };
                    y = lay_band(graph, members, top, stop, &mut layout) + 30.0;
                }
            }
        }
        layout.place_loops(graph);
        layout
    }

    /// A loop's way back swings below, the least that keeps it clear of other ports.
    fn place_loops(&mut self, graph: &Graph) {
        self.sags.clear();
        let dots = Dots::of(graph, &self.places);
        for l in graph.links.values() {
            let (Some(a), Some(b)) = (dots.at.get(&l.output_port), dots.at.get(&l.input_port))
            else {
                continue;
            };
            if b[0] > a[0] + 40.0 {
                continue;
            }
            let mut sag = 60.0;
            while sag < 900.0 {
                self.sags.insert(l.id, sag);
                let ends: BTreeSet<u32> = [l.output_node, l.input_node].into();
                let near = too_near(graph, &self.places, &self.sags, Some(&ends))
                    .into_iter()
                    .any(|(id, _)| id == l.id);
                if !near {
                    break;
                }
                sag += 20.0;
            }
        }
    }

    /// The layout after the graph changed: blocks already placed keep their places; a new
    /// block goes where its band and column have room; where the rules can't be kept so, the
    /// graph is laid out afresh (UI-ENGINE-LAYOUT-06).
    pub fn update(&self, graph: &Graph) -> Layout {
        let fresh = Layout::afresh(graph);
        let mut next = self.clone();
        next.places.retain(|id, _| fresh.places.contains_key(id));
        for (id, band) in &fresh.bands {
            match (self.bands.get(id), self.places.get(id)) {
                // the same band and column: it stays
                (Some(b), Some(_))
                    if b == band && self.columns.get(id) == fresh.columns.get(id) => {}
                // new, or its band or column changed: a place with room, or all afresh
                _ => match next.room_for(graph, *id, &fresh) {
                    Some(place) => {
                        next.places.insert(*id, place);
                    }
                    None => return fresh,
                },
            }
        }
        next.bands = fresh.bands.clone();
        next.columns = fresh.columns.clone();
        // frames and titles as the blocks now stand; frames that would cross others: afresh
        next.frames = next.frames_for(&fresh);
        next.titles = self.titles.clone();
        next.arrows = fresh.arrows.clone();
        if !next.frames_fit() {
            return fresh;
        }
        next.place_loops(graph);
        next
    }

    /// A free place in a node's band and column, inside the room its band already has.
    fn room_for(&self, graph: &Graph, id: u32, fresh: &Layout) -> Option<Place> {
        let band = fresh.bands[&id];
        let column = fresh.columns[&id];
        let height = block_height(&graph.nodes[&id]);
        let x = LEFT + column as f32 * COLUMN_PITCH;
        let mates: Vec<&Place> = self
            .places
            .iter()
            .filter(|(m, _)| self.bands.get(m) == Some(&band))
            .map(|(_, p)| p)
            .collect();
        if mates.is_empty() {
            return None;
        }
        let top = mates.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        let bottom = mates
            .iter()
            .map(|p| p.y + p.height)
            .fold(f32::MIN, f32::max);
        let mut in_column: Vec<&Place> = mates.iter().copied().filter(|p| p.x == x).collect();
        in_column.sort_by(|a, b| a.y.total_cmp(&b.y));
        let mut y = top;
        for p in in_column {
            if p.y - BLOCK_GAP >= y + height {
                break;
            }
            y = y.max(p.y + p.height + BLOCK_GAP);
        }
        (y + height <= bottom).then_some(Place { x, y, height })
    }

    /// Driver and group frames round the blocks as they now stand.
    fn frames_for(&self, fresh: &Layout) -> Vec<Frame> {
        let mut frames = Vec::new();
        for f in &fresh.frames {
            let ps: Vec<&Place> = f
                .members
                .iter()
                .filter_map(|m| self.places.get(m))
                .collect();
            if ps.is_empty() {
                continue;
            }
            let frame = match &f.kind {
                FrameKind::Group(_) => {
                    let x = ps.iter().map(|p| p.x).fold(f32::MAX, f32::min) - GROUP_MARGIN;
                    let y = ps.iter().map(|p| p.y).fold(f32::MAX, f32::min) - GROUP_TOP;
                    let right = ps
                        .iter()
                        .map(|p| p.x + BLOCK_WIDTH)
                        .fold(f32::MIN, f32::max)
                        + GROUP_MARGIN;
                    let low =
                        ps.iter().map(|p| p.y + p.height).fold(f32::MIN, f32::max) + GROUP_BOTTOM;
                    Frame {
                        x,
                        y,
                        width: right - x,
                        height: low - y,
                        ..f.clone()
                    }
                }
                FrameKind::Driver(_) => {
                    let old = self.frames.iter().find(|o| o.kind == f.kind);
                    let low =
                        ps.iter().map(|p| p.y + p.height).fold(f32::MIN, f32::max) + DRIVER_BOTTOM;
                    let right = ps
                        .iter()
                        .map(|p| p.x + BLOCK_WIDTH)
                        .fold(f32::MIN, f32::max)
                        + LEFT
                        - 20.0;
                    match old {
                        Some(o) => Frame {
                            height: (low - o.y).max(o.height),
                            width: (right - o.x).max(o.width),
                            ..o.clone()
                        },
                        None => return fresh.frames.clone(),
                    }
                }
            };
            frames.push(frame);
        }
        frames
    }

    /// Driver frames that don't overlap one another or blocks outside them.
    fn frames_fit(&self) -> bool {
        let drivers: Vec<&Frame> = self
            .frames
            .iter()
            .filter(|f| matches!(f.kind, FrameKind::Driver(_)))
            .collect();
        let overlap = |a: &Frame, b: &Frame| {
            a.x < b.x + b.width
                && b.x < a.x + a.width
                && a.y < b.y + b.height
                && b.y < a.y + a.height
        };
        for (i, a) in drivers.iter().enumerate() {
            if drivers[i + 1..].iter().any(|b| overlap(a, b)) {
                return false;
            }
            for (id, p) in &self.places {
                let inside = a.members.contains(id);
                let hits = p.x < a.x + a.width
                    && a.x < p.x + BLOCK_WIDTH
                    && p.y < a.y + a.height
                    && a.y < p.y + p.height;
                if hits && !inside {
                    return false;
                }
            }
        }
        true
    }

    /// The whole graph's size.
    pub fn size(&self) -> [f32; 2] {
        let right = self
            .places
            .values()
            .map(|p| p.x + BLOCK_WIDTH)
            .chain(self.frames.iter().map(|f| f.x + f.width))
            .fold(0.0, f32::max);
        let low = self
            .places
            .values()
            .map(|p| p.y + p.height)
            .chain(self.frames.iter().map(|f| f.y + f.height))
            .fold(0.0, f32::max);
        [right + 20.0, low + 20.0]
    }
}

/// Links that pass nearer than `link-clearance` to a port's dot they don't end at, and whose
/// dot it is, as laid out (UI-ENGINE-LINK-05).
pub fn links_too_near(graph: &Graph, layout: &Layout) -> Vec<(u32, u32)> {
    too_near(graph, &layout.places, &layout.sags, None)
}
