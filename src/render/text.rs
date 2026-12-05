//! Text: shaped by HarfBuzz through cosmic-text, drawn by glyphon, in the fonts Patchcord carries
//! (Inter and JetBrains Mono, spec/tokens.md); a character they lack from a font of the
//! desktop's that has it (INTEGRATION-DESKTOP-FONTS-01).

use super::picture::{Face, Label};
use glyphon::{Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, Style, Weight, fontdb};

const FONTS: [&[u8]; 5] = [
    include_bytes!("../../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/Inter-Italic.ttf"),
    include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../../assets/fonts/JetBrainsMono-SemiBold.ttf"),
];

/// Patchcord's fonts, chosen by name; the desktop's behind them for what they lack.
pub fn font_system() -> FontSystem {
    let ours = FONTS.map(|f| fontdb::Source::Binary(std::sync::Arc::new(f.to_vec())));
    FontSystem::new_with_fonts(ours)
}

/// How far `MonoTracked` spreads its letters, in parts of its size.
pub const TRACKING: f32 = 0.1;

/// How wide a letter of JetBrains Mono is, in parts of its size: every one is 600 of 1000.
pub const MONO_ADVANCE: f32 = 0.6;

fn attrs(face: Face) -> Attrs<'static> {
    let a = Attrs::new();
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

fn shape_line(fs: &mut FontSystem, text: &str, label: &Label) -> Shaped {
    let line = if label.wrap { WRAPPED_LINE } else { 1.25 };
    let mut buffer = Buffer::new(fs, Metrics::new(label.size, label.size * line));
    buffer.set_size(label.wrap.then_some(label.width), None);
    buffer.set_text(text, &attrs(label.face), Shaping::Advanced, None);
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
pub fn shape(fs: &mut FontSystem, label: &Label) -> Shaped {
    let whole = shape_line(fs, &label.text, label);
    if label.wrap || whole.width <= label.width {
        return whole;
    }
    let chars: Vec<char> = label.text.chars().collect();
    let (mut lo, mut hi) = (0, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let cut: String = chars[..mid].iter().collect::<String>() + "…";
        if shape_line(fs, &cut, label).width <= label.width {
            lo = mid
        } else {
            hi = mid - 1
        }
    }
    Shaped {
        cut: true,
        ..shape_line(fs, &(chars[..lo].iter().collect::<String>() + "…"), label)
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
