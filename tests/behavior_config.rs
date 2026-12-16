//! What Patchcord keeps between runs (spec/behavior/config.md), on files in a folder of the
//! test's own.

use patchcord::config::{Paths, Settings, State, read_settings, read_state};
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

/// An empty folder for one test, taken away however the test ends.
struct Folder(PathBuf);

impl std::ops::Deref for Folder {
    type Target = std::path::Path;
    fn deref(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn folder(test: &str) -> Folder {
    let dir = std::env::temp_dir().join(format!("patchcord-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    Folder(dir)
}

fn env<'a>(vars: &'a [(&str, &str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    move |name| {
        vars.iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| OsString::from(v))
    }
}

#[test]
fn behavior_config_files_01() {
    let home = Paths::from_env(env(&[("HOME", "/home/a")])).unwrap();
    assert_eq!(
        home.settings,
        PathBuf::from("/home/a/.config/patchcord/config.toml")
    );
    assert_eq!(
        home.state,
        PathBuf::from("/home/a/.local/state/patchcord/state.toml")
    );

    let xdg = Paths::from_env(env(&[
        ("HOME", "/home/a"),
        ("XDG_CONFIG_HOME", "/c"),
        ("XDG_STATE_HOME", "/s"),
    ]))
    .unwrap();
    assert_eq!(xdg.settings, PathBuf::from("/c/patchcord/config.toml"));
    assert_eq!(xdg.state, PathBuf::from("/s/patchcord/state.toml"));

    let empty_or_relative = Paths::from_env(env(&[
        ("HOME", "/home/a"),
        ("XDG_CONFIG_HOME", ""),
        ("XDG_STATE_HOME", "relative"),
    ]))
    .unwrap();
    assert_eq!(empty_or_relative, home, "as if not set");

    assert_eq!(Paths::from_env(env(&[])), None, "no home at all");
}

#[test]
fn behavior_config_settings_01() {
    let dir = folder("settings");
    let path = dir.join("patchcord/config.toml");

    // the first start: the file written, every setting commented out, the defaults used
    let first = read_settings(&path);
    assert_eq!(first.values, Settings::default());
    assert!(first.notices.is_empty());
    let written = std::fs::read_to_string(&path).unwrap();
    for setting in [
        "# steps = 100",
        "# time = 6",
        "# sans = \"\"",
        "# mono = \"\"",
        "# size = 11",
        "# hinting = false",
        "# shadows = true",
        "# scene_light = true",
        "# smoothing = true",
    ] {
        assert!(written.contains(setting), "{setting} in\n{written}");
    }
    assert!(
        written.parse::<toml::Table>().unwrap()["undo"]
            .as_table()
            .unwrap()
            .is_empty(),
        "all of it commented out"
    );

    // the user sets them; Patchcord reads them and doesn't write the file again
    let theirs = "[undo]\nsteps = 20\n\n[messages]\ntime = 2.5\n\n[font]\nsans = \"Inter\"\nmono = \"Iosevka\"\nsize = 15.4\n\n[text]\nhinting = true\n\n[render]\nshadows = false\nscene_light = false\nsmoothing = false\n";
    std::fs::write(&path, theirs).unwrap();
    let read = read_settings(&path);
    assert!(read.values.text_hinting);
    assert!(!read.values.render_shadows);
    assert!(!read.values.render_scene_light);
    assert_eq!(read.values.font_sans.as_deref(), Some("Inter"));
    assert_eq!(read.values.font_mono.as_deref(), Some("Iosevka"));
    assert_eq!(read.values.font_size, 15.4);
    assert!(!read.values.render_smoothing);
    assert_eq!(read.values.undo_steps, 20);
    assert_eq!(read.values.message_time, Duration::from_millis(2500));
    assert!(read.notices.is_empty());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), theirs);
}

#[test]
fn behavior_config_state_01() {
    let dir = folder("state");
    let path = dir.join("patchcord/state.toml");

    // no file: as the first time
    let first = read_state(&path);
    assert_eq!(first.values, State::default());
    assert!(!first.values.inspector.on);
    assert_eq!(first.values.inspector.size, 460.0);
    assert_eq!(first.values.inspector.tab, "info");
    assert_eq!(first.values.under_the_hood.size, 330.0);
    assert_eq!(first.values.under_the_hood.tab, "system");
    assert!(!first.values.devices);

    // written when Patchcord quits, read when it starts
    let mut state = first.values;
    state.inspector.on = true;
    state.inspector.size = 520.0;
    state.inspector.tab = "params".into();
    state.under_the_hood.on = true;
    state.under_the_hood.size = 200.0;
    state.under_the_hood.tab = "pw-top".into();
    state.devices = true;
    state.write(&path).unwrap();
    let again = read_state(&path);
    assert!(again.notices.is_empty());
    assert_eq!(again.values.inspector, state.inspector);
    assert_eq!(again.values.under_the_hood, state.under_the_hood);
    assert!(again.values.devices, "Devices on, as written");
}

#[test]
fn behavior_config_bad_01() {
    let dir = folder("bad");

    // a value that doesn't do: its default, the user told, the rest read, the file as it was
    let settings = dir.join("config.toml");
    let theirs = "[undo]\nsteps = -5\n\n[messages]\ntime = 3\n";
    std::fs::write(&settings, theirs).unwrap();
    let read = read_settings(&settings);
    assert_eq!(read.values.undo_steps, 100);
    assert_eq!(read.values.message_time, Duration::from_secs(3));
    assert_eq!(
        read.notices,
        [format!(
            "In {}, undo.steps = -5 can't be used: it must be a whole number from 1. Patchcord \
             uses 100 until you change it.",
            settings.display()
        )]
    );
    assert_eq!(std::fs::read_to_string(&settings).unwrap(), theirs);

    // a file under the home directory: written from «~», the user's name kept out (P-6)
    use patchcord::config::file_said;
    use std::path::Path;
    let home = Path::new("/home/someone");
    assert_eq!(
        file_said(
            Path::new("/home/someone/.config/patchcord/config.toml"),
            Some(home)
        ),
        "~/.config/patchcord/config.toml"
    );
    assert_eq!(
        file_said(Path::new("/home/someoneelse/config.toml"), Some(home)),
        "/home/someoneelse/config.toml",
        "another's home is not this one's"
    );
    assert_eq!(
        file_said(Path::new("/etc/patchcord.toml"), Some(home)),
        "/etc/patchcord.toml"
    );
    assert_eq!(
        file_said(Path::new("/home/someone/x.toml"), None),
        "/home/someone/x.toml"
    );

    // font.size out of 6..32, or not a number; a family not a name; an empty family: the
    // system's, as when not set, nothing said
    for (theirs, said) in [
        (
            "[font]\nsize = 5\n",
            "font.size = 5 can't be used: it must be a number of pixels from 6 to 32. Patchcord uses 11",
        ),
        ("[font]\nsize = 33\n", "font.size = 33 can't be used"),
        (
            "[font]\nsize = \"big\"\n",
            "font.size = \"big\" can't be used",
        ),
        (
            "[font]\nmono = 4\n",
            "font.mono = 4 can't be used: it must be the name of a font family. Patchcord uses the system's monospace",
        ),
    ] {
        std::fs::write(&settings, theirs).unwrap();
        let read = read_settings(&settings);
        assert_eq!(
            read.values.font_size,
            patchcord::tokens::FONT_SIZE_BASE,
            "{theirs}"
        );
        assert_eq!(read.values.font_mono, None, "{theirs}");
        assert_eq!(read.notices.len(), 1, "{theirs}: {:?}", read.notices);
        assert!(
            read.notices[0].contains(said),
            "{theirs}: {}",
            read.notices[0]
        );
    }
    for edge in ["6", "32"] {
        std::fs::write(&settings, format!("[font]\nsize = {edge}\n")).unwrap();
        let read = read_settings(&settings);
        assert!(read.notices.is_empty(), "{edge}: within");
    }
    std::fs::write(&settings, "[font]\nsans = \"\"\n").unwrap();
    let read = read_settings(&settings);
    assert_eq!(
        (read.values.font_sans, read.notices.len()),
        (None, 0),
        "empty: the system's"
    );

    // a family the system doesn't have, set aside when the fonts are chosen: said
    assert_eq!(
        patchcord::config::fonts_set_aside(&settings, &[("font.sans", "No Such Family".into())]),
        [format!(
            "In {}, font.sans = \"No Such Family\" can't be used: it must be a font family \
             installed in the system. Patchcord uses the system's sans-serif until you change it.",
            settings.display()
        )]
    );

    // a time longer than can be held: its default, said, not a crash
    std::fs::write(&settings, "[messages]\ntime = 1e20\n").unwrap();
    let read = read_settings(&settings);
    assert_eq!(read.values.message_time, patchcord::tokens::MESSAGE_TIME);
    assert_eq!(read.notices.len(), 1, "{:?}", read.notices);

    // a section that isn't a table: its settings their defaults, the user told
    std::fs::write(&settings, "undo = 5\n[messages]\ntime = 3\n").unwrap();
    let read = read_settings(&settings);
    assert_eq!(read.values.undo_steps, 100);
    assert_eq!(read.values.message_time, Duration::from_secs(3));
    assert_eq!(
        read.notices,
        [format!(
            "In {}, undo = 5 can't be used: it must be a table, [undo]. Patchcord uses each \
             key's default until you change it.",
            settings.display()
        )]
    );
    // every section so, each said once
    for section in ["undo", "messages", "font", "text", "render"] {
        std::fs::write(&settings, format!("{section} = 5\n")).unwrap();
        let read = read_settings(&settings);
        assert_eq!(read.values, Settings::default(), "{section}");
        assert_eq!(read.notices.len(), 1, "{section}: {:?}", read.notices);
        assert!(
            read.notices[0].contains(&format!("{section} = 5 can't be used")),
            "{section}: {:?}",
            read.notices
        );
    }

    // the bounds, «from 1», at their edge: 1 taken, 0 set aside
    std::fs::write(&settings, "[undo]\nsteps = 1\n[messages]\ntime = 1\n").unwrap();
    let read = read_settings(&settings);
    assert_eq!(read.values.undo_steps, 1);
    assert_eq!(read.values.message_time, Duration::from_secs(1));
    assert!(read.notices.is_empty(), "{:?}", read.notices);
    std::fs::write(&settings, "[undo]\nsteps = 0\n[messages]\ntime = 0.5\n").unwrap();
    let read = read_settings(&settings);
    assert_eq!(read.values.undo_steps, 100);
    assert_eq!(read.values.message_time, patchcord::tokens::MESSAGE_TIME);
    assert_eq!(read.notices.len(), 2, "{:?}", read.notices);

    // render.smoothing not a true or false: smoothed, the user told
    std::fs::write(&settings, "[render]\nsmoothing = 1\n").unwrap();
    let read = read_settings(&settings);
    assert!(read.values.render_smoothing);
    assert_eq!(read.notices.len(), 1, "{:?}", read.notices);

    // text.hinting not a true or false
    std::fs::write(&settings, "[text]\nhinting = \"yes\"\n").unwrap();
    let read = read_settings(&settings);
    assert!(!read.values.text_hinting);
    assert_eq!(
        read.notices,
        [format!(
            "In {}, text.hinting = \"yes\" can't be used: it must be true or false. Patchcord \
             uses false until you change it.",
            settings.display()
        )]
    );

    // a file that isn't TOML: every default, the user told, the file as it was
    let broken = "[undo\nsteps = 3\n";
    std::fs::write(&settings, broken).unwrap();
    let read = read_settings(&settings);
    assert_eq!(read.values, Settings::default());
    assert_eq!(
        read.notices,
        [format!(
            "{} can't be read: unclosed table, expected `]` at line 1, column 6. Patchcord \
             uses its default settings until you fix the file.",
            settings.display()
        )]
    );
    assert_eq!(std::fs::read_to_string(&settings).unwrap(), broken);

    // in the state, too
    let state = dir.join("state.toml");
    // a value where a table belongs: the panels as on a first run, said once
    for (text, key) in [
        ("engine = 5\n", "engine"),
        ("[engine]\ninspector = 5\n", "engine.inspector"),
        ("[engine]\nunder-the-hood = 5\n", "engine.under-the-hood"),
        ("[engine]\ndevices = 5\n", "engine.devices"),
    ] {
        std::fs::write(&state, text).unwrap();
        let read = read_state(&state);
        assert_eq!(read.values.inspector, State::default().inspector);
        assert_eq!(
            read.notices,
            [format!(
                "Patchcord's saved state in {} has {key} = 5, which it can't use: each key's \
                 default is used, and the state is written anew when Patchcord quits.",
                state.display()
            )]
        );
    }
    std::fs::write(
        &state,
        "[engine.inspector]\non = true\nwidth = -1\ntab = \"nowhere\"\n",
    )
    .unwrap();
    let read = read_state(&state);
    assert!(read.values.inspector.on);
    assert_eq!(read.values.inspector.size, 460.0);
    assert_eq!(read.values.inspector.tab, "info");
    assert_eq!(
        read.notices[0],
        format!(
            "Patchcord's saved state in {} has engine.inspector.width = -1, which it can't use: \
             460 is used, and the state is written anew when Patchcord quits.",
            state.display()
        )
    );
    assert_eq!(read.notices.len(), 2, "{:?}", read.notices);
    // `on` not a true or false: as kept by default, the user told
    std::fs::write(&state, "[engine.under-the-hood]\non = 5\n").unwrap();
    let read = read_state(&state);
    assert_eq!(
        read.values.under_the_hood.on,
        State::default().under_the_hood.on
    );
    assert_eq!(read.notices.len(), 1, "{:?}", read.notices);

    // a state that isn't TOML: as on the first run, the user told
    std::fs::write(&state, "on = = true\n").unwrap();
    let read = read_state(&state);
    assert_eq!(read.values, State::default());
    assert!(
        read.notices[0].starts_with(&format!(
            "Patchcord's saved state in {} can't be read: ",
            state.display()
        )) && read.notices[0]
            .ends_with(". It starts as on its first run, and writes the state anew when it quits."),
        "{:?}",
        read.notices
    );
}

#[test]
fn behavior_config_unknown_01() {
    let dir = folder("unknown");

    // the settings: a key Patchcord doesn't know is left as it is
    let settings = dir.join("config.toml");
    let theirs = "[undo]\nsteps = 7\nkind = \"fast\"\n\n[later]\nthing = 1\n";
    std::fs::write(&settings, theirs).unwrap();
    let read = read_settings(&settings);
    assert_eq!(read.values.undo_steps, 7);
    assert!(read.notices.is_empty());
    assert_eq!(std::fs::read_to_string(&settings).unwrap(), theirs);

    // the state: written back as read
    let state = dir.join("state.toml");
    std::fs::write(
        &state,
        "[engine.inspector]\non = true\nfold = [\"Props\"]\n\n[rack]\nzoom = 2\n",
    )
    .unwrap();
    let read = read_state(&state);
    read.values.write(&state).unwrap();
    let written: toml::Table = std::fs::read_to_string(&state).unwrap().parse().unwrap();
    assert_eq!(written["rack"]["zoom"].as_integer(), Some(2));
    assert_eq!(
        written["engine"]["inspector"]["fold"][0].as_str(),
        Some("Props")
    );
    assert_eq!(written["engine"]["inspector"]["on"].as_bool(), Some(true));
}
