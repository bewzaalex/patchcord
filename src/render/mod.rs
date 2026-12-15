//! Drawing with wgpu, as decision 0001 chose: the picture's triangles go to the GPU once, with
//! no copy kept; looks come from a table that a selection or a search rewrites; text from
//! glyphon. Over the graph, what is `selected`; over that, what the window shows (the find
//! field, a tooltip). A frame is drawn only when asked (UI-ENGINE-SHOWN-07).

pub mod fonts;
pub mod picture;
pub mod text;

use crate::engine::select::Focus;
use crate::engine::view::View;
use crate::tokens::{BACKGROUND, SCENE_LIGHT, SCENE_LIGHT_MIDDLE, SCENE_LIGHT_REACH};
use glyphon::{
    Cache, ColorMode, FontSystem, Resolution, SwashCache, TextArea, TextAtlas, TextBounds,
    TextRenderer, Viewport,
};
use picture::{Face, Label, Look, Picture, Rect, Vertex};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use text::Shaped;

/// The GPU Patchcord draws with, of those that can draw into its window: Vulkan on a GPU; where
/// there is none, OpenGL on a GPU; where there is no GPU, the software renderer, Vulkan first
/// (INTEGRATION-DESKTOP-RENDER-01). wgpu's own choice takes the first it finds, which may be the
/// software renderer before OpenGL on a GPU.
pub fn preferred_adapter(adapters: Vec<wgpu::Adapter>) -> Option<wgpu::Adapter> {
    adapters.into_iter().min_by_key(|a| {
        let info = a.get_info();
        let software = info.device_type == wgpu::DeviceType::Cpu;
        let vulkan = info.backend == wgpu::Backend::Vulkan;
        let gl = info.backend == wgpu::Backend::Gl;
        (software, !vulkan, !gl)
    })
}

/// How the GPU's memory is handed out: in blocks of 4 to 32 MB. wgpu's own choice for little
/// memory took larger blocks, whose unused ends held a third of what Patchcord had: on `stress`,
/// the panels open, 136.5 MB, and 91.4 MB in these blocks, measured
/// (QUALITY-PERFORMANCE-MEMORY-03).
pub const MEMORY_HINTS: wgpu::MemoryHints = wgpu::MemoryHints::Manual {
    suballocated_device_memory_block_size: 4 << 20..32 << 20,
};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Transform {
    scale: [f32; 2],
    offset: [f32; 2],
    /// The graph's room lit, in the frame's pixels; width 0: not lit (UI-ENGINE-LIGHT-01).
    room: [f32; 4],
    /// `scene-light-middle`, `scene-light-reach`, then padding.
    middle: [f32; 4],
    background: [f32; 4],
    /// `scene-light`'s colours, each with where it stands.
    stops: [[f32; 4]; 3],
}

/// Triangles on the GPU and how many.
struct Triangles(wgpu::Buffer, u32);

/// Lines of text, shaped.
struct Text {
    lines: Vec<(Label, Rc<Shaped>)>,
}

/// What a line of the window's text is shaped from: the same key, the same shape.
#[derive(Clone, PartialEq, Eq, Hash)]
struct ShapeKey {
    text: String,
    face: Face,
    size: u32,
    width: u32,
    wrap: bool,
}

impl ShapeKey {
    fn of(label: &Label) -> ShapeKey {
        ShapeKey {
            text: label.text.clone(),
            face: label.face,
            size: label.size.to_bits(),
            width: label.width.to_bits(),
            wrap: label.wrap,
        }
    }
}

pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    pipeline: wgpu::RenderPipeline,
    scene_transform: wgpu::Buffer,
    window_transform: wgpu::Buffer,
    looks: wgpu::Buffer,
    scene_bind: wgpu::BindGroup,
    window_bind: wgpu::BindGroup,
    /// The graph, its triangles sent once; its elements kept to work out their looks.
    picture: Picture,
    graph: Option<Triangles>,
    graph_text: Text,
    /// The graph's error marks' text, drawn with what is over the graph's text.
    marks_text: Text,
    /// What was shaped of the graph's text, its marks' and the selection's, kept to be taken
    /// again when the same line comes back.
    graph_shaped: HashMap<ShapeKey, Rc<Shaped>>,
    marks_shaped: HashMap<ShapeKey, Rc<Shaped>>,
    chosen_shaped: HashMap<ShapeKey, Rc<Shaped>>,
    focus: Focus,
    /// What is `selected`, over the graph.
    chosen: Option<Triangles>,
    /// Up to which of its vertices what turns `selected` is drawn under the graph's blocks.
    chosen_under: u32,
    chosen_looks: Vec<Look>,
    chosen_text: Text,
    msaa: Option<(wgpu::Texture, [u32; 2])>,
    fonts: FontSystem,
    swash: SwashCache,
    atlas: TextAtlas,
    /// The graph's text, drawn after the graph; the text of what is over it (error marks, the
    /// selection), after that; the window's, after what the window shows.
    text: TextRenderer,
    over_text: TextRenderer,
    window_text: TextRenderer,
    /// The text of what floats over the window's own (`Picture::float`).
    floating_text: TextRenderer,
    /// A failure drawing text, said once until its reason changes
    /// (INTEGRATION-DESKTOP-STDERR-01).
    text_failed: std::cell::RefCell<crate::stderr::Once>,
    /// The window's text, shaped once and kept while it is shown: a panel's lines stay the
    /// same from frame to frame, while a notice's ring asks for a frame each 16 ms. Measured on
    /// `stress` with the inspector, Under the hood and Devices open, the same frame drawn again
    /// (P-7): on the reference machine's GPU 2.9 ms a frame kept, 4.2 ms shaped each time
    /// (median, three runs each); with llvmpipe 24.2 ms against 25.7 ms.
    window_shaped: HashMap<ShapeKey, Shaped>,
    viewport: Viewport,
    /// `text.hinting`
    hinting: bool,
    /// Samples a pixel: `smooth-samples` when `render.smoothing`, else 1, and then no
    /// multisampled texture at all.
    samples: u32,
}

/// Lines of text shaped, each taken from `kept` where the same was shaped before: a graph's
/// change leaves most of its text as it was, and shaping it all again took 96 ms on `stress`,
/// measured. `kept` keeps only what these lines use.
fn shape_kept(
    fonts: &mut FontSystem,
    labels: Vec<Label>,
    hinting: bool,
    kept: &mut HashMap<ShapeKey, Rc<Shaped>>,
) -> Text {
    let mut now = HashMap::new();
    let lines = labels
        .into_iter()
        .map(|label| {
            let key = ShapeKey::of(&label);
            let shaped = now
                .get(&key)
                .or_else(|| kept.get(&key))
                .cloned()
                .unwrap_or_else(|| Rc::new(text::shape(fonts, &label, hinting)));
            now.insert(key, shaped.clone());
            (label, shaped)
        })
        .collect();
    *kept = now;
    Text { lines }
}

/// What the window shows over the graph, taken in for a frame: its triangles, the rectangles
/// its pieces are held to, its text.
struct WindowPart {
    triangles: Option<Triangles>,
    clips: Vec<(u32, Option<Rect>)>,
    labels: Vec<Label>,
    /// From which vertex and which label on it floats over the rest, its text too.
    over_from: (u32, usize),
    /// The graph's room lit; its ground, the vertices up to `under_graph`, drawn before the
    /// graph (UI-ENGINE-LIGHT-01).
    light: Option<Rect>,
    under_graph: u32,
}

/// The vertices `from` to `to` of some triangles, as far as there are.
fn draw_part(pass: &mut wgpu::RenderPass, triangles: &Option<Triangles>, from: u32, to: u32) {
    if let Some(Triangles(buffer, count)) = triangles {
        pass.set_vertex_buffer(0, buffer.slice(..));
        pass.draw(from.min(*count)..to.min(*count), 0..1);
    }
}

/// Where a line of the graph's text is drawn in the window, at the view's zoom; None when it is
/// out of the window.
fn graph_text_area<'a>(
    label: &Label,
    shaped: &'a Shaped,
    alpha: f32,
    view: &View,
    scale: f32,
    [w, h]: [u32; 2],
    bounds: TextBounds,
) -> Option<TextArea<'a>> {
    let at = view.to_window([
        left_of(label, shaped),
        label.baseline - shaped.above_baseline,
    ]);
    let (left, top) = (at[0] * scale, at[1] * scale);
    let reach = [
        shaped.width * view.zoom * scale,
        label.size * text::REACH_DOWN * view.zoom * scale,
    ];
    if left > w as f32 || top > h as f32 || left + reach[0] < 0.0 || top + reach[1] < 0.0 {
        return None;
    }
    Some(TextArea {
        buffer: &shaped.buffer,
        left,
        top,
        scale: view.zoom * scale,
        bounds,
        default_color: text::colour(label, alpha),
        custom_glyphs: &[],
    })
}

/// Where a shaped line starts, in its own space.
fn left_of(label: &Label, shaped: &Shaped) -> f32 {
    if label.centred {
        label.x - shaped.width / 2.0
    } else if label.to_left {
        label.x - shaped.width
    } else {
        label.x
    }
}

/// The window's triangles in pieces, each with the rectangle it is held to (None: the whole
/// window).
fn pieces(clips: &[(u32, Option<Rect>)], count: u32) -> Vec<(std::ops::Range<u32>, Option<Rect>)> {
    let mut pieces = Vec::new();
    let (mut from, mut rect) = (0, None);
    for &(at, next) in clips {
        let at = at.min(count);
        if at > from {
            pieces.push((from..at, rect));
        }
        (from, rect) = (at, next);
    }
    if count > from {
        pieces.push((from..count, rect));
    }
    pieces
}

/// A rectangle of the window in the target's pixels, within it; None when nothing of it is.
fn scissor(rect: Option<Rect>, scale: f32, size: [u32; 2]) -> Option<[u32; 4]> {
    let [x, y, w, h] = rect.unwrap_or([0.0, 0.0, f32::MAX, f32::MAX]);
    let left = (x * scale).floor().clamp(0.0, size[0] as f32) as u32;
    let top = (y * scale).floor().clamp(0.0, size[1] as f32) as u32;
    let right = ((x + w) * scale).ceil().clamp(0.0, size[0] as f32) as u32;
    let bottom = ((y + h) * scale).ceil().clamp(0.0, size[1] as f32) as u32;
    (right > left && bottom > top).then_some([left, top, right - left, bottom - top])
}

impl Renderer {
    /// Samples a pixel the frame is drawn with (INTEGRATION-DESKTOP-RENDER-02).
    pub fn samples(&self) -> u32 {
        self.samples
    }

    /// A renderer with fonts made ready before (`text::fonts_ready`), its text hinted as
    /// `text.hinting` says (INTEGRATION-DESKTOP-FONTS-02), its edges smoothed as
    /// `render.smoothing` says (INTEGRATION-DESKTOP-RENDER-02).
    pub fn with_fonts(
        device: wgpu::Device,
        queue: wgpu::Queue,
        format: wgpu::TextureFormat,
        fonts: FontSystem,
        hinting: bool,
        smoothing: bool,
    ) -> Renderer {
        let samples = if smoothing {
            crate::tokens::SMOOTH_SAMPLES
        } else {
            1
        };
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("graph"),
            source: wgpu::ShaderSource::Wgsl(include_str!("graph.wgsl").into()),
        });
        let multisample = wgpu::MultisampleState {
            count: samples,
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
        let transform = |label| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: std::mem::size_of::<Transform>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let (scene_transform, window_transform) = (transform("scene"), transform("window"));
        let looks = Renderer::looks_buffer(&device, 1);
        let scene_bind = Renderer::bind(&device, &pipeline, &scene_transform, &looks);
        let window_bind = Renderer::bind(&device, &pipeline, &window_transform, &looks);
        let cache = Cache::new(&device);
        let mut atlas = TextAtlas::with_color_mode(&device, &queue, &cache, format, ColorMode::Web);
        let text = TextRenderer::new(&mut atlas, &device, multisample, None);
        let over_text = TextRenderer::new(&mut atlas, &device, multisample, None);
        let window_text = TextRenderer::new(&mut atlas, &device, multisample, None);
        let floating_text = TextRenderer::new(&mut atlas, &device, multisample, None);
        let viewport = Viewport::new(&device, &cache);
        Renderer {
            device,
            queue,
            format,
            pipeline,
            scene_transform,
            window_transform,
            looks,
            scene_bind,
            window_bind,
            picture: Picture::default(),
            graph: None,
            graph_text: Text { lines: Vec::new() },
            marks_text: Text { lines: Vec::new() },
            graph_shaped: HashMap::new(),
            marks_shaped: HashMap::new(),
            chosen_shaped: HashMap::new(),
            focus: Focus::default(),
            chosen: None,
            chosen_under: 0,
            chosen_looks: Vec::new(),
            chosen_text: Text { lines: Vec::new() },
            msaa: None,
            fonts,
            hinting,
            samples,
            swash: SwashCache::new(),
            atlas,
            text,
            over_text,
            window_text,
            floating_text,
            text_failed: Default::default(),
            window_shaped: HashMap::new(),
            viewport,
        }
    }

    fn looks_buffer(device: &wgpu::Device, count: usize) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("looks"),
            size: (count.max(1) * std::mem::size_of::<Look>()) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn bind(
        device: &wgpu::Device,
        pipeline: &wgpu::RenderPipeline,
        transform: &wgpu::Buffer,
        looks: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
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
        })
    }

    fn triangles(&self, vertices: &[Vertex]) -> Option<Triangles> {
        (!vertices.is_empty()).then(|| {
            let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("triangles"),
                size: std::mem::size_of_val(vertices) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.queue
                .write_buffer(&buffer, 0, bytemuck::cast_slice(vertices));
            Triangles(buffer, vertices.len() as u32)
        })
    }

    /// Writes the looks: the graph's for the focus, then what is `selected`, then `tail`.
    fn write_looks(&mut self, tail: &[Look]) {
        let mut all = self.picture.looks(&self.focus);
        all.extend(&self.chosen_looks);
        all.extend(tail);
        if std::mem::size_of_val(all.as_slice()) > self.looks.size() as usize {
            self.looks = Renderer::looks_buffer(&self.device, all.len().next_power_of_two());
            self.scene_bind = Renderer::bind(
                &self.device,
                &self.pipeline,
                &self.scene_transform,
                &self.looks,
            );
            self.window_bind = Renderer::bind(
                &self.device,
                &self.pipeline,
                &self.window_transform,
                &self.looks,
            );
        }
        if !all.is_empty() {
            self.queue
                .write_buffer(&self.looks, 0, bytemuck::cast_slice(&all));
        }
    }

    /// The number of looks before the window's own.
    fn graph_looks(&self) -> u32 {
        (self.picture.looks(&Focus::default()).len() + self.chosen_looks.len()) as u32
    }

    /// A new picture of the graph: its triangles to the GPU, its text shaped.
    pub fn set_picture(&mut self, mut picture: Picture) {
        self.graph = self.triangles(&picture.vertices);
        picture.vertices = Vec::new(); // on the GPU now: no copy kept
        let labels = std::mem::take(&mut picture.labels);
        self.graph_text = shape_kept(
            &mut self.fonts,
            labels,
            self.hinting,
            &mut self.graph_shaped,
        );
        let marks = std::mem::take(&mut picture.mark_labels);
        self.marks_text = shape_kept(&mut self.fonts, marks, self.hinting, &mut self.marks_shaped);
        self.picture = picture;
        self.write_looks(&[]);
    }

    /// A new selection or search: the graph's looks again, and what turns `selected` over it.
    pub fn set_focus(&mut self, focus: Focus, chosen: Picture) {
        self.focus = focus;
        let first = self.picture.looks(&Focus::default()).len() as u32;
        self.chosen_under = chosen.under_blocks_until;
        let (vertices, looks, labels) = chosen.renumbered(first);
        self.chosen = self.triangles(&vertices);
        self.chosen_looks = looks;
        self.chosen_text = shape_kept(
            &mut self.fonts,
            labels,
            self.hinting,
            &mut self.chosen_shaped,
        );
        self.write_looks(&[]);
    }

    /// The whole text of a cut line under a point of the window, for a tooltip
    /// (UI-ENGINE-BLOCK-04, PORT-04, LINK-03, AREA-04).
    pub fn tip_at(&self, at: [f32; 2], view: &View) -> Option<String> {
        let p = view.to_scene(at);
        let lines = self.graph_text.lines.iter().chain(&self.marks_text.lines);
        lines.into_iter().find_map(|(label, shaped)| {
            let left = left_of(label, shaped);
            let top = label.baseline - shaped.above_baseline;
            let area = [left, top, shaped.width, label.size * text::HOVER_LINE];
            (label.tip && shaped.cut && picture::inside(p, area)).then(|| label.text.clone())
        })
    }

    /// Draws a frame into `target`, `size` device pixels, at the window's `scale`; `window` is
    /// what the window shows over the graph, in its logical pixels.
    pub fn draw(
        &mut self,
        target: &wgpu::TextureView,
        size: [u32; 2],
        scale: f32,
        view: &View,
        window: Picture,
    ) {
        let window = self.take_window(window);
        self.write_transforms(size, scale, view, window.light);
        self.prepare_text(size, scale, view, &window.labels, window.over_from.1);
        let msaa = self.samples_view(size);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let [r, g, b] = BACKGROUND.0;
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("frame"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    // smoothed: drawn into the samples, then resolved into the frame
                    view: msaa.as_ref().unwrap_or(target),
                    resolve_target: msaa.as_ref().map(|_| target),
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
            // the room's ground, lit, under the graph (UI-ENGINE-LIGHT-01)
            if window.under_graph > 0 {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &self.window_bind, &[]);
                draw_part(&mut pass, &window.triangles, 0, window.under_graph);
            }
            self.draw_graph(&mut pass);
            self.draw_window(&mut pass, &window, scale, size);
        }
        self.queue.submit([encoder.finish()]);
        self.atlas.trim();
    }

    /// Where the scene and the window are drawn on the screen: the view's zoom and place, the
    /// window's scale; and the light on the graph's room, in the frame's pixels, so it stays
    /// with the room, not the graph (UI-ENGINE-LIGHT-01).
    /// The light worked out for each pixel of the room: measured on `stress` with all three
    /// panels on, three runs each against 5f81348's (P-7), frames 0.3 to 1.4 ms slower on the GPU
    /// (carry p95 9.1 to 9.5 ms, against 8.1 to 9.2), 1 to 5 with llvmpipe (select 27.4 to 28.1,
    /// against 22.8 to 24.5), within budget.
    fn write_transforms(&mut self, [w, h]: [u32; 2], scale: f32, view: &View, light: Option<Rect>) {
        let k = [2.0 * scale / w as f32, -2.0 * scale / h as f32];
        let [r, g, b] = BACKGROUND.0;
        let lit = Transform {
            scale: k,
            offset: [-1.0, 1.0],
            room: light.map_or([0.0; 4], |room| room.map(|v| v * scale)),
            middle: [
                SCENE_LIGHT_MIDDLE[0],
                SCENE_LIGHT_MIDDLE[1],
                SCENE_LIGHT_REACH,
                0.0,
            ],
            background: [r, g, b, 1.0],
            stops: SCENE_LIGHT.map(|(at, c)| [c.0[0], c.0[1], c.0[2], at]),
        };
        self.queue.write_buffer(
            &self.scene_transform,
            0,
            bytemuck::bytes_of(&Transform {
                scale: [view.zoom * k[0], view.zoom * k[1]],
                offset: [view.pan[0] * k[0] - 1.0, view.pan[1] * k[1] + 1.0],
                ..lit
            }),
        );
        self.queue
            .write_buffer(&self.window_transform, 0, bytemuck::bytes_of(&lit));
    }

    /// What the window shows over the graph, taken in: its triangles to the GPU, its looks
    /// after the graph's, its text shaped where it wasn't already.
    fn take_window(&mut self, window: Picture) -> WindowPart {
        let mut window = window;
        let clips = std::mem::take(&mut window.clips);
        let (light, under_graph) = (window.light, window.under_graph);
        let over_from = window
            .over_from
            .unwrap_or((window.vertices.len() as u32, window.labels.len()));
        let (window_vertices, window_looks, window_labels) = window.renumbered(self.graph_looks());
        self.write_looks(&window_looks);
        let window_triangles = self.triangles(&window_vertices);
        let mut shown = HashSet::new();
        for label in &window_labels {
            let key = ShapeKey::of(label);
            if !self.window_shaped.contains_key(&key) {
                let shaped = text::shape(&mut self.fonts, label, self.hinting);
                self.window_shaped.insert(key.clone(), shaped);
            }
            shown.insert(key);
        }
        self.window_shaped.retain(|k, _| shown.contains(k));

        WindowPart {
            triangles: window_triangles,
            clips,
            labels: window_labels,
            over_from,
            light,
            under_graph,
        }
    }

    /// The text of a frame laid out: the graph's, only what is in the window; then what is
    /// over it; then the window's own.
    fn prepare_text(
        &mut self,
        [w, h]: [u32; 2],
        scale: f32,
        view: &View,
        window_labels: &[Label],
        over_from: usize,
    ) {
        self.viewport.update(
            &self.queue,
            Resolution {
                width: w,
                height: h,
            },
        );
        let bounds = TextBounds {
            left: 0,
            top: 0,
            right: w as i32,
            bottom: h as i32,
        };
        // the graph's text, only what is in the window; then what is over it
        let focus = &self.focus;
        let areas: Vec<TextArea> = self
            .graph_text
            .lines
            .iter()
            .filter_map(|(l, s)| {
                let alpha = Picture::label_alpha(l, focus);
                graph_text_area(l, s, alpha, view, scale, [w, h], bounds)
            })
            .collect();
        let over_areas: Vec<TextArea> = self
            .marks_text
            .lines
            .iter()
            .map(|(l, s)| (l, s, Picture::label_alpha(l, focus)))
            .chain(self.chosen_text.lines.iter().map(|(l, s)| (l, s, 1.0)))
            .filter_map(|(l, s, alpha)| graph_text_area(l, s, alpha, view, scale, [w, h], bounds))
            .collect();
        let mut window_areas = Vec::new();
        let mut floating_areas = Vec::new();
        for (i, label) in window_labels.iter().enumerate() {
            let shaped = &self.window_shaped[&ShapeKey::of(label)];
            let left = left_of(label, shaped) * scale;
            let top = (label.baseline - shaped.above_baseline) * scale;
            let bounds = label.clip.map_or(bounds, |[x, y, cw, ch]| TextBounds {
                left: (x * scale).floor() as i32,
                top: (y * scale).floor() as i32,
                right: ((x + cw) * scale).ceil() as i32,
                bottom: ((y + ch) * scale).ceil() as i32,
            });
            let area = TextArea {
                buffer: &shaped.buffer,
                left,
                top,
                scale,
                bounds,
                default_color: text::colour(label, 1.0),
                custom_glyphs: &[],
            };
            if i < over_from {
                window_areas.push(area);
            } else {
                floating_areas.push(area);
            }
        }
        // the graph's text, the marks' over it, the window's over all: each its own renderer
        for (renderer, areas) in [
            (&mut self.text, areas),
            (&mut self.over_text, over_areas),
            (&mut self.window_text, window_areas),
            (&mut self.floating_text, floating_areas),
        ] {
            if let Err(e) = renderer.prepare(
                &self.device,
                &self.queue,
                &mut self.fonts,
                &mut self.atlas,
                &self.viewport,
                areas,
                &mut self.swash,
            ) {
                self.text_failed
                    .borrow_mut()
                    .say(crate::stderr::text_undrawn(e));
            }
        }
    }

    /// The multisampled texture to draw into when edges are smoothed, made again when the
    /// frame's size changes; none when not smoothed (INTEGRATION-DESKTOP-RENDER-02).
    fn samples_view(&mut self, size: [u32; 2]) -> Option<wgpu::TextureView> {
        let [w, h] = size;
        if self.samples > 1 && self.msaa.as_ref().is_none_or(|m| m.1 != size) {
            let texture = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("multisampled"),
                size: wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: self.samples,
                dimension: wgpu::TextureDimension::D2,
                format: self.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            self.msaa = Some((texture, size));
        }
        (self.samples > 1).then(|| {
            self.msaa
                .as_ref()
                .expect("made above")
                .0
                .create_view(&Default::default())
        })
    }

    /// The graph's part of a frame, in its layers: its links and frames; a selected node's links;
    /// its blocks; its text; its error marks and what turns `selected`; their text
    /// (UI-ENGINE-AREA-04, UI-ENGINE-SELECT-01, 03).
    fn draw_graph(&self, pass: &mut wgpu::RenderPass) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.scene_bind, &[]);
        let (blocks, over, under) = (
            self.picture.blocks_from,
            self.picture.marks_from,
            self.chosen_under,
        );
        draw_part(pass, &self.graph, 0, blocks);
        draw_part(pass, &self.chosen, 0, under);
        draw_part(pass, &self.graph, blocks, over);
        if let Err(e) = self.text.render(&self.atlas, &self.viewport, pass) {
            self.text_failed
                .borrow_mut()
                .say(crate::stderr::text_undrawn(e));
        }
        // the text drawn with its own pipeline: ours again for what goes over it
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.scene_bind, &[]);
        draw_part(pass, &self.graph, over, u32::MAX);
        draw_part(pass, &self.chosen, under, u32::MAX);
        if let Err(e) = self.over_text.render(&self.atlas, &self.viewport, pass) {
            self.text_failed
                .borrow_mut()
                .say(crate::stderr::text_undrawn(e));
        }
    }

    /// What the window shows over the graph: its pieces, each held to its rectangle; its text;
    /// then what floats over all of it, and its text.
    fn draw_window(
        &self,
        pass: &mut wgpu::RenderPass,
        window: &WindowPart,
        scale: f32,
        size: [u32; 2],
    ) {
        let over = window.over_from.0;
        for (from, to, text) in [
            (window.under_graph, over, &self.window_text),
            (over, u32::MAX, &self.floating_text),
        ] {
            if let Some(Triangles(buffer, count)) = &window.triangles {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &self.window_bind, &[]);
                pass.set_vertex_buffer(0, buffer.slice(..));
                for (range, rect) in pieces(&window.clips, *count) {
                    let range = range.start.max(from)..range.end.min(to);
                    if range.is_empty() {
                        continue;
                    }
                    match scissor(rect, scale, size) {
                        Some([x, y, sw, sh]) => pass.set_scissor_rect(x, y, sw, sh),
                        None => continue,
                    }
                    pass.draw(range, 0..1);
                }
                pass.set_scissor_rect(0, 0, size[0], size[1]);
            }
            if let Err(e) = text.render(&self.atlas, &self.viewport, pass) {
                self.text_failed
                    .borrow_mut()
                    .say(crate::stderr::text_undrawn(e));
            }
        }
    }

    /// How many lines a text takes, wrapped at `width`.
    pub fn lines(&mut self, text: &str, face: picture::Face, size: f32, width: f32) -> usize {
        let label = Label::new(text, face, size, crate::tokens::TEXT, [0.0, 0.0], width).wrapped();
        text::shape(&mut self.fonts, &label, self.hinting).lines
    }

    /// How wide a line of text is, in logical pixels, as it would be drawn.
    pub fn measure(&mut self, text: &str, face: picture::Face, size: f32) -> f32 {
        let label = Label::new(text, face, size, crate::tokens::TEXT, [0.0, 0.0], f32::MAX);
        text::shape(&mut self.fonts, &label, self.hinting).width
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }
}
