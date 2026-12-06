//! The window: PipeWire's changes in, the user's mouse and keys, frames out.

mod actions;
mod find;
pub mod inspector;
pub mod messages;
pub mod sheet;
pub mod under_the_hood;

use crate::config::{self, Paths, Settings, State};
use crate::engine::geometry::BLOCK_WIDTH;
use crate::engine::hit::hit;
use crate::engine::layout::Layout;
use crate::engine::link::{Ends, History};
use crate::engine::select::{self, Focus, Selection};
use crate::engine::view::View;
use crate::model::{Graph, Kind, Objects};
use crate::pipewire::events::Event;
use crate::pipewire::{self, Command, Update};
use crate::render::Renderer;
use crate::render::picture::{Face, Look, Owner, Picture, closed, rounded_rect};
use crate::tokens::{AREA_LINE, Colour, EVENTS_KEPT, TEXT};
use actions::{Carrying, Pending};
use find::Find;
use inspector::Inspector;
use messages::Messages;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};
use under_the_hood::UnderTheHood;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::platform::wayland::WindowAttributesExtWayland;
use winit::window::{CursorIcon, Window, WindowId};

/// The application's id (INTEGRATION-DESKTOP-ENTRY-01).
pub const APP_ID: &str = "io.github.bewzaalex.Patchcord";

/// One wheel step (120) zooms by this much (BEHAVIOR-ENGINE-NAV-01).
const WHEEL: f32 = 1.0015;
/// Ctrl+= and Ctrl+-: as one wheel step.
const KEY_ZOOM: f32 = 1.197;
/// A press that moves less than this is a click, not a drag.
const DRAG_FROM: f32 = 4.0;
/// A tooltip: below and right of the pointer; its ground, as the approved mockup has it.
const TIP_OFFSET: [f32; 2] = [14.0, 18.0];
const TIP_GROUND: Colour = Colour([0.059, 0.063, 0.075]);

/// The PipeWire thread has something.
#[derive(Debug)]
struct PipeWireChanged;

struct Surface {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
}

struct App {
    updates: Receiver<Update>,
    objects: Objects,
    graph: Graph,
    layout: Option<Layout>,
    view: View,
    /// Laid out afresh and fit, the first time there is a graph to show (BEHAVIOR-ENGINE-NAV-04).
    fitted: bool,
    changed: bool,
    surface: Option<Surface>,
    cursor: [f32; 2],
    press: Option<[f32; 2]>,
    dragging: bool,
    modifiers: ModifiersState,
    selection: Option<Selection>,
    find: Option<Find>,
    /// The whole of a cut name under the pointer.
    tip: Option<String>,
    /// What the press was on, to tell a link carried from the graph moved.
    press_on: Option<Selection>,
    carrying: Option<Carrying>,
    commands: ::pipewire::channel::Sender<Command>,
    next_request: u64,
    pending: HashMap<u64, Pending>,
    /// Links Patchcord made, watched until they settle, to say if PipeWire puts one in error.
    made: HashMap<u32, Ends>,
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
    /// What PipeWire reported, the last `events-kept` of it (UI-ENGINE-UTH-05).
    events: VecDeque<Event>,
    /// The profiler's latest cycle of each driver (UI-ENGINE-UTH-04), and whether it is
    /// listened to.
    profile: under_the_hood::Profile,
    profiler_on: bool,
    /// The pointer shown now.
    pointer: CursorIcon,
    /// Why PipeWire's connection was lost, once it is.
    lost: Option<String>,
    /// `text.hinting` (INTEGRATION-DESKTOP-FONTS-02).
    text_hinting: bool,
    /// `render.smoothing` (INTEGRATION-DESKTOP-RENDER-02).
    render_smoothing: bool,
    /// The fonts being made ready, until the renderer takes them.
    fonts: Option<std::thread::JoinHandle<glyphon::FontSystem>>,
}

impl App {
    fn window_size(&self) -> [f32; 2] {
        self.surface.as_ref().map_or([1.0, 1.0], |s| {
            let size = s
                .window
                .inner_size()
                .to_logical::<f32>(s.window.scale_factor());
            [size.width, size.height]
        })
    }

    /// The part of the window the graph is seen in: all of it but the panels.
    fn graph_size(&self) -> [f32; 2] {
        let [w, h] = self.window_size();
        [
            w - self.inspector.width(w),
            h - self.under_the_hood.height(h),
        ]
    }

    /// Whether a point of the window is on the graph, not on a panel.
    fn on_graph(&self, p: [f32; 2]) -> bool {
        let [w, h] = self.graph_size();
        p[0] < w && p[1] < h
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
    fn set_pointer(&mut self, at: [f32; 2]) {
        let icon = if self.inspector.resizes(at) {
            CursorIcon::EwResize
        } else if self.under_the_hood.resizes(at) {
            CursorIcon::NsResize
        } else {
            CursorIcon::Default
        };
        if icon != self.pointer {
            self.pointer = icon;
            if let Some(s) = &self.surface {
                s.window.set_cursor(icon);
            }
        }
    }

    fn redraw(&self) {
        if let Some(s) = &self.surface {
            s.window.request_redraw();
        }
    }

    /// Patchcord's own client: the one in this process.
    fn own_client(&self) -> Option<u32> {
        let me = std::process::id().to_string();
        self.objects
            .of(Kind::Client)
            .find(|c| c.prop("application.process.id").as_deref() == Some(me.as_str()))
            .map(|c| c.id)
    }

    /// What PipeWire sent since the last look, taken in all at once (UI-ENGINE-SHOWN-05, 07).
    fn take_updates(&mut self) {
        while let Ok(update) = self.updates.try_recv() {
            match update {
                // an event changes no object: only what Under the hood shows
                Update::Event(event) => {
                    if self.events.len() == EVENTS_KEPT {
                        self.events.pop_front();
                    }
                    self.events.push_back(event);
                    if self.under_the_hood.panel.on {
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
                Update::Put(object) => self.objects.put(object),
                Update::Remove(id) => self.objects.remove(id),
                Update::Gone(why) => self.lost(why),
                Update::Connected => self.connected(),
                Update::Done { request, result } => self.done(request, result),
            }
            self.changed = true;
        }
    }

    /// Connected to PipeWire again, the graph read afresh: changes can be made again; the loss's
    /// message goes, and the user is told (INTEGRATION-PIPEWIRE-LOST-01, UI-MESSAGES-TEXT-11).
    fn connected(&mut self) {
        if let Some(reason) = self.lost.take() {
            self.messages.withdraw(&messages::lost_text(&reason));
            self.messages.notice(messages::connected_text());
        }
        self.redraw();
    }

    /// PipeWire's connection lost: said once (UI-MESSAGES-TEXT-10); what is shown stays as it
    /// was, and nothing more can be asked of PipeWire.
    fn lost(&mut self, reason: String) {
        if self.lost.is_none() {
            self.messages.error(messages::lost_text(&reason));
            self.lost = Some(reason);
            self.redraw();
        }
    }

    /// The profiler listened to only while Under the hood shows PW-TOP or PROBLEMS
    /// (UI-ENGINE-UTH-04): asked of PipeWire's thread when that changes; what it told is
    /// forgotten when it is no longer listened to.
    fn listen_to_profiler(&mut self) {
        let uth = &self.under_the_hood.panel;
        let wanted = uth.on && (uth.tab == "pw-top" || uth.tab == "problems");
        if wanted == self.profiler_on {
            return;
        }
        self.profiler_on = wanted;
        if !wanted {
            self.profile.clear();
        }
        let _ = self.commands.send(Command::Profiler(wanted));
    }

    /// The graph, its layout and its picture again, after a change.
    fn rebuild(&mut self) {
        self.graph = Graph::from_objects(&self.objects, self.own_client());
        let layout = match &self.layout {
            Some(old) if self.fitted => old.update(&self.graph),
            _ => Layout::afresh(&self.graph),
        };
        if !self.fitted && !layout.places.is_empty() {
            self.view.fit(layout.size(), self.graph_size());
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
        if self
            .carrying
            .as_ref()
            .is_some_and(|c| !self.graph.ports.contains_key(&c.from()))
        {
            self.carrying = None;
        }
        self.watch_made_links();
        self.refocus();
    }

    /// The looks again for what is selected or found.
    fn refocus(&mut self) {
        let Some(layout) = &self.layout else { return };
        if let Some(f) = &mut self.find {
            f.matches = select::find(&self.graph, layout.places.keys().copied(), &f.text);
        }
        let focus = match (&self.carrying, self.selection, &self.find) {
            (Some(c), _, _) => Focus::of_carry(&self.graph, c.from(), c.takers(), c.moving()),
            (None, Some(s), _) => Focus::of_selection(&self.graph, s),
            (None, None, Some(f)) if !f.text.is_empty() => Focus::of_search(&f.matches),
            _ => Focus::default(),
        };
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
        let window = self.graph_size();
        let (left, top) = (
            place.x * self.view.zoom + self.view.pan[0],
            place.y * self.view.zoom + self.view.pan[1],
        );
        let (right, bottom) = (
            left + BLOCK_WIDTH * self.view.zoom,
            top + place.height * self.view.zoom,
        );
        if left < 0.0 || top < 0.0 || right > window[0] || bottom > window[1] {
            let middle = [place.x + BLOCK_WIDTH / 2.0, place.y + place.height / 2.0];
            self.view.pan = [
                window[0] / 2.0 - middle[0] * self.view.zoom,
                window[1] / 2.0 - middle[1] * self.view.zoom,
            ];
        }
    }

    /// A click selects what is under the pointer; on an empty place, nothing (BEHAVIOR-ENGINE-SELECT-01, 02).
    fn click(&mut self, at: [f32; 2]) {
        let Some(layout) = &self.layout else { return };
        let under = hit(&self.graph, layout, self.view.to_scene(at), self.selection);
        self.select(under);
    }

    fn open_find(&mut self) {
        if self.find.is_none() {
            self.find = Some(Find::default());
        }
        if let Some(s) = &self.surface {
            s.window.set_ime_allowed(true);
        }
        self.refocus();
    }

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
            Key::Character(c) if ctrl && c.eq_ignore_ascii_case("z") => {
                f.undo();
                self.selection = None;
                self.refocus();
            }
            Key::Character(c) if ctrl && c.eq_ignore_ascii_case("f") => {}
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

    /// A key in Engine's graph (spec/behavior/keys.md, «Engine / the graph»).
    fn graph_key(&mut self, key: &Key) {
        let window = self.graph_size();
        let ctrl = self.modifiers.control_key();
        match key {
            Key::Named(NamedKey::Escape) => self.select(None),
            Key::Named(NamedKey::Delete) => self.delete(),
            Key::Character(c) if ctrl && c.eq_ignore_ascii_case("z") => {
                self.undo(self.modifiers.shift_key())
            }
            // A: laid out afresh, on the user's asking (BEHAVIOR-ENGINE-RELAYOUT-01)
            Key::Character(c) if !ctrl && c.eq_ignore_ascii_case("a") => {
                let layout = Layout::afresh(&self.graph);
                if let Some(s) = &mut self.surface {
                    s.renderer.set_picture(Picture::of(&self.graph, &layout));
                }
                self.layout = Some(layout);
                self.refocus();
            }
            Key::Character(c) if ctrl && c.eq_ignore_ascii_case("f") => self.open_find(),
            Key::Character(c) if !ctrl && c.eq_ignore_ascii_case("f") => {
                if let Some(l) = &self.layout {
                    self.view.fit(l.size(), window);
                }
            }
            Key::Character(c) if ctrl && c == "0" => self.view.actual_size(window),
            // I: the inspector on and off (BEHAVIOR-ENGINE-INSPECT-01)
            Key::Character(c) if !ctrl && c.eq_ignore_ascii_case("i") => self.inspector.toggle(),
            // U: Under the hood on and off (BEHAVIOR-ENGINE-UTH-01)
            Key::Character(c) if !ctrl && c.eq_ignore_ascii_case("u") => {
                self.under_the_hood.toggle()
            }
            Key::Character(c) if ctrl && (c == "=" || c == "+") => self
                .view
                .zoom_at([window[0] / 2.0, window[1] / 2.0], KEY_ZOOM),
            Key::Character(c) if ctrl && c == "-" => self
                .view
                .zoom_at([window[0] / 2.0, window[1] / 2.0], 1.0 / KEY_ZOOM),
            _ => return,
        }
        self.redraw();
    }

    /// What the window shows over the graph: the find field, a tooltip, the messages.
    /// The surface is out of `self` while this is drawn, so the window's size is passed in.
    fn window_picture(&mut self, renderer: &mut Renderer, window: [f32; 2]) -> Picture {
        let mut pic = Picture::default();
        let under = self.under_the_hood.place(window);
        let id = self.selected_id();
        self.under_the_hood.draw(
            &mut pic,
            under,
            &self.objects,
            &self.events,
            &self.profile,
            id,
        );
        let place = self.inspector.place(window, under[1]);
        let mut note_lines =
            |text: &str, width: f32| renderer.lines(text, Face::Sans, inspector::NOTE_SIZE, width);
        self.inspector.draw(
            &mut pic,
            &mut note_lines,
            place,
            &self.objects,
            &self.graph,
            id,
        );
        if let Some(f) = &self.find {
            f.draw(&mut pic, renderer);
        }
        // the messages above Under the hood (UI-MESSAGES-TOAST-01)
        let mut lines =
            |text: &str, width: f32| renderer.lines(text, Face::Sans, messages::SIZE, width);
        self.messages
            .draw(&mut pic, &mut lines, [window[0], under[1]], Instant::now());
        if let Some(tip) = &self.tip {
            let width = renderer.measure(tip, Face::Sans, 11.0) + 20.0;
            let [x, y] = [
                self.cursor[0] + TIP_OFFSET[0],
                self.cursor[1] + TIP_OFFSET[1],
            ];
            let ground = pic.plain(Look::solid(TIP_GROUND));
            pic.fan(&rounded_rect(x, y, width, 22.0, 4.0), ground);
            let edge = pic.plain(Look::solid(AREA_LINE));
            pic.line(&closed(rounded_rect(x, y, width, 22.0, 4.0)), 1.0, edge);
            pic.label(
                tip,
                Face::Sans,
                11.0,
                TEXT,
                [x + 10.0, y + 15.0],
                width,
                Owner::Nobody,
                false,
            );
        }
        pic
    }
}

impl ApplicationHandler<PipeWireChanged> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.surface.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("Patchcord")
            .with_inner_size(LogicalSize::new(1280.0, 800.0))
            .with_name(APP_ID, "");
        let window = Arc::new(event_loop.create_window(attributes).expect("a window"));
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(
                Box::new(event_loop.owned_display_handle()),
            ));
        let surface = instance
            .create_surface(window.clone())
            .expect("a surface to draw on");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .expect("a GPU, or lavapipe");
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            memory_hints: crate::render::MEMORY_HINTS,
            ..Default::default()
        }))
        .expect("a device");
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("a surface format");
        // colours as they are, blended as the mockups blend them
        config.format = config.format.remove_srgb_suffix();
        config.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&device, &config);
        let fonts = match self.fonts.take().map(|f| f.join()) {
            Some(Ok(fonts)) => fonts,
            _ => crate::render::text::font_system(),
        };
        let renderer = Renderer::with_fonts(
            device,
            queue,
            config.format,
            fonts,
            self.text_hinting,
            self.render_smoothing,
        );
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
        self.state.inspector = self.inspector.panel.clone();
        self.state.under_the_hood = self.under_the_hood.panel.clone();
        if let Some(paths) = &self.paths
            && let Err(e) = self.state.write(&paths.state)
        {
            eprintln!("Patchcord can't write {}: {e}", paths.state.display());
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if std::mem::take(&mut self.changed) {
            self.rebuild();
        }
        self.listen_to_profiler();
        // frames only while something moves by itself: a carried link at the edge, a notice's ring
        let now = Instant::now();
        let mut next = None;
        if self.edge_scroll() {
            next = Some(now + Duration::from_millis(16));
        }
        if self.messages.tick(self.cursor, now) {
            self.redraw();
        }
        if self.messages.running() {
            self.redraw();
            // a frame each 16 ms, so the ring's arc moves smoothly
            next = next.or(Some(now + Duration::from_millis(16)));
        }
        event_loop.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(s) = &mut self.surface {
                    s.config.width = size.width.max(1);
                    s.config.height = size.height.max(1);
                    s.surface.configure(s.renderer.device(), &s.config);
                }
                self.redraw();
            }
            WindowEvent::ScaleFactorChanged { .. } => self.redraw(),
            WindowEvent::ModifiersChanged(m) => self.modifiers = m.state(),
            WindowEvent::CursorMoved { position, .. } => {
                let scale = self
                    .surface
                    .as_ref()
                    .map_or(1.0, |s| s.window.scale_factor()) as f32;
                let at = [position.x as f32 / scale, position.y as f32 / scale];
                let moved = [at[0] - self.cursor[0], at[1] - self.cursor[1]];
                self.cursor = at;
                self.set_pointer(at);
                let window = self.window_size();
                if self.inspector.drag_to(at, window) || self.under_the_hood.drag_to(at, window) {
                    self.redraw();
                    return;
                }
                if let Some(from) = self.press {
                    if !self.dragging
                        && (at[0] - from[0]).abs() + (at[1] - from[1]).abs() > DRAG_FROM
                    {
                        self.dragging = true;
                        // pressed on a port: a link carried; on an empty place: the graph moved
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
                // the pointer changes nothing but the tooltips (UI-ENGINE-SELECT-04)
                let tip = if self.press.is_some() || !self.on_graph(at) {
                    None
                } else {
                    self.surface
                        .as_ref()
                        .and_then(|s| s.renderer.tip_at(at, &self.view))
                };
                if tip.is_some() || self.tip.is_some() {
                    self.tip = tip;
                    self.redraw();
                }
            }
            WindowEvent::CursorLeft { .. } => {
                if self.tip.take().is_some() {
                    self.redraw();
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => match state {
                ElementState::Pressed => {
                    if self.messages.click(self.cursor) || self.inspector.press(self.cursor) {
                        self.redraw();
                        return;
                    }
                    match self.under_the_hood.press(self.cursor) {
                        under_the_hood::Press::Missed => {}
                        under_the_hood::Press::Taken => {
                            self.redraw();
                            return;
                        }
                        under_the_hood::Press::Select(id) => {
                            self.select_object(id);
                            self.redraw();
                            return;
                        }
                    }
                    self.press = Some(self.cursor);
                    self.dragging = false;
                    self.press_on = self.layout.as_ref().and_then(|l| {
                        hit(
                            &self.graph,
                            l,
                            self.view.to_scene(self.cursor),
                            self.selection,
                        )
                    });
                }
                ElementState::Released => {
                    if self.inspector.release() | self.under_the_hood.release() {
                        self.set_pointer(self.cursor);
                        return;
                    }
                    if self.carrying.is_some() {
                        self.let_go();
                    } else if self.press.is_some() && !self.dragging {
                        self.click(self.cursor);
                    }
                    self.press = None;
                }
            },
            WindowEvent::MouseWheel { delta, .. } => {
                let (on_inspector, on_under) = (
                    self.inspector.over(self.cursor),
                    self.under_the_hood.over(self.cursor),
                );
                if on_inspector || on_under {
                    let scale = self
                        .surface
                        .as_ref()
                        .map_or(1.0, |s| s.window.scale_factor());
                    let (lines, pixels) = match delta {
                        MouseScrollDelta::LineDelta(_, y) => (y, 0.0),
                        MouseScrollDelta::PixelDelta(p) => (0.0, -(p.y / scale) as f32),
                    };
                    if on_inspector {
                        self.inspector.wheel(lines, pixels);
                    } else {
                        self.under_the_hood.wheel(lines, pixels);
                    }
                    self.redraw();
                    return;
                }
                match delta {
                    // a wheel's steps zoom about the pointer; a touchpad's swipe moves the graph
                    MouseScrollDelta::LineDelta(_, y) => {
                        self.view.zoom_at(self.cursor, WHEEL.powf(y * 120.0))
                    }
                    MouseScrollDelta::PixelDelta(p) => {
                        let scale = self
                            .surface
                            .as_ref()
                            .map_or(1.0, |s| s.window.scale_factor());
                        self.view
                            .move_by([(p.x / scale) as f32, (p.y / scale) as f32]);
                    }
                }
                self.tip = None;
                self.redraw();
            }
            WindowEvent::PinchGesture { delta, .. } if self.on_graph(self.cursor) => {
                self.view.zoom_at(self.cursor, 1.0 + delta as f32);
                self.redraw();
            }
            WindowEvent::Ime(Ime::Preedit(text, _)) => {
                if let Some(f) = &mut self.find {
                    f.preedit = text;
                    self.redraw();
                }
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                if let Some(f) = &mut self.find {
                    f.preedit.clear();
                    f.type_text(&text);
                    self.selection = None;
                    self.refocus();
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                // anywhere, even with a link carried or the find field open: Ctrl+Q quits as
                // closing the window does; nothing carried is made (spec/behavior/keys.md)
                if quits(&event.logical_key, self.modifiers) {
                    event_loop.exit();
                    return;
                }
                // a link carried: Esc drops it (spec/behavior/keys.md, «Engine / a link carried»)
                if self.carrying.is_some() {
                    if event.logical_key == Key::Named(NamedKey::Escape) {
                        self.drop_carry();
                    }
                } else if !self.find_key(&event.logical_key, event.text.as_deref()) {
                    self.graph_key(&event.logical_key);
                }
            }
            WindowEvent::RedrawRequested => {
                // the surface taken out a moment, so the window's picture can measure its text
                let window = self.window_size();
                let Some(mut s) = self.surface.take() else {
                    return;
                };
                let picture = self.window_picture(&mut s.renderer, window);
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

/// Runs Patchcord until its window is closed. Wayland only (INTEGRATION-DESKTOP-WINDOW-01).
/// Whether a key quits Patchcord: Ctrl+Q, wherever the keyboard is
/// (INTEGRATION-DESKTOP-WINDOW-02).
pub fn quits(key: &Key, modifiers: ModifiersState) -> bool {
    matches!(key, Key::Character(c) if c.eq_ignore_ascii_case("q")) && modifiers.control_key()
}

pub fn run() {
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        eprintln!("Patchcord needs Wayland: WAYLAND_DISPLAY is not set.");
        std::process::exit(1);
    }
    let fonts = crate::render::text::fonts_ready();
    let event_loop = EventLoop::<PipeWireChanged>::with_user_event()
        .build()
        .expect("an event loop");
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
    let mut messages = Messages::new(settings.message_time);
    for n in notices {
        messages.notice(n);
    }
    let mut app = App {
        updates: rx,
        objects: Objects::default(),
        graph: Graph::default(),
        layout: None,
        view: View::default(),
        fitted: false,
        changed: false,
        surface: None,
        cursor: [0.0, 0.0],
        press: None,
        dragging: false,
        modifiers: ModifiersState::empty(),
        selection: None,
        find: None,
        tip: None,
        press_on: None,
        carrying: None,
        commands,
        next_request: 0,
        pending: HashMap::new(),
        made: HashMap::new(),
        history: History::new(settings.undo_steps),
        messages,
        select_when_seen: None,
        paths,
        inspector: Inspector::new(state.inspector.clone()),
        under_the_hood: UnderTheHood::new(state.under_the_hood.clone()),
        events: VecDeque::new(),
        profile: under_the_hood::Profile::new(),
        profiler_on: false,
        pointer: CursorIcon::Default,
        lost: None,
        fonts: Some(fonts),
        text_hinting: settings.text_hinting,
        render_smoothing: settings.render_smoothing,
        state,
    };
    event_loop.run_app(&mut app).expect("the event loop");
}
