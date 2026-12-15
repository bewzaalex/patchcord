//! What Patchcord writes on its standard error (spec/integration/desktop.md «STDERR»,
//! spec/ui/messages.md «On standard error»).

use patchcord::stderr::{self, Once};
use std::collections::BTreeMap;
use std::path::Path;

/// The UI-MESSAGES-STDERR-* texts, by number, as the specification gives them.
fn specified() -> (BTreeMap<u32, String>, String) {
    let spec = std::fs::read_to_string("spec/ui/messages.md").unwrap();
    let rows = spec
        .lines()
        .filter_map(|l| l.strip_prefix("| UI-MESSAGES-STDERR-"))
        .map(|l| {
            let cells: Vec<&str> = l.split(" | ").collect();
            (cells[0].parse().unwrap(), cells[1].to_string())
        })
        .collect();
    let section = spec.split("## On standard error").nth(1).unwrap();
    let failed = section.split("| ID |").next().unwrap().replace('\n', " ");
    (rows, failed)
}

/// Every file of the code, with its text.
fn sources(dir: &Path, into: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, into);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).unwrap();
            into.push((path.display().to_string(), text));
        }
    }
}

#[test]
fn integration_desktop_stderr_01() {
    let (spec, failed) = specified();
    let ours: BTreeMap<u32, String> = [
        (1, stderr::cannot_start("{what failed}")),
        (2, stderr::NEEDS_WAYLAND.to_string()),
        (3, stderr::settings_unwritten("{file}", "{reason}")),
        (4, stderr::state_unwritten("{file}", "{reason}")),
        (5, stderr::NO_PROFILER_PROTOCOL.to_string()),
        (6, stderr::text_undrawn("{reason}")),
    ]
    .into();
    assert_eq!(ours, spec, "each text word for word as specified");

    // only the one file writes on standard error
    let mut files = Vec::new();
    sources(Path::new("src"), &mut files);
    for (path, text) in &files {
        if path.ends_with("stderr.rs") {
            continue;
        }
        for writes in ["eprintln!", "eprint!", "io::stderr", "dbg!"] {
            assert!(!text.contains(writes), "{path} writes on standard error");
        }
    }

    // what failed, for a start that failed: each as the specification says it
    let code: String = files.iter().map(|(_, t)| t.as_str()).collect();
    let phrases: Vec<String> = failed
        .split('«')
        .skip(1)
        .map(|p| p.split('»').next().unwrap().to_string())
        .collect();
    assert_eq!(phrases.len(), 11);
    for phrase in phrases {
        // a phrase whole, or up to what is put in it
        let said = match phrase.split_once('{') {
            Some((fixed, _)) => format!("\"{fixed}"),
            None => format!("\"{phrase}\""),
        };
        assert!(code.contains(&said), "the code says {said}");
    }

    // a failure that comes each frame: written once, again only when its reason changes
    let mut once = Once::default();
    let failure = || stderr::text_undrawn("the atlas is full");
    assert!(once.line(failure()).is_some(), "the first frame: written");
    assert!(once.line(failure()).is_none(), "the second, the same: not");
    assert_eq!(
        once.line(stderr::text_undrawn("the device is lost")),
        Some("Patchcord can't draw its text: the device is lost"),
        "another reason: written"
    );
    assert!(
        once.line(failure()).is_some(),
        "and the first again, changed back"
    );
}
