//! What the user does to links in Engine, and what becomes of it: carrying a new link or an end
//! of the selected one, asking PipeWire, Delete, undoing and doing again, saying what failed
//! (spec/behavior/engine.md «Linking», «Taking links away», «Undo», «Carrying near the edge»;
//! spec/ui/messages.md).

use super::App;
use crate::engine::link::{Ends, Step, own_link, own_port, takers};
use crate::engine::select::Selection;
use crate::pipewire::Command;
use crate::tokens::{EDGE_ZONE, LINK_SNAP};
use std::collections::BTreeSet;

/// The most the graph moves in a frame when a carried link is at the very edge.
const EDGE_SPEED: f32 = 12.0;

/// What is carried: a new link from a port, or an end of the selected link, its other end fixed.
#[derive(Clone, Copy, Debug)]
pub(super) enum Carry {
    New { from: u32 },
    End { link: u32, fixed: u32 },
}

pub(super) struct Carrying {
    pub carry: Carry,
    takers: BTreeSet<u32>,
    /// Where the pointer is, in the scene, and the port the link holds to, if one is near.
    pub at: [f32; 2],
    pub held: Option<u32>,
}

impl Carrying {
    /// The port the carried line starts from.
    pub fn from(&self) -> u32 {
        match self.carry {
            Carry::New { from } => from,
            Carry::End { fixed, .. } => fixed,
        }
    }

    pub fn takers(&self) -> &BTreeSet<u32> {
        &self.takers
    }

    pub fn moving(&self) -> Option<u32> {
        match self.carry {
            Carry::End { link, .. } => Some(link),
            Carry::New { .. } => None,
        }
    }
}

/// What a request to PipeWire was for.
#[derive(Debug)]
pub(super) enum Action {
    Make(Ends),
    /// A move's first half: the new link; the old one goes once it is made.
    MoveMake {
        old: u32,
        to: Ends,
    },
    Unlink,
}

/// What follows from a request's answer for the steps that can be undone.
#[derive(Debug)]
pub(super) enum Then {
    /// The user's own change: a step, once done.
    Record(Step),
    /// Undoing or doing again a step: it is dropped if it can't be done
    /// (BEHAVIOR-ENGINE-UNDO-02).
    Undoing(Step),
    Redoing(Step),
    Nothing,
}

pub(super) struct Pending {
    action: Action,
    then: Then,
}

impl App {
    fn ask(&mut self, command: impl FnOnce(u64) -> Command, action: Action, then: Then) {
        // while the connection is lost, nothing is asked: what is shown may no longer be there
        // (UI-MESSAGES-TEXT-10)
        if self.lost.is_some() {
            return;
        }
        self.next_request += 1;
        let request = self.next_request;
        if !(self.to_pipewire)(command(request)) {
            // the thread that talks to PipeWire is gone: said once, with why if it told
            let why = self
                .lost
                .clone()
                .unwrap_or_else(|| "Patchcord's PipeWire thread ended".into());
            self.lost(why);
            return;
        }
        self.pending.insert(request, Pending { action, then });
    }

    fn make(&mut self, ends: Ends, then: Then) {
        let (output_port, input_port) = (ends.output_port, ends.input_port);
        self.ask(
            |request| Command::Link {
                request,
                output_port,
                input_port,
            },
            Action::Make(ends),
            then,
        );
    }

    fn unlink(&mut self, link: u32, then: Then) {
        self.ask(
            |request| Command::Unlink { request, link },
            Action::Unlink,
            then,
        );
    }

    /// A link moved: the new one asked for first, the old one taken away once it is made, so
    /// the sound never goes to neither (BEHAVIOR-ENGINE-LINK-04).
    fn move_link(&mut self, old: u32, to: Ends, then: Then) {
        let (output_port, input_port) = (to.output_port, to.input_port);
        self.ask(
            |request| Command::Link {
                request,
                output_port,
                input_port,
            },
            Action::MoveMake { old, to },
            then,
        );
    }

    /// PipeWire's answer to a request.
    pub(super) fn done(&mut self, request: u64, result: Result<Option<u32>, String>) {
        let Some(Pending { action, then }) = self.pending.remove(&request) else {
            return;
        };
        match (action, result) {
            (Action::Make(ends), Ok(link)) => {
                if let Some(id) = link {
                    self.made.insert(id, ends);
                }
                self.succeeded(then);
            }
            (Action::MoveMake { old, to }, Ok(link)) => {
                if let Some(id) = link {
                    self.made.insert(id, to);
                    // the moved link stays selected: the new one, once it is in the graph
                    // (BEHAVIOR-ENGINE-LINK-04)
                    if self.selection == Some(Selection::Link(old)) {
                        self.select_when_seen = Some(id);
                    }
                }
                self.unlink(old, Then::Nothing);
                self.succeeded(then);
            }
            (Action::Unlink, Ok(_)) => self.succeeded(then),
            (action, Err(reason)) => {
                let text = match &action {
                    Action::Make(e) => self.make_failed(e, &reason),
                    Action::MoveMake { .. } => {
                        format!("PipeWire didn't move the link: {reason}. The old link stays.")
                    }
                    Action::Unlink => format!("PipeWire didn't take the link away: {reason}."),
                };
                self.messages.error(text);
                match then {
                    Then::Undoing(step) => self.history.drop_undone(&step),
                    Then::Redoing(step) => self.history.drop_redone(&step),
                    _ => {}
                }
            }
        }
        self.redraw();
    }

    fn succeeded(&mut self, then: Then) {
        if let Then::Record(step) = then {
            self.history.record(step);
        }
    }

    /// UI-MESSAGES-TEXT-12, 13: the link a step takes away is gone already.
    fn already_gone(&self, e: &Ends, again: bool) -> String {
        let port = |p: u32| {
            self.graph
                .ports
                .get(&p)
                .map(|p| p.name.clone())
                .unwrap_or_default()
        };
        let link = format!(
            "the link from {} {} to {} {} is already gone",
            e.output_node_name,
            port(e.output_port),
            e.input_node_name,
            port(e.input_port)
        );
        if again {
            format!("Can't redo the change: {link}. The change is taken off the redo list.")
        } else {
            format!("Can't undo the last change: {link}. The change is taken off the undo list.")
        }
    }

    /// UI-MESSAGES-TEXT-03.
    fn make_failed(&self, e: &Ends, reason: &str) -> String {
        let port = |p: u32| {
            self.graph
                .ports
                .get(&p)
                .map(|p| p.name.clone())
                .unwrap_or_default()
        };
        format!(
            "PipeWire didn't make the link from {} {} to {} {}: {reason}.",
            e.output_node_name,
            port(e.output_port),
            e.input_node_name,
            port(e.input_port)
        )
    }

    /// A link Patchcord made that PipeWire then put in error says so, once (BEHAVIOR-ENGINE-LINK-03).
    pub(super) fn watch_made_links(&mut self) {
        let mut settled = Vec::new();
        for (id, ends) in &self.made {
            match self.graph.links.get(id).and_then(|l| l.state.clone()) {
                Some(state) if state == "error" => {
                    let reason = self.graph.links[id].error.clone().unwrap_or_default();
                    let text = self.make_failed(ends, &reason);
                    self.messages.error(text);
                    settled.push(*id);
                }
                Some(state) if state == "active" || state == "paused" => settled.push(*id),
                None => settled.push(*id),
                _ => {}
            }
        }
        for id in settled {
            self.made.remove(&id);
        }
    }

    /// Delete: the selected link taken away; nothing for a node, a port, or a link of
    /// Patchcord's own (BEHAVIOR-ENGINE-UNLINK-01, BEHAVIOR-ENGINE-LINK-05).
    pub(super) fn delete(&mut self) {
        let Some(Selection::Link(link)) = self.selection else {
            return;
        };
        if own_link(&self.graph, link) {
            return;
        }
        let Some(ends) = Ends::of_link(&self.graph, link) else {
            return;
        };
        self.unlink(link, Then::Record(Step::Removed(ends)));
        self.select(None);
    }

    /// Ctrl+Z and Ctrl+Shift+Z (BEHAVIOR-ENGINE-UNDO-01, 02).
    pub(super) fn undo(&mut self, again: bool) {
        // while the connection is lost nothing can be asked: the step stays where it is, to be
        // undone once connected again (UI-MESSAGES-TEXT-10)
        if self.lost.is_some() {
            return;
        }
        let kept = if again {
            self.history.redo()
        } else {
            self.history.undo()
        };
        let Some(kept) = kept else { return };
        // what is asked of PipeWire: the step itself, or what undoes it
        let step = if again { kept.clone() } else { kept.reversed() };
        let then = if again {
            Then::Redoing(kept)
        } else {
            Then::Undoing(kept)
        };
        // UI-MESSAGES-TEXT-01, 02
        let gone = |name: &str| {
            if again {
                format!(
                    "Can't redo the change: {name} is no longer in PipeWire. The change is \
                     taken off the redo list."
                )
            } else {
                format!(
                    "Can't undo the last change: {name} is no longer in PipeWire. The change \
                     is taken off the undo list."
                )
            }
        };
        match step {
            Step::Made(ends) => match ends.gone_in(&self.graph) {
                Some(name) => self.cannot(gone(&name), then),
                None => self.make(ends, then),
            },
            Step::Removed(ends) => match (ends.link_in(&self.graph), ends.gone_in(&self.graph)) {
                (Some(link), _) => self.unlink(link, then),
                (None, Some(name)) => self.cannot(gone(&name), then),
                // taken away by another program already (UI-MESSAGES-TEXT-12, 13)
                (None, None) => {
                    let text = self.already_gone(&ends, again);
                    self.cannot(text, then)
                }
            },
            Step::Moved { from, to } => {
                match (from.link_in(&self.graph), to.gone_in(&self.graph)) {
                    (_, Some(name)) => self.cannot(gone(&name), then),
                    (Some(old), None) => self.move_link(old, to, then),
                    (None, None) => self.make(to, then),
                }
            }
        }
    }

    /// A step that can't be done any more: said, and dropped (BEHAVIOR-ENGINE-UNDO-02).
    fn cannot(&mut self, text: String, then: Then) {
        self.messages.error(text);
        match then {
            Then::Undoing(step) => self.history.drop_undone(&step),
            Then::Redoing(step) => self.history.drop_redone(&step),
            _ => {}
        }
        self.redraw();
    }

    /// A press on a port, moved: a new link carried from it, or an end of the selected link
    /// (BEHAVIOR-ENGINE-LINK-01, 04). Patchcord's own ports and links don't start one.
    pub(super) fn start_carry(&mut self, port: u32) {
        if own_port(&self.graph, port) {
            return;
        }
        let carry = match self.selection {
            Some(Selection::Link(link)) if !own_link(&self.graph, link) => {
                match self.graph.links.get(&link) {
                    Some(l) if l.output_port == port => Carry::End {
                        link,
                        fixed: l.input_port,
                    },
                    Some(l) if l.input_port == port => Carry::End {
                        link,
                        fixed: l.output_port,
                    },
                    _ => Carry::New { from: port },
                }
            }
            _ => Carry::New { from: port },
        };
        let from = match carry {
            Carry::New { from } => from,
            Carry::End { fixed, .. } => fixed,
        };
        let at = self.view.to_scene(self.cursor);
        self.carrying = Some(Carrying {
            carry,
            takers: takers(&self.graph, from),
            at,
            held: None,
        });
        self.refocus();
    }

    /// The pointer moved while carrying: the link holds to a port that can take it within
    /// `link-snap` (BEHAVIOR-ENGINE-LINK-03).
    pub(super) fn carry_to(&mut self) {
        let at = self.view.to_scene(self.cursor);
        let Some(layout) = &self.layout else { return };
        let Some(c) = &mut self.carrying else { return };
        c.at = at;
        c.held = c
            .takers
            .iter()
            .filter_map(|p| {
                crate::engine::geometry::port_dot(&self.graph, layout, *p)
                    .map(|d| (*p, (d[0] - at[0]).hypot(d[1] - at[1])))
            })
            .filter(|(_, d)| *d <= LINK_SNAP)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(p, _)| p);
        self.refocus();
    }

    /// Let go: on a port it holds to, the link asked for or moved; anywhere else, nothing
    /// (BEHAVIOR-ENGINE-LINK-03, 04).
    pub(super) fn let_go(&mut self) {
        let Some(c) = self.carrying.take() else {
            return;
        };
        if let Some(to) = c.held
            && let Some(ends) = Ends::between(&self.graph, c.from(), to)
        {
            match c.carry {
                Carry::New { .. } => self.make(ends.clone(), Then::Record(Step::Made(ends))),
                Carry::End { link, .. } => {
                    if let Some(old) = Ends::of_link(&self.graph, link) {
                        let step = Step::Moved {
                            from: old.clone(),
                            to: ends.clone(),
                        };
                        self.move_link(link, ends, Then::Record(step));
                    }
                }
            }
        }
        self.refocus();
    }

    /// Esc while carrying: nothing made or moved.
    pub(super) fn drop_carry(&mut self) {
        if self.carrying.take().is_some() {
            self.refocus();
        }
    }

    /// While carrying within `edge-zone` of the window's edge, the graph moves that way, faster
    /// the nearer (BEHAVIOR-ENGINE-EDGE-01). True when it moved.
    pub(super) fn edge_scroll(&mut self) -> bool {
        if self.carrying.is_none() {
            return false;
        }
        let window = self.graph_size();
        let push = |at: f32, size: f32| {
            if at < EDGE_ZONE {
                EDGE_SPEED * (EDGE_ZONE - at.max(0.0)) / EDGE_ZONE
            } else if at > size - EDGE_ZONE {
                -EDGE_SPEED * (at.min(size) - (size - EDGE_ZONE)) / EDGE_ZONE
            } else {
                0.0
            }
        };
        let by = [
            push(self.cursor[0], window[0]),
            push(self.cursor[1], window[1]),
        ];
        if by == [0.0, 0.0] {
            return false;
        }
        self.view.move_by(by);
        self.carry_to();
        true
    }
}
