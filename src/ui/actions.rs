//! What the user does to links in Engine, and what becomes of it: carrying a new link or an end
//! of the selected one, asking PipeWire, Delete, undoing and doing again, saying what failed
//! (spec/behavior/engine.md «Linking», «Taking links away», «Undo», «Carrying near the edge»;
//! spec/ui/messages.md).

use super::App;
use super::devices::Ask;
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

impl Carry {
    /// The port the carried line starts from: the new link's, or the moved link's fixed end.
    fn from(self) -> u32 {
        match self {
            Carry::New { from } => from,
            Carry::End { fixed, .. } => fixed,
        }
    }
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
        self.carry.from()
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

/// A link's ends in words: «Firefox output_FL to Speakers playback_FL».
fn link_words(e: &Ends) -> String {
    format!(
        "{} {} to {} {}",
        e.output_node_name, e.output_port_name, e.input_node_name, e.input_port_name
    )
}

/// What Patchcord says when a device, read back, hasn't what Devices asked: what it has, not a
/// refusal (UI-MESSAGES-TEXT-18, 19).
fn device_has(ask: &Ask, now: &str) -> String {
    match ask {
        Ask::Profile {
            device_name,
            profile,
            ..
        } => format!("{device_name} has the profile {now}, not {profile} as asked."),
        Ask::Route { node, route, .. } => {
            format!("{node} has the route {now}, not {route} as asked.")
        }
        // a default is no device's param: never read back
        Ask::Default { node, sink, .. } => {
            let way = if *sink { "output" } else { "input" };
            format!("PipeWire didn't make {node} the default {way}.")
        }
    }
}

/// What Patchcord says when PipeWire refuses what Devices asked (UI-MESSAGES-TEXT-15..17).
fn device_refused(ask: &Ask, reason: &str) -> String {
    match ask {
        Ask::Profile {
            device_name,
            profile,
            ..
        } => {
            format!("PipeWire didn't give {device_name} the profile {profile}: {reason}.")
        }
        Ask::Route { node, route, .. } => {
            format!("PipeWire didn't give {node} the route {route}: {reason}.")
        }
        Ask::Default { node, sink, .. } => {
            let way = if *sink { "output" } else { "input" };
            format!("PipeWire didn't make {node} the default {way}: {reason}.")
        }
    }
}

/// How PipeWire settled a link Patchcord made.
#[derive(Clone, Copy, PartialEq)]
enum Settled {
    Works,
    Failed,
    Gone,
}

/// A link as the user saw it: its id, and its `object.serial` where the graph gave one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SeenLink {
    id: u32,
    serial: Option<u64>,
}

/// What a request to PipeWire was asked for (not `keys::Action`, what a key does).
#[derive(Debug)]
pub(super) enum Asked {
    Make(Ends),
    /// A move's first half: the new link; the old one goes once it is made.
    MoveMake {
        old: SeenLink,
        to: Ends,
    },
    Unlink,
    /// A profile, a port or a default, asked from Devices (BEHAVIOR-ENGINE-DEVICES-02..04).
    Device(super::devices::Ask),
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
    asked: Asked,
    then: Then,
}

/// A link Patchcord made, a step already, watched until PipeWire settles it: `active` or
/// `paused`, or `error`, which is said (BEHAVIOR-ENGINE-LINK-03, 04).
pub(super) struct Made {
    ends: Ends,
    /// Whether the graph has listed it yet: until it has, it is waited for, not gone.
    seen: bool,
}

impl App {
    fn ask(&mut self, command: impl FnOnce(u64) -> Command, asked: Asked, then: Then) {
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
                .unwrap_or_else(|| "Patchcord's PipeWire thread stopped".into());
            self.lost(why);
            return;
        }
        self.pending.insert(request, Pending { asked, then });
    }

    fn make(&mut self, ends: Ends, then: Then) {
        self.ask(link_command(&ends), Asked::Make(ends), then);
    }

    /// A profile, a port or a default asked of PipeWire, for WirePlumber to keep
    /// (BEHAVIOR-ENGINE-DEVICES-02..04).
    pub(super) fn ask_device(&mut self, ask: Ask) {
        let command = ask.clone();
        self.ask(
            move |request| match command {
                Ask::Profile { device, index, .. } => Command::Profile {
                    request,
                    device,
                    index,
                },
                Ask::Route {
                    device,
                    index,
                    place,
                    ..
                } => Command::Route {
                    request,
                    device,
                    index,
                    place,
                },
                Ask::Default {
                    sink, node_name, ..
                } => Command::Default {
                    request,
                    sink,
                    node_name,
                },
            },
            Asked::Device(ask),
            Then::Nothing,
        );
    }

    /// A link taken away, as it is seen now.
    fn unlink(&mut self, link: u32, then: Then) {
        let seen = self.seen_link(link);
        self.unlink_seen(seen, then);
    }

    /// A link taken away, the one seen: where its id is another's by now, nothing (P-5).
    fn unlink_seen(&mut self, SeenLink { id, serial }: SeenLink, then: Then) {
        self.ask(
            |request| Command::Unlink {
                request,
                link: id,
                serial,
            },
            Asked::Unlink,
            then,
        );
    }

    /// A link as it is seen now: its id, and its `object.serial`, which PipeWire never gives
    /// again as it does an id.
    fn seen_link(&self, id: u32) -> SeenLink {
        let serial = self
            .objects
            .get(id)
            .and_then(|o| o.prop("object.serial")?.parse().ok());
        SeenLink { id, serial }
    }

    /// A link moved: the new one asked for first, the old one taken away once it is made, so
    /// the sound never goes to neither (BEHAVIOR-ENGINE-LINK-04). The old one is the one seen
    /// as the move begins: if it goes meanwhile, and its id is given to another, that other
    /// stays.
    fn move_link(&mut self, old: u32, to: Ends, then: Then) {
        let old = self.seen_link(old);
        self.ask(link_command(&to), Asked::MoveMake { old, to }, then);
    }

    /// A device's param read back not as asked: what it has said (BEHAVIOR-ENGINE-DEVICES-02,
    /// 03).
    pub(super) fn has(&mut self, request: u64, now: &str) {
        let Some(Pending { asked, then }) = self.pending.remove(&request) else {
            return;
        };
        if let Asked::Device(ask) = &asked {
            self.messages.error(device_has(ask, now));
        }
        self.drop_failed_step(then);
        self.redraw();
    }

    /// PipeWire's answer to a request.
    pub(super) fn done(&mut self, request: u64, result: Result<Option<u32>, String>) {
        let Some(Pending { asked, then }) = self.pending.remove(&request) else {
            return;
        };
        match (asked, result) {
            // made: a step at once, whatever its state, so a paused program's link is undone
            // as any other; watched, its error said if it comes (BEHAVIOR-ENGINE-LINK-03, UNDO-01)
            (Asked::Make(ends), Ok(Some(id))) => {
                self.succeeded(then);
                let made = Made { ends, seen: false };
                self.made.insert(id, made);
            }
            (Asked::Make(_), Ok(None)) => self.succeeded(then),
            // the new link made: the old one goes at once, whatever the new one's state, so a
            // move never waits for sound to flow; the new one watched as any made, its error
            // said if it comes (BEHAVIOR-ENGINE-LINK-04)
            (Asked::MoveMake { old, to }, Ok(Some(id))) => {
                // the moved link stays selected: the new one, once it is in the graph
                if self.selection == Some(Selection::Link(old.id)) {
                    self.select_when_seen = Some(id);
                }
                self.unlink_seen(old, Then::Nothing);
                self.succeeded(then);
                let made = Made {
                    ends: to,
                    seen: false,
                };
                self.made.insert(id, made);
            }
            (Asked::MoveMake { old, .. }, Ok(None)) => {
                self.unlink_seen(old, Then::Nothing);
                self.succeeded(then);
            }
            (Asked::Unlink, Ok(_)) => self.succeeded(then),
            // taken: what changed shows as PipeWire reports it; never a step to undo
            // (BEHAVIOR-ENGINE-DEVICES-05)
            (Asked::Device(_), Ok(_)) => {}
            (asked, Err(reason)) => {
                let text = match &asked {
                    Asked::Make(e) => self.make_failed(e, &reason),
                    Asked::MoveMake { .. } => move_failed(&reason),
                    Asked::Unlink => format!("PipeWire didn't take the link away: {reason}."),
                    Asked::Device(ask) => device_refused(ask, &reason),
                };
                self.messages.error(text);
                self.drop_failed_step(then);
            }
        }
        self.redraw();
    }

    /// A step undone or done again that couldn't be: it is dropped (BEHAVIOR-ENGINE-UNDO-02);
    /// the user's own change that didn't come about is no step at all.
    fn drop_failed_step(&mut self, then: Then) {
        match then {
            Then::Undoing(step) => self.history.drop_undone(&step),
            Then::Redoing(step) => self.history.drop_redone(&step),
            _ => {}
        }
    }

    fn succeeded(&mut self, then: Then) {
        if let Then::Record(step) = then {
            self.history.record(step);
        }
    }

    /// UI-MESSAGES-TEXT-03.
    fn make_failed(&self, e: &Ends, reason: &str) -> String {
        format!(
            "PipeWire didn't make the link from {}: {reason}.",
            link_words(e)
        )
    }

    /// Links Patchcord made, as PipeWire settles them (BEHAVIOR-ENGINE-LINK-03, 04): one that
    /// works ends a move, the old link taken away; one PipeWire puts in error says so, once, and
    /// stays, drawn in error, a move's too: Ctrl+Z moves it back.
    pub(super) fn watch_made_links(&mut self) {
        for (id, how) in self.settled_links() {
            if let Some(made) = self.made.remove(&id) {
                self.link_settled(id, made, how);
            }
        }
    }

    /// The links made that PipeWire has settled since the last look: working, in error, or
    /// gone once listed.
    fn settled_links(&mut self) -> Vec<(u32, Settled)> {
        let mut settled = Vec::new();
        for (id, made) in &mut self.made {
            let link = self.graph.links.get(id);
            made.seen |= link.is_some();
            match link.and_then(|l| l.state.as_deref()) {
                Some("error") => settled.push((*id, Settled::Failed)),
                Some("active" | "paused") => settled.push((*id, Settled::Works)),
                _ if made.seen && link.is_none() => settled.push((*id, Settled::Gone)),
                _ => {}
            }
        }
        settled
    }

    /// What follows from how a link made was settled.
    fn link_settled(&mut self, id: u32, made: Made, how: Settled) {
        let reason = || self.graph.links[&id].error.clone().unwrap_or_default();
        match how {
            Settled::Works => {}
            Settled::Failed => self.messages.error(made_in_error(&made.ends, &reason())),
            Settled::Gone => {
                if self.select_when_seen == Some(id) {
                    self.select_when_seen = None;
                }
            }
        }
    }

    /// Delete: the selected link taken away; nothing for a node, a port, or a link of
    /// Patchcord's own (BEHAVIOR-ENGINE-UNLINK-01, BEHAVIOR-ENGINE-LINK-05).
    pub(super) fn delete(&mut self) {
        // while the connection is lost nothing can be asked: the selection stays as it was
        // (UI-MESSAGES-TEXT-10)
        if self.lost.is_some() {
            return;
        }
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

    /// Ctrl+Z (BEHAVIOR-ENGINE-UNDO-01, 02).
    pub(super) fn undo(&mut self) {
        self.go(Way::Back);
    }

    /// Ctrl+Shift+Z (BEHAVIOR-ENGINE-UNDO-01, 02).
    pub(super) fn redo(&mut self) {
        self.go(Way::Again);
    }

    /// The next step undone or done again, as PipeWire still lets it be.
    fn go(&mut self, way: Way) {
        // while the connection is lost nothing can be asked: the step stays where it is, to be
        // undone once connected again (INTEGRATION-PIPEWIRE-LOST-02)
        if self.lost.is_some() {
            return;
        }
        let kept = match way {
            Way::Back => self.history.undo(),
            Way::Again => self.history.redo(),
        };
        let Some(kept) = kept else { return };
        // what is asked of PipeWire: what undoes the step, or the step itself
        let (step, then) = match way {
            Way::Back => (kept.reversed(), Then::Undoing(kept)),
            Way::Again => (kept.clone(), Then::Redoing(kept)),
        };
        // UI-MESSAGES-TEXT-01, 02
        let gone = |name: &str| way.cannot(&format!("{name} is no longer in PipeWire"));
        match step {
            Step::Made(ends) => match ends.gone_in(&self.graph) {
                Some(name) => self.cannot(gone(&name), then),
                None => self.make(ends, then),
            },
            Step::Removed(ends) => match (ends.link_in(&self.graph), ends.gone_in(&self.graph)) {
                (Some(link), _) => self.unlink(link, then),
                (None, Some(name)) => self.cannot(gone(&name), then),
                // taken away by another program already (UI-MESSAGES-TEXT-12, 13)
                (None, None) => self.cannot(way.already_gone(&ends), then),
            },
            Step::Moved { from, to } => {
                match (from.link_in(&self.graph), to.gone_in(&self.graph)) {
                    (_, Some(name)) => self.cannot(gone(&name), then),
                    (Some(old), None) => self.move_link(old, to, then),
                    // the link it moves away from is gone: with a port of it, as a device
                    // unplugged (UI-MESSAGES-TEXT-01, 02), or taken away by another program
                    // (UI-MESSAGES-TEXT-12, 13)
                    (None, None) => match from.gone_in(&self.graph) {
                        Some(name) => self.cannot(gone(&name), then),
                        None => self.cannot(way.already_gone(&from), then),
                    },
                }
            }
        }
    }

    /// A step that can't be done any more: said, and dropped (BEHAVIOR-ENGINE-UNDO-02).
    fn cannot(&mut self, text: String, then: Then) {
        self.messages.error(text);
        self.drop_failed_step(then);
        self.redraw();
    }

    /// A press on a port, moved: a new link carried from it, or an end of the selected link
    /// (BEHAVIOR-ENGINE-LINK-01, 04). Patchcord's own ports and links don't start one.
    pub(super) fn start_carry(&mut self, port: u32) {
        // nothing carried while the connection is lost: it could make nothing
        // (INTEGRATION-PIPEWIRE-LOST-02); nor from a port of Patchcord's own
        if self.lost.is_some() || own_port(&self.graph, port) {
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
        let at = self.view.to_scene(self.pointer_at);
        self.carrying = Some(Carrying {
            carry,
            takers: takers(&self.graph, carry.from()),
            at,
            held: None,
        });
        self.refocus();
    }

    /// The pointer moved while carrying: the link holds to a port that can take it within
    /// `link-snap`, the pointer and the port's dot both in the graph's room, never to one
    /// hidden under the toolbar or a panel (BEHAVIOR-ENGINE-LINK-03).
    pub(super) fn carry_to(&mut self) {
        let at = self.view.to_scene(self.pointer_at);
        // in the graph's room, and not under Devices' card or a list of it (P-1: never held to
        // what isn't shown; BEHAVIOR-ENGINE-LINK-03)
        let devices = &self.devices;
        let pointer_on_graph =
            self.on_graph(self.pointer_at) && !self.over_devices(self.pointer_at);
        let (room, view, zoom) = (self.graph_room(), self.view, self.zoom);
        let seen = |dot: [f32; 2]| {
            let at = view.to_window(dot);
            super::in_room(at, room) && !devices.over([at[0] / zoom, at[1] / zoom])
        };
        let Some(layout) = &self.layout else { return };
        let Some(c) = &mut self.carrying else { return };
        c.at = at;
        c.held = c
            .takers
            .iter()
            .filter(|_| pointer_on_graph)
            .filter_map(|p| {
                crate::engine::geometry::port_dot(&self.graph, layout, *p)
                    .filter(|d| seen(*d))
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

    /// The graph changed while a link is carried: the ports that can take it found again, and
    /// the one it holds to; dropped when its port, or the link whose end it is, is gone
    /// (BEHAVIOR-ENGINE-LINK-02, 04).
    pub(super) fn carry_through_change(&mut self) {
        let Some(c) = &self.carrying else { return };
        let gone = !self.graph.ports.contains_key(&c.from())
            || c.moving()
                .is_some_and(|l| !self.graph.links.contains_key(&l));
        if gone {
            self.carrying = None;
            return;
        }
        let from = c.from();
        if let Some(c) = &mut self.carrying {
            c.takers = takers(&self.graph, from);
        }
        self.carry_to();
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
        let [x, y, w, h] = self.graph_room();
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
            push(self.pointer_at[0] - x, w),
            push(self.pointer_at[1] - y, h),
        ];
        if by == [0.0, 0.0] {
            return false;
        }
        self.view.move_by(by);
        self.carry_to();
        true
    }
}

/// A link PipeWire made, then put in error: UI-MESSAGES-TEXT-14.
fn made_in_error(e: &Ends, reason: &str) -> String {
    format!(
        "PipeWire made the link from {}, but put it in error: {reason}. It stays, drawn in \
         error, until you take it away.",
        link_words(e)
    )
}

/// Which way through the steps: undone, or done again (BEHAVIOR-ENGINE-UNDO-01).
#[derive(Clone, Copy)]
enum Way {
    Back,
    Again,
}

impl Way {
    /// A step that can't be taken this way, and why: UI-MESSAGES-TEXT-01, 02, 12, 13.
    fn cannot(self, why: &str) -> String {
        match self {
            Way::Back => {
                format!("Can't undo the last change: {why}. The change is taken off the undo list.")
            }
            Way::Again => {
                format!("Can't redo the change: {why}. The change is taken off the redo list.")
            }
        }
    }

    /// The link a step takes away is gone already: UI-MESSAGES-TEXT-12, 13.
    fn already_gone(self, e: &Ends) -> String {
        self.cannot(&format!("the link from {} is already gone", link_words(e)))
    }
}

/// A link asked of PipeWire between two ends.
fn link_command(ends: &Ends) -> impl FnOnce(u64) -> Command + use<> {
    let (output_port, input_port) = (ends.output_port, ends.input_port);
    let (output_serial, input_serial) = (ends.output_serial, ends.input_serial);
    move |request| Command::Link {
        request,
        output_port,
        input_port,
        output_serial,
        input_serial,
    }
}

/// A move PipeWire didn't make: UI-MESSAGES-TEXT-04.
fn move_failed(reason: &str) -> String {
    format!("PipeWire didn't move the link: {reason}. The old link stays.")
}
