//! Patchcord: a PipeWire patchbay drawn as a rack of gear, patched with cords.

mod ambience;
mod config;
mod denoise;
mod dirs;
mod dsp;
mod graph;
mod mem;
mod mimic;
mod onair;
mod portal;
mod pw;
mod report;
mod shortcuts;
mod shot;
mod ui;
mod wave;

use std::sync::{Arc, Mutex};

use winit::event_loop::EventLoop;

use pw::Connection;

fn main() {
    mem::limit_arenas();
    let args: Vec<String> = std::env::args().skip(1).collect();
    // pictures without a window (see `shot`)
    let shot = match args.first().map(String::as_str) {
        Some("--render") if args.len() >= 2 => Some(shot::render(&args[1], &args[2..])),
        Some("--record") if args.len() >= 2 => Some(shot::record(&args[1])),
        Some("--report") if args.len() >= 2 => Some(shot::from_report(&args[1])),
        _ => None,
    };
    if let Some(r) = shot {
        if let Err(e) = r {
            eprintln!("patchcord: {e}");
            std::process::exit(1);
        }
        return;
    }
    let event_loop = EventLoop::<()>::with_user_event().build().expect("event loop");
    // PipeWire wakes the event loop whenever it has news
    // (so does the desktop's file dialog, when it answers)
    let proxy = Mutex::new(event_loop.create_proxy());
    let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
        let _ = proxy.lock().map(|p| p.send_event(()));
    });
    let conn = Connection::start(wake.clone());
    let mut app = ui::app::App::new(conn, wake);
    if let Err(e) = event_loop.run_app(&mut app) {
        eprintln!("patchcord: {e}");
    }
}
