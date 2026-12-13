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
    // a metainfo of that name, launching that entry, saying what stays as Patchcord grows
    // (INTEGRATION-DESKTOP-ENTRY-02); validated whole, its releases added, in the release workflow
    let meta = std::fs::read_to_string(asset(&format!("{APP_ID}.metainfo.xml")))
        .expect("a metainfo named by the id");
    for (what, line) in [
        ("its id", format!("<id>{APP_ID}</id>")),
        (
            "the entry it launches",
            format!("<launchable type=\"desktop-id\">{APP_ID}.desktop</launchable>"),
        ),
        (
            "its summary",
            "<summary>PipeWire patchbay</summary>".to_string(),
        ),
        (
            "its licence",
            "<project_license>MIT</project_license>".to_string(),
        ),
        (
            "its content rating",
            "<content_rating type=\"oars-1.1\"/>".to_string(),
        ),
    ] {
        assert!(meta.contains(&line), "{what}: {line}");
    }
    let categories = value("Categories");
    for c in categories.split(';').filter(|c| !c.is_empty()) {
        assert!(
            meta.contains(&format!("<category>{c}</category>")),
            "the entry's category {c}"
        );
    }
    assert!(
        !meta.contains("<releases>"),
        "its releases from CHANGELOG.md, not written in"
    );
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
