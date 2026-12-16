//! The graph's room lit (UI-ENGINE-LIGHT-01).

mod common;

use common::{Dump, Running, bounds, picture, test_dump};
use patchcord::config::Settings;
use patchcord::engine::layout::Layout;
use patchcord::engine::select::{Focus, Selection};
use patchcord::engine::view::View;
use patchcord::model::Graph;
use patchcord::render::Renderer;
use patchcord::render::picture::{Look, Owner, Part, Picture, Rect};
use patchcord::tokens::*;
use patchcord::ui::Wheel;
use serde_json::json;

/// A sink, and a source in error, PipeWire's reason with it; nothing linked.
fn graph() -> Graph {
    Dump::new()
        .node(
            10,
            json!({ "device.id": 1, "media.class": "Audio/Sink", "node.description": "Speakers" }),
        )
        .audio(11, 10, "input", "playback_FL", "FL")
        .object(
            20,
            "Node",
            json!({ "device.id": 2, "media.class": "Audio/Source", "node.description": "Mic" }),
            json!({ "state": "error", "error": "no device" }),
        )
        .audio(21, 20, "output", "capture_MONO", "MONO")
        .graph()
}

/// The room's ground in a window's picture: its look, its rectangle, how many vertices.
fn ground(pic: &Picture) -> Option<(Look, [f32; 4], usize)> {
    let first = pic.drawn().into_iter().next()?;
    Some((first.look, bounds(&first.points), first.points.len()))
}

#[test]
fn ui_engine_light_01() {
    // lit: the room's ground the first thing drawn, under the graph, the room's own rectangle
    let mut r = Running::new(test_dump("typical"));
    let pic = r.draw();
    let room = r.app.graph_room();
    assert_eq!(pic.light, Some(room), "the room lit");
    let (look, b, vertices) = ground(&pic).expect("the room's ground");
    assert_eq!(look, Look::ground(), "the light where it stands");
    assert_eq!(b, [room[0], room[1], room[0] + room[2], room[1] + room[3]]);
    assert_eq!(
        pic.under_graph as usize, vertices,
        "it alone under the graph"
    );

    // the graph moved and zoomed: the light where it was
    r.app
        .pointer_moved([room[2] / 2.0, room[1] + room[3] / 2.0]);
    r.app.wheel(Wheel::Pixels([120.0, -80.0]));
    r.app.wheel(Wheel::Lines(2.0));
    assert_ne!(r.app.view(), View::default(), "the graph moved");
    assert_eq!(r.draw().light, Some(room), "the light the room's still");

    // the inspector shown: the narrower room's
    r.key("i", false, false);
    let narrower = r.app.graph_room();
    assert!(narrower[2] < room[2]);
    let pic = r.draw();
    assert_eq!(pic.light, Some(narrower), "the narrower room's");
    let (_, b, _) = ground(&pic).unwrap();
    assert_eq!(b[2], narrower[2], "its ground as wide");

    // render.scene_light false: background alone, nothing under the graph
    let settings = Settings {
        render_scene_light: false,
        ..Settings::default()
    };
    let mut r = Running::with(test_dump("typical"), true, &settings);
    let pic = r.draw();
    assert_eq!(pic.light, None, "not lit");
    assert_eq!(pic.under_graph, 0);
    assert!(
        pic.drawn().iter().all(|d| d.look != Look::ground()),
        "no ground of the room's"
    );

    // what is drawn in the ground's colour takes the light where it stands: a dimmed block's
    // body, `block` faded onto it; the ground under a port's dot; an error mark's ring and cross
    let g = graph();
    let (_, pic) = picture(&g);
    assert!(
        pic.drawn()
            .iter()
            .all(|d| d.look != Look::solid(BACKGROUND)),
        "nothing in `background` itself"
    );
    let dimmed = Focus::of_selection(&g, Selection::Node(10));
    assert!(dimmed.dimmed(20));
    let looks = pic.looks(&dimmed);
    let drawn = pic.drawn();
    let of = |owner: Owner, part: Part| {
        drawn
            .iter()
            .enumerate()
            .filter(|(_, d)| *d.owner == owner && d.part == part)
            .map(|(k, _)| looks[k])
            .collect::<Vec<_>>()
    };
    assert_eq!(
        of(Owner::Node(20), Part::Ground),
        [Look::on_ground(BLOCK, DIM)],
        "a dimmed block's body: block faded onto the light"
    );
    let on = pic.looks(&Focus::default());
    assert!(
        drawn
            .iter()
            .enumerate()
            .any(|(k, d)| *d.owner == Owner::Nobody
                && on[k] == Look::ground()
                && d.points.len() > 3),
        "the ground under a port's dot"
    );
    let ring: Vec<_> = drawn
        .iter()
        .enumerate()
        .filter(|(_, d)| *d.owner == Owner::Node(20) && d.part == Part::Plain)
        .filter(|(k, _)| on[*k].ground[0] > 0.0)
        .collect();
    assert!(
        !ring.is_empty(),
        "an error mark's ring and cross on the light"
    );
    for (k, _) in ring {
        assert_eq!(on[k], Look::ground());
        assert_eq!(
            looks[k].ground[0], DIM,
            "dimmed with its block, faded as it was"
        );
    }
}

/// `scene-light` at a pixel's middle `p` of `room`, in 0..255, as the specification gives it:
/// an oval as the room is, its colours between their stops.
fn light_at(p: [f32; 2], room: Rect) -> [f32; 3] {
    let u = [
        ((p[0] - room[0]) / room[2] - SCENE_LIGHT_MIDDLE[0]) / SCENE_LIGHT_REACH,
        ((p[1] - room[1]) / room[3] - SCENE_LIGHT_MIDDLE[1]) / SCENE_LIGHT_REACH,
    ];
    let t = (u[0] * u[0] + u[1] * u[1]).sqrt();
    let pair = SCENE_LIGHT
        .windows(2)
        .find(|w| t <= w[1].0)
        .unwrap_or(&SCENE_LIGHT[1..]);
    let ((a, ca), (b, cb)) = (pair[0], pair[1]);
    let f = ((t - a) / (b - a)).clamp(0.0, 1.0);
    [0, 1, 2].map(|i| (ca.0[i] + (cb.0[i] - ca.0[i]) * f) * 255.0)
}

/// A frame drawn on the first adapter, at the window's `scale`: `g` in `view`, `focus` on it, a
/// window that lights `room` (in its logical pixels) or not; its pixels, RGBA, row by row, `SIZE`
/// wide.
fn frame(g: &Graph, view: &View, focus: Option<Focus>, room: Option<Rect>, scale: f32) -> Vec<u8> {
    const SIZE: [u32; 2] = [640, 384];
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut renderer =
        Renderer::with_fonts(device, queue, format, common::font_system(), false, false);
    let layout = Layout::afresh(g);
    renderer.set_picture(Picture::of(g, &layout));
    if let Some(f) = focus {
        let chosen = Picture::chosen(g, &layout, &f);
        renderer.set_focus(f, chosen);
    }
    let mut window = Picture::default();
    if let Some(room) = room {
        window.lit(room);
    }
    let texture = renderer.device().create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: SIZE[0],
            height: SIZE[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    renderer.draw(
        &texture.create_view(&Default::default()),
        SIZE,
        scale,
        view,
        window,
    );
    let row = SIZE[0] * 4;
    let buffer = renderer.device().create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (row * SIZE[1]) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = renderer
        .device()
        .create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: SIZE[0],
            height: SIZE[1],
            depth_or_array_layers: 1,
        },
    );
    renderer.queue().submit([encoder.finish()]);
    buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    renderer
        .device()
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    buffer.slice(..).get_mapped_range().unwrap().to_vec()
}

/// The pixel at `[x, y]` of a frame, RGB.
fn pixel(f: &[u8], [x, y]: [u32; 2]) -> [f32; 3] {
    let k = ((y * 640 + x) * 4) as usize;
    [f[k] as f32, f[k + 1] as f32, f[k + 2] as f32]
}

fn near(a: [f32; 3], b: [f32; 3], what: &str) {
    assert!(
        a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 1.5),
        "{what}: {a:?}, not {b:?}"
    );
}

#[test]
#[ignore = "needs a GPU"]
fn ui_engine_light_01_drawn() {
    // the light as the specification gives it, on the GPU: at its middle, toward the room's
    // edges, beyond its reach; the graph moved far off, so only the ground is seen
    let room = [0.0, 24.0, 620.0, 360.0];
    let g = graph();
    let mut away = View::default();
    away.move_by([5000.0, 5000.0]);
    let lit = frame(&g, &away, None, Some(room), 1.0);
    for p in [[260, 186], [40, 40], [500, 370], [130, 300], [400, 100]] {
        let at = [p[0] as f32 + 0.5, p[1] as f32 + 0.5];
        near(pixel(&lit, p), light_at(at, room), &format!("{p:?}"));
    }
    // no ring: where the light falls between two shades, both show near each other, not one
    // up to where the next begins, as a ring does; along it from its middle out to its reach
    let mut between = 0;
    for x in (311..612).step_by(4) {
        // a patch 4 px across, 8 down, by the light's middle row, where it changes least down
        let at: Vec<[u32; 2]> = (x..x + 4)
            .flat_map(|x| (182..190).map(move |y| [x, y]))
            .collect();
        let shades: Vec<f32> = at.iter().map(|&p| pixel(&lit, p)[0]).collect();
        let truth: Vec<f32> = at
            .iter()
            .map(|p| light_at([p[0] as f32 + 0.5, p[1] as f32 + 0.5], room)[0])
            .collect();
        let low = truth[0].floor();
        if truth
            .iter()
            .all(|t| t.floor() == low && (0.25..=0.75).contains(&(t - low)))
        {
            between += 1;
            assert!(
                shades.contains(&low) && shades.contains(&(low + 1.0)),
                "x {x}: the light between {low} and {}, drawn {shades:?}",
                low + 1.0
            );
        }
    }
    assert!(
        between >= 3,
        "{between} places between two shades looked at"
    );
    // at the window's scale 2, the room half as many of its pixels: the same light on the frame
    let half = room.map(|v| v / 2.0);
    let scaled = frame(&g, &away, None, Some(half), 2.0);
    for p in [[260, 186], [40, 40], [500, 370]] {
        let at = [p[0] as f32 + 0.5, p[1] as f32 + 0.5];
        near(
            pixel(&scaled, p),
            light_at(at, room),
            &format!("scale 2, {p:?}"),
        );
    }
    // fixed to the room: the graph moved elsewhere, the same light
    let mut elsewhere = View::default();
    elsewhere.move_by([-7000.0, 3000.0]);
    elsewhere.zoom_at([0.0, 0.0], 2.0);
    assert!(
        frame(&g, &elsewhere, None, Some(room), 1.0) == lit,
        "the light where it was"
    );
    // not lit: background, all of it
    let bg = BACKGROUND.0.map(|c| c * 255.0);
    let flat = frame(&g, &away, None, None, 1.0);
    near(pixel(&flat, [260, 186]), bg, "not lit: background");
    // a dimmed block's body: block faded onto the light where it stands
    let layout = Layout::afresh(&g);
    let place = layout.places[&20];
    let p = [
        (place.x + patchcord::engine::geometry::BLOCK_WIDTH - 10.0) as u32,
        (place.y + 6.0) as u32,
    ];
    assert!(
        patchcord::render::picture::inside([p[0] as f32, p[1] as f32], room),
        "{p:?} in the room, on the light"
    );
    let dimmed = frame(
        &g,
        &View::default(),
        Some(Focus::of_selection(&g, Selection::Node(10))),
        Some(room),
        1.0,
    );
    let under = light_at([p[0] as f32 + 0.5, p[1] as f32 + 0.5], room);
    let body = [0, 1, 2].map(|i| BLOCK.0[i] * 255.0 * DIM + under[i] * (1.0 - DIM));
    near(pixel(&dimmed, p), body, "a dimmed block's body");
    // not lit: the same body on background, as it was
    let flat = frame(
        &g,
        &View::default(),
        Some(Focus::of_selection(&g, Selection::Node(10))),
        None,
        1.0,
    );
    let body = [0, 1, 2].map(|i| BLOCK.0[i] * 255.0 * DIM + bg[i] * (1.0 - DIM));
    near(
        pixel(&flat, p),
        body,
        "not lit: a dimmed block's body on background",
    );
}
