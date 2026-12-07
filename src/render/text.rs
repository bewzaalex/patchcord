//! Text: shaped by HarfBuzz through cosmic-text, drawn by glyphon, in the fonts Patchcord carries
//! (Inter and JetBrains Mono, spec/tokens.md); a character they lack from a font of the
//! desktop's that has it (INTEGRATION-DESKTOP-FONTS-01).

use super::picture::{Face, Label};
use glyphon::cosmic_text::CacheKeyFlags;
use glyphon::{Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, Style, Weight, fontdb};

const FONTS: [&[u8]; 5] = [
    include_bytes!("../../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/Inter-Italic.ttf"),
    include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../../assets/fonts/JetBrainsMono-SemiBold.ttf"),
];

/// The families of the fonts Patchcord carries.
const OUR_FAMILIES: [&str; 2] = ["Inter", "JetBrains Mono"];

/// Patchcord's fonts, chosen by name; the desktop's behind them for what they lack. A copy of
/// one of its families installed in the system is left out, so the text is drawn the same with
/// it or without it, whatever its version (INTEGRATION-DESKTOP-FONTS-01).
pub fn font_system() -> FontSystem {
    let ours = FONTS.map(|f| fontdb::Source::Binary(std::sync::Arc::new(f.to_vec())));
    let mut fs = FontSystem::new_with_fonts(ours);
    let installed: Vec<fontdb::ID> = fs
        .db()
        .faces()
        .filter(|f| !matches!(f.source, fontdb::Source::Binary(_)))
        .filter(|f| {
            f.families
                .iter()
                .any(|(name, _)| OUR_FAMILIES.contains(&name.as_str()))
        })
        .map(|f| f.id)
        .collect();
    for id in installed {
        fs.db_mut().remove_face(id);
    }
    fs
}

/// The fonts made ready on a thread of their own, from the program's start: finding the
/// desktop's fonts and shaping a first text in each face take some 270 ms, measured, which
/// would otherwise stand between the start and the first frame (QUALITY-PERFORMANCE-START-01).
pub fn fonts_ready() -> std::thread::JoinHandle<FontSystem> {
    std::thread::Builder::new()
        .name("fonts".into())
        .spawn(|| {
            let mut fs = font_system();
            for face in [
                Face::Sans,
                Face::SansBold,
                Face::SansItalic,
                Face::Mono,
                Face::MonoBold,
                Face::MonoTracked,
            ] {
                let mut buffer = Buffer::new(&mut fs, Metrics::new(12.0, 15.0));
                buffer.set_text("Ab 0 · → …", &attrs(face, false), Shaping::Advanced, None);
                buffer.shape_until_scroll(&mut fs, false);
            }
            fs
        })
        .expect("a thread for the fonts")
}

/// How far `MonoTracked` spreads its letters, in parts of its size.
pub const TRACKING: f32 = 0.1;

/// How wide a letter of JetBrains Mono is, in parts of its size: every one is 600 of 1000.
pub const MONO_ADVANCE: f32 = 0.6;

/// What a face asks of the glyphs drawn in it: hinted only when the setting `text.hinting`
/// says so (INTEGRATION-DESKTOP-FONTS-02).
pub fn flags(hinting: bool) -> CacheKeyFlags {
    if hinting {
        CacheKeyFlags::empty()
    } else {
        CacheKeyFlags::DISABLE_HINTING
    }
}

/// How a face is drawn: its font, weight, style and spacing, hinted or not.
pub fn attrs(face: Face, hinting: bool) -> Attrs<'static> {
    let a = Attrs::new().cache_key_flags(flags(hinting));
    match face {
        Face::Sans => a.family(Family::Name("Inter")),
        Face::SansBold => a.family(Family::Name("Inter")).weight(Weight::SEMIBOLD),
        Face::SansItalic => a.family(Family::Name("Inter")).style(Style::Italic),
        Face::Mono => a.family(Family::Name("JetBrains Mono")),
        Face::MonoBold => a
            .family(Family::Name("JetBrains Mono"))
            .weight(Weight::SEMIBOLD),
        Face::MonoTracked => a
            .family(Family::Name("JetBrains Mono"))
            .letter_spacing(TRACKING),
    }
}

/// A line of text shaped once: the buffer, its width, its top from the label's baseline, and
/// whether it was cut to fit.
pub struct Shaped {
    pub buffer: Buffer,
    pub width: f32,
    pub above_baseline: f32,
    pub cut: bool,
    /// How many lines it takes: one, but for a wrapped text.
    pub lines: usize,
}

/// The height of a line of a wrapped text, for its size: 12 px text, lines 18 px apart, as the
/// approved messages mockup has them.
pub const WRAPPED_LINE: f32 = 1.5;
/// The height of a line of text that isn't wrapped, for its size: room for its letters and
/// their tails.
const LINE: f32 = 1.25;
/// How far below a line's top its text may reach, for its size: a line's height with room to
/// spare, so text just out of the window is left out, never text just in it.
pub const REACH_DOWN: f32 = 1.5;
/// How tall a line counts under the pointer, for its size, for the tooltip of a cut text.
pub const HOVER_LINE: f32 = 1.3;

fn shape_line(fs: &mut FontSystem, text: &str, label: &Label, hinting: bool) -> Shaped {
    let line = if label.wrap { WRAPPED_LINE } else { LINE };
    let mut buffer = Buffer::new(fs, Metrics::new(label.size, label.size * line));
    buffer.set_size(label.wrap.then_some(label.width), None);
    buffer.set_text(text, &attrs(label.face, hinting), Shaping::Advanced, None);
    buffer.shape_until_scroll(fs, false);
    let (width, above_baseline) = buffer
        .layout_runs()
        .next()
        .map_or((0.0, label.size), |r| (r.line_w, r.line_y));
    let lines = buffer.layout_runs().count().max(1);
    Shaped {
        buffer,
        width,
        above_baseline,
        cut: false,
        lines,
    }
}

/// A label shaped, cut with `…` to its width when longer (UI-ENGINE-BLOCK-04, PORT-04).
pub fn shape(fs: &mut FontSystem, label: &Label, hinting: bool) -> Shaped {
    let whole = shape_line(fs, &label.text, label, hinting);
    if label.wrap || whole.width <= label.width {
        return whole;
    }
    let chars: Vec<char> = label.text.chars().collect();
    let (mut lo, mut hi) = (0, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let cut: String = chars[..mid].iter().collect::<String>() + "…";
        if shape_line(fs, &cut, label, hinting).width <= label.width {
            lo = mid
        } else {
            hi = mid - 1
        }
    }
    Shaped {
        cut: true,
        ..shape_line(
            fs,
            &(chars[..lo].iter().collect::<String>() + "…"),
            label,
            hinting,
        )
    }
}

pub fn colour(label: &Label, alpha: f32) -> Color {
    let [r, g, b] = label.colour.0;
    Color::rgba(
        (r * 255.0) as u8,
        (g * 255.0) as u8,
        (b * 255.0) as u8,
        (alpha * 255.0) as u8,
    )
}
