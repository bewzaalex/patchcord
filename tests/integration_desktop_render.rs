//! How Patchcord draws on the desktop (spec/integration/desktop.md «RENDER»). Needs a GPU,
//! OpenGL and lavapipe, so ignored by default; run with
//! `cargo test --test integration_desktop_render -- --ignored`.

mod common;

use patchcord::engine::layout::Layout;
use patchcord::engine::view::View;
use patchcord::model::Graph;
use patchcord::render::Renderer;
use patchcord::render::picture::Picture;

/// A frame of the typical graph drawn with smoothing as said; the renderer, to ask after it.
fn drawn(smoothing: bool) -> Renderer {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut renderer = Renderer::with_fonts(
        device,
        queue,
        format,
        common::font_system(),
        false,
        smoothing,
    );
    let g = Graph::from_objects(&common::test_objects("typical"), None);
    renderer.set_picture(Picture::of(&g, &Layout::afresh(&g)));
    let size = [640, 400];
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
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    renderer.draw(
        &texture.create_view(&Default::default()),
        size,
        1.0,
        &View::default(),
        Picture::default(),
    );
    renderer
}

#[test]
#[ignore = "needs a GPU"]
fn integration_desktop_render_02() {
    // the user's `render.smoothing` reaches what the renderer is made with
    for smoothing in [false, true] {
        let settings = patchcord::config::Settings {
            render_smoothing: smoothing,
            ..Default::default()
        };
        let r = common::Running::with(common::Dump::new(), true, &settings);
        assert_eq!(
            r.app.render_settings().1,
            smoothing,
            "render.smoothing = {smoothing}"
        );
    }
    assert_eq!(drawn(true).samples(), 4, "smoothed: four samples a pixel");
    assert_eq!(
        drawn(false).samples(),
        1,
        "not smoothed: one, and still drawn"
    );
}

/// The typical graph drawn with the first adapter of `backend` that is, or isn't, the software
/// renderer, smoothed as Patchcord starts: its pixels, RGBA, row by row; and the adapter's name.
fn pixels(backend: wgpu::Backends, software: bool) -> Option<(Vec<u8>, String)> {
    pixels_with(backend, software, None)
}

/// The same, a node of the graph selected.
fn pixels_with(
    backend: wgpu::Backends,
    software: bool,
    selected: Option<patchcord::engine::select::Selection>,
) -> Option<(Vec<u8>, String)> {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.enumerate_adapters(backend))
        .into_iter()
        .find(|a| (a.get_info().device_type == wgpu::DeviceType::Cpu) == software)?;
    let name = format!(
        "{} ({:?})",
        adapter.get_info().name,
        adapter.get_info().backend
    );
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        memory_hints: patchcord::render::MEMORY_HINTS,
        ..Default::default()
    }))
    .ok()?;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut renderer =
        Renderer::with_fonts(device, queue, format, common::font_system(), false, true);
    let g = Graph::from_objects(&common::test_objects("typical"), None);
    let layout = Layout::afresh_whole(&g);
    renderer.set_picture(Picture::of(&g, &layout));
    if let Some(s) = selected {
        let focus = patchcord::engine::select::Focus::of_selection(&g, s);
        let chosen = Picture::chosen(&g, &layout, &focus);
        renderer.set_focus(focus, chosen);
    }
    let size = [1024u32, 640u32];
    let mut view = View::default();
    view.fit(layout.bounds(), [0.0, 0.0, size[0] as f32, size[1] as f32]);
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
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    renderer.draw(
        &texture.create_view(&Default::default()),
        size,
        1.0,
        &view,
        Picture::default(),
    );
    // read back: rows of 1024 × 4 bytes, a multiple of 256 as a copy needs
    let row = size[0] * 4;
    let buffer = renderer.device().create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (row * size[1]) as u64,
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
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
    );
    renderer.queue().submit([encoder.finish()]);
    buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    renderer
        .device()
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    let data = buffer.slice(..).get_mapped_range().unwrap().to_vec();
    Some((data, name))
}

/// How much of a picture differs from another: the share of pixels with a channel more than
/// `by` levels apart.
fn differing(a: &[u8], b: &[u8], by: u8) -> f32 {
    let pixels = a.len() / 4;
    let apart = a
        .chunks(4)
        .zip(b.chunks(4))
        .filter(|(p, q)| p.iter().zip(q.iter()).any(|(x, y)| x.abs_diff(*y) > by))
        .count();
    apart as f32 / pixels as f32
}

/// `render-alike`: pictures drawn by two renderers are alike when at most this share of their
/// pixels has a channel more than `RENDER_ALIKE_LEVELS` apart (spec/tokens.md).
const RENDER_ALIKE: f32 = 0.001;
const RENDER_ALIKE_LEVELS: u8 = 8;

/// The adapters of a kind: on a backend, and the software renderer or not.
fn adapters(backends: wgpu::Backends, software: Option<bool>) -> Vec<wgpu::Adapter> {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    pollster::block_on(instance.enumerate_adapters(backends))
        .into_iter()
        .filter(|a| {
            software.is_none_or(|s| (a.get_info().device_type == wgpu::DeviceType::Cpu) == s)
        })
        .collect()
}

fn kind(adapter: &wgpu::Adapter) -> (wgpu::Backend, bool) {
    let info = adapter.get_info();
    (info.backend, info.device_type == wgpu::DeviceType::Cpu)
}

#[test]
#[ignore = "needs a GPU, OpenGL and lavapipe"]
fn integration_desktop_render_01() {
    use patchcord::render::preferred_adapter;
    use wgpu::{Backend, Backends};
    // Vulkan; where there is no Vulkan, OpenGL; where there is no GPU, the software renderer
    let all = preferred_adapter(adapters(Backends::all(), None)).unwrap();
    assert_eq!(kind(&all), (Backend::Vulkan, false), "Vulkan on the GPU");
    let mut no_vulkan = adapters(Backends::GL, None);
    no_vulkan.extend(adapters(Backends::VULKAN, Some(true)));
    let gl = preferred_adapter(no_vulkan).unwrap();
    assert_eq!(
        kind(&gl),
        (Backend::Gl, false),
        "no Vulkan driver: OpenGL, before lavapipe"
    );
    let soft = preferred_adapter(adapters(Backends::all(), Some(true))).unwrap();
    assert_eq!(
        kind(&soft),
        (Backend::Vulkan, true),
        "no GPU: the software renderer"
    );

    // the same picture from each
    let (vulkan, name) = pixels(Backends::VULKAN, false).expect("Vulkan on a GPU");
    let background = &vulkan[..4];
    let drawn = vulkan.chunks(4).filter(|p| p != &background).count();
    // the typical graph fit to the picture covers some 7 % of it
    assert!(
        drawn * 20 > vulkan.len() / 4,
        "the graph drawn, not an empty picture"
    );
    for (backend, software, what) in [
        (Backends::GL, false, "OpenGL"),
        (Backends::VULKAN, true, "the software renderer"),
    ] {
        let (other, other_name) = pixels(backend, software).unwrap_or_else(|| panic!("{what}"));
        let apart = differing(&vulkan, &other, RENDER_ALIKE_LEVELS);
        println!(
            "{what} ({other_name}) against {name}: {:.4} % of pixels more than {RENDER_ALIKE_LEVELS} apart",
            apart * 100.0
        );
        assert!(apart <= RENDER_ALIKE, "{what}: the same picture");
    }
}

/// What turns `selected` is drawn, over the graph and its text: a selected node's frame and its
/// links in the selection's colour (UI-ENGINE-SELECT-01, 03).
#[test]
#[ignore = "needs a GPU"]
fn the_selection_drawn_over_the_graph() {
    use patchcord::engine::select::Selection;
    let g = Graph::from_objects(&common::test_objects("typical"), None);
    // the topmost node with a link: in sight, the graph fit with its top shown
    let layout = Layout::afresh_whole(&g);
    let node = *layout
        .places
        .keys()
        .filter(|id| g.links.values().any(|l| l.output_node == **id))
        .min_by(|a, b| layout.places[a].y.total_cmp(&layout.places[b].y))
        .unwrap();
    let (plain, _) = pixels(wgpu::Backends::VULKAN, false).unwrap();
    let (selected, _) =
        pixels_with(wgpu::Backends::VULKAN, false, Some(Selection::Node(node))).unwrap();
    // pixels turned towards the selection's colour, the graph fit small: its lines thinner
    // than a pixel, blended with what is under them
    let towards_yellow = plain
        .chunks(4)
        .zip(selected.chunks(4))
        .filter(|(a, b)| {
            let warm = |p: &[u8]| p[0] as i32 - p[2] as i32;
            warm(b) > warm(a) + 40 && b[1] as i32 - b[2] as i32 > 30
        })
        .count();
    assert!(
        towards_yellow > 100,
        "the selection drawn: {towards_yellow} px"
    );
}
