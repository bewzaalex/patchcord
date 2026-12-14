//! What the user does to links: which ports can take a carried link, which links are Patchcord's
//! own, and the steps that can be undone (spec/behavior/engine.md, «Linking», «Taking links
//! away», «Undo»).

use crate::model::{Direction, Graph, Origin};
use std::collections::{BTreeSet, VecDeque};

/// Is this node Patchcord's own?
fn own(graph: &Graph, node: u32) -> bool {
    graph
        .nodes
        .get(&node)
        .is_some_and(|n| n.origin == Origin::Patchcord)
}

/// A port of Patchcord's own node: it starts no link and takes none (BEHAVIOR-ENGINE-LINK-01, 02).
pub fn own_port(graph: &Graph, port: u32) -> bool {
    graph.ports.get(&port).is_some_and(|p| own(graph, p.node))
}

/// A link to or from a node of Patchcord's own: Patchcord runs it, so it isn't made, moved or
/// taken away by hand (BEHAVIOR-ENGINE-LINK-05).
pub fn own_link(graph: &Graph, link: u32) -> bool {
    graph
        .links
        .get(&link)
        .is_some_and(|l| own(graph, l.output_node) || own(graph, l.input_node))
}

/// The ports that can take a link carried from `from`: going the other way, carrying the same
/// media type, not linked to `from` already, not Patchcord's own (BEHAVIOR-ENGINE-LINK-02).
pub fn takers(graph: &Graph, from: u32) -> BTreeSet<u32> {
    let Some(f) = graph.ports.get(&from) else {
        return BTreeSet::new();
    };
    let linked: BTreeSet<u32> = graph
        .links
        .values()
        .filter_map(|l| {
            if l.output_port == from {
                Some(l.input_port)
            } else if l.input_port == from {
                Some(l.output_port)
            } else {
                None
            }
        })
        .collect();
    graph
        .ports
        .values()
        .filter(|p| {
            p.direction != f.direction
                && p.media == f.media
                && !linked.contains(&p.id)
                && !own(graph, p.node)
        })
        .map(|p| p.id)
        .collect()
}

/// A link by its two ends, as PipeWire is asked for it; with the names its nodes had, to say
/// which is gone when a step can't be done (UI-MESSAGES-TEXT-01, 02).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ends {
    pub output_port: u32,
    pub input_port: u32,
    /// The ports' `object.serial`s: a port whose id is another's by now is gone
    /// (BEHAVIOR-ENGINE-UNDO-02); without one, the id alone.
    pub output_serial: Option<u64>,
    pub input_serial: Option<u64>,
    pub output_node_name: String,
    pub input_node_name: String,
    /// The ports' names, kept to name a port once it is gone (UI-MESSAGES-TEXT-01, 02).
    pub output_port_name: String,
    pub input_port_name: String,
}

impl Ends {
    /// The ends of a link from `a` to `b`, whichever of them is the output.
    pub fn between(graph: &Graph, a: u32, b: u32) -> Option<Ends> {
        let (pa, pb) = (graph.ports.get(&a)?, graph.ports.get(&b)?);
        let (out, inp) = if pa.direction == Direction::Output {
            (pa, pb)
        } else {
            (pb, pa)
        };
        let name = |node: u32| graph.node_name(node);
        Some(Ends {
            output_port: out.id,
            input_port: inp.id,
            output_serial: out.serial,
            input_serial: inp.serial,
            output_node_name: name(out.node),
            input_node_name: name(inp.node),
            output_port_name: out.name.clone(),
            input_port_name: inp.name.clone(),
        })
    }

    pub fn of_link(graph: &Graph, link: u32) -> Option<Ends> {
        let l = graph.links.get(&link)?;
        Ends::between(graph, l.output_port, l.input_port)
    }

    /// The link between these ends now, if there is one: none while a port of them is gone,
    /// so a link between others' ports that took their ids is never taken (P-5).
    pub fn link_in(&self, graph: &Graph) -> Option<u32> {
        if self.gone_in(graph).is_some() {
            return None;
        }
        graph
            .links
            .values()
            .find(|l| l.output_port == self.output_port && l.input_port == self.input_port)
            .map(|l| l.id)
    }

    /// A port at these ends that is gone, if one is, named with its node: «WH-1000XM4
    /// playback_FL» (UI-MESSAGES-TEXT-01, 02).
    /// A port is gone where no port has its id now, or the one that has is another, of
    /// another `object.serial` (BEHAVIOR-ENGINE-UNDO-02).
    pub fn gone_in(&self, graph: &Graph) -> Option<String> {
        let gone = |id: u32, serial: Option<u64>| match graph.ports.get(&id) {
            None => true,
            Some(p) => serial.is_some_and(|s| p.serial != Some(s)),
        };
        if gone(self.output_port, self.output_serial) {
            Some(format!(
                "{} {}",
                self.output_node_name, self.output_port_name
            ))
        } else if gone(self.input_port, self.input_serial) {
            Some(format!("{} {}", self.input_node_name, self.input_port_name))
        } else {
            None
        }
    }
}

/// A change the user made to links (BEHAVIOR-ENGINE-UNDO-01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Made(Ends),
    Removed(Ends),
    /// One step, though it is two to PipeWire.
    Moved {
        from: Ends,
        to: Ends,
    },
}

impl Step {
    /// The step that undoes this one.
    pub fn reversed(&self) -> Step {
        match self {
            Step::Made(e) => Step::Removed(e.clone()),
            Step::Removed(e) => Step::Made(e.clone()),
            Step::Moved { from, to } => Step::Moved {
                from: to.clone(),
                to: from.clone(),
            },
        }
    }
}

/// The steps that can be undone and done again, while Patchcord runs; none at its start (P-4).
#[derive(Debug)]
pub struct History {
    done: VecDeque<Step>,
    undone: Vec<Step>,
    limit: usize,
}

impl Default for History {
    fn default() -> History {
        History::new(crate::tokens::UNDO_STEPS)
    }
}

impl History {
    /// No steps yet; at most `limit` kept (`undo.steps`).
    pub fn new(limit: usize) -> History {
        History {
            done: VecDeque::new(),
            undone: Vec::new(),
            limit,
        }
    }

    /// A new change: the way forward is dropped (BEHAVIOR-ENGINE-UNDO-03); the oldest goes when
    /// there are more than `undo.steps`.
    pub fn record(&mut self, step: Step) {
        self.undone.clear();
        self.done.push_back(step);
        while self.done.len() > self.limit {
            self.done.pop_front();
        }
    }

    /// No steps any more: PipeWire's objects are new ones, connected again
    /// (BEHAVIOR-ENGINE-UNDO-01).
    pub fn clear(&mut self) {
        self.done.clear();
        self.undone.clear();
    }

    /// The step undo would undo, if any, left where it is (UI-ENGINE-TOOLBAR-03).
    pub fn next_undo(&self) -> Option<&Step> {
        self.done.back()
    }

    /// The step redo would do again, if any, left where it is.
    pub fn next_redo(&self) -> Option<&Step> {
        self.undone.last()
    }

    /// The step to undo, moved to the way forward.
    pub fn undo(&mut self) -> Option<Step> {
        let step = self.done.pop_back()?;
        self.undone.push(step.clone());
        Some(step)
    }

    /// The step to do again, moved back.
    pub fn redo(&mut self) -> Option<Step> {
        let step = self.undone.pop()?;
        self.done.push_back(step.clone());
        Some(step)
    }

    /// A step undone that couldn't be: it is dropped (BEHAVIOR-ENGINE-UNDO-02). It is found by
    /// itself, not as the last: another may have been undone while PipeWire answered.
    pub fn drop_undone(&mut self, step: &Step) {
        if let Some(i) = self.undone.iter().rposition(|s| s == step) {
            self.undone.remove(i);
        }
    }

    /// A step done again that couldn't be: it is dropped, found by itself.
    pub fn drop_redone(&mut self, step: &Step) {
        if let Some(i) = self.done.iter().rposition(|s| s == step) {
            self.done.remove(i);
        }
    }
}
