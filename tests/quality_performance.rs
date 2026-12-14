//! Patchcord's budgets (spec/quality/performance.md), measured without a window: the program's
//! own parts (the graph, its layout, the renderer, the panels) put together here and drawn into
//! a texture, the GPU waited for after each frame. What a window adds (the compositor, the
//! connection to PipeWire, the event loop) is not in these figures; the load at rest,
//! QUALITY-PERFORMANCE-IDLE-01, is measured on the running program instead. Each test prints the machine it ran on
//! (QUALITY-PERFORMANCE-GRAPH-02). Ignored by default: they need a GPU and are run in release:
//! `cargo test --release --test quality_performance -- --ignored --nocapture --test-threads 1`.

mod common;

use patchcord::config::State;
use patchcord::engine::layout::Layout;
use patchcord::engine::link::takers;
use patchcord::engine::select::{Focus, Selection};
use patchcord::engine::view::View;
use patchcord::model::{Graph, Objects};
use patchcord::render::Renderer;
use patchcord::render::picture::{Face, Picture};
use patchcord::ui::devices::Devices;
use patchcord::ui::inspector::{self, Inspector};
use patchcord::ui::under_the_hood::{Profile, UnderTheHood};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// The reference machine's screen (QUALITY-PERFORMANCE-GRAPH-02) and its scale.
const SCREEN: [u32; 2] = [2560, 1600];
const SCALE: f32 = 1.7;
/// `frame-time`, `frame-time-soft`, `frame-time-soft-smoothed`, `soft-window`, `start-time`, `memory-anon`, `gpu-memory`,
/// `memory-drift`, `drift-span` (spec/tokens.md).
const FRAME_TIME: Duration = Duration::from_millis(16);
const FRAME_TIME_SOFT: Duration = Duration::from_millis(33);
const FRAME_TIME_SOFT_SMOOTHED: Duration = Duration::from_millis(45);
const SOFT_WINDOW: [u32; 2] = [1920, 1080];
const START_TIME: Duration = Duration::from_millis(500);
const MEMORY_ANON: f64 = 64.0;
const GPU_MEMORY: f64 = 192.0;
const MEMORY_DRIFT: f64 = 10.0;
const DRIFT_SPAN: Duration = Duration::from_secs(3600);
/// The first frames make what later ones reuse; they are the start's, not a frame's.
const WARM_UP: usize = 2;

/// The GPU to draw on, the hardware one or the software renderer (lavapipe): its device and
/// queue, and its name.
fn device(software: bool) -> (wgpu::Device, wgpu::Queue, String) {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapters = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
    let adapter = adapters
        .into_iter()
        .find(|a| (a.get_info().device_type == wgpu::DeviceType::Cpu) == software)
        .expect(if software { "lavapipe" } else { "a GPU" });
    let name = adapter.get_info().name;
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        memory_hints: patchcord::render::MEMORY_HINTS,
        ..Default::default()
    }))
    .unwrap();
    (device, queue, name)
}

/// A renderer on that GPU, smoothed or not (`render.smoothing`, QUALITY-PERFORMANCE-FRAME-02).
fn renderer(software: bool, smoothed: bool) -> (Renderer, String) {
    let (device, queue, name) = device(software);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let fonts = common::font_system();
    (
        Renderer::with_fonts(device, queue, format, fonts, false, smoothed),
        name,
    )
}

/// The machine a measurement ran on (QUALITY-PERFORMANCE-GRAPH-02).
fn machine(gpu: &str) -> String {
    let cpu = std::fs::read_to_string("/proc/cpuinfo")
        .unwrap_or_default()
        .lines()
        .find_map(|l| {
            l.strip_prefix("model name")
                .map(|m| m.trim_start_matches([' ', '\t', ':']).to_string())
        })
        .unwrap_or_default();
    format!("{cpu}; {gpu}")
}

/// A frame drawn into a texture the window's size, and waited for: how long it took.
fn frame(renderer: &mut Renderer, size: [u32; 2], view: &View, window: Picture) -> Duration {
    let started = Instant::now();
    let texture = renderer.device().create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    renderer.draw(
        &texture.create_view(&Default::default()),
        size,
        SCALE,
        view,
        window,
    );
    renderer
        .device()
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    started.elapsed()
}

/// What the window shows over the graph: the inspector on the selection's params, Under the hood
/// on its objects, Devices with its shadow; drawn as the program draws them each frame.
struct Panels {
    inspector: Inspector,
    under: UnderTheHood,
    devices: Devices,
}

impl Panels {
    /// Open on a scene: Devices lists its devices, as after the graph is read.
    fn open(scene: &Scene) -> Panels {
        let state = State::default();
        let mut panel = state.inspector;
        panel.on = true;
        panel.tab = "params".into();
        let mut under = state.under_the_hood;
        under.on = true;
        under.tab = "objects".into();
        Panels {
            inspector: Inspector::new(panel),
            under: UnderTheHood::new(under),
            devices: {
                let mut d = Devices::new(true, true);
                d.refresh(&scene.objects, &scene.graph);
                d
            },
        }
    }

    fn picture(
        &mut self,
        renderer: &mut Renderer,
        size: [u32; 2],
        objects: &Objects,
        graph: &Graph,
        selected: Option<u32>,
    ) -> Picture {
        let window = [size[0] as f32 / SCALE, size[1] as f32 / SCALE];
        let mut pic = Picture::default();
        let graph_width = window[0] - self.inspector.width(window[0]);
        let top = self.devices.band(graph_width, window[1]);
        let under = self
            .under
            .place(window, patchcord::tokens::TOOLBAR_HEIGHT + top);
        let place = self.inspector.place(window, top, under[1]);
        // the graph's room lit, first, as the program draws it (UI-ENGINE-LIGHT-01)
        pic.lit([0.0, top, graph_width, under[1] - top]);
        // the panels' one shadow first, under them all, as the program draws it (UI-ENGINE-LINE-02)
        {
            let mut measure = |t: &str, face, size| renderer.measure(t, face, size);
            let devices = self
                .devices
                .shape(&mut measure, 0.0, window, graph_width, under[1]);
            for (rect, radius) in [(under, 0.0), (place, 0.0)].into_iter().chain(devices) {
                patchcord::ui::sheet::shadow(&mut pic, rect, radius, 0.0);
            }
        }
        // in the program's order: Devices in the corner first, the inspector, Under the hood,
        // Devices as a band last
        let banded = self.devices.band(graph_width, window[1]) > 0.0;
        let mut measure = |t: &str, face, size| renderer.measure(t, face, size);
        if !banded {
            self.devices
                .draw(&mut pic, &mut measure, 0.0, window, graph_width, under[1]);
        }
        let mut lines =
            |text: &str, width: f32| renderer.lines(text, Face::Sans, inspector::NOTE_SIZE, width);
        self.inspector
            .draw(&mut pic, &mut lines, place, objects, graph, selected);
        self.under.draw(
            &mut pic,
            under,
            &patchcord::ui::under_the_hood::Contents {
                objects,
                events: &VecDeque::new(),
                said: &std::collections::VecDeque::new(),
                profile: &Profile::new(),
            },
            selected,
        );
        let mut measure = |t: &str, face, size| renderer.measure(t, face, size);
        if banded {
            self.devices
                .draw(&mut pic, &mut measure, 0.0, window, graph_width, under[1]);
        }
        pic
    }
}

/// `stress` with everything set up, as the program has it once the graph is shown.
struct Scene {
    objects: Objects,
    graph: Graph,
    layout: Layout,
}

impl Scene {
    fn of(name: &str) -> Scene {
        let objects = common::test_objects(name);
        let graph = Graph::from_objects(&objects, None);
        let layout = Layout::afresh(&graph);
        Scene {
            objects,
            graph,
            layout,
        }
    }
}

/// The slowest frame and the 95th percentile, past the warm-up.
fn worst(frames: &[Duration]) -> (Duration, Duration) {
    let mut v: Vec<Duration> = frames.iter().skip(WARM_UP).copied().collect();
    v.sort();
    (v[v.len() * 95 / 100], *v.last().unwrap())
}

/// Every frame of zooming, panning, selecting, carrying a link and resizing, on `stress`
/// zoomed out to show it all, the panels open; how long each took.
fn frames_of_use(renderer: &mut Renderer, size: [u32; 2]) -> Vec<(&'static str, Vec<Duration>)> {
    let scene = Scene::of("stress");
    renderer.set_picture(Picture::of(&scene.graph, &scene.layout));
    let mut panels = Panels::open(&scene);
    let logical = [size[0] as f32 / SCALE, size[1] as f32 / SCALE];
    let mut view = View::default();
    view.fit(scene.layout.bounds(), [0.0, 0.0, logical[0], logical[1]]);
    let port = *scene.graph.ports.keys().next().unwrap();
    let node = scene.graph.ports[&port].node;
    let mut out = Vec::new();

    let mut zoom = Vec::new();
    for k in 0..40 {
        let factor = if k < 20 { 1.08 } else { 1.0 / 1.08 };
        view.zoom_at([logical[0] / 2.0, logical[1] / 2.0], factor);
        let window = panels.picture(renderer, size, &scene.objects, &scene.graph, None);
        zoom.push(frame(renderer, size, &view, window));
    }
    out.push(("zoom", zoom));

    let mut pan = Vec::new();
    for k in 0..40 {
        view.move_by([if k < 20 { 15.0 } else { -15.0 }, 5.0]);
        let window = panels.picture(renderer, size, &scene.objects, &scene.graph, None);
        pan.push(frame(renderer, size, &view, window));
    }
    out.push(("pan", pan));

    // a selection: the looks again, what turns selected drawn over
    let mut select = Vec::new();
    for selection in [
        Selection::Node(node),
        Selection::Port(port),
        Selection::Node(node),
    ]
    .into_iter()
    .cycle()
    .take(20)
    {
        let started = Instant::now();
        let focus = Focus::of_selection(&scene.graph, selection);
        let chosen = Picture::chosen(&scene.graph, &scene.layout, &focus);
        renderer.set_focus(focus, chosen);
        let id = match selection {
            Selection::Node(id)
            | Selection::Port(id)
            | Selection::Link(id)
            | Selection::Object(id) => id,
        };
        let window = panels.picture(renderer, size, &scene.objects, &scene.graph, Some(id));
        select.push(started.elapsed() + frame(renderer, size, &view, window));
    }
    out.push(("select", select));

    // a link carried from a port, the pointer moving: the carried line again each frame
    let ends = takers(&scene.graph, port);
    let dot = patchcord::engine::geometry::port_dot(&scene.graph, &scene.layout, port).unwrap();
    let mut carry = Vec::new();
    for k in 0..40 {
        let started = Instant::now();
        let focus = Focus::of_carry(&scene.graph, port, &ends, None);
        let mut chosen = Picture::chosen(&scene.graph, &scene.layout, &focus);
        chosen.append(Picture::carried(
            &scene.graph,
            &scene.layout,
            port,
            [dot[0] + 10.0 * k as f32, dot[1] + 4.0 * k as f32],
            None,
            None,
        ));
        renderer.set_focus(focus, chosen);
        let window = panels.picture(renderer, size, &scene.objects, &scene.graph, Some(port));
        carry.push(started.elapsed() + frame(renderer, size, &view, window));
    }
    out.push(("carry", carry));

    // the window resized from its narrowest to the whole screen
    let mut resize = Vec::new();
    for k in 0..=40 {
        let t = k as f32 / 40.0;
        let at = [
            (480.0 + (size[0] as f32 - 480.0) * t) as u32,
            (360.0 + (size[1] as f32 - 360.0) * t) as u32,
        ];
        let window = panels.picture(renderer, at, &scene.objects, &scene.graph, None);
        resize.push(frame(renderer, at, &view, window));
    }
    out.push(("resize", resize));
    out
}

fn report_and_check(software: bool, smoothed: bool, size: [u32; 2], budget: Duration) {
    let (mut renderer, gpu) = renderer(software, smoothed);
    let how = if smoothed { "smoothed" } else { "not smoothed" };
    eprintln!("machine: {}; {how}", machine(&gpu));
    let mut over = Vec::new();
    for (what, frames) in frames_of_use(&mut renderer, size) {
        let (p95, max) = worst(&frames);
        eprintln!("{what}: p95 {p95:.1?}, slowest {max:.1?}");
        // on the GPU every frame; on the software renderer, which shares the processor with
        // all the system runs, 95 in 100 (QUALITY-PERFORMANCE-FRAME-01, 02)
        let checked = if software { p95 } else { max };
        if checked > budget {
            over.push(format!("{what} {checked:.1?}"));
        }
    }
    assert!(over.is_empty(), "frames over {budget:?}: {over:?}");
}

#[test]
#[ignore = "needs a GPU; run in release"]
fn quality_performance_frame_01() {
    // smoothed, as Patchcord starts
    report_and_check(false, true, SCREEN, FRAME_TIME);
}

#[test]
#[ignore = "needs lavapipe; run in release"]
fn quality_performance_frame_02() {
    // as its user with no GPU sets it, not smoothed; and as Patchcord starts, smoothed
    report_and_check(true, false, SOFT_WINDOW, FRAME_TIME_SOFT);
    report_and_check(true, true, SOFT_WINDOW, FRAME_TIME_SOFT_SMOOTHED);
}

/// `layout-time` (tokens.md)
const LAYOUT_TIME: Duration = Duration::from_millis(50);

/// Laying `stress` out afresh, its whole search, the slowest of a few times
/// (QUALITY-PERFORMANCE-LAYOUT-01).
#[test]
#[ignore = "measures; run in release"]
fn quality_performance_layout_01() {
    let graph = Graph::from_objects(&common::test_objects("stress"), None);
    let mut slowest = Duration::ZERO;
    for _ in 0..5 {
        let started = Instant::now();
        std::hint::black_box(Layout::afresh(&graph));
        slowest = slowest.max(started.elapsed());
    }
    eprintln!("stress laid out afresh, the slowest of five: {slowest:.1?}");
    assert!(slowest <= LAYOUT_TIME, "{slowest:?} over {LAYOUT_TIME:?}");
}

#[test]
#[ignore = "needs a GPU; run in release"]
fn quality_performance_start_01() {
    // as the program starts: the system's fonts chosen, their mono letters measured, the rest of
    // them made ready on a thread of their own, the rest meanwhile
    let started = Instant::now();
    let choice = patchcord::render::fonts::choose(None, None, None).expect("the system's fonts");
    patchcord::render::text::measure_mono(&choice);
    let fonts = patchcord::render::text::fonts_ready(choice);
    let scene = Scene::of("typical");
    let (device, queue, gpu) = device(false);
    let fonts = fonts.join().expect("the fonts");
    let mut renderer = Renderer::with_fonts(
        device,
        queue,
        wgpu::TextureFormat::Rgba8Unorm,
        fonts,
        false,
        true,
    );
    renderer.set_picture(Picture::of(&scene.graph, &scene.layout));
    let mut view = View::default();
    view.fit(
        scene.layout.bounds(),
        [0.0, 0.0, SCREEN[0] as f32 / SCALE, SCREEN[1] as f32 / SCALE],
    );
    frame(&mut renderer, SCREEN, &view, Picture::default());
    let took = started.elapsed();
    eprintln!("machine: {}", machine(&gpu));
    eprintln!("from reading typical to its first frame drawn: {took:.1?}");
    assert!(took <= START_TIME, "{took:?} over {START_TIME:?}");
}

/// This process's own memory, its anonymous pages, in MiB.
fn memory_anon() -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .unwrap_or_default()
        .lines()
        .find_map(|l| l.strip_prefix("RssAnon:"))
        .and_then(|v| v.split_whitespace().next()?.parse::<f64>().ok())
        .unwrap_or(0.0)
        / 1024.0
}

/// The GPU memory this process holds, VRAM and GTT, from its DRM fdinfo, in MiB.
/// A size as the kernel writes it in fdinfo, in KiB: the number, then nothing (bytes), KiB or
/// MiB, as it divides (seen here: all three on one machine).
fn in_kib(written: &str) -> f64 {
    let mut parts = written.split_whitespace();
    let n = parts
        .next()
        .and_then(|n| n.parse::<f64>().ok())
        .unwrap_or(0.0);
    match parts.next() {
        None => n / 1024.0,
        Some("KiB") => n,
        Some("MiB") => n * 1024.0,
        Some("GiB") => n * 1024.0 * 1024.0,
        Some(_) => 0.0,
    }
}

#[test]
fn fdinfo_sizes_read_in_kib() {
    assert_eq!(in_kib("\t2048"), 2.0, "bytes");
    assert_eq!(in_kib(" 3 KiB"), 3.0);
    assert_eq!(in_kib(" 4 MiB"), 4096.0);
}

fn gpu_memory() -> f64 {
    let mut clients = std::collections::BTreeMap::new();
    for entry in std::fs::read_dir("/proc/self/fdinfo")
        .into_iter()
        .flatten()
        .flatten()
    {
        let text = std::fs::read_to_string(entry.path()).unwrap_or_default();
        let mut client = None;
        let mut kib = 0.0;
        for line in text.lines() {
            if let Some(c) = line.strip_prefix("drm-client-id:") {
                client = Some(c.trim().to_string());
            }
            for key in ["drm-total-vram:", "drm-total-gtt:"] {
                if let Some(v) = line.strip_prefix(key) {
                    kib += in_kib(v);
                }
            }
        }
        if let Some(c) = client {
            clients.insert(c, kib);
        }
    }
    clients.values().sum::<f64>() / 1024.0
}

/// `stress` drawn with the panels open, as the program shows it: its own memory and its GPU
/// memory then.
fn memory_on_stress() -> (f64, f64, String) {
    let (mut renderer, gpu) = renderer(false, true);
    let scene = Scene::of("stress");
    renderer.set_picture(Picture::of(&scene.graph, &scene.layout));
    let mut panels = Panels::open(&scene);
    let mut view = View::default();
    view.fit(
        scene.layout.bounds(),
        [0.0, 0.0, SCREEN[0] as f32 / SCALE, SCREEN[1] as f32 / SCALE],
    );
    let node = *scene.layout.places.keys().next().unwrap();
    for _ in 0..5 {
        let window = panels.picture(
            &mut renderer,
            SCREEN,
            &scene.objects,
            &scene.graph,
            Some(node),
        );
        frame(&mut renderer, SCREEN, &view, window);
    }
    (memory_anon(), gpu_memory(), machine(&gpu))
}

/// Whether this test runs in a process of its own. If not, it is run again so, and true is
/// returned once that run passed: what tests before it in this process took stays in its heap,
/// and would be counted as Patchcord's (measured: 76.9 MiB after the others, 40.3 MiB alone).
fn ran_alone(test: &str) -> bool {
    const ALONE: &str = "PATCHCORD_TEST_ALONE";
    if std::env::var_os(ALONE).is_some() {
        return false;
    }
    let run = std::process::Command::new(std::env::current_exe().unwrap())
        .args([test, "--exact", "--ignored", "--nocapture"])
        .env(ALONE, "1")
        .status()
        .unwrap();
    assert!(run.success(), "{test}, in a process of its own");
    true
}

#[test]
#[ignore = "needs a GPU; run in release"]
fn quality_performance_memory_01() {
    if ran_alone("quality_performance_memory_01") {
        return;
    }
    let (anon, _, machine) = memory_on_stress();
    eprintln!("machine: {machine}");
    eprintln!("stress, the panels open: own memory {anon:.1} MiB");
    assert!(
        anon <= MEMORY_ANON,
        "own memory {anon:.1} MiB over {MEMORY_ANON} MiB"
    );
}

#[test]
#[ignore = "needs a GPU; run in release"]
fn quality_performance_memory_03() {
    let (_, held, machine) = memory_on_stress();
    eprintln!("machine: {machine}");
    eprintln!("stress, the panels open: GPU memory {held:.1} MiB");
    assert!(
        held <= GPU_MEMORY,
        "GPU memory {held:.1} MiB over {GPU_MEMORY} MiB"
    );
}

#[test]
#[ignore = "needs a GPU and drift-span (QUALITY_DRIFT_SECONDS shortens it); run in release"]
fn quality_performance_memory_02() {
    let span = std::env::var("QUALITY_DRIFT_SECONDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .map(Duration::from_secs)
        .unwrap_or(DRIFT_SPAN);
    let (mut renderer, gpu) = renderer(false, true);
    let mut scene = Scene::of("typical");
    let mut panels = Panels::open(&scene);
    let mut view = View::default();
    view.fit(
        scene.layout.bounds(),
        [0.0, 0.0, SCREEN[0] as f32 / SCALE, SCREEN[1] as f32 / SCALE],
    );
    // a node that comes and goes, as programs start and stop
    let extra = common::Dump::new()
        .node(9000, serde_json::json!({ "node.name": "comes and goes", "media.class": "Stream/Output/Audio" }))
        .audio(9001, 9000, "output", "output_FL", "FL")
        .objects();
    let mut round = |scene: &mut Scene, k: usize| {
        if k.is_multiple_of(2) {
            for o in extra.all() {
                scene.objects.put(o.raw.clone());
            }
        } else {
            scene.objects.remove(9000);
            scene.objects.remove(9001);
        }
        scene.graph = Graph::from_objects(&scene.objects, None);
        scene.layout = scene.layout.update(&scene.graph);
        renderer.set_picture(Picture::of(&scene.graph, &scene.layout));
        // as the program does after a change of the graph
        panels.devices.refresh(&scene.objects, &scene.graph);
        panels.inspector.toggle();
        panels.under.toggle();
        let window = panels.picture(&mut renderer, SCREEN, &scene.objects, &scene.graph, None);
        frame(&mut renderer, SCREEN, &view, window);
    };
    for k in 0..20 {
        round(&mut scene, k);
    }
    let before = memory_anon();
    let started = Instant::now();
    let mut k = 0;
    while started.elapsed() < span {
        round(&mut scene, k);
        k += 1;
    }
    let grew = memory_anon() - before;
    eprintln!("machine: {}", machine(&gpu));
    eprintln!("over {span:?}, {k} changes: own memory grew {grew:.1} MiB");
    assert!(
        grew <= MEMORY_DRIFT,
        "grew {grew:.1} MiB over {MEMORY_DRIFT} MiB"
    );
}

/// `idle-cpu`, `idle-span` (spec/tokens.md).
const IDLE_CPU: f64 = 0.005;
const IDLE_SPAN: Duration = Duration::from_secs(10);

#[test]
fn quality_performance_idle_01() {
    use patchcord::pipewire::Update;
    for name in ["typical", "stress"] {
        let mut r = common::Running::new(common::test_dump(name));
        // nothing changes, the user does nothing: no frame, nothing to wake for
        let still = |r: &mut common::Running, what: &str| {
            for _ in 0..3 {
                assert_eq!(
                    r.app.settle(Instant::now()),
                    None,
                    "{name}, {what}: nothing to wake for"
                );
                assert!(!r.app.take_frame(), "{name}, {what}: no frame");
            }
        };
        still(&mut r, "as it starts");
        // a selection, the inspector open: the same
        let node = *r.app.layout().unwrap().places.keys().next().unwrap();
        let place = r.app.layout().unwrap().places[&node];
        r.click(r.in_window([place.x + 100.0, place.y + 20.0]));
        r.key("i", false, false);
        r.app.take_frame();
        still(&mut r, "a selection, the inspector open");
        // Under the hood on a tab that updates by itself: drawn when it updates, only then
        r.key("u", false, false);
        r.app.take_frame();
        still(&mut r, "Under the hood open");
        let event = patchcord::pipewire::events::added(
            &serde_json::json!({ "id": 900, "type": "PipeWire:Interface:Client", "info": { "props": {} } }),
        );
        r.send(Update::Event(event));
        assert!(r.app.take_frame(), "{name}: drawn when EVENTS gets one");
        still(&mut r, "after it");
    }
}

/// CPU time a process has used, user and system: fields 14 and 15 of /proc/<pid>/stat, in
/// clock ticks.
fn cpu_time(pid: u32) -> Duration {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
    // the fields after the program's name, which is in brackets and may hold spaces
    let rest = &stat[stat.rfind(')').unwrap() + 2..];
    let fields: Vec<&str> = rest.split(' ').collect();
    let ticks: u64 = fields[11].parse::<u64>().unwrap() + fields[12].parse::<u64>().unwrap();
    let per_second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as u64;
    Duration::from_millis(ticks * 1000 / per_second)
}

#[test]
#[ignore = "opens Patchcord's window on the desktop, on the live graph, for some 15 s"]
fn quality_performance_idle_01_running() {
    let mut patchcord = std::process::Command::new(env!("CARGO_BIN_EXE_patchcord"))
        .spawn()
        .unwrap();
    // started, the graph read and drawn; then let alone
    std::thread::sleep(Duration::from_secs(4));
    let before = cpu_time(patchcord.id());
    std::thread::sleep(IDLE_SPAN);
    let used = cpu_time(patchcord.id()) - before;
    assert!(
        patchcord.try_wait().unwrap().is_none(),
        "Patchcord still running when measured"
    );
    patchcord.kill().unwrap();
    let _ = patchcord.wait();
    let share = used.as_secs_f64() / IDLE_SPAN.as_secs_f64();
    println!(
        "at rest: {:.3} % of one core over {} s ({} ms); budget {:.1} %",
        share * 100.0,
        IDLE_SPAN.as_secs(),
        used.as_millis(),
        IDLE_CPU * 100.0
    );
    assert!(share <= IDLE_CPU, "within idle-cpu");
}

/// A change to the stress graph, from PipeWire's objects to the picture ready to draw: the
/// graph made again, the layout kept with a new node put in, the picture and its text, within
/// `graph-update` (UI-ENGINE-SHOWN-05).
#[test]
#[ignore = "needs a GPU; run in release"]
fn a_change_on_stress_within_graph_update() {
    use patchcord::tokens::GRAPH_UPDATE;
    use serde_json::json;
    let (mut renderer, gpu) = renderer(false, true);
    eprintln!("machine: {}", machine(&gpu));
    let g = Graph::from_objects(&common::test_objects("stress"), None);
    let before = Layout::afresh(&g);
    renderer.set_picture(Picture::of(&g, &before));
    let sink = g
        .nodes
        .values()
        .find(|n| n.class.as_deref() == Some("Audio/Sink") && before.chains.contains_key(&n.id))
        .unwrap();
    let more = common::test_dump("stress")
        .node(90_000, json!({ "media.class": "Stream/Output/Audio" }))
        .audio(90_001, 90_000, "output", "output_FL", "FL")
        .link(
            90_002,
            (90_000, 90_001),
            (sink.id, sink.inputs[0]),
            "active",
        )
        .objects();
    let mut slowest = Duration::ZERO;
    for _ in 0..5 {
        let started = Instant::now();
        let g = Graph::from_objects(&more, None);
        let layout = before.update(&g);
        renderer.set_picture(Picture::of(&g, &layout));
        slowest = slowest.max(started.elapsed());
    }
    eprintln!("a program come to stress, the slowest of five: {slowest:?}");
    assert!(slowest <= GRAPH_UPDATE, "within graph-update");
}
