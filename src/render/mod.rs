//! Drawing with wgpu, as decision 0001 chose: the picture's triangles go to the GPU once, with
//! no copy kept; looks come from a table; text from glyphon. A frame is drawn only when asked
//! (UI-ENGINE-SHOWN-07).

pub mod picture;
pub mod text;

use crate::engine::view::View;
use crate::tokens::BACKGROUND;
use glyphon::{
    Cache, ColorMode, FontSystem, Resolution, SwashCache, TextArea, TextAtlas, TextBounds,
    TextRenderer, Viewport,
};
use picture::{Label, Look, Picture, Vertex};
use text::Shaped;

/// Samples a pixel: the graph's triangles are smoothed by multisampling.
const SAMPLES: u32 = 4;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Transform {
    scale: [f32; 2],
    offset: [f32; 2],
}

pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    pipeline: wgpu::RenderPipeline,
    transform: wgpu::Buffer,
    looks: wgpu::Buffer,
    bind: wgpu::BindGroup,
    vertices: Option<(wgpu::Buffer, u32)>,
    msaa: Option<(wgpu::Texture, [u32; 2])>,
    fonts: FontSystem,
    swash: SwashCache,
    atlas: TextAtlas,
    text: TextRenderer,
    viewport: Viewport,
    labels: Vec<(Label, Shaped)>,
}

impl Renderer {
    pub fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat) -> Renderer {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("graph"),
            source: wgpu::ShaderSource::Wgsl(include_str!("graph.wgsl").into()),
        });
        let multisample = wgpu::MultisampleState {
            count: SAMPLES,
            ..Default::default()
        };
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("graph"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32, 2 => Uint32],
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample,
            multiview_mask: None,
            cache: None,
        });
        let transform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("transform"),
            size: std::mem::size_of::<Transform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let (looks, bind) = Renderer::looks_buffer(&device, &pipeline, &transform, 1);
        let cache = Cache::new(&device);
        let mut atlas = TextAtlas::with_color_mode(&device, &queue, &cache, format, ColorMode::Web);
        let text = TextRenderer::new(&mut atlas, &device, multisample, None);
        let viewport = Viewport::new(&device, &cache);
        Renderer {
            device,
            queue,
            format,
            pipeline,
            transform,
            looks,
            bind,
            vertices: None,
            msaa: None,
            fonts: text::font_system(),
            swash: SwashCache::new(),
            atlas,
            text,
            viewport,
            labels: Vec::new(),
        }
    }

    fn looks_buffer(
        device: &wgpu::Device,
        pipeline: &wgpu::RenderPipeline,
        transform: &wgpu::Buffer,
        count: usize,
    ) -> (wgpu::Buffer, wgpu::BindGroup) {
        let looks = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("looks"),
            size: (count.max(1) * std::mem::size_of::<Look>()) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("graph"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: transform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: looks.as_entire_binding(),
                },
            ],
        });
        (looks, bind)
    }

    /// A new picture: its triangles and looks to the GPU, its text shaped.
    pub fn set_picture(&mut self, picture: Picture) {
        if picture.looks.len() * std::mem::size_of::<Look>() > self.looks.size() as usize {
            (self.looks, self.bind) = Renderer::looks_buffer(
                &self.device,
                &self.pipeline,
                &self.transform,
                picture.looks.len().next_power_of_two(),
            );
        }
        if !picture.looks.is_empty() {
            self.queue
                .write_buffer(&self.looks, 0, bytemuck::cast_slice(&picture.looks));
        }
        self.vertices = (!picture.vertices.is_empty()).then(|| {
            let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("picture"),
                size: (picture.vertices.len() * std::mem::size_of::<Vertex>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.queue
                .write_buffer(&buffer, 0, bytemuck::cast_slice(&picture.vertices));
            (buffer, picture.vertices.len() as u32)
        });
        let fonts = &mut self.fonts;
        self.labels = picture
            .labels
            .into_iter()
            .map(|label| {
                let shaped = text::shape(fonts, &label);
                (label, shaped)
            })
            .collect();
    }

    /// Draws a frame into `target`, `size` device pixels, at the window's `scale`.
    pub fn draw(&mut self, target: &wgpu::TextureView, size: [u32; 2], scale: f32, view: &View) {
        let [w, h] = size;
        let k = [2.0 * scale / w as f32, -2.0 * scale / h as f32];
        self.queue.write_buffer(
            &self.transform,
            0,
            bytemuck::bytes_of(&Transform {
                scale: [view.zoom * k[0], view.zoom * k[1]],
                offset: [view.pan[0] * k[0] - 1.0, view.pan[1] * k[1] + 1.0],
            }),
        );

        // text: only what is in the window
        self.viewport.update(
            &self.queue,
            Resolution {
                width: w,
                height: h,
            },
        );
        let to_window = |x: f32, y: f32| {
            [
                (x * view.zoom + view.pan[0]) * scale,
                (y * view.zoom + view.pan[1]) * scale,
            ]
        };
        let mut areas = Vec::new();
        for (label, shaped) in &self.labels {
            let x = if label.centred {
                label.x - shaped.width / 2.0
            } else if label.to_left {
                label.x - shaped.width
            } else {
                label.x
            };
            let [left, top] = to_window(x, label.baseline - shaped.above_baseline);
            let reach = [
                shaped.width * view.zoom * scale,
                label.size * 1.5 * view.zoom * scale,
            ];
            if left > w as f32 || top > h as f32 || left + reach[0] < 0.0 || top + reach[1] < 0.0 {
                continue;
            }
            areas.push(TextArea {
                buffer: &shaped.buffer,
                left,
                top,
                scale: view.zoom * scale,
                bounds: TextBounds {
                    left: 0,
                    top: 0,
                    right: w as i32,
                    bottom: h as i32,
                },
                default_color: text::colour(label, 1.0),
                custom_glyphs: &[],
            });
        }
        if let Err(e) = self.text.prepare(
            &self.device,
            &self.queue,
            &mut self.fonts,
            &mut self.atlas,
            &self.viewport,
            areas,
            &mut self.swash,
        ) {
            eprintln!("text: {e}");
        }

        if self.msaa.as_ref().is_none_or(|m| m.1 != size) {
            let texture = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("multisampled"),
                size: wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: SAMPLES,
                dimension: wgpu::TextureDimension::D2,
                format: self.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            self.msaa = Some((texture, size));
        }
        let msaa = self
            .msaa
            .as_ref()
            .expect("made above")
            .0
            .create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let [r, g, b] = BACKGROUND.0;
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("frame"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &msaa,
                    resolve_target: Some(target),
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: r as f64,
                            g: g as f64,
                            b: b as f64,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            if let Some((buffer, count)) = &self.vertices {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &self.bind, &[]);
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.draw(0..*count, 0..1);
            }
            if let Err(e) = self.text.render(&self.atlas, &self.viewport, &mut pass) {
                eprintln!("text: {e}");
            }
        }
        self.queue.submit([encoder.finish()]);
        self.atlas.trim();
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }
}
