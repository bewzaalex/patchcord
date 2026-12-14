//! How Patchcord's text is drawn on the desktop (spec/integration/desktop.md «FONTS»).

mod common;

use glyphon::cosmic_text::CacheKeyFlags;
use glyphon::{Buffer, FontSystem, Metrics, Shaping, fontdb};
use patchcord::render::fonts::{Choice, choose};
use patchcord::render::picture::Face;
use patchcord::render::text::{FaceWidths, attrs, font_system_of};
use std::path::{Path, PathBuf};

/// The files a text is drawn from, each glyph's, and whether it had the glyph (not its
/// «missing» box).
fn drawn_from(fs: &mut FontSystem, text: &str, face: Face) -> Vec<(Option<PathBuf>, bool)> {
    let mut buffer = Buffer::new(fs, Metrics::new(12.0, 15.0));
    buffer.set_text(text, &attrs(face, false), Shaping::Advanced, None);
    buffer.shape_until_scroll(fs, false);
    let glyphs: Vec<_> = buffer
        .layout_runs()
        .flat_map(|r| r.glyphs.iter().map(|g| (g.font_id, g.glyph_id)))
        .collect();
    glyphs
        .into_iter()
        .map(|(font, glyph)| {
            let file = fs.db().face(font).and_then(|f| match &f.source {
                fontdb::Source::File(p) => Some(p.clone()),
                fontdb::Source::SharedFile(p, _) => Some(p.clone()),
                _ => None,
            });
            (file, glyph != 0)
        })
        .collect()
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fonts")
        .join(name)
}

/// The tests' fontconfig, a family named for each or not.
fn chosen(sans: Option<&str>, mono: Option<&str>) -> Choice {
    choose(Some(&common::fonts_conf()), sans, mono).expect("the tests' fonts")
}

#[test]
fn integration_desktop_fonts_01() {
    // nothing set: sans-serif and monospace as fontconfig matches them, each face its best
    // match at its weight and slant; none carried, each from its file
    let c = chosen(None, None);
    let files = |faces: &[patchcord::render::fonts::FaceFile]| -> Vec<PathBuf> {
        faces.iter().map(|f| f.path.clone()).collect()
    };
    assert_eq!(
        files(&c.sans),
        [
            "Inter-Regular.ttf",
            "Inter-SemiBold.ttf",
            "Inter-Italic.ttf"
        ]
        .map(fixture),
        "font-sans: its faces"
    );
    assert_eq!(
        files(&c.mono),
        ["JetBrainsMono-Regular.ttf", "JetBrainsMono-SemiBold.ttf"].map(fixture),
        "font-mono: its faces"
    );
    assert!(c.set_aside.is_empty());
    let mut fs = font_system_of(&c);
    for (face, file) in [
        (Face::Sans, "Inter-Regular.ttf"),
        (Face::SansBold, "Inter-SemiBold.ttf"),
        (Face::SansItalic, "Inter-Italic.ttf"),
        (Face::Mono, "JetBrainsMono-Regular.ttf"),
        (Face::MonoBold, "JetBrainsMono-SemiBold.ttf"),
        (Face::MonoTracked, "JetBrainsMono-Regular.ttf"),
    ] {
        for (from, had) in drawn_from(&mut fs, "Speakers мікрофон 47 · →", face) {
            assert_eq!(from, Some(fixture(file)), "{face:?}: from the face chosen");
            assert!(had, "{face:?}: it has the letter");
        }
    }

    // font.mono an installed family: its faces
    let c = chosen(None, Some("Inter"));
    assert_eq!(
        files(&c.mono),
        ["Inter-Regular.ttf", "Inter-SemiBold.ttf"].map(fixture)
    );
    assert!(c.set_aside.is_empty());
    // and drawn from them: font-mono Inter's, font-sans JetBrains Mono's, as named
    let c = chosen(Some("JetBrains Mono"), Some("Inter"));
    let mut fs = font_system_of(&c);
    for (face, file) in [
        (Face::Sans, "JetBrainsMono-Regular.ttf"),
        (Face::Mono, "Inter-Regular.ttf"),
        (Face::MonoBold, "Inter-SemiBold.ttf"),
    ] {
        for (from, _) in drawn_from(&mut fs, "Speakers 47", face) {
            assert_eq!(from, Some(fixture(file)), "{face:?}: the family named");
        }
    }

    // font.sans a family not installed: the system's sans-serif, the setting set aside
    let c = chosen(Some("No Such Family"), None);
    assert_eq!(c.sans[0].path, fixture("Inter-Regular.ttf"));
    assert_eq!(
        c.set_aside,
        [("font.sans", "No Such Family".to_string())],
        "set aside, so the user is told"
    );

    // a monospace font narrower than another: measured in it, never assumed
    let jetbrains = FaceWidths::mono(&chosen(None, None));
    let inter = FaceWidths::mono(&chosen(None, Some("Inter")));
    assert!(
        (jetbrains.width("i0", 10.0) - 2.0 * 6.0).abs() < 0.01,
        "JetBrains Mono's letters 600 of 1000 wide"
    );
    assert!(
        inter.width("ii", 10.0) < inter.width("MM", 10.0),
        "Inter's letters each as wide as they are"
    );
    // a fontconfig file it can't read: said, nothing chosen
    let none = choose(Some(Path::new("/nonexistent/fonts.conf")), None, None);
    assert!(
        none.as_ref().is_err_and(|e| e.contains("can't read")),
        "{:?}",
        none.map(|_| ())
    );
}

/// What the fonts lack, from the next font fontconfig sorts that has it; and nothing set, the
/// fonts `fc-match` names. On the system's fontconfig: it needs a desktop font with Chinese and
/// one with an emoji, and fails without them rather than pass with that case unchecked. CI
/// installs Noto CJK and Noto Color Emoji and runs it; the packages' builds leave it out.
#[test]
#[ignore = "needs a desktop font with Chinese and one with an emoji"]
fn integration_desktop_fonts_01_system() {
    let c = choose(None, None, None).expect("the system's fonts");
    for (generic, face) in [("sans-serif", &c.sans[0]), ("monospace", &c.mono[0])] {
        let out = std::process::Command::new("fc-match")
            .args(["-f", "%{file}", generic])
            .output()
            .expect("fc-match");
        assert_eq!(
            face.path,
            PathBuf::from(String::from_utf8_lossy(&out.stdout).into_owned()),
            "{generic}: as fc-match names it"
        );
    }
    // whether a face has a character
    let has = |f: &patchcord::render::fonts::FaceFile, ch: char| {
        std::fs::read(&f.path).ok().is_some_and(|data| {
            ttf_parser::Face::parse(&data, f.index).is_ok_and(|face| face.glyph_index(ch).is_some())
        })
    };
    let mut fs = font_system_of(&c);
    let ours: Vec<&str> = [&c.sans[..], &c.mono[..]]
        .concat()
        .iter()
        .map(|f| f.family.clone().leak() as &str)
        .collect();
    for (text, what) in [("中", "Chinese"), ("😀", "an emoji")] {
        let ch = text.chars().next().unwrap();
        // from font-sans where it has it; else from the first font fontconfig sorts after it
        // that has it, a family of its own
        let expected = if has(&c.sans[0], ch) {
            c.sans[0].family.clone()
        } else {
            c.fallback
                .iter()
                .filter(|f| !ours.contains(&f.family.as_str()))
                .find(|f| has(f, ch))
                .map(|f| f.family.clone())
                .unwrap_or_else(|| {
                    panic!(
                        "{what}: no font of this desktop has it; install one (fonts-noto-cjk, \
                         fonts-noto-color-emoji)"
                    )
                })
        };
        for (from, had) in drawn_from(&mut fs, text, Face::Sans) {
            assert!(had, "{what}: drawn, not a missing box");
            let from = from.expect("from a file");
            let family = c
                .sans
                .iter()
                .chain(&c.fallback)
                .find(|f| f.path == from)
                .map(|f| f.family.clone());
            assert_eq!(family, Some(expected.clone()), "{what}: from {from:?}");
        }
    }
}

#[test]
fn integration_desktop_fonts_02() {
    // the user's `text.hinting` reaches what the renderer is made with
    for hinting in [false, true] {
        let settings = patchcord::config::Settings {
            text_hinting: hinting,
            ..Default::default()
        };
        let r = common::Running::with(common::Dump::new(), true, &settings);
        assert_eq!(
            r.app.render_settings().0,
            hinting,
            "text.hinting = {hinting}"
        );
    }
    for face in [
        Face::Sans,
        Face::SansBold,
        Face::SansItalic,
        Face::Mono,
        Face::MonoBold,
        Face::MonoTracked,
    ] {
        assert!(
            attrs(face, false)
                .cache_key_flags
                .contains(CacheKeyFlags::DISABLE_HINTING),
            "{face:?}: not hinted, by default"
        );
        assert!(
            !attrs(face, true)
                .cache_key_flags
                .contains(CacheKeyFlags::DISABLE_HINTING),
            "{face:?}: hinted, when text.hinting says so"
        );
    }
}

#[test]
fn integration_desktop_fonts_03() {
    use common::Running;
    use patchcord::config::Settings;
    use patchcord::tokens::{
        INSPECTOR_MIN, INSPECTOR_WIDTH, SIZE_TOOLBAR, TOOLBAR_HEIGHT, UTH_HEIGHT,
    };
    let at = |size: f32| {
        let settings = Settings {
            font_size: size,
            ..Settings::default()
        };
        let mut r = Running::with(common::test_dump("typical"), true, &settings);
        r.key("i", false, false);
        r.key("u", false, false);
        r
    };
    let word = |pic: &patchcord::render::picture::Picture, text: &str| {
        pic.labels
            .iter()
            .find(|l| l.text == text)
            .cloned()
            .unwrap_or_else(|| panic!("{text} drawn"))
    };
    // font.size 11, nothing set: the window as the tokens give it
    let mut plain = at(11.0);
    let pic = plain.draw();
    assert_eq!(word(&pic, "ARRANGE").size, SIZE_TOOLBAR);
    let room = plain.app.graph_room();
    assert_eq!(room[1], TOOLBAR_HEIGHT);
    assert_eq!(room[2], common::WINDOW[0] - INSPECTOR_WIDTH);

    // font.size 15.4: the toolbar, a panel's text and its tabs 1.4 times their tokens
    let mut large = at(15.4);
    let pic = large.draw();
    let (small, big) = (word(&plain.draw(), "ARRANGE"), word(&pic, "ARRANGE"));
    assert!(
        (big.size - 1.4 * SIZE_TOOLBAR).abs() < 1e-4,
        "the toolbar's words"
    );
    assert!(
        (big.x - 1.4 * small.x).abs() < 1e-3 && (big.baseline - 1.4 * small.baseline).abs() < 1e-3
    );
    let (small, big) = (word(&plain.draw(), "SYSTEM"), word(&pic, "SYSTEM"));
    assert!(
        (big.size - 1.4 * small.size).abs() < 1e-4,
        "Under the hood's tabs"
    );
    let room = large.app.graph_room();
    assert!(
        (room[1] - 1.4 * TOOLBAR_HEIGHT).abs() < 1e-3,
        "the graph under a taller toolbar"
    );
    // the inspector as wide, Under the hood as high, in the window's pixels
    assert!(
        (room[2] - (common::WINDOW[0] - INSPECTOR_WIDTH)).abs() < 1e-3,
        "the inspector as wide"
    );
    assert!(
        (room[1] + room[3] - (common::WINDOW[1] - UTH_HEIGHT)).abs() < 1e-3,
        "Under the hood as high"
    );
    // its parts answer the pointer where they are drawn: the inspector's button turns it off
    let button = pic
        .labels
        .iter()
        .find(|l| l.text == "INSPECTOR" && l.baseline < 1.4 * TOOLBAR_HEIGHT)
        .expect("the toolbar's INSPECTOR")
        .clone();
    large.click([button.x + 4.0, button.baseline - 4.0]);
    assert_eq!(
        large.app.graph_room()[2],
        common::WINDOW[0],
        "the inspector off, its button pressed where it is drawn"
    );
    // its edge dragged: as wide as dragged, in pixels; its least its token's in that share
    large.key("i", false, false);
    large.draw();
    let edge = common::WINDOW[0] - INSPECTOR_WIDTH;
    large.press_and_move([edge, 400.0], [edge - 100.0, 400.0]);
    large.app.release();
    assert!(
        (large.app.graph_room()[2] - (edge - 100.0)).abs() < 1.0,
        "as wide as dragged: {}",
        large.app.graph_room()[2]
    );
    large.draw();
    large.press_and_move([edge - 100.0, 400.0], [common::WINDOW[0] - 10.0, 400.0]);
    large.app.release();
    assert!(
        (common::WINDOW[0] - large.app.graph_room()[2] - 1.4 * INSPECTOR_MIN).abs() < 1.0,
        "its least 1.4 times inspector-min: {}",
        large.app.graph_room()[2]
    );
    // the graph as large as it is zoomed, whatever font.size: drawn at its view's zoom alone
    assert_eq!(at(15.4).app.view().zoom, plain.app.view().zoom);
}
