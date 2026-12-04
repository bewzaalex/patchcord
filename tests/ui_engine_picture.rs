//! A picture of Engine without a window, to look at: the graph drawn into a texture and saved as
//! a PPM in target/. Ignored by default; run with
//! `cargo test --release --test ui_engine_picture -- --ignored`; PICTURE_GRAPH=name|live,
//! PICTURE_ZOOM=z, PICTURE_SELECT=node:id|port:id|link:id, PICTURE_FIND=text,
//! PICTURE_CARRY=port (a new link carried from it, 300 right and 100 up of its dot).

mod common;

use patchcord::engine::layout::Layout;
use patchcord::engine::select::{Focus, Selection, find};
use patchcord::engine::view::View;
use patchcord::model::{Graph, Objects};
use patchcord::render::Renderer;
use patchcord::render::picture::Picture;

fn graph() -> Graph {
    match std::env::var("PICTURE_GRAPH").as_deref() {
        Ok("live") => {
            let out = std::process::Command::new("pw-dump")
                .output()
                .expect("pw-dump");
            Graph::from_objects(
                &Objects::from_dump(&String::from_utf8_lossy(&out.stdout)).unwrap(),
                None,
            )
        }
        Ok(name) => common::test_graph(name),
        Err(_) => common::test_graph("typical"),
    }
}

#[test]
#[ignore = "draws a picture to look at"]
fn ui_engine_picture() {
    let (w, h, scale) = (1920u32, 1080u32, 1.7f32);
    let g = graph();
    let layout = Layout::afresh(&g);
    let mut view = View::default();
    let zoom: f32 = std::env::var("PICTURE_ZOOM")
        .ok()
        .and_then(|z| z.parse().ok())
        .unwrap_or(0.0);
    if zoom > 0.0 {
        view.zoom = zoom;
        view.pan = [10.0, 10.0];
    } else {
        view.fit(layout.size(), [w as f32 / scale, h as f32 / scale]);
    }
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut renderer = Renderer::new(device, queue, format);
    renderer.set_picture(Picture::of(&g, &layout));
    let selection = std::env::var("PICTURE_SELECT").ok().and_then(|s| {
        let (kind, id) = s.split_once(':')?;
        let id = id.parse().ok()?;
        Some(match kind {
            "node" => Selection::Node(id),
            "port" => Selection::Port(id),
            _ => Selection::Link(id),
        })
    });
    let focus = match (selection, std::env::var("PICTURE_FIND")) {
        (Some(s), _) => Focus::of_selection(&g, s),
        (None, Ok(typed)) => Focus::of_search(&find(&g, layout.places.keys().copied(), &typed)),
        _ => Focus::default(),
    };
    let carry: Option<u32> = std::env::var("PICTURE_CARRY")
        .ok()
        .and_then(|p| p.parse().ok());
    let focus = match carry {
        Some(from) => Focus::of_carry(&g, from, &patchcord::engine::link::takers(&g, from), None),
        None => focus,
    };
    let mut chosen = Picture::chosen(&g, &layout, &focus);
    if let Some(from) = carry {
        let dot = patchcord::engine::geometry::port_dot(&g, &layout, from).unwrap();
        chosen.append(Picture::carried(
            &g,
            &layout,
            from,
            [dot[0] + 300.0, dot[1] - 100.0],
            false,
            None,
        ));
    }
    renderer.set_focus(focus, chosen);
    let texture = renderer.device().create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: w,
            height: h,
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
        [w, h],
        scale,
        &view,
        Picture::default(),
    );
    let buffer = renderer.device().create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (w * h * 4) as u64,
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
                bytes_per_row: Some(w * 4),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    renderer.queue().submit([encoder.finish()]);
    buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    renderer
        .device()
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    let rgba = buffer.slice(..).get_mapped_range().unwrap().to_vec();
    let mut ppm = format!("P6 {w} {h} 255\n").into_bytes();
    ppm.extend(rgba.chunks(4).flat_map(|p| [p[0], p[1], p[2]]));
    let path = format!("{}/target/engine.ppm", env!("CARGO_MANIFEST_DIR"));
    std::fs::write(&path, ppm).unwrap();
    eprintln!("written {path}");
}
