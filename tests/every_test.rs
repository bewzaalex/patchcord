//! Every test says what it is for: named in its requirement's acceptance, or in tests/README.md
//! with a comment (review f753bca 3.40).

use std::path::Path;

/// Every file under `dir` with the extension `ext`, with its text.
fn files(dir: &Path, ext: &str, into: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, ext, into);
        } else if path.extension().is_some_and(|e| e == ext) {
            let text = std::fs::read_to_string(&path).unwrap();
            into.push((path.display().to_string(), text));
        }
    }
}

/// The names of the `#[test]` functions in a file's text.
fn tests_in(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut names = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if line.trim() != "#[test]" {
            continue;
        }
        // the function after it, past any other attribute
        let name = lines[i + 1..]
            .iter()
            .map(|l| l.trim())
            .find(|l| !l.starts_with("#["))
            .and_then(|l| l.strip_prefix("fn "))
            .and_then(|l| l.split('(').next())
            .expect("a function after #[test]");
        names.push(name.to_string());
    }
    names
}

#[test]
fn every_test_named() {
    let mut code = Vec::new();
    files(Path::new("src"), "rs", &mut code);
    files(Path::new("tests"), "rs", &mut code);
    let mut said = Vec::new();
    files(Path::new("spec"), "md", &mut said);
    said.push((
        "tests/README.md".into(),
        std::fs::read_to_string("tests/README.md").unwrap(),
    ));
    let said: String = said.into_iter().map(|(_, t)| t).collect();
    // `pipewire_live_*`: every test with that start
    let starts: Vec<&str> = said
        .split('`')
        .skip(1)
        .step_by(2)
        .filter_map(|w| w.strip_suffix('*'))
        .collect();
    let mut unnamed = Vec::new();
    let mut count = 0;
    for (path, text) in &code {
        for name in tests_in(text) {
            count += 1;
            let named =
                said.contains(&format!("`{name}`")) || starts.iter().any(|s| name.starts_with(s));
            if !named {
                unnamed.push(format!("{path} {name}"));
            }
        }
    }
    assert!(count > 100, "the tests found: {count}");
    assert!(
        unnamed.is_empty(),
        "named in no acceptance and not in tests/README.md:\n{}",
        unnamed.join("\n")
    );
}
