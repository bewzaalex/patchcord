//! How Patchcord's text is drawn on the desktop (spec/integration/desktop.md «FONTS»).

use glyphon::cosmic_text::CacheKeyFlags;
use patchcord::render::picture::Face;
use patchcord::render::text::attrs;

#[test]
fn integration_desktop_fonts_02() {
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
