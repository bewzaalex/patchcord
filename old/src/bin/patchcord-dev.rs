//! The developer's tool (ADR 0043), not shipped: pictures without a window, for the README, the
//! release and checking how things are drawn. Built with `--features dev`:
//! `cargo run --release --features dev --bin patchcord-dev -- --render out.png rack`.
//!
//! - `--render OUT.png [...]`: the live graph as a picture (`shot::render`); it starts level
//!   meters in PipeWire.
//! - `--record DIR`: frames of a scripted session on the live graph, for the README's animation.
//! - `--report REPORT.txt`: a report saved by SAVE REPORT drawn as its sender's Patchcord drew it,
//!   no PipeWire.

use patchcord::shot;

fn main() {
    patchcord::limit_arenas();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let r = match args.first().map(String::as_str) {
        Some("--render") if args.len() >= 2 => shot::render(&args[1], &args[2..]),
        Some("--record") if args.len() >= 2 => shot::record(&args[1]),
        Some("--report") if args.len() >= 2 => shot::from_report(&args[1]),
        _ => Err("usage: patchcord-dev --render OUT.png [...] | --record DIR | --report REPORT.txt".to_owned()),
    };
    if let Err(e) = r {
        eprintln!("patchcord-dev: {e}");
        std::process::exit(1);
    }
}
