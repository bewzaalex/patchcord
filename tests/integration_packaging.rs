//! How Patchcord is packaged (spec/integration/packaging.md).

#[test]
fn integration_packaging_content_03() {
    // no window and no PipeWire to reach: neither display nor PipeWire's socket given
    let run = std::process::Command::new(env!("CARGO_BIN_EXE_patchcord"))
        .arg("--version")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("DISPLAY")
        .env("PIPEWIRE_REMOTE", "no-such-pipewire")
        .output()
        .unwrap();
    assert!(run.status.success(), "exits with 0");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        format!("Patchcord {}\n", env!("CARGO_PKG_VERSION"))
    );
    assert!(run.stderr.is_empty(), "nothing else said");
}
