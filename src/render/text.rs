//! Text: shaped by HarfBuzz through cosmic-text, drawn by glyphon, in the system's fonts as
//! fontconfig chooses them; a character they lack from the next font fontconfig sorts that has
//! it (INTEGRATION-DESKTOP-FONTS-01).

use super::fonts::{Choice, FaceFile};
use super::picture::{Face, Label};
use glyphon::cosmic_text::{CacheKeyFlags, Fallback};
use glyphon::{Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, Style, Weight, fontdb};
use unicode_script::Script;

/// The fonts fontconfig sorts, for what the faces lack, in its order.
struct Sorted(Vec<&'static str>);

impl Fallback for Sorted {
    fn common_fallback(&self) -> &[&'static str] {
        &self.0
    }
    fn forbidden_fallback(&self) -> &[&'static str] {
        &[]
    }
    fn script_fallback(&self, _script: Script, _locale: &str) -> &[&'static str] {
        &[]
    }
}

/// The fonts fontconfig chose, and nothing else: `font-sans` and `font-mono` its best matches,
/// drawn as the generic families; what they lack from the fonts it sorts after them. A copy of
/// one of their families elsewhere is left out, so the face drawn is the one it chose.
pub fn font_system_of(choice: &Choice) -> FontSystem {
    let mut db = fontdb::Database::new();
    let ours: Vec<&FaceFile> = choice.sans.iter().chain(&choice.mono).collect();
    let mut loaded: Vec<&std::path::Path> = Vec::new();
    for face in &ours {
        if !loaded.contains(&face.path.as_path()) {
            let _ = db.load_font_file(&face.path);
            loaded.push(&face.path);
        }
    }
    let families: Vec<&str> = ours.iter().map(|f| f.family.as_str()).collect();
    let mut sorted = Vec::new();
    for face in &choice.fallback {
        if families.contains(&face.family.as_str()) || loaded.contains(&face.path.as_path()) {
            continue;
        }
        let _ = db.load_font_file(&face.path);
        loaded.push(&face.path);
        if !sorted.iter().any(|f: &&str| *f == face.family) {
            // made once, at the start, kept while Patchcord runs, as cosmic-text asks
            sorted.push(&*Box::leak(face.family.clone().into_boxed_str()));
        }
    }
    db.set_sans_serif_family(&choice.sans[0].family);
    db.set_monospace_family(&choice.mono[0].family);
    let locale = sys_locale::get_locale().unwrap_or_else(|| "en-US".into());
    FontSystem::new_with_locale_and_db_and_fallback(locale, db, Sorted(sorted))
}

/// The system's fonts, as the settings name them (None: the system's own).
pub fn font_system(sans: Option<&str>, mono: Option<&str>) -> Result<(FontSystem, Choice), String> {
    let choice = super::fonts::choose(None, sans, mono)?;
    Ok((font_system_of(&choice), choice))
}

/// The fonts made ready on a thread of their own, from the program's start: finding the
/// desktop's fonts and shaping a first text in each face take some 270 ms, measured, which
/// would otherwise stand between the start and the first frame (QUALITY-PERFORMANCE-START-01).
pub fn fonts_ready(choice: Choice) -> std::thread::JoinHandle<FontSystem> {
    std::thread::Builder::new()
        .name("fonts".into())
        .spawn(move || {
            let mut fs = font_system_of(&choice);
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

/// How wide a face's letters are, read from the fonts fontconfig chose: the face's own, then
/// those sorted after it for a letter it lacks. Chosen once, at the start, before anything is
/// laid out (INTEGRATION-DESKTOP-FONTS-01).
pub struct FaceWidths {
    /// Each face, read when a letter first asks for it: the face's own at once, those after it
    /// only for a letter it lacks, so a large font that is never needed is never read.
    faces: Vec<(
        FaceFile,
        std::sync::OnceLock<Option<ttf_parser::Face<'static>>>,
    )>,
}

impl FaceWidths {
    /// `font-mono`'s, from `choice`'s files; what is read of them kept while Patchcord runs.
    pub fn mono(choice: &Choice) -> FaceWidths {
        FaceWidths::of(&choice.mono[0], choice)
    }

    /// `font-sans`'s, as it is, not semibold nor italic.
    pub fn sans(choice: &Choice) -> FaceWidths {
        FaceWidths::of(&choice.sans[0], choice)
    }

    fn of(first: &FaceFile, choice: &Choice) -> FaceWidths {
        let faces: Vec<_> = std::iter::once(first)
            .chain(&choice.fallback)
            .map(|f| (f.clone(), std::sync::OnceLock::new()))
            .collect();
        let widths = FaceWidths { faces };
        widths.face(0);
        widths
    }

    /// The `k`th face, read the first time it is asked for.
    fn face(&self, k: usize) -> Option<&ttf_parser::Face<'static>> {
        let (file, face) = &self.faces[k];
        face.get_or_init(|| {
            let data: &'static [u8] = Box::leak(std::fs::read(&file.path).ok()?.into_boxed_slice());
            ttf_parser::Face::parse(data, file.index).ok()
        })
        .as_ref()
    }

    /// A letter's width at `size`: from the first face that has it; none, nothing.
    fn letter(&self, c: char, size: f32) -> f32 {
        (0..self.faces.len())
            .filter_map(|k| self.face(k))
            .find_map(|face| {
                let glyph = face.glyph_index(c)?;
                let advance = face.glyph_hor_advance(glyph)? as f32;
                Some(advance / face.units_per_em() as f32 * size)
            })
            .unwrap_or(0.0)
    }

    /// How wide `text` is at `size`.
    pub fn width(&self, text: &str, size: f32) -> f32 {
        text.chars().map(|c| self.letter(c, size)).sum()
    }
}

static MONO: std::sync::OnceLock<FaceWidths> = std::sync::OnceLock::new();
static SANS: std::sync::OnceLock<FaceWidths> = std::sync::OnceLock::new();

/// `font-mono`'s and `font-sans`'s widths, from the fonts chosen; once a run, the first chosen
/// kept.
pub fn measure_text(choice: &Choice) {
    let _ = MONO.set(FaceWidths::mono(choice));
    let _ = SANS.set(FaceWidths::sans(choice));
}

/// How wide a text in `font-mono` is at `size`, measured in its font.
///
/// # Panics
///
/// Before the fonts are chosen (`measure_text`): a width never assumed.
pub fn mono_width(text: &str, size: f32) -> f32 {
    MONO.get()
        .expect("the fonts chosen before text is measured")
        .width(text, size)
}

/// How wide a text in `font-sans`, as it is, is at `size`, measured in its font.
///
/// # Panics
///
/// As `mono_width`.
pub fn sans_width(text: &str, size: f32) -> f32 {
    SANS.get()
        .expect("the fonts chosen before text is measured")
        .width(text, size)
}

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
        Face::Sans => a.family(Family::SansSerif),
        Face::SansBold => a.family(Family::SansSerif).weight(Weight::SEMIBOLD),
        Face::SansItalic => a.family(Family::SansSerif).style(Style::Italic),
        Face::Mono => a.family(Family::Monospace),
        Face::MonoBold => a.family(Family::Monospace).weight(Weight::SEMIBOLD),
        Face::MonoTracked => a.family(Family::Monospace).letter_spacing(TRACKING),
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
