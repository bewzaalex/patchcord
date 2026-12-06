//! How the desktop knows Patchcord (spec/integration/desktop.md «ENTRY»).

use patchcord::ui::APP_ID;
use std::path::PathBuf;

fn asset(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(path)
}

#[test]
fn integration_desktop_entry_01() {
    assert_eq!(APP_ID, "io.github.bewzaalex.Patchcord");
    // a desktop entry of that name, naming the icon and the window by it
    let entry_path = asset(&format!("{APP_ID}.desktop"));
    let entry = std::fs::read_to_string(&entry_path).expect("a desktop entry named by the id");
    let value = |key: &str| {
        entry
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{key}=")))
            .unwrap_or_else(|| panic!("{key} in the desktop entry"))
    };
    assert_eq!(value("Icon"), APP_ID);
    assert_eq!(value("StartupWMClass"), APP_ID);
    assert_eq!(value("Exec"), env!("CARGO_PKG_NAME"), "runs the program");
    // an icon of that name, a scalable one
    let icon = std::fs::read_to_string(asset(&format!("icons/{APP_ID}.svg")))
        .expect("an icon named by the id");
    assert!(icon.trim_start().starts_with("<svg") && icon.contains("viewBox"));
    // the desktop's own check, where it is installed
    match std::process::Command::new("desktop-file-validate")
        .arg(&entry_path)
        .output()
    {
        Ok(out) => assert!(
            out.status.success() && out.stdout.is_empty() && out.stderr.is_empty(),
            "desktop-file-validate: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
        Err(_) => eprintln!("desktop-file-validate isn't installed: the entry's form not checked"),
    }
}
