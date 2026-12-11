//! How Patchcord's text is drawn on the desktop (spec/integration/desktop.md «FONTS»).

mod common;

use glyphon::cosmic_text::CacheKeyFlags;
use glyphon::{Buffer, FontSystem, Metrics, Shaping, fontdb};
use patchcord::render::picture::Face;
use patchcord::render::text::{attrs, font_system};

/// The faces a text is drawn from, each glyph's: whether the face is one Patchcord carries, and
/// whether it had the glyph (not its «missing» box).
fn drawn_from(fs: &mut FontSystem, text: &str, face: Face) -> Vec<(bool, bool)> {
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
            let ours = fs
                .db()
                .face(font)
                .is_some_and(|f| matches!(f.source, fontdb::Source::Binary(_)));
            (ours, glyph != 0)
        })
        .collect()
}

/// Whether a font of the desktop's has a character.
fn desktop_has(fs: &mut FontSystem, c: char) -> bool {
    let faces: Vec<_> = fs
        .db()
        .faces()
        .filter(|f| !matches!(f.source, fontdb::Source::Binary(_)))
        .map(|f| (f.id, f.weight))
        .collect();
    faces.into_iter().any(|(id, weight)| {
        fs.get_font(id, weight)
            .is_some_and(|font| font.as_swash().charmap().map(c) != 0)
    })
}

/// Needs a desktop font with Chinese and one with an emoji: without them it fails, rather than
/// pass with that case unchecked. CI installs Noto CJK and Noto Color Emoji and runs it; the
/// packages' builds, which have neither, leave it out.
#[test]
#[ignore = "needs a desktop font with Chinese and one with an emoji"]
fn integration_desktop_fonts_01() {
    let mut fs = font_system();
    // the fonts it carries draw its own text, installed in the system or not
    for face in [
        Face::Sans,
        Face::SansBold,
        Face::SansItalic,
        Face::Mono,
        Face::MonoBold,
    ] {
        for (ours, had) in drawn_from(&mut fs, "Speakers мікрофон 47 · →", face) {
            assert!(ours && had, "{face:?}: from Patchcord's own font");
        }
    }
    // what they lack, from a font of the desktop's that has it
    for (text, what) in [("中文", "Chinese"), ("😀", "an emoji")] {
        let c = text.chars().next().unwrap();
        assert!(
            desktop_has(&mut fs, c),
            "no font of this desktop has {what}: install one (fonts-noto-cjk, \
             fonts-noto-color-emoji)"
        );
        for (ours, had) in drawn_from(&mut fs, text, Face::Sans) {
            assert!(!ours && had, "{what}: from a font of the desktop's");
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
