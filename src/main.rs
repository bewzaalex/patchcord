fn main() {
    // asked its version: said, and nothing else done: no window, no PipeWire
    // (INTEGRATION-PACKAGING-CONTENT-03)
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("Patchcord {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    patchcord::ui::run();
}
