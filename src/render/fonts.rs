//! The system's fonts, as fontconfig chooses them (INTEGRATION-DESKTOP-FONTS-01): the faces
//! Patchcord draws in, the best match of each family at each weight and slant, and after them
//! the fonts fontconfig sorts for what they lack. Patchcord carries none of its own.

use fontconfig_sys as fc;
use fontconfig_sys::constants::{
    FC_FAMILY, FC_FILE, FC_INDEX, FC_SLANT, FC_SLANT_ITALIC, FC_WEIGHT, FC_WEIGHT_REGULAR,
    FC_WEIGHT_SEMIBOLD,
};
use std::ffi::{CStr, CString, c_char, c_int};
use std::path::{Path, PathBuf};

/// A face in a font file: where, which in the file, its family.
#[derive(Clone, Debug, PartialEq)]
pub struct FaceFile {
    pub path: PathBuf,
    pub index: u32,
    pub family: String,
}

/// What fontconfig chose: the faces Patchcord draws in, each family's; the fonts sorted after
/// them; and the settings set aside, a family named that the system doesn't have.
#[derive(Clone, Debug)]
pub struct Choice {
    /// As it is, semibold, italic: `font-sans`'s.
    pub sans: [FaceFile; 3],
    /// As it is, semibold: `font-mono`'s.
    pub mono: [FaceFile; 2],
    /// For a character the faces lack, in fontconfig's order.
    pub fallback: Vec<FaceFile>,
    /// A setting's key and the family it named, set aside.
    pub set_aside: Vec<(&'static str, String)>,
}

/// The fonts fontconfig gives for `sans` and `mono`, the families the settings name (None: the
/// system's `sans-serif` and `monospace`); `config`, a fontconfig file of its own to read
/// instead of the system's (the tests'). Err: fontconfig can't be opened or knows no font.
pub fn choose(
    config: Option<&Path>,
    sans: Option<&str>,
    mono: Option<&str>,
) -> Result<Choice, String> {
    let lib = fc::statics::LIB_RESULT
        .as_ref()
        .map_err(|e| format!("fontconfig can't be opened: {e}"))?;
    let config = Config::open(lib, config)?;
    let mut set_aside = Vec::new();
    let mut family = |key: &'static str, named: Option<&str>, generic: &str| -> String {
        match named {
            Some(name) if config.has(name) => name.to_string(),
            Some(name) => {
                set_aside.push((key, name.to_string()));
                generic.to_string()
            }
            None => generic.to_string(),
        }
    };
    let sans_family = family("font.sans", sans, "sans-serif");
    let mono_family = family("font.mono", mono, "monospace");
    let face = |family: &str, weight: c_int, italic: bool| {
        config
            .best(family, weight, italic)
            .ok_or_else(|| format!("fontconfig has no font for {family}"))
    };
    let sans = [
        face(&sans_family, FC_WEIGHT_REGULAR, false)?,
        face(&sans_family, FC_WEIGHT_SEMIBOLD, false)?,
        face(&sans_family, FC_WEIGHT_REGULAR, true)?,
    ];
    let mono = [
        face(&mono_family, FC_WEIGHT_REGULAR, false)?,
        face(&mono_family, FC_WEIGHT_SEMIBOLD, false)?,
    ];
    let fallback = config.sorted(&sans_family);
    Ok(Choice {
        sans,
        mono,
        fallback,
        set_aside,
    })
}

/// A fontconfig configuration, freed when done with.
struct Config<'a> {
    lib: &'a fc::Fc,
    raw: *mut fc::FcConfig,
}

impl<'a> Config<'a> {
    /// The system's, as fontconfig loads it for any program (`FONTCONFIG_FILE` honoured); or
    /// one read from `file`.
    fn open(lib: &'a fc::Fc, file: Option<&Path>) -> Result<Config<'a>, String> {
        // SAFETY: fontconfig's documented calls, each result checked before it is used
        let raw = unsafe {
            match file {
                None => (lib.FcInitLoadConfigAndFonts)(),
                Some(file) => {
                    let path = CString::new(file.as_os_str().as_encoded_bytes())
                        .map_err(|_| "a fontconfig file's path with a 0 in it")?;
                    let raw = (lib.FcConfigCreate)();
                    if raw.is_null() {
                        return Err("fontconfig loads no configuration".into());
                    }
                    // held at once, so it is freed however this ends
                    let config = Config { lib, raw };
                    if (lib.FcConfigParseAndLoad)(raw, path.as_ptr().cast(), 1) == 0
                        || (lib.FcConfigBuildFonts)(raw) == 0
                    {
                        return Err(format!("fontconfig can't read {}", file.display()));
                    }
                    return Ok(config);
                }
            }
        };
        if raw.is_null() {
            return Err("fontconfig loads no configuration".into());
        }
        Ok(Config { lib, raw })
    }

    /// A pattern asking for `family` at `weight`, italic or not, filled in as fontconfig fills
    /// a program's: the configuration's rules, then its defaults (the locale's language too).
    fn pattern(&self, family: &str, weight: c_int, italic: bool) -> Option<Pattern<'a>> {
        let name = CString::new(family).ok()?;
        // SAFETY: a pattern made here, freed by `Pattern`'s drop
        unsafe {
            let p = Pattern {
                lib: self.lib,
                raw: (self.lib.FcPatternCreate)(),
            };
            if p.raw.is_null() {
                return None;
            }
            (self.lib.FcPatternAddString)(p.raw, FC_FAMILY.as_ptr(), name.as_ptr().cast());
            (self.lib.FcPatternAddInteger)(p.raw, FC_WEIGHT.as_ptr(), weight);
            if italic {
                (self.lib.FcPatternAddInteger)(p.raw, FC_SLANT.as_ptr(), FC_SLANT_ITALIC);
            }
            (self.lib.FcConfigSubstitute)(self.raw, p.raw, fc::FcMatchPattern);
            (self.lib.FcDefaultSubstitute)(p.raw);
            Some(p)
        }
    }

    /// Fontconfig's best match for `family` at that weight and slant.
    fn best(&self, family: &str, weight: c_int, italic: bool) -> Option<FaceFile> {
        let asked = self.pattern(family, weight, italic)?;
        let mut result = fc::FcResultNoMatch;
        // SAFETY: the match is a new pattern, freed by `Pattern`'s drop
        let found = Pattern {
            lib: self.lib,
            raw: unsafe { (self.lib.FcFontMatch)(self.raw, asked.raw, &mut result) },
        };
        (!found.raw.is_null() && result == fc::FcResultMatch)
            .then(|| found.face())
            .flatten()
    }

    /// Whether the system has `family`: its best match one of that family, case not counting.
    fn has(&self, family: &str) -> bool {
        let Some(asked) = self.pattern(family, FC_WEIGHT_REGULAR, false) else {
            return false;
        };
        let mut result = fc::FcResultNoMatch;
        // SAFETY: as in `best`
        let found = Pattern {
            lib: self.lib,
            raw: unsafe { (self.lib.FcFontMatch)(self.raw, asked.raw, &mut result) },
        };
        !found.raw.is_null()
            && found
                .strings(FC_FAMILY)
                .iter()
                .any(|f| f.eq_ignore_ascii_case(family))
    }

    /// The fonts fontconfig sorts for `family`, best first, each adding characters the ones
    /// before it lack.
    fn sorted(&self, family: &str) -> Vec<FaceFile> {
        let Some(asked) = self.pattern(family, FC_WEIGHT_REGULAR, false) else {
            return Vec::new();
        };
        let mut result = fc::FcResultNoMatch;
        // SAFETY: the set is freed here; its patterns belong to it and are read before
        unsafe {
            let set =
                (self.lib.FcFontSort)(self.raw, asked.raw, 1, std::ptr::null_mut(), &mut result);
            if set.is_null() {
                return Vec::new();
            }
            let fonts = std::slice::from_raw_parts((*set).fonts, (*set).nfont.max(0) as usize);
            let faces = fonts
                .iter()
                .filter_map(|&raw| {
                    let p = std::mem::ManuallyDrop::new(Pattern { lib: self.lib, raw });
                    p.face()
                })
                .collect();
            (self.lib.FcFontSetDestroy)(set);
            faces
        }
    }
}

impl Drop for Config<'_> {
    fn drop(&mut self) {
        // SAFETY: made by `open`, freed once
        unsafe { (self.lib.FcConfigDestroy)(self.raw) }
    }
}

/// A fontconfig pattern, freed when done with.
struct Pattern<'a> {
    lib: &'a fc::Fc,
    raw: *mut fc::FcPattern,
}

impl Pattern<'_> {
    /// Every value of a string property, in order.
    fn strings(&self, property: &CStr) -> Vec<String> {
        let mut values = Vec::new();
        for n in 0.. {
            let mut s: *mut fc::FcChar8 = std::ptr::null_mut();
            // SAFETY: the string belongs to the pattern; copied before it goes
            let r =
                unsafe { (self.lib.FcPatternGetString)(self.raw, property.as_ptr(), n, &mut s) };
            if r != fc::FcResultMatch || s.is_null() {
                break;
            }
            values.push(
                unsafe { CStr::from_ptr(s as *const c_char) }
                    .to_string_lossy()
                    .into_owned(),
            );
        }
        values
    }

    /// The face a font's pattern names: its file, its index there, its first family.
    fn face(&self) -> Option<FaceFile> {
        let path = PathBuf::from(self.strings(FC_FILE).into_iter().next()?);
        let family = self.strings(FC_FAMILY).into_iter().next()?;
        let mut index: c_int = 0;
        // SAFETY: an integer read into `index`
        unsafe { (self.lib.FcPatternGetInteger)(self.raw, FC_INDEX.as_ptr(), 0, &mut index) };
        Some(FaceFile {
            path,
            index: index.max(0) as u32,
            family,
        })
    }
}

impl Drop for Pattern<'_> {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            // SAFETY: a pattern made or matched here, freed once
            unsafe { (self.lib.FcPatternDestroy)(self.raw) }
        }
    }
}
