//! How Patchcord draws on the desktop's GPU (spec/integration/desktop.md «RENDER»). Needs a GPU,
//! so ignored by default; run with
//! `cargo test --test integration_desktop_render -- --ignored`.

mod common;

use patchcord::engine::layout::Layout;
use patchcord::engine::view::View;
use patchcord::model::Graph;
use patchcord::render::picture::Picture;
use patchcord::render::{Renderer, text};

/// A frame of the typical graph drawn with smoothing as said; the renderer, to ask after it.
fn drawn(smoothing: bool) -> Renderer {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut renderer =
        Renderer::with_fonts(device, queue, format, text::font_system(), false, smoothing);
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
    assert_eq!(drawn(true).samples(), 4, "smoothed: four samples a pixel");
    assert_eq!(
        drawn(false).samples(),
        1,
        "not smoothed: one, and still drawn"
    );
}
