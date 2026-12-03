//! Patchcord: a PipeWire patchbay drawn as a rack of gear, patched with cords.
//!
//! The program is `run` (the `patchcord` binary). `shot` makes pictures without a window: the
//! developer's tool (`patchcord-dev`, built with `--features dev`, ADR 0043), not the user's.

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
pub mod shot;
mod ui;
mod wave;

use std::sync::{Arc, Mutex};

use winit::event_loop::EventLoop;

use pw::Connection;

/// Keeps the allocator's arenas few (`mem`): first thing in a process.
pub fn limit_arenas() {
    mem::limit_arenas();
}

/// Patchcord's window, until it is closed.
pub fn run() {
    limit_arenas();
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
