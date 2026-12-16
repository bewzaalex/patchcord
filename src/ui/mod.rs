//! The window: PipeWire's changes in, the user's mouse and keys, frames out.

mod actions;
pub mod devices;
pub mod find;
pub mod inspector;
pub mod keys;
pub mod messages;
pub mod sheet;
pub mod toolbar;
pub mod under_the_hood;

use crate::config::{self, Paths, Settings, State};
use crate::engine::geometry::BLOCK_WIDTH;
use crate::engine::hit::{arrow_at, hit};
use crate::engine::layout::Layout;
use crate::engine::link::History;
use crate::engine::select::{self, Focus, Selection};
use crate::engine::view::View;
use crate::model::{Graph, Objects};
use crate::pipewire::events::Event;
use crate::pipewire::{self, Command, Update};
use crate::render::Renderer;
use crate::render::picture::{Face, Look, Owner, Picture, Rect, arrow_tip};
use crate::tokens::{
    AREA_LINE, DRAG_FROM, EVENTS_KEPT, SMALL_HEIGHT, SMALL_WIDTH, TEXT, TIP_GROUND, TIP_OFFSET,
    TOOLBAR_HEIGHT, ZOOM_MAX, ZOOM_MIN, ZOOM_STEP,
};
use actions::{Carrying, Pending};
use find::Find;
use inspector::Inspector;
use keys::Action;
use messages::Messages;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};
use toolbar::Toolbar;
use under_the_hood::UnderTheHood;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, ModifiersState, NamedKey, PhysicalKey};
use winit::platform::wayland::WindowAttributesExtWayland;
use winit::window::{CursorIcon, Window, WindowId};

/// The application's id (INTEGRATION-DESKTOP-ENTRY-01).
pub const APP_ID: &str = "io.github.bewzaalex.Patchcord";

/// A tooltip: its text's size, from one line to the next, its first baseline from its top, the
/// room its lines leave above and below together, beside them, and its corners.
const TIP_SIZE: f32 = 11.0;
const TIP_LINE: f32 = 14.0;
const TIP_BASELINE: f32 = 15.0;
const TIP_ABOVE_BELOW: f32 = 8.0;
const TIP_PAD: f32 = 10.0;
const TIP_RADIUS: f32 = 4.0;

/// The PipeWire thread has something.
#[derive(Debug)]
struct PipeWireChanged;

struct Surface {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
}

/// Which panels are on: the inspector, Under the hood, Devices.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Panels([bool; 3]);

impl Panels {
    const INSPECTOR: usize = 0;
    const UNDER_THE_HOOD: usize = 1;
    const DEVICES: usize = 2;
}

/// A small window's panels: those on when it became small, and whether one was pressed since
/// (BEHAVIOR-ENGINE-PANELS-01).
#[derive(Clone, Copy, Debug)]
struct Small {
    kept: Panels,
    pressed: bool,
}

/// Patchcord's window and what it shows, apart from the window itself: what PipeWire sent,
/// the user's mouse and keys, what is asked of PipeWire. The window's events come in through
/// its methods, so the tests drive it as the user would (spec/behavior/engine.md).
pub struct App {
    updates: Receiver<Update>,
    objects: Objects,
    graph: Graph,
    layout: Option<Layout>,
    view: View,
    /// Laid out afresh and fit, the first time the graph is read whole (BEHAVIOR-ENGINE-NAV-04).
    fitted: bool,
    /// PipeWire's graph read whole once, not only its first objects.
    read_whole: bool,
    /// The client PipeWire gave Patchcord's own connection, once told (MODEL-GRAPH-ORIGIN-01).
    own_client: Option<u32>,
    /// Objects come again while the connection is lost: PipeWire is read anew, its ids given
    /// out again (INTEGRATION-PIPEWIRE-LOST-01).
    read_again: bool,
    changed: bool,
    surface: Option<Surface>,
    /// Where the pointer is in the window.
    pointer_at: [f32; 2],
    /// Whether the pointer is in the window: once it leaves, `pointer_at` is where it was last.
    pointer_in: bool,
    press: Option<[f32; 2]>,
    dragging: bool,
    modifiers: ModifiersState,
    selection: Option<Selection>,
    find: Option<Find>,
    /// The toolbar as last drawn (UI-ENGINE-TOOLBAR-01).
    toolbar: Toolbar,
    /// The least width the window was last given, from the toolbar at its narrowest.
    least_width_given: f32,
    /// The whole of a cut name under the pointer.
    tip: Option<String>,
    /// What the press was on, to tell a link carried from the graph moved.
    press_on: Option<Selection>,
    carrying: Option<Carrying>,
    /// Sends a command to PipeWire's thread; false when it is gone.
    to_pipewire: Box<dyn Fn(Command) -> bool>,
    /// The window's size in logical pixels, and how many of the screen's a logical pixel is.
    window_size: [f32; 2],
    /// While the window is small: the panels that were on, and whether one was turned on or
    /// off since (BEHAVIOR-ENGINE-PANELS-01).
    small: Option<Small>,
    scale: f32,
    /// Something changed what is seen: a frame is to be drawn (UI-ENGINE-SHOWN-07).
    wants_frame: bool,
    next_request: u64,
    pending: HashMap<u64, Pending>,
    /// Links Patchcord made, watched until they settle, to say if PipeWire puts one in error.
    made: HashMap<u32, actions::Made>,
    history: History,
    messages: Messages,
    /// A link to select as soon as it is in the graph: the new one of a move.
    select_when_seen: Option<u32>,
    /// Where the settings and the state are; none without a home.
    paths: Option<Paths>,
    /// What is kept of Patchcord between runs, written when it quits.
    state: State,
    inspector: Inspector,
    under_the_hood: UnderTheHood,
    devices: devices::Devices,
    /// `render.shadows`: whether the panels and Devices' lists cast a shadow (UI-ENGINE-LINE-02).
    shadows: bool,
    /// `render.scene_light`: whether the graph's room is lit (UI-ENGINE-LIGHT-01).
    scene_light: bool,
    /// What PipeWire reported, the last `events-kept` of it (UI-ENGINE-UTH-05).
    events: VecDeque<Event>,
    /// How many events have gone, the oldest past `events-kept`.
    events_gone: u64,
    /// The profiler's latest cycle of each driver (UI-ENGINE-UTH-04), and whether it is
    /// listened to.
    profile: under_the_hood::Profile,
    profiler_on: bool,
    /// The pointer shown now.
    pointer_shape: CursorIcon,
    /// Why PipeWire's connection was lost, once it is.
    lost: Option<String>,
    /// `text.hinting` (INTEGRATION-DESKTOP-FONTS-02).
    text_hinting: bool,
    /// `render.smoothing` (INTEGRATION-DESKTOP-RENDER-02).
    render_smoothing: bool,
    /// The fonts being made ready, until the renderer takes them.
    fonts: Option<std::thread::JoinHandle<glyphon::FontSystem>>,
    /// What the window shows over the graph is drawn at: `font-size`'s share of 11 px. The
    /// window's own parts are laid out in its units, the window's pixels over it; the graph in
    /// the window's pixels (INTEGRATION-DESKTOP-FONTS-03).
    zoom: f32,
    /// The fonts fontconfig chose at the start, to make them again should the thread fail.
    choice: Option<crate::render::fonts::Choice>,
}

impl App {
    /// The graph's room: the window less the toolbar, the panels and Devices' band, as x, y,
    /// width, height (UI-ENGINE-TOOLBAR-01, UI-ENGINE-DEVICES-01).
    /// Where F fits the graph: the graph's room under Devices' card, where it is a card, so no
    /// block is fitted under it (BEHAVIOR-ENGINE-NAV-03, P-1).
    fn fit_room(&self) -> Rect {
        let [x, y, w, h] = self.graph_room();
        let z = self.zoom;
        match self.devices.card_cover(w / z, h / z) {
            // where the panel reaches the room's bottom, beside it (BEHAVIOR-ENGINE-NAV-03)
            Some([_, _, cw, ch]) if ch * z >= h - 0.5 => [x + cw * z, y, w - cw * z, h],
            Some([_, _, _, ch]) => [x, y + ch * z, w, h - ch * z],
            None => [x, y, w, h],
        }
    }

    /// Whether a point of the window is on Devices' card or its list.
    pub fn over_devices(&self, at: [f32; 2]) -> bool {
        self.devices.over(self.ui(at))
    }

    /// A point of the window in the units its own parts are laid out in (INTEGRATION-DESKTOP-
    /// FONTS-03).
    fn ui(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [x / self.zoom, y / self.zoom]
    }

    /// The window's size in those units.
    fn ui_size(&self) -> [f32; 2] {
        self.ui(self.window_size)
    }

    /// The graph's room in the units the window's parts are laid out in.
    fn room_ui(&self) -> Rect {
        let [w, h] = self.ui_size();
        let top = self.under_toolbar([w, h]);
        [
            0.0,
            top,
            w - self.inspector.width(w),
            (h - top - self.under_the_hood.height(h, top)).max(0.0),
        ]
    }

    /// The graph's room in the window's pixels, where the graph is drawn.
    pub fn graph_room(&self) -> Rect {
        self.room_ui().map(|v| v * self.zoom)
    }

    /// Where the graph and the inspector begin in a window `width` wide: under the toolbar,
    /// and under Devices where it is a band (UI-ENGINE-DEVICES-01, UI-ENGINE-INSPECT-01).
    fn under_toolbar(&self, [width, height]: [f32; 2]) -> f32 {
        TOOLBAR_HEIGHT
            + self
                .devices
                .band(width - self.inspector.width(width), height)
    }

    /// The middle of the graph's room, which the keys zoom about (BEHAVIOR-ENGINE-NAV-01).
    fn graph_middle(&self) -> [f32; 2] {
        let [x, y, w, h] = self.graph_room();
        [x + w / 2.0, y + h / 2.0]
    }

    /// Whether a point of the window is on the graph, not on the toolbar or a panel.
    fn on_graph(&self, p: [f32; 2]) -> bool {
        in_room(p, self.graph_room())
    }

    /// The object selected, by its id, for the inspector.
    fn selected_id(&self) -> Option<u32> {
        self.selection.map(|s| match s {
            Selection::Node(id)
            | Selection::Port(id)
            | Selection::Link(id)
            | Selection::Object(id) => id,
        })
    }

    /// An object selected from a row of OBJECTS: on the graph if it is there, else in the
    /// inspector only (BEHAVIOR-ENGINE-UTH-03).
    fn select_object(&mut self, id: u32) {
        let placed = |n: &u32| {
            self.layout
                .as_ref()
                .is_some_and(|l| l.places.contains_key(n))
        };
        let selection = if self.graph.links.contains_key(&id) {
            Selection::Link(id)
        } else if self.graph.ports.contains_key(&id) {
            Selection::Port(id)
        } else if placed(&id) {
            Selection::Node(id)
        } else {
            Selection::Object(id)
        };
        self.select(Some(selection));
    }

    /// The theme's resize cursor over an edge that drags, its default pointer elsewhere
    /// (INTEGRATION-DESKTOP-CURSOR-02); set only when it changes.
    fn set_pointer_shape(&mut self, at: [f32; 2]) {
        let at = self.ui(at);
        // the dots on a panel's edge lighter with the pointer over it (UI-ENGINE-LINE-01)
        if self.inspector.state.hover_edge(Some(at))
            | self.under_the_hood.state.hover_edge(Some(at))
        {
            self.redraw();
        }
        let icon = if self.inspector.state.resizes(at) {
            CursorIcon::EwResize
        } else if self.under_the_hood.state.resizes(at) {
            CursorIcon::NsResize
        } else {
            CursorIcon::Default
        };
        if icon != self.pointer_shape {
            self.pointer_shape = icon;
            if let Some(s) = &self.surface {
                s.window.set_cursor(icon);
            }
        }
    }

    /// A frame asked for; however often it is asked before the next, one is drawn.
    fn redraw(&mut self) {
        self.wants_frame = true;
    }

    /// What PipeWire sent since the last look, taken in all at once (UI-ENGINE-SHOWN-05, 07).
    pub fn take_updates(&mut self) {
        while let Ok(update) = self.updates.try_recv() {
            match update {
                // an event changes no object: only what Under the hood shows
                Update::Event(event) => {
                    if self.events.len() == EVENTS_KEPT {
                        self.events.pop_front();
                        self.events_gone += 1;
                    }
                    self.events.push_back(event);
                    if self.under_the_hood.state.panel().on {
                        self.redraw();
                    }
                    continue;
                }
                // a profile changes no object: only PW-TOP and PROBLEMS, which it comes for
                Update::Profile(points) => {
                    if self.profiler_on {
                        for point in points {
                            self.profile.insert(point.driver.id, point);
                        }
                        self.redraw();
                    }
                    continue;
                }
                Update::Put(object) => {
                    self.read_again |= self.lost.is_some();
                    self.objects.put(object)
                }
                Update::Remove(id) => {
                    self.read_again |= self.lost.is_some();
                    self.objects.remove(id)
                }
                Update::Gone(why) => self.lost(why),
                Update::Connected => self.connected(),
                Update::Own(id) => self.own_client = Some(id),
                Update::Done { request, result } => self.done(request, result),
                Update::Has { request, now } => self.has(request, &now),
            }
            self.changed = true;
        }
    }

    /// PipeWire's graph read whole: the first time, it can be fit (BEHAVIOR-ENGINE-NAV-04);
    /// connected again after a loss, changes can be made again, the loss's message goes, and the
    /// user is told (INTEGRATION-PIPEWIRE-LOST-01, UI-MESSAGES-TEXT-11).
    fn connected(&mut self) {
        self.read_whole = true;
        if let Some(reason) = self.lost.take() {
            self.messages.withdraw(&messages::lost_text(&reason));
            self.messages.notice(messages::connected_text());
            // PipeWire's objects are new ones, their ids given out again: what named the old ones
            // goes, and the graph is laid out afresh, as no node can be known for the one it was
            // (BEHAVIOR-ENGINE-UNDO-01, INTEGRATION-PIPEWIRE-LOST-01)
            self.history.clear();
            self.selection = None;
            self.layout = None;
            self.read_again = false;
            if let Some(f) = &mut self.find {
                f.at = None;
            }
        }
        self.redraw();
    }

    /// PipeWire's connection lost: said once (UI-MESSAGES-TEXT-10); what is shown stays as it
    /// was, and nothing more can be asked of PipeWire.
    fn lost(&mut self, reason: String) {
        if self.lost.is_none() {
            self.messages.lasting_error(messages::lost_text(&reason));
            self.lost = Some(reason);
            // connected again, its client is a new one, told again (MODEL-GRAPH-ORIGIN-01)
            self.own_client = None;
            // what waits on PipeWire's objects waits no more: a link carried is dropped, links
            // made are no longer watched, nothing is to be selected when it comes
            self.carrying = None;
            self.made.clear();
            self.select_when_seen = None;
            self.redraw();
        }
    }

    /// The profiler listened to only while Under the hood shows PW-TOP or PROBLEMS
    /// (UI-ENGINE-UTH-04): asked of PipeWire's thread when that changes; what it told is
    /// forgotten when it is no longer listened to.
    fn listen_to_profiler(&mut self) {
        let uth = self.under_the_hood.state.panel();
        let wanted = uth.on
            && (uth.tab == crate::config::tab::PW_TOP || uth.tab == crate::config::tab::PROBLEMS);
        if wanted == self.profiler_on {
            return;
        }
        self.profiler_on = wanted;
        if !wanted {
            self.profile.clear();
        }
        (self.to_pipewire)(Command::Profiler(wanted));
    }

    /// The graph, its layout and its picture again, after a change.
    fn rebuild(&mut self) {
        self.graph = Graph::from_objects(&self.objects, self.own_client);
        self.devices.refresh(&self.objects, &self.graph);
        // the graph read again after the connection was lost: ids no longer name what they
        // named, so no place is kept by them (INTEGRATION-PIPEWIRE-LOST-01)
        let layout = match &self.layout {
            Some(old) if self.fitted && !self.read_again => old.update(&self.graph),
            _ => Layout::afresh(&self.graph),
        };
        if !self.fitted && self.read_whole && !layout.places.is_empty() {
            self.view.fit(layout.bounds(), self.fit_room());
            self.fitted = true;
        }
        if let Some(s) = &mut self.surface {
            s.renderer.set_picture(Picture::of(&self.graph, &layout));
        }
        self.layout = Some(layout);
        // what was selected and is gone is no longer selected
        let still = match self.selection {
            Some(Selection::Node(n)) => self.graph.nodes.contains_key(&n),
            Some(Selection::Port(p)) => self.graph.ports.contains_key(&p),
            Some(Selection::Link(l)) => self.graph.links.contains_key(&l),
            Some(Selection::Object(o)) => self.objects.get(o).is_some(),
            None => true,
        };
        if !still {
            self.selection = None;
        }
        if let Some(link) = self.select_when_seen
            && self.graph.links.contains_key(&link)
        {
            self.selection = Some(Selection::Link(link));
            self.select_when_seen = None;
        }
        self.carry_through_change();
        self.watch_made_links();
        self.refocus();
    }

    /// The looks again for what is selected or found, and what the find field found, found
    /// again (UI-ENGINE-SELECT-01, BEHAVIOR-ENGINE-FIND-02, 03).
    fn refocus(&mut self) {
        let Some(layout) = &self.layout else { return };
        if let Some(f) = &mut self.find {
            f.matches = select::find(&self.graph, &layout.places, &f.text);
            // which match is selected, found again among the matches as they are now: one
            // may have come or gone before it (BEHAVIOR-ENGINE-FIND-03)
            f.at = match self.selection {
                Some(Selection::Node(n)) if f.at.is_some() => {
                    f.matches.iter().position(|m| *m == n)
                }
                _ => None,
            };
        }
        let focus = self.focus();
        let mut chosen = Picture::chosen(&self.graph, layout, &focus);
        if let Some(c) = &self.carrying {
            chosen.append(Picture::carried(
                &self.graph,
                layout,
                c.from(),
                c.at,
                c.held,
                c.moving(),
            ));
        }
        if let Some(s) = &mut self.surface {
            s.renderer.set_focus(focus, chosen);
        }
        self.redraw();
    }

    /// What stays as it is and what is dimmed now: a link carried, else the selection, else
    /// what the find field found (UI-ENGINE-SELECT, BEHAVIOR-ENGINE-FIND-02, 03).
    pub fn focus(&self) -> Focus {
        match (&self.carrying, self.selection, &self.find) {
            (Some(c), _, _) => Focus::of_carry(&self.graph, c.from(), c.takers(), c.moving()),
            (None, Some(s), _) => Focus::of_selection(&self.graph, s),
            (None, None, Some(f)) if !f.text.is_empty() => Focus::of_search(&f.matches),
            _ => Focus::default(),
        }
    }

    /// Selects a node or a link, or nothing; the looks made again only when that changes
    /// (BEHAVIOR-ENGINE-SELECT-01, 02).
    fn select(&mut self, selection: Option<Selection>) {
        if selection != self.selection {
            self.selection = selection;
            self.refocus();
        }
    }

    /// The graph moved to show a node, if it isn't in sight (BEHAVIOR-ENGINE-FIND-03).
    fn show(&mut self, node: u32) {
        let Some(place) = self
            .layout
            .as_ref()
            .and_then(|l| l.places.get(&node))
            .copied()
        else {
            return;
        };
        let [x, y, w, h] = self.graph_room();
        let [left, top] = self.view.to_window([place.x, place.y]);
        let [right, bottom] = self
            .view
            .to_window([place.x + BLOCK_WIDTH, place.y + place.height]);
        if left < x || top < y || right > x + w || bottom > y + h {
            let middle = [place.x + BLOCK_WIDTH / 2.0, place.y + place.height / 2.0];
            let [mx, my] = self.graph_middle();
            self.view.pan = [
                mx - middle[0] * self.view.zoom,
                my - middle[1] * self.view.zoom,
            ];
        }
    }

    /// A click selects what is under the pointer; on an empty place, nothing (BEHAVIOR-ENGINE-SELECT-01, 02).
    fn click(&mut self, at: [f32; 2]) {
        let Some(layout) = &self.layout else { return };
        let under = hit(&self.graph, layout, self.view.to_scene(at), self.selection);
        self.select(under);
    }

    /// Opens the find field ready to type, the typed text and the input method's going to it;
    /// opened already, it stays as it is (BEHAVIOR-ENGINE-FIND-01, 04).
    fn open_find(&mut self) {
        if self.find.is_none() {
            self.find = Some(Find::default());
        }
        if let Some(s) = &self.surface {
            s.window.set_ime_allowed(true);
        }
        self.refocus();
    }

    /// Closes the find field: nothing is dimmed by it any more, and a node Enter selected stays
    /// selected (BEHAVIOR-ENGINE-FIND-04).
    fn close_find(&mut self) {
        self.find = None;
        if let Some(s) = &self.surface {
            s.window.set_ime_allowed(false);
        }
        self.refocus();
    }

    /// A key in the find field, which has the keyboard while open (BEHAVIOR-KEYS-RULES-02): it
    /// takes what types and its own keys; true when it took the key.
    fn find_key(&mut self, key: &Key, text: Option<&str>) -> bool {
        let ctrl = self.modifiers.control_key();
        let shift = self.modifiers.shift_key();
        let Some(f) = &mut self.find else {
            return false;
        };
        match key {
            Key::Named(NamedKey::Escape) => self.close_find(),
            Key::Named(NamedKey::Enter) => {
                if let Some(node) = f.step(shift) {
                    self.selection = Some(Selection::Node(node));
                    self.show(node);
                }
                self.refocus();
            }
            Key::Named(NamedKey::Backspace) => {
                f.backspace();
                self.selection = None;
                self.refocus();
            }
            // Ctrl+Z its own; Ctrl+Shift+Z nothing, never a link (spec/behavior/keys.md)
            Key::Character(c) if ctrl && c.eq_ignore_ascii_case("z") => {
                if !shift {
                    f.undo();
                    self.selection = None;
                    self.refocus();
                }
            }
            Key::Character(c) if ctrl && c.eq_ignore_ascii_case("f") => {}
            // the letter after the caret, which stands at the end: nothing; never a link
            Key::Named(NamedKey::Delete) => {}
            _ => match text.filter(|t| !ctrl && !t.chars().any(char::is_control)) {
                Some(t) => {
                    f.type_text(t);
                    self.selection = None;
                    self.refocus();
                }
                None => return false,
            },
        }
        true
    }

    /// A key in Engine's graph (spec/behavior/keys.md, «Engine / the graph»). Held, it acts
    /// once, but zooming goes on (BEHAVIOR-KEYS-RULES-04); the find field's keys repeat, as
    /// `find_key` takes them before this.
    fn graph_key(&mut self, key: &Key, repeat: bool) {
        let (ctrl, shift) = (self.modifiers.control_key(), self.modifiers.shift_key());
        if let Some(action) = keys::action(key, ctrl, shift)
            && (!repeat || matches!(action, Action::ZoomIn | Action::ZoomOut))
        {
            self.act(action);
        }
    }

    /// What a key on the graph, or a toolbar's button, asks (BEHAVIOR-ENGINE-TOOLBAR-01).
    fn act(&mut self, action: Action) {
        let middle = self.graph_middle();
        match action {
            Action::ClearSelection => self.select(None),
            Action::Delete => self.delete(),
            Action::Undo => self.undo(),
            Action::Redo => self.redo(),
            // laid out afresh, on the user's asking (BEHAVIOR-ENGINE-RELAYOUT-01)
            Action::Arrange => {
                let layout = Layout::afresh(&self.graph);
                if let Some(s) = &mut self.surface {
                    s.renderer.set_picture(Picture::of(&self.graph, &layout));
                }
                self.layout = Some(layout);
                self.refocus();
            }
            Action::Find => self.open_find(),
            Action::Fit => {
                if let Some(l) = &self.layout {
                    self.view.fit(l.bounds(), self.fit_room());
                }
            }
            Action::ActualSize => self.view.actual_size(middle),
            Action::ZoomIn => self.view.zoom_at(middle, ZOOM_STEP),
            Action::ZoomOut => self.view.zoom_at(middle, 1.0 / ZOOM_STEP),
            Action::Inspector => self.panel_pressed(Panels::INSPECTOR),
            Action::UnderTheHood => self.panel_pressed(Panels::UNDER_THE_HOOD),
            Action::Devices => self.panel_pressed(Panels::DEVICES),
        }
        self.tip_again();
        self.redraw();
    }

    /// The toolbar's button at a point, unless the find field, open, stands over it there
    /// (UI-ENGINE-TOOLBAR-04).
    fn toolbar_button(&self, at: [f32; 2]) -> Option<toolbar::Button> {
        if self.find.as_ref().is_some_and(|f| f.over(at)) {
            return None;
        }
        self.toolbar.button_at(at)
    }

    /// The tooltip said again after an action, the pointer still: over undo or redo it names
    /// the step there is now (UI-ENGINE-TOOLBAR-03); over the find field, now open, nothing; over
    /// the graph, nothing until the pointer moves, as what was under it may have moved.
    fn tip_again(&mut self) {
        self.tip = match self.toolbar.hover {
            Some(toolbar::Button::Find) if self.find.is_some() => {
                self.toolbar.hover = None;
                None
            }
            Some(button) => Some(toolbar::tooltip(button, &self.toolbar_state(None))),
            None => None,
        };
    }

    /// What the toolbar shows of Engine as it is now; `find` the find field's width, while open.
    fn toolbar_state(&self, find: Option<f32>) -> toolbar::State<'_> {
        toolbar::State {
            undo: self.history.next_undo(),
            redo: self.history.next_redo(),
            lost: self.lost.is_some(),
            zoom: self.view.zoom,
            zoom_min: self.view.zoom <= ZOOM_MIN,
            zoom_max: self.view.zoom >= ZOOM_MAX,
            inspector: self.inspector.state.panel().on,
            under_the_hood: self.under_the_hood.state.panel().on,
            devices: self.devices.on,
            find,
        }
    }

    /// Devices, in the graph's corner or a band across the top (UI-ENGINE-DEVICES-01).
    fn draw_devices(
        &mut self,
        pic: &mut Picture,
        text: &mut dyn TextMeasure,
        window: [f32; 2],
        graph_width: f32,
        room: Rect,
    ) {
        let mut measure = |t: &str, face: Face, size: f32| text.measure(t, face, size);
        self.devices.draw(
            pic,
            &mut measure,
            TOOLBAR_HEIGHT,
            window,
            graph_width,
            room[1] + room[3],
        );
    }

    /// What the window shows over the graph: the panels, the find field, the messages, a
    /// tooltip. `text` measures text as it will be drawn: the renderer, or in a test anything
    /// that answers alike. The window's size is passed in, the surface being out of `self`
    /// while this is drawn.
    pub fn window_picture(&mut self, text: &mut dyn TextMeasure, window: [f32; 2]) -> Picture {
        // laid out in the window's own units, drawn `zoom` times as large
        let window = self.ui(window);
        let mut pic = Picture::default();
        let under = self
            .under_the_hood
            .place(window, self.under_toolbar(window));
        let id = self.selected_id();
        let place = self
            .inspector
            .place(window, self.under_toolbar(window), under[1]);
        // the panels' one shadow on the graph, each panel's before any panel, so none falls on
        // another (UI-ENGINE-LINE-02)
        let room = self.room_ui();
        // the graph's room lit, its ground under the graph (UI-ENGINE-LIGHT-01)
        if self.scene_light {
            pic.lit(room);
        }
        let graph_width = window[0] - self.inspector.width(window[0]);
        if self.shadows {
            let mut measure = |t: &str, face: Face, size: f32| text.measure(t, face, size);
            let devices = self.devices.shape(
                &mut measure,
                TOOLBAR_HEIGHT,
                window,
                graph_width,
                room[1] + room[3],
            );
            let panels = [
                (self.inspector.state.panel().on, place, 0.0),
                (self.under_the_hood.state.panel().on, under, 0.0),
            ];
            for (rect, radius) in panels
                .into_iter()
                .filter(|(on, r, _)| *on && r[2] > 0.0 && r[3] > 0.0)
                .map(|(_, r, radius)| (r, radius))
                .chain(devices)
            {
                sheet::shadow(&mut pic, rect, radius, 0.0);
            }
        }
        // Devices in the graph's corner first, so the inspector's and Under the hood's lines,
        // where it meets them, are drawn whole over it (UI-ENGINE-DEVICES-01, LINE-01)
        let banded = self.devices.band(graph_width, window[1]) > 0.0;
        if !banded {
            self.draw_devices(&mut pic, text, window, graph_width, room);
        }
        let mut note_lines =
            |t: &str, width: f32| text.lines(t, Face::Sans, inspector::NOTE_SIZE, width);
        self.inspector.draw(
            &mut pic,
            &mut note_lines,
            place,
            &self.objects,
            &self.graph,
            id,
        );
        // Under the hood after the inspector, which stands on it: its top edge, dragged, whole
        // in `selected` (UI-ENGINE-LINE-01)
        self.under_the_hood
            .rows_gone(self.events_gone, self.messages.gone());
        let contents = under_the_hood::Contents {
            objects: &self.objects,
            events: &self.events,
            said: self.messages.said(),
            profile: &self.profile,
        };
        self.under_the_hood.draw(&mut pic, under, &contents, id);
        // a band over the inspector last, so its line under it is whole over the inspector's
        // ground (UI-ENGINE-LINE-01)
        if banded {
            self.draw_devices(&mut pic, text, window, graph_width, room);
        }
        // the toolbar over all, the find field open in it (UI-ENGINE-TOOLBAR-01, FIND-01)
        let mut measure = |t: &str, face: Face, size: f32| text.measure(t, face, size);
        let find_width = self.find.as_ref().map(|f| f.width(&mut measure));
        // taken out while drawn: what it shows is read from the rest of `self`
        let mut toolbar = std::mem::take(&mut self.toolbar);
        toolbar.draw(
            &mut pic,
            &mut measure,
            window[0],
            &self.toolbar_state(find_width),
        );
        self.toolbar = toolbar;
        if let Some(f) = &mut self.find {
            f.draw(
                &mut pic,
                &mut measure,
                self.toolbar.find_at,
                self.toolbar.find_room,
            );
        }
        // the messages above Under the hood (UI-MESSAGES-TOAST-01)
        let mut lines = |t: &str, width: f32| text.lines(t, Face::Sans, messages::SIZE, width);
        self.messages
            .draw(&mut pic, &mut lines, [window[0], under[1]], Instant::now());
        // a list open in Devices over all of it, its text too (UI-ENGINE-DEVICES-04)
        let mut measure = |t: &str, face: Face, size: f32| text.measure(t, face, size);
        self.devices.draw_list(&mut pic, &mut measure, window);
        if let Some(tip) = &self.tip {
            pic.float();
            draw_tip(&mut pic, text, tip, self.ui(self.pointer_at), window);
        }
        pic.zoomed(self.zoom)
    }
}

/// A tooltip drawn whole in the window, by the pointer (UI-ENGINE-TIP-01): a line each, as its
/// text breaks them (UI-ENGINE-AREA-03), on `tip-ground`.
fn draw_tip(
    pic: &mut Picture,
    text: &mut dyn TextMeasure,
    tip: &str,
    pointer: [f32; 2],
    window: [f32; 2],
) {
    let lines: Vec<&str> = tip.lines().collect();
    let width = lines
        .iter()
        .map(|l| text.measure(l, Face::Sans, TIP_SIZE))
        .fold(0.0, f32::max)
        + 2.0 * TIP_PAD;
    let height = TIP_ABOVE_BELOW + TIP_LINE * lines.len() as f32;
    let [x, y] = tip_place(pointer, [width, height], window);
    let ground = pic.plain(Look::solid(TIP_GROUND));
    let edge = pic.plain(Look::solid(AREA_LINE));
    pic.rounded_box([x, y, width, height], TIP_RADIUS, ground, edge, 1.0);
    for (k, line) in lines.iter().enumerate() {
        pic.label(
            line,
            Face::Sans,
            TIP_SIZE,
            TEXT,
            [x + TIP_PAD, y + TIP_BASELINE + k as f32 * TIP_LINE],
            width - 2.0 * TIP_PAD,
            Owner::Nobody,
            false,
        );
    }
}

/// Whether a point is in the graph's room: its left and top edges in, its right and bottom out,
/// as they are the edges of the panels beside it.
fn in_room(p: [f32; 2], [x, y, w, h]: Rect) -> bool {
    p[0] >= x && p[0] < x + w && p[1] >= y && p[1] < y + h
}

/// Where a tooltip `size` big stands in a window: `tip-offset` right of and below the pointer;
/// moved left as far as it must at the window's right edge, above the pointer at its bottom
/// edge, from its left edge when wider than the window (UI-ENGINE-TIP-01).
pub fn tip_place(pointer: [f32; 2], size: [f32; 2], window: [f32; 2]) -> [f32; 2] {
    let x = (pointer[0] + TIP_OFFSET[0])
        .min(window[0] - size[0])
        .max(0.0);
    let below = pointer[1] + TIP_OFFSET[1];
    let y = if below + size[1] > window[1] {
        (pointer[1] - size[1]).max(0.0)
    } else {
        below
    };
    [x, y]
}

/// The wheel or a touchpad's swipe: a wheel's steps, or a distance in logical pixels.
#[derive(Clone, Copy, Debug)]
pub enum Wheel {
    Lines(f32),
    Pixels([f32; 2]),
}

/// A link being carried, as the tests see it: the port it is carried from, the port it holds
/// to, and the link whose end is moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carried {
    pub from: u32,
    pub held: Option<u32>,
    pub moving: Option<u32>,
}

impl App {
    /// Patchcord before its window opens: PipeWire's updates come on `updates`, commands go
    /// through `to_pipewire`; `notices` are said once it shows.
    pub fn new(
        updates: Receiver<Update>,
        to_pipewire: Box<dyn Fn(Command) -> bool>,
        settings: &Settings,
        state: State,
        paths: Option<Paths>,
        notices: Vec<String>,
    ) -> App {
        let zoom = settings.font_size / crate::tokens::FONT_SIZE_BASE;
        let mut messages = Messages::new(settings.message_time);
        for n in notices {
            messages.notice(n);
        }
        App {
            updates,
            objects: Objects::default(),
            graph: Graph::default(),
            layout: None,
            view: View::default(),
            fitted: false,
            read_whole: false,
            own_client: None,
            read_again: false,
            changed: false,
            surface: None,
            pointer_at: [0.0, 0.0],
            pointer_in: false,
            press: None,
            dragging: false,
            modifiers: ModifiersState::empty(),
            selection: None,
            find: None,
            toolbar: Toolbar::default(),
            least_width_given: 0.0,
            tip: None,
            press_on: None,
            carrying: None,
            to_pipewire,
            window_size: crate::tokens::WINDOW_SIZE,
            small: None,
            scale: 1.0,
            wants_frame: false,
            next_request: 0,
            pending: HashMap::new(),
            made: HashMap::new(),
            history: History::new(settings.undo_steps),
            messages,
            select_when_seen: None,
            paths,
            inspector: Inspector::new(state.inspector.clone()).zoomed(zoom),
            under_the_hood: UnderTheHood::new(state.under_the_hood.clone()).zoomed(zoom),
            devices: devices::Devices::new(state.devices, settings.render_shadows),
            shadows: settings.render_shadows,
            scene_light: settings.render_scene_light,
            events: VecDeque::new(),
            events_gone: 0,
            profile: under_the_hood::Profile::new(),
            profiler_on: false,
            pointer_shape: CursorIcon::Default,
            lost: None,
            fonts: None,
            choice: None,
            zoom,
            text_hinting: settings.text_hinting,
            render_smoothing: settings.render_smoothing,
            state,
        }
    }

    /// What has changed taken in, before waiting for more: the graph made again, the profiler
    /// listened to or not. Returns when to look again, while something moves by itself: a
    /// carried link at the edge, a notice's ring.
    pub fn settle(&mut self, now: Instant) -> Option<Instant> {
        if std::mem::take(&mut self.changed) {
            self.rebuild();
        }
        self.listen_to_profiler();
        let mut next = None;
        if self.edge_scroll() {
            next = Some(now + Duration::from_millis(16));
        }
        // a notice's time stands still only with the pointer on it, in the window
        // (BEHAVIOR-MESSAGES-LIFE-01)
        let pointer = if self.pointer_in {
            self.ui(self.pointer_at)
        } else {
            [f32::NEG_INFINITY; 2]
        };
        if self.messages.tick(pointer, now) {
            self.redraw();
        }
        if self.messages.running() {
            self.redraw();
            // a frame each 16 ms, so the ring's arc moves smoothly
            next = next.or(Some(now + Duration::from_millis(16)));
        }
        next
    }

    /// What the renderer is made with, as the user set it: `text.hinting` and
    /// `render.smoothing` (INTEGRATION-DESKTOP-FONTS-02, INTEGRATION-DESKTOP-RENDER-02).
    pub fn render_settings(&self) -> (bool, bool) {
        (self.text_hinting, self.render_smoothing)
    }

    /// Whether a frame is to be drawn; asking takes the wish (UI-ENGINE-SHOWN-07).
    pub fn take_frame(&mut self) -> bool {
        std::mem::take(&mut self.wants_frame)
    }

    /// The window's size in logical pixels and its scale.
    pub fn resized(&mut self, window: [f32; 2], scale: f32) {
        self.window_size = window;
        self.scale = scale;
        self.panels_for_window();
        self.redraw();
    }

    /// Which panels are on: the inspector, Under the hood, Devices.
    fn panels_on(&self) -> Panels {
        Panels([
            self.inspector.state.panel().on,
            self.under_the_hood.state.panel().on,
            self.devices.on,
        ])
    }

    fn set_panels(&mut self, Panels([inspector, uth, devices]): Panels) {
        self.inspector.state.set_on(inspector);
        self.under_the_hood.state.set_on(uth);
        self.devices.set_on(devices);
    }

    /// The window made small: every panel off, those on kept; no longer small: those kept on
    /// again, unless one was turned on or off meanwhile (BEHAVIOR-ENGINE-PANELS-01). Patchcord
    /// started in a small window is as one made small: its first size comes here.
    fn panels_for_window(&mut self) {
        let ([w, h], [least_w, least_h]) = (self.ui_size(), [SMALL_WIDTH, SMALL_HEIGHT]);
        let small = w < least_w || h < least_h;
        match (small, self.small) {
            (true, None) => {
                self.small = Some(Small {
                    kept: self.panels_on(),
                    pressed: false,
                });
                self.set_panels(Panels([false; 3]));
            }
            (false, Some(s)) => {
                self.small = None;
                if !s.pressed {
                    self.set_panels(s.kept);
                }
            }
            _ => {}
        }
    }

    /// A panel's button or key: it on or off; in a small window, it alone (BEHAVIOR-ENGINE-
    /// PANELS-01).
    fn panel_pressed(&mut self, which: usize) {
        let mut on = self.panels_on();
        if let Some(s) = &mut self.small {
            s.pressed = true;
            let mine = !on.0[which];
            on = Panels([false; 3]);
            on.0[which] = mine;
        } else {
            on.0[which] = !on.0[which];
        }
        self.set_panels(on);
    }

    pub fn set_modifiers(&mut self, modifiers: ModifiersState) {
        self.modifiers = modifiers;
    }

    /// The pointer moved to a point of the window, in logical pixels.
    pub fn pointer_moved(&mut self, at: [f32; 2]) {
        let moved = [at[0] - self.pointer_at[0], at[1] - self.pointer_at[1]];
        self.pointer_at = at;
        self.pointer_in = true;
        self.set_pointer_shape(at);
        if self.drag_panel_edges(at) {
            return;
        }
        if self.press.is_some() {
            self.drag_on_graph(at, moved);
        }
        self.hover_toolbar(self.ui(at));
        if self.devices.hover(self.ui(at)) {
            self.redraw();
        }
        let tip = self.tip_at(at);
        if tip.is_some() || self.tip.is_some() {
            self.tip = tip;
            self.redraw();
        }
    }

    /// A panel's edge, or its scrollbar's thumb, dragged: true when one was.
    fn drag_panel_edges(&mut self, at: [f32; 2]) -> bool {
        let (at, window) = (self.ui(at), self.ui_size());
        let top = self.under_toolbar(window);
        let dragged = self.inspector.state.drag_to(at, window, 0.0)
            || self.under_the_hood.state.drag_to(at, window, top)
            || self.devices.drag(at);
        if dragged {
            self.redraw();
        }
        dragged
    }

    /// The pointer moved, pressed on the graph: past `DRAG_FROM`, a press on a port carries a
    /// link (BEHAVIOR-ENGINE-LINK-01, 04), on an empty place moves the graph
    /// (BEHAVIOR-ENGINE-NAV-02).
    fn drag_on_graph(&mut self, at: [f32; 2], moved: [f32; 2]) {
        let Some(from) = self.press else { return };
        if !self.dragging && (at[0] - from[0]).abs() + (at[1] - from[1]).abs() > DRAG_FROM {
            self.dragging = true;
            if let Some(Selection::Port(p)) = self.press_on {
                self.start_carry(p);
            }
        }
        if self.carrying.is_some() {
            self.carry_to();
        } else if self.dragging && self.press_on.is_none() {
            self.view.move_by(moved);
            self.redraw();
        }
    }

    /// The toolbar's button under the pointer, its ground `sheet` (UI-ENGINE-TOOLBAR-03).
    fn hover_toolbar(&mut self, at: [f32; 2]) {
        let hover = self.toolbar_button(at);
        if hover != self.toolbar.hover {
            self.toolbar.hover = hover;
            self.redraw();
        }
    }

    /// The tooltip for where the pointer is: a toolbar button's (UI-ENGINE-TOOLBAR-03); a cut
    /// cell's in Under the hood (UI-ENGINE-UTH-01); on the
    /// graph, nothing pressed, a cut name's or what a group's arrow is inferred from
    /// (UI-ENGINE-SELECT-04, AREA-03).
    fn tip_at(&self, at: [f32; 2]) -> Option<String> {
        if let Some(button) = self.toolbar.hover {
            return Some(toolbar::tooltip(button, &self.toolbar_state(None)));
        }
        if self.over_devices(at) {
            return self.devices.tip_at(self.ui(at));
        }
        if self.under_the_hood.state.over(self.ui(at)) {
            return self.under_the_hood.tip_at(self.ui(at));
        }
        if self.press.is_some() || !self.on_graph(at) {
            return None;
        }
        let arrow = || {
            let layout = self.layout.as_ref()?;
            let (from, to) = arrow_at(layout, self.view.to_scene(at))?;
            Some(arrow_tip(&self.graph, from, to))
        };
        self.surface
            .as_ref()
            .and_then(|s| s.renderer.tip_at(at, &self.view))
            .or_else(arrow)
    }

    pub fn pointer_left(&mut self) {
        self.pointer_in = false;
        if self.inspector.state.hover_edge(None) | self.under_the_hood.state.hover_edge(None) {
            self.redraw();
        }
        if self.tip.take().is_some() | self.toolbar.hover.take().is_some() {
            self.redraw();
        }
    }

    /// The left button pressed where the pointer is.
    pub fn press(&mut self) {
        let at = self.pointer_at;
        let u = self.ui(at);
        // the find field closes at a press outside it, but on the toolbar's buttons, which do
        // what they do with it open; the press goes on to what is there (BEHAVIOR-ENGINE-FIND-04)
        if self.find.as_ref().is_some_and(|f| !f.over(u)) && self.toolbar_button(u).is_none() {
            self.close_find();
            self.redraw();
        }
        if !self.pressed_over_graph(u) {
            self.press_graph(at);
        }
    }

    /// A press on what stands over the graph or beside it: the toolbar, a toast, a panel, the
    /// find field, `at` in the window's own units. True when one took it, so the graph under it
    /// gets nothing.
    fn pressed_over_graph(&mut self, at: [f32; 2]) -> bool {
        // a list open in Devices: a click on it chooses, anywhere else closes it; on a
        // toolbar's button, the button does what it does too (BEHAVIOR-ENGINE-DEVICES-02)
        if self.devices.list_open() {
            if let devices::Press::Ask(ask) = self.devices.press(at) {
                self.ask_device(ask);
            }
            if !self.devices.list_open()
                && let Some(action) = self.toolbar_button(at).and_then(|b| b.action())
            {
                self.act(action);
            }
            self.redraw();
            return true;
        }
        // a button of the toolbar: what its key does, whatever has the keyboard
        // (BEHAVIOR-ENGINE-TOOLBAR-01)
        if let Some(button) = self.toolbar_button(at) {
            if let Some(action) = button.action() {
                self.act(action);
            }
            return true;
        }
        let on_find = self.find.as_ref().is_some_and(|f| f.over(at));
        // elsewhere on the strip: nothing, the graph under it isn't seen
        if at[1] < TOOLBAR_HEIGHT && !on_find {
            return true;
        }
        if self.messages.click(at) || self.inspector.press(at) {
            self.redraw();
            return true;
        }
        match self.devices.press(at) {
            devices::Press::Missed => {}
            devices::Press::Taken => {
                self.redraw();
                return true;
            }
            devices::Press::Ask(ask) => {
                self.ask_device(ask);
                self.redraw();
                return true;
            }
        }
        // on the find field: the field's
        if on_find {
            return true;
        }
        match self.under_the_hood.press(at) {
            under_the_hood::Press::Missed => false,
            under_the_hood::Press::Taken => {
                self.redraw();
                true
            }
            under_the_hood::Press::Select(id) => {
                self.select_object(id);
                self.redraw();
                true
            }
        }
    }

    /// A press on the graph: what is under it, kept until let go or dragged.
    fn press_graph(&mut self, at: [f32; 2]) {
        self.press = Some(at);
        self.dragging = false;
        self.press_on = self
            .layout
            .as_ref()
            .and_then(|l| hit(&self.graph, l, self.view.to_scene(at), self.selection));
    }

    /// The left button let go.
    pub fn release(&mut self) {
        if self.inspector.state.release()
            | self.under_the_hood.state.release()
            | self.devices.release()
        {
            self.set_pointer_shape(self.pointer_at);
            // the edge let go: its line no longer in `selected` (UI-ENGINE-LINE-01)
            self.redraw();
            return;
        }
        if self.carrying.is_some() {
            self.let_go();
        } else if self.press.is_some() && !self.dragging {
            self.click(self.pointer_at);
        }
        self.press = None;
    }

    /// Over a panel, it scrolls; over the graph, a wheel's steps zoom about the pointer and a
    /// touchpad's swipe moves the graph (BEHAVIOR-ENGINE-NAV-01, 02).
    pub fn wheel(&mut self, wheel: Wheel) {
        let u = self.ui(self.pointer_at);
        let (on_inspector, on_under) = (
            self.inspector.state.over(u),
            self.under_the_hood.state.over(u),
        );
        if on_inspector || on_under {
            let (lines, pixels) = match wheel {
                Wheel::Lines(y) => (y, 0.0),
                Wheel::Pixels([_, y]) => (0.0, -y / self.zoom),
            };
            if on_inspector {
                self.inspector.state.wheel(lines, pixels);
            } else {
                self.under_the_hood.state.wheel(lines, pixels);
            }
            self.redraw();
            return;
        }
        // over Devices, its lines scroll where they don't fit (BEHAVIOR-ENGINE-DEVICES-06);
        // over the toolbar, nothing: neither is the graph
        if self.devices.over(u) {
            let (lines, pixels) = match wheel {
                Wheel::Lines(y) => (y, 0.0),
                Wheel::Pixels([_, y]) => (0.0, -y / self.zoom),
            };
            self.devices.wheel(lines, pixels);
            self.redraw();
            return;
        }
        if u[1] < TOOLBAR_HEIGHT {
            return;
        }
        match wheel {
            // `zoom-step` a step, a part of a step by as much of it (BEHAVIOR-ENGINE-NAV-01)
            Wheel::Lines(y) => self.view.zoom_at(self.pointer_at, ZOOM_STEP.powf(y)),
            Wheel::Pixels(by) => self.view.move_by(by),
        }
        self.tip = None;
        self.redraw();
    }

    /// A touchpad's pinch, over the graph (BEHAVIOR-ENGINE-NAV-01).
    /// A touchpad's pinch zooms the graph about the pointer, never over Devices' card
    /// (BEHAVIOR-ENGINE-NAV-01, UI-ENGINE-DEVICES-01).
    pub fn pinch(&mut self, delta: f32) {
        if self.on_graph(self.pointer_at) && !self.over_devices(self.pointer_at) {
            self.view.zoom_at(self.pointer_at, 1.0 + delta);
            self.redraw();
        }
    }

    /// What an input method is composing, shown in the find field.
    pub fn preedit(&mut self, text: String) {
        if let Some(f) = &mut self.find {
            f.preedit = text;
            self.redraw();
        }
    }

    /// What an input method sends, typed in the find field.
    pub fn commit(&mut self, text: &str) {
        if let Some(f) = &mut self.find {
            f.preedit.clear();
            f.type_text(text);
            self.selection = None;
            self.refocus();
        }
    }

    /// A key pressed, where it is on the keyboard, the text it types, and whether it is a
    /// repeat of a key held; true when Patchcord is to quit.
    pub fn key(
        &mut self,
        key: &Key,
        physical: PhysicalKey,
        text: Option<&str>,
        repeat: bool,
    ) -> bool {
        // answered as the layout names it, or where it gives no Latin character, by the key's
        // place on a US layout (BEHAVIOR-KEYS-RULES-03); what it types stays as typed
        let key = &keys::in_any_layout(key, physical);
        // anywhere, even with a link carried or the find field open: Ctrl+Q quits as closing the
        // window does; nothing carried is made (spec/behavior/keys.md)
        if quits(key, self.modifiers) {
            return true;
        }
        // a list open in Devices: Esc closes it, nothing chosen (spec/behavior/keys.md)
        if self.devices.list_open() && *key == Key::Named(NamedKey::Escape) {
            self.devices.close();
            self.redraw();
            return false;
        }
        // a link carried: Esc drops it (spec/behavior/keys.md, «Engine / a link carried»)
        if self.carrying.is_some() {
            if *key == Key::Named(NamedKey::Escape) {
                self.drop_carry();
            }
        } else if !self.find_key(key, text) {
            self.graph_key(key, repeat);
        }
        false
    }

    /// Patchcord quits: its state is written (BEHAVIOR-CONFIG-STATE-01,
    /// INTEGRATION-DESKTOP-WINDOW-02).
    pub fn quit(&mut self) {
        self.state = self.kept_state();
        if let Some(paths) = &self.paths
            && let Err(e) = self.state.write(&paths.state)
        {
            crate::stderr::say(&crate::stderr::state_unwritten(
                &crate::config::said(&paths.state),
                e,
            ));
        }
    }

    /// What is kept of Patchcord for its next run, as it stands now: the panels on or off,
    /// their sizes and tabs (BEHAVIOR-ENGINE-INSPECT-06, BEHAVIOR-ENGINE-UTH-05).
    /// In a small window, the panels that would come back where none was pressed
    /// (BEHAVIOR-ENGINE-PANELS-01).
    pub fn kept_state(&self) -> State {
        let mut state = self.state.clone();
        state.inspector = self.inspector.state.panel().clone();
        state.under_the_hood = self.under_the_hood.state.panel().clone();
        state.devices = self.devices.on;
        if let Some(Small {
            kept: Panels([inspector, uth, devices]),
            pressed: false,
        }) = self.small
        {
            state.inspector.on = inspector;
            state.under_the_hood.on = uth;
            state.devices = devices;
        }
        state
    }

    /// The pointer shown now (INTEGRATION-DESKTOP-CURSOR-02).
    pub fn pointer_shape(&self) -> CursorIcon {
        self.pointer_shape
    }

    /// Which panels are on now: the inspector, Under the hood, Devices.
    pub fn panels(&self) -> [bool; 3] {
        self.panels_on().0
    }

    pub fn selection(&self) -> Option<Selection> {
        self.selection
    }

    pub fn view(&self) -> View {
        self.view
    }

    pub fn graph(&self) -> &Graph {
        &self.graph
    }

    pub fn layout(&self) -> Option<&Layout> {
        self.layout.as_ref()
    }

    /// What the find field says it found, while it is open: «2 found», «1 of 2», «none».
    pub fn find_said(&self) -> Option<String> {
        self.find.as_ref().map(|f| f.said())
    }

    /// What is typed in the find field, while it is open.
    pub fn find_text(&self) -> Option<&str> {
        self.find.as_ref().map(|f| f.text.as_str())
    }

    pub fn carried(&self) -> Option<Carried> {
        self.carrying.as_ref().map(|c| Carried {
            from: c.from(),
            held: c.held,
            moving: c.moving(),
        })
    }

    /// The tooltip under the pointer, if one is shown.
    pub fn tip(&self) -> Option<&str> {
        self.tip.as_deref()
    }

    /// What the messages say now.
    pub fn said(&self) -> Vec<&str> {
        self.messages.texts()
    }

    /// The toolbar as last drawn.
    /// The least the window may be made: the toolbar at its narrowest, `window-least-height`
    /// (UI-ENGINE-TOOLBAR-04, INTEGRATION-DESKTOP-WINDOW-03).
    pub fn least_size(&self) -> [f32; 2] {
        [self.toolbar.least_width, crate::tokens::WINDOW_LEAST_HEIGHT]
    }

    pub fn toolbar(&self) -> &Toolbar {
        &self.toolbar
    }
}

/// How wide a text is, and how many lines it takes wrapped at a width, as it will be drawn.
pub trait TextMeasure {
    fn measure(&mut self, text: &str, face: Face, size: f32) -> f32;
    fn lines(&mut self, text: &str, face: Face, size: f32, width: f32) -> usize;
}

impl TextMeasure for Renderer {
    fn measure(&mut self, text: &str, face: Face, size: f32) -> f32 {
        Renderer::measure(self, text, face, size)
    }
    fn lines(&mut self, text: &str, face: Face, size: f32, width: f32) -> usize {
        Renderer::lines(self, text, face, size, width)
    }
}

/// The window as it opens: `window-size` big, unless the desktop gives it another
/// (INTEGRATION-DESKTOP-WINDOW-03).
pub fn window_attributes() -> winit::window::WindowAttributes {
    let [w, h] = crate::tokens::WINDOW_SIZE;
    Window::default_attributes()
        .with_title("Patchcord")
        .with_inner_size(LogicalSize::new(w as f64, h as f64))
        .with_name(APP_ID, "")
}

/// What stops Patchcord before its window is drawn: said on standard error, and it exits with
/// 1, no panic (INTEGRATION-DESKTOP-WINDOW-01).
fn cannot_start(what: impl std::fmt::Display) -> ! {
    crate::stderr::say(&crate::stderr::cannot_start(what));
    std::process::exit(1)
}

impl ApplicationHandler<PipeWireChanged> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.surface.is_some() {
            return;
        }
        let window = Arc::new(
            event_loop
                .create_window(window_attributes())
                .unwrap_or_else(|e| cannot_start(format!("no window: {e}"))),
        );
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(
                Box::new(event_loop.owned_display_handle()),
            ));
        let surface = instance
            .create_surface(window.clone())
            .unwrap_or_else(|e| cannot_start(format!("no surface to draw on: {e}")));
        let adapters = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()))
            .into_iter()
            .filter(|a| a.is_surface_supported(&surface))
            .collect();
        let adapter = crate::render::preferred_adapter(adapters).unwrap_or_else(|| {
            cannot_start("no GPU, nor a software renderer, can draw in its window")
        });
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            memory_hints: crate::render::MEMORY_HINTS,
            ..Default::default()
        }))
        .unwrap_or_else(|e| cannot_start(format!("the GPU can't be used: {e}")));
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .unwrap_or_else(|| cannot_start("the GPU can't draw in its window"));
        // colours as they are, blended as the mockups blend them
        config.format = config.format.remove_srgb_suffix();
        config.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&device, &config);
        let fonts = match self.fonts.take().map(|f| f.join()) {
            Some(Ok(fonts)) => fonts,
            _ => match &self.choice {
                Some(choice) => crate::render::text::font_system_of(choice),
                None => cannot_start("no fonts were chosen"),
            },
        };
        let (hinting, smoothing) = self.render_settings();
        let renderer =
            Renderer::with_fonts(device, queue, config.format, fonts, hinting, smoothing);
        let scale = window.scale_factor();
        let logical = size.to_logical::<f32>(scale);
        self.resized([logical.width, logical.height], scale as f32);
        self.surface = Some(Surface {
            window,
            surface,
            config,
            renderer,
        });
        self.rebuild();
    }

    fn user_event(&mut self, _: &ActiveEventLoop, _: PipeWireChanged) {
        self.take_updates();
    }

    /// Patchcord quits, its window closed or Ctrl+Q pressed: its state is written
    /// (BEHAVIOR-CONFIG-STATE-01, INTEGRATION-DESKTOP-WINDOW-02).
    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.quit();
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let next = self.settle(Instant::now());
        if self.take_frame()
            && let Some(s) = &self.surface
        {
            s.window.request_redraw();
        }
        event_loop.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                let Some(s) = &mut self.surface else { return };
                s.config.width = size.width.max(1);
                s.config.height = size.height.max(1);
                s.surface.configure(s.renderer.device(), &s.config);
                let scale = s.window.scale_factor();
                let logical = size.to_logical::<f32>(scale);
                self.resized([logical.width, logical.height], scale as f32);
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                let window = self.window_size;
                self.resized(window, scale_factor as f32);
            }
            WindowEvent::ModifiersChanged(m) => self.set_modifiers(m.state()),
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer_moved([
                    position.x as f32 / self.scale,
                    position.y as f32 / self.scale,
                ]);
            }
            WindowEvent::CursorLeft { .. } => self.pointer_left(),
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => match state {
                ElementState::Pressed => self.press(),
                ElementState::Released => self.release(),
            },
            WindowEvent::MouseWheel { delta, .. } => self.wheel(match delta {
                MouseScrollDelta::LineDelta(_, y) => Wheel::Lines(y),
                MouseScrollDelta::PixelDelta(p) => {
                    Wheel::Pixels([p.x as f32 / self.scale, p.y as f32 / self.scale])
                }
            }),
            WindowEvent::PinchGesture { delta, .. } => self.pinch(delta as f32),
            WindowEvent::Ime(Ime::Preedit(text, _)) => self.preedit(text),
            WindowEvent::Ime(Ime::Commit(text)) => self.commit(&text),
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                if self.key(
                    &event.logical_key,
                    event.physical_key,
                    event.text.as_deref(),
                    event.repeat,
                ) {
                    event_loop.exit();
                }
            }
            WindowEvent::RedrawRequested => {
                // the surface taken out a moment, so the window's picture can measure its text
                let window = self.window_size;
                let Some(mut s) = self.surface.take() else {
                    return;
                };
                let picture = self.window_picture(&mut s.renderer, window);
                // never narrower than the toolbar at its narrowest (UI-ENGINE-TOOLBAR-04), nor
                // lower than window-least-height (INTEGRATION-DESKTOP-WINDOW-03)
                if self.toolbar.least_width != self.least_width_given {
                    self.least_width_given = self.toolbar.least_width;
                    let [w, h] = self.least_size();
                    s.window.set_min_inner_size(Some(LogicalSize::new(w, h)));
                }
                if let wgpu::CurrentSurfaceTexture::Success(frame)
                | wgpu::CurrentSurfaceTexture::Suboptimal(frame) =
                    s.surface.get_current_texture()
                {
                    let target = frame.texture.create_view(&Default::default());
                    let scale = s.window.scale_factor() as f32;
                    s.renderer.draw(
                        &target,
                        [s.config.width, s.config.height],
                        scale,
                        &self.view,
                        picture,
                    );
                    s.window.pre_present_notify();
                    s.renderer.queue().present(frame);
                }
                self.surface = Some(s);
            }
            _ => {}
        }
    }
}

/// Whether a key quits Patchcord: Ctrl+Q, wherever the keyboard is
/// (INTEGRATION-DESKTOP-WINDOW-02).
pub fn quits(key: &Key, modifiers: ModifiersState) -> bool {
    matches!(key, Key::Character(c) if c.eq_ignore_ascii_case("q")) && modifiers.control_key()
}

/// Runs Patchcord until its window is closed. Wayland only (INTEGRATION-DESKTOP-WINDOW-01).
pub fn run() {
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        crate::stderr::say(crate::stderr::NEEDS_WAYLAND);
        std::process::exit(1);
    }
    let event_loop = EventLoop::<PipeWireChanged>::with_user_event()
        .build()
        .unwrap_or_else(|e| cannot_start(format!("the Wayland display can't be reached: {e}")));
    event_loop.set_control_flow(ControlFlow::Wait);
    let proxy: EventLoopProxy<PipeWireChanged> = event_loop.create_proxy();
    let (tx, rx) = channel();
    let commands = pipewire::start(tx, move || {
        let _ = proxy.send_event(PipeWireChanged);
    });
    let paths = Paths::here();
    let settings = paths.as_ref().map(|p| config::read_settings(&p.settings));
    let state = paths.as_ref().map(|p| config::read_state(&p.state));
    let (settings, mut notices) = settings.map_or_else(
        || (Settings::default(), Vec::new()),
        |r| (r.values, r.notices),
    );
    let state = state.map_or_else(State::default, |r| {
        notices.extend(r.notices);
        r.values
    });
    // the system's fonts, chosen before anything is laid out: a text's width is measured in
    // them (INTEGRATION-DESKTOP-FONTS-01); made ready on a thread of their own
    let choice = crate::render::fonts::choose(
        None,
        settings.font_sans.as_deref(),
        settings.font_mono.as_deref(),
    )
    .unwrap_or_else(|e| cannot_start(e));
    crate::render::text::measure_text(&choice);
    if let Some(p) = &paths {
        notices.extend(config::fonts_set_aside(&p.settings, &choice.set_aside));
    }
    let fonts = crate::render::text::fonts_ready(choice.clone());
    let to_pipewire = Box::new(move |c: Command| commands.send(c).is_ok());
    let mut app = App::new(rx, to_pipewire, &settings, state, paths, notices);
    app.fonts = Some(fonts);
    app.choice = Some(choice);
    event_loop.run_app(&mut app).expect("the event loop");
}
