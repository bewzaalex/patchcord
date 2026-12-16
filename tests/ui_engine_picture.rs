//! A picture of Engine without a window, to look at: the graph drawn into a texture and saved as
//! a PPM in target/. Ignored by default; run with
//! `cargo test --release --test ui_engine_picture -- --ignored`; PICTURE_GRAPH=name|live,
//! PICTURE_ZOOM=z, PICTURE_SELECT=node:id|port:id|link:id, PICTURE_FIND=text,
//! PICTURE_CARRY=port (a new link carried from it, 300 right and 100 up of its dot),
//! PICTURE_INSPECT=info|props|params (the inspector on, on that tab, showing the selection),
//! PICTURE_FOLD=EnumFormat,Props (those parameters folded), PICTURE_SCROLL=lines,
//! PICTURE_UTH=system|objects|pw-top|events|problems (Under the hood on, on that tab),
//! PICTURE_UTH_SCROLL=lines; PICTURE_DEVICES=card|open:<a field's words> (Devices on, that
//! field's list open); PICTURE_SIZE=WxH (device pixels), PICTURE_SCALE=s,
//! PICTURE_FONT_SIZE=px (`font.size`), PICTURE_OUT=path (target/engine.ppm unless said): the README's screenshots
//! (tools/screenshots.py).

mod common;

use patchcord::engine::layout::Layout;
use patchcord::engine::select::{Focus, Selection, find};
use patchcord::engine::view::View;
use patchcord::model::{Graph, Objects};
use patchcord::render::Renderer;
use patchcord::render::picture::Picture;
use patchcord::tokens::{TOOLBAR_HEIGHT, ZOOM_MAX, ZOOM_MIN};
use patchcord::ui::inspector::Inspector;
use patchcord::ui::toolbar::{State, Toolbar};

/// Devices drawn, a field's list opened first where `how` says `open:<its words>`
/// (UI-ENGINE-DEVICES).
fn draw_devices(
    d: &mut patchcord::ui::devices::Devices,
    how: &str,
    window: &mut Picture,
    renderer: &mut Renderer,
    size: [f32; 2],
    graph_width: f32,
    room_bottom: f32,
) {
    let mut measure = |t: &str, face, size| renderer.measure(t, face, size);
    if let Some(field) = how.strip_prefix("open:") {
        // a first drawing finds the field, to open it as a click would
        let mut first = Picture::default();
        d.draw(
            &mut first,
            &mut measure,
            TOOLBAR_HEIGHT,
            size,
            graph_width,
            room_bottom,
        );
        let at = first
            .labels
            .iter()
            .find(|l| l.text == field)
            .map(|l| [l.x + 4.0, l.baseline - 4.0])
            .expect("the field to open");
        d.press(at);
    }
    d.draw(
        window,
        &mut measure,
        TOOLBAR_HEIGHT,
        size,
        graph_width,
        room_bottom,
    );
}

fn objects() -> Objects {
    match std::env::var("PICTURE_GRAPH").as_deref() {
        Ok("live") => {
            let out = std::process::Command::new("pw-dump")
                .output()
                .expect("pw-dump");
            Objects::from_dump(&String::from_utf8_lossy(&out.stdout)).unwrap()
        }
        Ok(name) => common::test_objects(name),
        Err(_) => common::test_objects("typical"),
    }
}

#[test]
#[ignore = "draws a picture to look at"]
fn ui_engine_picture() {
    let (w, h) = std::env::var("PICTURE_SIZE")
        .ok()
        .and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or((1920u32, 1080u32));
    let scale: f32 = std::env::var("PICTURE_SCALE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1.7);
    let objects = objects();
    let g = Graph::from_objects(&objects, None);
    let layout = Layout::afresh(&g);
    let mut view = View::default();
    let zoom: f32 = std::env::var("PICTURE_ZOOM")
        .ok()
        .and_then(|z| z.parse().ok())
        .unwrap_or(0.0);
    if zoom > 0.0 {
        view.zoom = zoom;
        view.pan = [10.0, 10.0 + TOOLBAR_HEIGHT];
    }
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut renderer =
        Renderer::with_fonts(device, queue, format, common::font_system(), false, true);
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
        (None, Ok(typed)) => Focus::of_search(&find(&g, &layout.places, &typed)),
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
            None,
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
    let mut window = Picture::default();
    // PICTURE_FONT_SIZE: the window's parts laid out in its own units, drawn at that size's
    // share of 11 px; the graph in pixels (INTEGRATION-DESKTOP-FONTS-03)
    let k = std::env::var("PICTURE_FONT_SIZE")
        .ok()
        .and_then(|s| s.parse::<f32>().ok())
        .map_or(1.0, |s| s / patchcord::tokens::FONT_SIZE_BASE);
    let size = [w as f32 / scale / k, h as f32 / scale / k];
    let mut under = [0.0, size[1], size[0], 0.0];
    let selected = selection.map(|s| match s {
        Selection::Node(id) | Selection::Port(id) | Selection::Link(id) | Selection::Object(id) => {
            id
        }
    });
    // Devices on, if asked: a band at the top where its panel doesn't fit (UI-ENGINE-DEVICES-01)
    let how = std::env::var("PICTURE_DEVICES").ok();
    let mut devices = how.as_ref().map(|_| {
        let mut d = patchcord::ui::devices::Devices::new(true, true);
        d.refresh(&objects, &g);
        d
    });
    // the graph's room lit, then the panels' one shadow, under them all (UI-ENGINE-LIGHT-01,
    // LINE-02)
    {
        let state = patchcord::config::State::default();
        let inspector_w = std::env::var("PICTURE_INSPECT").ok().map_or(0.0, |tab| {
            let mut panel = state.inspector.clone();
            panel.on = true;
            panel.tab = tab;
            Inspector::new(panel).zoomed(k).width(size[0])
        });
        let graph_width = size[0] - inspector_w;
        let band = devices
            .as_ref()
            .map_or(0.0, |d| d.band(graph_width, size[1]));
        let top = TOOLBAR_HEIGHT + band;
        let uth = std::env::var("PICTURE_UTH").ok().map(|tab| {
            let mut panel = state.under_the_hood.clone();
            panel.on = true;
            panel.tab = tab;
            patchcord::ui::under_the_hood::UnderTheHood::new(panel)
                .zoomed(k)
                .place(size, top)
        });
        let room_bottom = uth.map_or(size[1], |u| u[1]);
        // the graph's room lit, first, as the program draws it (UI-ENGINE-LIGHT-01)
        window.lit([0.0, top, graph_width, room_bottom - top]);
        let mut measure = |t: &str, face, size| renderer.measure(t, face, size);
        let shapes = uth
            .map(|u| (u, 0.0))
            .into_iter()
            .chain((inspector_w > 0.0).then(|| {
                (
                    [size[0] - inspector_w, top, inspector_w, room_bottom - top],
                    0.0,
                )
            }))
            .chain(devices.as_ref().and_then(|d| {
                d.shape(&mut measure, TOOLBAR_HEIGHT, size, graph_width, room_bottom)
            }));
        for (rect, radius) in shapes {
            patchcord::ui::sheet::shadow(&mut window, rect, radius, 0.0);
        }
        // Devices in the corner first, as the program draws it, the panels' lines over it
        if let (Some(d), Some(how)) = (&mut devices, &how)
            && band == 0.0
        {
            draw_devices(
                d,
                how,
                &mut window,
                &mut renderer,
                size,
                graph_width,
                room_bottom,
            );
        }
    }
    if let Ok(tab) = std::env::var("PICTURE_UTH") {
        let mut panel = patchcord::config::State::default().under_the_hood;
        panel.on = true;
        panel.tab = tab;
        let mut uth = patchcord::ui::under_the_hood::UnderTheHood::new(panel).zoomed(k);
        // under the toolbar and Devices' band, as the program has it (`uth-max`)
        let inspector_w = std::env::var("PICTURE_INSPECT").ok().map_or(0.0, |_| {
            Inspector::new(patchcord::config::State::default().inspector)
                .zoomed(k)
                .width(size[0])
        });
        let band = devices
            .as_ref()
            .map_or(0.0, |d| d.band(size[0] - inspector_w, size[1]));
        under = uth.place(size, TOOLBAR_HEIGHT + band);
        let events = std::collections::VecDeque::new();
        // a first drawing finds how tall it is, to scroll it as the wheel would
        let profile = patchcord::ui::under_the_hood::Profile::new();
        uth.draw(
            &mut Picture::default(),
            under,
            &patchcord::ui::under_the_hood::Contents {
                objects: &objects,
                events: &events,
                said: &std::collections::VecDeque::new(),
                profile: &profile,
            },
            selected,
        );
        let scroll: f32 = std::env::var("PICTURE_UTH_SCROLL")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0);
        uth.frame.wheel(-scroll / 3.0, 0.0);
        uth.draw(
            &mut window,
            under,
            &patchcord::ui::under_the_hood::Contents {
                objects: &objects,
                events: &events,
                said: &std::collections::VecDeque::new(),
                profile: &profile,
            },
            selected,
        );
    }
    let band = |graph_width: f32| {
        devices
            .as_ref()
            .map_or(0.0, |d| d.band(graph_width, size[1]))
    };
    let mut inspector_width = 0.0;
    if let Ok(tab) = std::env::var("PICTURE_INSPECT") {
        let mut panel = patchcord::config::State::default().inspector;
        panel.on = true;
        panel.tab = tab;
        let mut inspector = Inspector::new(panel).zoomed(k);
        // under the toolbar, and Devices' band (UI-ENGINE-INSPECT-01)
        let top = TOOLBAR_HEIGHT + band(size[0] - inspector.width(size[0]));
        let place = inspector.place(size, top, under[1]);
        inspector_width = place[2];
        let id = selected;
        let folds = std::env::var("PICTURE_FOLD").unwrap_or_default();
        let mut note_lines = |text: &str, width: f32| {
            renderer.lines(
                text,
                patchcord::render::picture::Face::Sans,
                patchcord::ui::inspector::NOTE_SIZE,
                width,
            )
        };
        // a first drawing finds where the headings are, to fold them as a click would
        let mut first = Picture::default();
        inspector.draw(&mut first, &mut note_lines, place, &objects, &g, id);
        for name in folds.split(',').filter(|n| !n.is_empty()) {
            inspector.fold(name);
        }
        let scroll: f32 = std::env::var("PICTURE_SCROLL")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0);
        inspector.frame.wheel(-scroll / 3.0, 0.0);
        inspector.draw(&mut window, &mut note_lines, place, &objects, &g, id);
    }
    // the graph fit in its room: the window less the toolbar, the panels and Devices' band
    let graph_width = size[0] - inspector_width;
    let top = TOOLBAR_HEIGHT + band(graph_width);
    if zoom <= 0.0 {
        view.fit(
            layout.bounds(),
            [0.0, top * k, graph_width * k, (under[1] - top) * k],
        );
    }
    // Devices, a field's list open if asked (UI-ENGINE-DEVICES)
    // Devices as a band last, its line whole over the inspector (UI-ENGINE-LINE-01)
    let banded = band(graph_width) > 0.0;
    if let (Some(d), Some(how)) = (&mut devices, &how)
        && banded
    {
        draw_devices(
            d,
            how,
            &mut window,
            &mut renderer,
            size,
            graph_width,
            under[1],
        );
    }
    // the toolbar over all (UI-ENGINE-TOOLBAR-01)
    let state = State {
        undo: None,
        redo: None,
        lost: false,
        zoom: view.zoom,
        zoom_min: view.zoom <= ZOOM_MIN,
        zoom_max: view.zoom >= ZOOM_MAX,
        inspector: inspector_width > 0.0,
        under_the_hood: under[3] > 0.0,
        devices: devices.is_some(),
        find: None,
    };
    let mut measure = |t: &str, face, size| renderer.measure(t, face, size);
    Toolbar::default().draw(&mut window, &mut measure, size[0], &state);
    if let Some(d) = &mut devices {
        d.draw_list(&mut window, &mut measure, size);
    }
    renderer.draw(
        &texture.create_view(&Default::default()),
        [w, h],
        scale,
        &view,
        window.zoomed(k),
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
    let path = std::env::var("PICTURE_OUT")
        .unwrap_or_else(|_| format!("{}/target/engine.ppm", env!("CARGO_MANIFEST_DIR")));
    std::fs::write(&path, ppm).unwrap();
    eprintln!("written {path}");
}
