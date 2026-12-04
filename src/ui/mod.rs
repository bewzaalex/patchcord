//! The window: PipeWire's changes in, the user's mouse and keys, frames out.

use crate::engine::geometry::BLOCK_WIDTH;
use crate::engine::layout::Layout;
use crate::engine::view::View;
use crate::model::{Graph, Kind, Objects};
use crate::pipewire::{self, Update};
use crate::render::Renderer;
use crate::render::picture::Picture;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, ModifiersState};
use winit::platform::wayland::WindowAttributesExtWayland;
use winit::window::{Window, WindowId};

/// The application's id (INTEGRATION-DESKTOP-ENTRY-01).
pub const APP_ID: &str = "io.github.bewzaalex.Patchcord";

/// One wheel step (120) zooms by this much (BEHAVIOR-ENGINE-NAV-01).
const WHEEL: f32 = 1.0015;
/// Ctrl+= and Ctrl+-: as one wheel step.
const KEY_ZOOM: f32 = 1.197;
/// A press that moves less than this is a click, not a drag.
const DRAG_FROM: f32 = 4.0;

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
                Update::Put(object) => self.objects.put(object),
                Update::Remove(id) => self.objects.remove(id),
                Update::Gone(why) => eprintln!("PipeWire: {why}"),
            }
            self.changed = true;
        }
    }

    /// The graph, its layout and its picture again, after a change.
    fn rebuild(&mut self) {
        self.graph = Graph::from_objects(&self.objects, self.own_client());
        let layout = match &self.layout {
            Some(old) if self.fitted => old.update(&self.graph),
            _ => Layout::afresh(&self.graph),
        };
        if !self.fitted && !layout.places.is_empty() {
            self.view.fit(layout.size(), self.window_size());
            self.fitted = true;
        }
        if let Some(s) = &mut self.surface {
            s.renderer.set_picture(Picture::of(&self.graph, &layout));
        }
        self.layout = Some(layout);
        self.redraw();
    }

    /// Is there a block under this point of the window?
    fn on_block(&self, at: [f32; 2]) -> bool {
        let p = self.view.to_scene(at);
        self.layout.as_ref().is_some_and(|l| {
            l.places.values().any(|b| {
                p[0] >= b.x && p[0] <= b.x + BLOCK_WIDTH && p[1] >= b.y && p[1] <= b.y + b.height
            })
        })
    }

    fn key(&mut self, key: &Key) {
        let window = self.window_size();
        let ctrl = self.modifiers.control_key();
        match key {
            Key::Character(c) if !ctrl && c.eq_ignore_ascii_case("f") => {
                if let Some(l) = &self.layout {
                    self.view.fit(l.size(), window);
                }
            }
            Key::Character(c) if ctrl && c == "0" => self.view.actual_size(window),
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
            memory_hints: wgpu::MemoryHints::MemoryUsage, // decision 0001: the default holds 226 MB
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
        let renderer = Renderer::new(device, queue, config.format);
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

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if std::mem::take(&mut self.changed) {
            self.rebuild();
        }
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
                if let Some(from) = self.press {
                    if !self.dragging
                        && (at[0] - from[0]).abs() + (at[1] - from[1]).abs() > DRAG_FROM
                    {
                        self.dragging = true;
                    }
                    if self.dragging {
                        self.view
                            .move_by([at[0] - self.cursor[0], at[1] - self.cursor[1]]);
                        self.redraw();
                    }
                }
                self.cursor = at;
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => match state {
                // dragging an empty place moves the graph (BEHAVIOR-ENGINE-NAV-02)
                ElementState::Pressed if !self.on_block(self.cursor) => {
                    self.press = Some(self.cursor);
                    self.dragging = false;
                }
                _ => self.press = None,
            },
            WindowEvent::MouseWheel { delta, .. } => {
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
                self.redraw();
            }
            WindowEvent::PinchGesture { delta, .. } => {
                self.view.zoom_at(self.cursor, 1.0 + delta as f32);
                self.redraw();
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                self.key(&event.logical_key)
            }
            WindowEvent::RedrawRequested => {
                let Some(s) = &mut self.surface else { return };
                let frame = match s.surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(f)
                    | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
                    _ => return,
                };
                let target = frame.texture.create_view(&Default::default());
                let scale = s.window.scale_factor() as f32;
                s.renderer.draw(
                    &target,
                    [s.config.width, s.config.height],
                    scale,
                    &self.view,
                );
                s.window.pre_present_notify();
                s.renderer.queue().present(frame);
            }
            _ => {}
        }
    }
}

/// Runs Patchcord until its window is closed. Wayland only (INTEGRATION-DESKTOP-WINDOW-01).
pub fn run() {
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        eprintln!("Patchcord needs Wayland: WAYLAND_DISPLAY is not set.");
        std::process::exit(1);
    }
    let event_loop = EventLoop::<PipeWireChanged>::with_user_event()
        .build()
        .expect("an event loop");
    event_loop.set_control_flow(ControlFlow::Wait);
    let proxy: EventLoopProxy<PipeWireChanged> = event_loop.create_proxy();
    let (tx, rx) = channel();
    let _pipewire = pipewire::start(tx, move || {
        let _ = proxy.send_event(PipeWireChanged);
    });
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
    };
    event_loop.run_app(&mut app).expect("the event loop");
}
