//! Small made-up graphs in `pw-dump`'s form, for the tests (P-6: nothing real in them).

#![allow(dead_code)]

use patchcord::engine::layout::Layout;
use patchcord::model::{Graph, Objects};
use patchcord::pipewire::{Command, Update};
use patchcord::render::picture::Picture;
use patchcord::ui::under_the_hood::UnderTheHood;
use serde_json::{Value, json};

/// The tests' own fontconfig: it knows only Inter and JetBrains Mono, the fonts the tests and
/// mockups are drawn with, kept in tests/fonts for them alone (INTEGRATION-DESKTOP-FONTS-01).
pub fn fonts_conf() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fonts/fonts.conf")
}

/// The fonts the tests' fontconfig chooses, as Patchcord's start chooses the system's.
pub fn choice() -> patchcord::render::fonts::Choice {
    static CHOICE: std::sync::OnceLock<patchcord::render::fonts::Choice> =
        std::sync::OnceLock::new();
    CHOICE
        .get_or_init(|| {
            patchcord::render::fonts::choose(Some(&fonts_conf()), None, None)
                .expect("the tests' fonts")
        })
        .clone()
}

/// The fonts chosen, as Patchcord chooses them at its start: text measured in them.
pub fn ready() {
    patchcord::render::text::measure_text(&choice());
}

/// The tests' fonts, ready to shape text.
pub fn font_system() -> glyphon::FontSystem {
    ready();
    patchcord::render::text::font_system_of(&choice())
}

/// The window the tests draw in, and Patchcord runs in.
pub const WINDOW: [f32; 2] = [1280.0, 800.0];

/// A graph laid out afresh, whole, and drawn.
pub fn picture(g: &Graph) -> (Layout, Picture) {
    ready();
    let layout = Layout::afresh_whole(g);
    let pic = Picture::of(g, &layout);
    (layout, pic)
}

/// The request a command was asked with.
pub fn request(c: &Command) -> u64 {
    match c {
        Command::Link { request, .. }
        | Command::Unlink { request, .. }
        | Command::Profile { request, .. }
        | Command::Route { request, .. }
        | Command::Default { request, .. } => *request,
        Command::Profiler(_) => panic!("not a request"),
    }
}

/// Under the hood shown, on `tab`.
pub fn under_the_hood_on(tab: &str) -> UnderTheHood {
    let mut panel = patchcord::config::State::default().under_the_hood;
    panel.on = true;
    panel.tab = tab.into();
    UnderTheHood::new(panel)
}

/// A graph built object by object.
pub struct Dump(pub Vec<Value>);

impl Dump {
    pub fn new() -> Dump {
        Dump(Vec::new())
    }
    pub fn object(mut self, id: u32, kind: &str, props: Value, info: Value) -> Dump {
        let mut i = info.as_object().cloned().unwrap_or_default();
        i.insert("props".into(), props);
        self.0
            .push(json!({ "id": id, "type": format!("PipeWire:Interface:{kind}"), "info": i }));
        self
    }
    pub fn client(self, id: u32, props: Value) -> Dump {
        self.object(id, "Client", props, json!({}))
    }
    pub fn node(self, id: u32, props: Value) -> Dump {
        self.object(id, "Node", props, json!({ "state": "suspended" }))
    }
    /// A node a driver runs now.
    pub fn running(self, id: u32, driver: Option<u32>, mut props: Value) -> Dump {
        if let Some(d) = driver {
            props["node.driver-id"] = json!(d);
        }
        self.object(id, "Node", props, json!({ "state": "running" }))
    }
    pub fn port(self, id: u32, node: u32, direction: &str, name: &str, media: Value) -> Dump {
        self.object(
            id,
            "Port",
            json!({ "node.id": node, "port.name": name }),
            json!({ "direction": direction, "params": { "EnumFormat": [media] } }),
        )
    }
    /// A port with properties of its own beside its node and name.
    pub fn port_with(self, id: u32, direction: &str, props: Value, media: Value) -> Dump {
        self.object(
            id,
            "Port",
            props,
            json!({ "direction": direction, "params": { "EnumFormat": [media] } }),
        )
    }
    /// An audio port with its channel position.
    pub fn audio(self, id: u32, node: u32, direction: &str, name: &str, channel: &str) -> Dump {
        self.object(
            id,
            "Port",
            json!({ "node.id": node, "port.name": name, "audio.channel": channel }),
            json!({ "direction": direction, "params": { "EnumFormat": [{ "mediaType": "audio", "mediaSubtype": "dsp" }] } }),
        )
    }
    pub fn link(self, id: u32, from: (u32, u32), to: (u32, u32), state: &str) -> Dump {
        self.object(id, "Link", json!({}), json!({ "output-node-id": from.0, "output-port-id": from.1, "input-node-id": to.0, "input-port-id": to.1, "state": state }))
    }
    pub fn objects(&self) -> Objects {
        ready();
        Objects::from_dump(&Value::Array(self.0.clone()).to_string()).unwrap()
    }
    pub fn graph(self) -> Graph {
        ready();
        let objects = Objects::from_dump(&Value::Array(self.0).to_string()).unwrap();
        Graph::from_objects(&objects, None)
    }
    /// The graph, with the client `own` as Patchcord's own.
    pub fn graph_with_own(self, own: u32) -> Graph {
        ready();
        let objects = Objects::from_dump(&Value::Array(self.0).to_string()).unwrap();
        Graph::from_objects(&objects, Some(own))
    }
}

/// The objects of one of the test graphs in tests/graphs.
pub fn test_objects(name: &str) -> Objects {
    ready();
    Objects::from_dump(&test_graph_text(name)).unwrap()
}

/// One of the test graphs in tests/graphs, as `pw-dump` writes it.
fn test_graph_text(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/graphs/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

/// One of the test graphs in tests/graphs, object by object.
pub fn test_dump(name: &str) -> Dump {
    ready();
    match serde_json::from_str(&test_graph_text(name)).unwrap() {
        Value::Array(objects) => Dump(objects),
        _ => panic!("{name}: not a list of objects"),
    }
}

/// One of the test graphs in tests/graphs.
pub fn test_graph(name: &str) -> Graph {
    Graph::from_objects(&test_objects(name), None)
}

/// The smallest rectangle round some points: left, top, right, bottom.
pub fn bounds(points: &[[f32; 2]]) -> [f32; 4] {
    points.iter().fold(
        [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
        |[l, t, r, b], p| [l.min(p[0]), t.min(p[1]), r.max(p[0]), b.max(p[1])],
    )
}

/// Two lengths the same, to a hundredth of a pixel.
pub fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

/// Patchcord without its window: PipeWire's objects sent to it, what it asks of PipeWire kept,
/// the user's mouse and keys given as the window would give them.
pub struct Running {
    pub app: patchcord::ui::App,
    updates: std::sync::mpsc::Sender<Update>,
    asked: std::rc::Rc<std::cell::RefCell<Vec<Command>>>,
}

impl Running {
    /// Patchcord shown, its window 1280 × 800, with the graph of `dump` read whole.
    pub fn new(dump: Dump) -> Running {
        Running::reading(dump, true)
    }

    /// Patchcord shown as `new` shows it, PipeWire having told its connection's client is `own`
    /// (MODEL-GRAPH-ORIGIN-01).
    pub fn owning(dump: Dump, own: u32) -> Running {
        let mut r = Running::new(dump);
        r.send(Update::Own(own));
        r
    }

    /// Patchcord shown with the objects of `dump`; with `whole` false, more yet to come, as
    /// while PipeWire's graph is first read.
    pub fn reading(dump: Dump, whole: bool) -> Running {
        Running::with(dump, whole, &patchcord::config::Settings::default())
    }

    /// Patchcord shown with the objects of `dump`, as `settings` say.
    pub fn with(dump: Dump, whole: bool, settings: &patchcord::config::Settings) -> Running {
        Running::saying(dump, whole, settings, Vec::new())
    }

    /// Patchcord shown as `with` shows it, saying `notices` once it shows.
    pub fn saying(
        dump: Dump,
        whole: bool,
        settings: &patchcord::config::Settings,
        notices: Vec<String>,
    ) -> Running {
        Running::started(dump, whole, settings, notices, None, true)
    }

    /// Patchcord shown as `new` shows it, its thread for PipeWire gone: nothing asked arrives.
    pub fn cut_off(dump: Dump) -> Running {
        Running::started(dump, true, &Default::default(), Vec::new(), None, false)
    }

    /// Patchcord shown with the objects of `dump`, its settings and state at `paths`.
    pub fn keeping(dump: Dump, paths: patchcord::config::Paths) -> Running {
        Running::started(
            dump,
            true,
            &Default::default(),
            Vec::new(),
            Some(paths),
            true,
        )
    }

    fn started(
        dump: Dump,
        whole: bool,
        settings: &patchcord::config::Settings,
        notices: Vec<String>,
        paths: Option<patchcord::config::Paths>,
        answers: bool,
    ) -> Running {
        ready();
        use patchcord::config::State;
        let (updates, receiver) = std::sync::mpsc::channel();
        let asked = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let kept = asked.clone();
        let to_pipewire = Box::new(move |c| {
            kept.borrow_mut().push(c);
            answers
        });
        let app = patchcord::ui::App::new(
            receiver,
            to_pipewire,
            settings,
            State::default(),
            paths,
            notices,
        );
        let mut running = Running {
            app,
            updates,
            asked,
        };
        running.app.resized(WINDOW, 1.0);
        for object in dump.0 {
            running.updates.send(Update::Put(object)).unwrap();
        }
        // read whole, as PipeWire's thread tells once it is
        if whole {
            running.updates.send(Update::Connected).unwrap();
        }
        running.settle();
        running.app.take_frame();
        running.asked();
        running
    }

    /// What PipeWire sent taken in, as the window does when woken, then settled.
    pub fn send(&mut self, update: Update) {
        self.updates.send(update).unwrap();
        self.settle();
    }

    /// Sent by PipeWire, not yet taken in.
    pub fn arrives(&mut self, update: Update) {
        self.updates.send(update).unwrap();
    }

    pub fn settle(&mut self) {
        self.app.take_updates();
        self.app.settle(std::time::Instant::now());
    }

    /// A frame of what the window shows over the graph (the panels, the find field, the
    /// messages), its text measured as JetBrains Mono's advance would: 0.6 of its size a letter.
    pub fn draw(&mut self) -> patchcord::render::picture::Picture {
        let window = WINDOW;
        self.app.window_picture(&mut Measure, window)
    }

    /// The window resized to `window`, and drawn at that size.
    #[allow(dead_code)]
    pub fn draw_in(&mut self, window: [f32; 2]) -> patchcord::render::picture::Picture {
        self.app.resized(window, 1.0);
        self.app.window_picture(&mut Measure, window)
    }

    /// What was asked of PipeWire since the last look.
    pub fn asked(&mut self) -> Vec<Command> {
        self.asked.borrow_mut().drain(..).collect()
    }

    /// A point of the scene, where it is in the window.
    pub fn in_window(&self, scene: [f32; 2]) -> [f32; 2] {
        self.app.view().to_window(scene)
    }

    /// A port's dot, in the window.
    pub fn dot(&self, port: u32) -> [f32; 2] {
        let layout = self.app.layout().unwrap();
        self.in_window(
            patchcord::engine::geometry::port_dot(self.app.graph(), layout, port).unwrap(),
        )
    }

    /// The middle of a link's line, in the window.
    pub fn link_middle(&self, link: u32) -> [f32; 2] {
        use patchcord::engine::geometry::{link_curve_of, on_curve};
        let layout = self.app.layout().unwrap();
        let curve = link_curve_of(self.app.graph(), layout, link).unwrap();
        self.in_window(on_curve(&curve, 0.5))
    }

    pub fn click(&mut self, at: [f32; 2]) {
        self.app.pointer_moved(at);
        self.app.press();
        self.app.release();
    }

    /// Pressed at `from`, moved to `to` in a few steps, still held.
    pub fn press_and_move(&mut self, from: [f32; 2], to: [f32; 2]) {
        self.app.pointer_moved(from);
        self.app.press();
        for k in 1..=4 {
            let t = k as f32 / 4.0;
            self.app.pointer_moved([
                from[0] + (to[0] - from[0]) * t,
                from[1] + (to[1] - from[1]) * t,
            ]);
        }
    }

    pub fn drag(&mut self, from: [f32; 2], to: [f32; 2]) {
        self.press_and_move(from, to);
        self.app.release();
    }

    /// A key that types `text`, with Ctrl and Shift as given.
    pub fn key(&mut self, text: &str, ctrl: bool, shift: bool) -> bool {
        use winit::keyboard::{Key, ModifiersState};
        let mut m = ModifiersState::empty();
        m.set(ModifiersState::CONTROL, ctrl);
        m.set(ModifiersState::SHIFT, shift);
        self.app.set_modifiers(m);
        let typed = (!ctrl).then_some(text);
        let quits = self
            .app
            .key(&Key::Character(text.into()), unidentified(), typed, false);
        self.app.set_modifiers(ModifiersState::empty());
        quits
    }

    /// A key at a place on the keyboard that types `text` in the layout in use, with Ctrl and
    /// Shift as given: `key_at("я", KeyCode::KeyZ, ..)` is a Ukrainian layout's «я».
    pub fn key_at(
        &mut self,
        text: &str,
        at: winit::keyboard::KeyCode,
        ctrl: bool,
        shift: bool,
    ) -> bool {
        use winit::keyboard::{Key, ModifiersState, PhysicalKey};
        let mut m = ModifiersState::empty();
        m.set(ModifiersState::CONTROL, ctrl);
        m.set(ModifiersState::SHIFT, shift);
        self.app.set_modifiers(m);
        let typed = (!ctrl).then_some(text);
        let quits = self.app.key(
            &Key::Character(text.into()),
            PhysicalKey::Code(at),
            typed,
            false,
        );
        self.app.set_modifiers(ModifiersState::empty());
        quits
    }

    /// A key held: pressed, then repeated `times` as the desktop repeats it.
    pub fn held(&mut self, key: winit::keyboard::Key, ctrl: bool, times: usize) {
        use winit::keyboard::ModifiersState;
        let mut m = ModifiersState::empty();
        m.set(ModifiersState::CONTROL, ctrl);
        self.app.set_modifiers(m);
        let typed = match (&key, ctrl) {
            (winit::keyboard::Key::Character(c), false) => Some(c.to_string()),
            _ => None,
        };
        for k in 0..=times {
            self.app.key(&key, unidentified(), typed.as_deref(), k > 0);
        }
        self.app.set_modifiers(ModifiersState::empty());
    }

    /// A key with a name: Escape, Delete, Enter, Backspace.
    pub fn named(&mut self, key: winit::keyboard::NamedKey) {
        self.app.key(
            &winit::keyboard::Key::Named(key),
            unidentified(),
            None,
            false,
        );
    }
}

/// A key whose place on the keyboard isn't known: answered as its layout names it.
fn unidentified() -> winit::keyboard::PhysicalKey {
    winit::keyboard::PhysicalKey::Unidentified(winit::keyboard::NativeKeyCode::Unidentified)
}

/// Text measured without shaping: every letter `MEASURE_ADVANCE` of its size wide.
pub struct Measure;

/// JetBrains Mono's advance, 600 of 1000: the tests' stand-in for a shaped width.
pub const MEASURE_ADVANCE: f32 = 0.6;

impl patchcord::ui::TextMeasure for Measure {
    fn measure(&mut self, text: &str, _: patchcord::render::picture::Face, size: f32) -> f32 {
        text.chars().count() as f32 * size * MEASURE_ADVANCE
    }
    fn lines(
        &mut self,
        text: &str,
        _: patchcord::render::picture::Face,
        size: f32,
        width: f32,
    ) -> usize {
        ((text.chars().count() as f32 * size * MEASURE_ADVANCE / width.max(1.0)).ceil() as usize)
            .max(1)
    }
}

/// A program playing into a sink, a recorder of the sink's monitor, a node linked to nothing.
pub fn playing_and_recorded() -> Graph {
    Dump::new()
        .client(9, json!({ "application.name": "Teams for Linux" }))
        .running(10, Some(10), json!({ "device.id": 1, "media.class": "Audio/Sink", "node.description": "Speakers" }))
        .audio(11, 10, "input", "playback_FL", "FL")
        .audio(12, 10, "output", "monitor_FL", "FL")
        .running(20, Some(10), json!({ "media.class": "Stream/Output/Audio", "client.id": 9, "media.name": "A call" }))
        .audio(21, 20, "output", "output_FL", "FL")
        .running(30, Some(10), json!({ "media.class": "Stream/Input/Audio", "client.id": 9 }))
        .audio(31, 30, "input", "input_FL", "FL")
        .link(40, (20, 21), (10, 11), "active")
        .link(41, (10, 12), (30, 31), "active")
        .node(50, json!({ "device.id": 2, "media.class": "Audio/Source", "node.description": "Microphone" }))
        .audio(51, 50, "output", "capture_MONO", "MONO")
        .graph()
}
