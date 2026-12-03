//! The front panel of a device as an SVG document (ported from docs/design/mockup).
//!
//! The name and LCD block on the left, then the port groups: inputs on the left, outputs on the
//! right (in a rack the outputs sit against the signal meter, with a grille between). Each port
//! is a mult: one jack per cord plugged in, plus one free jack.

use std::borrow::Cow;
use std::fmt::Write;
use std::sync::OnceLock;

use resvg::tiny_skia::{FillRule, FilterQuality, Paint, Path, PathBuilder, Pattern, Pixmap, SpreadMode, Transform};
use resvg::usvg;

use super::print::{SECTION, SMALL, SWITCH, Style};
use super::text::{self, esc};
use crate::graph::{Device, Dir, Finish, Media, VOL_MAX};

/// A face's height (a unit's): its frames with a little room above and below them (2026-11-26: it
/// was 128, room for a four-line screen and its keys under the frames' bottom)
pub const DEV_H: f64 = 108.0;
/// How much higher than it used to a unit's content sits: its frames are drawn in their own
/// numbers (18 to 110 down a unit), the unit's top `LIFT` above where those start
pub(crate) const LIFT: f64 = 10.0;
/// distance between jacks
pub const JP: f64 = 48.0;
/// a rack is at least this wide
pub const RACK_MIN: f64 = 1000.0;
/// room around a face for its shadow
pub const SHADOW: f64 = 30.0;
/// The room round a face in its picture: its outline's edge reaches a pixel past it, no more
/// (its shadow is a picture of its own, `SHADOW` round).
pub const FACE_PAD: f64 = 2.0;
/// width of the name and LCD block
const IDW: f64 = 190.0;
const PAD: f64 = 16.0;
/// A unit of the rack: a 1U face (`DEV_H`, 1.719" in a real rack) and the gap to the next one,
/// as in a real rack (1.75"); the rails' holes and the screws are in proportion to it.
pub const RACK_U: f64 = DEV_H * 1.75 / 1.719;
/// the gap between two faces in the rack (0.031")
pub const RACK_GAP: f64 = RACK_U - DEV_H;
/// The rack's screws: their head, the room round them (to the face's edge and to its LCD alike),
/// and where they sit from the face's side edge.
pub const RACK_SCREW_R: f64 = 7.2;
const RACK_SCREW_PAD: f64 = 10.25;
pub const RACK_SCREW_X: f64 = RACK_SCREW_PAD + RACK_SCREW_R;
/// How far down from a face's top, and up from its bottom, its screws are: in the rack's
/// holes, the top one of its first unit and the bottom one of its last (0.25" into a unit).
pub const RACK_SCREW_Y: f64 = RACK_U * 0.25 / 1.75 - RACK_GAP / 2.0;
/// In the rack a face runs over the rails, with no ears of its own: what is on it starts this far
/// in, the screws beside its LCD.
const EAR: f64 = RACK_SCREW_X + RACK_SCREW_R + RACK_SCREW_PAD + 1.5 - PAD;
const TITLE: f64 = 14.0;
/// the name's baseline
const TITLE_Y: f64 = 33.0 - LIFT;
/// characters the LCD shows on one line
pub const LCD_CH: usize = 27;
/// where the LCD's text area is, relative to the face (without rack ears): right under the name,
/// down to the row of keys; the same on every face
pub const LCD_X: f64 = PAD + 1.5;
pub const LCD_Y: f64 = 33.0;
pub const LCD_W: f64 = IDW - 3.0;
/// three lines (it had four: its cords now share the third)
pub const LCD_H: f64 = 45.0;
/// the row of keys under the LCD, on every face: HIDE at its left, then a card's PROFILE and PORT
/// sharing the rest evenly (the row a little in from the LCD's edges, clear of the desk's screws);
/// its bottom level with the frames' bottom edge
const KEY_Y: f64 = 110.0 - LIFT - KEY_H;
const KEY_H: f64 = 14.0;
const KEY_IN: f64 = 4.0;
const HIDE_W: f64 = 22.0;
const KEY_GAP: f64 = 6.0;

/// What you plug into: a stereo jack carries the L and R ports, a mono jack one port.
#[derive(Clone, Debug)]
pub struct JackDef {
    /// stays the same while the device and its split switches do
    pub key: String,
    pub group: usize,
    pub ports: Vec<u32>,
    pub dir: Dir,
    pub media: Media,
    pub label: String,
}

pub fn jacks(dev: &Device, split: &[bool]) -> Vec<JackDef> {
    let mut v = Vec::new();
    // another group one way with a port of the same name (every effect of Easy Effects has its
    // input_FL): jacks keyed by their node too
    let repeats = |gi: usize| {
        let g = &dev.groups[gi];
        dev.groups.iter().enumerate().any(|(o, h)| o != gi && h.dir == g.dir && h.ports.iter().any(|p| g.ports.iter().any(|q| q.name == p.name)))
    };
    for (gi, g) in dev.groups.iter().enumerate() {
        // one of an app's several streams: its jacks keyed by its number (their names repeat); the
        // number is in the frame's name (OUTPUT 2), the jack says what it carries (MONO)
        let pre = if g.stream > 0 {
            format!("{}:", g.stream)
        } else if repeats(gi) {
            format!("n{}:", g.ports.first().map_or(0, |p| p.node))
        } else {
            String::new()
        };
        if g.stereo && !split.get(gi).copied().unwrap_or(false) {
            let names = format!("{}+{}", g.ports[0].name, g.ports[1].name);
            v.push(JackDef {
                key: format!("{}|{:?}|{pre}{names}", dev.key, g.dir),
                group: gi,
                ports: vec![g.ports[0].id, g.ports[1].id],
                dir: g.dir,
                media: Media::Audio,
                label: "STEREO".into(),
            });
        } else {
            for p in &g.ports {
                v.push(JackDef {
                    key: format!("{}|{:?}|{pre}{}", dev.key, g.dir, p.name),
                    group: gi,
                    ports: vec![p.id],
                    dir: g.dir,
                    media: p.media,
                    label: p.label.clone(),
                });
            }
        }
    }
    v
}

/// Where things are on a face, relative to its top-left corner.
#[derive(Clone, Debug, Default)]
pub struct Geometry {
    pub w: f64,
    /// a unit (`DEV_H`) for every row of at most `PER_ROW` frames
    pub h: f64,
    /// the first jack of each mult, by `JackDef` index
    pub jacks: Vec<(f64, f64)>,
    /// split/join switches: group and rectangle (x, y, w, h)
    pub switches: Vec<(usize, [f64; 4])>,
    /// left edge of the panel proper (after a rack ear)
    pub left: f64,
    /// each group's left edge, width, the width of its jacks part (the rest is its controls), and
    /// how far down its unit starts
    pub groups: Vec<(f64, f64, f64, f64)>,
    /// the free space between inputs and outputs in a rack, for the grille
    pub grille: Option<(f64, f64)>,
    /// vents on a multi-unit face, where it has nothing to show: (x0, x1, how far down its unit)
    pub vents: Vec<[f64; 3]>,
    /// how wide the name may be: the screen's width, or in the rack, over a first unit with no
    /// frames, on to the face's right edge (docs/design/rack-top, variants C and D)
    pub title_w: f64,
    /// the name where it runs on past the screen's width (x, y, w, h): no vents under it
    pub title: Option<[f64; 4]>,
    /// a card's PROFILE key (x, y, w, h)
    pub profile: Option<[f64; 4]>,
    /// REMOVE, where a card has PROFILE: on a device Patchcord made (a WAVEMAKER, a DENOISE)
    pub remove: Option<[f64; 4]>,
    /// beside it, the PORT key of a card whose output or input has ports to choose from
    pub port: Option<[f64; 4]>,
    /// the HIDE key, at the left of the row under the LCD (x, y, w, h; no width while the device
    /// has cords: it isn't there)
    pub hide: [f64; 4],
    /// the controls of each app stream, by group
    pub mix: Vec<(usize, MixGeo)>,
    /// a DENOISE's block (ADR 0030), by its input's group
    pub fx: Vec<(usize, FxGeo)>,
    /// a WAVEMAKER's block (ADR 0032), by its output's group
    pub gens: Vec<(usize, GenGeo)>,
    /// an AMBIENCE's block (ADR 0034), by its output's group
    pub ambs: Vec<(usize, AmbGeo)>,
    /// an ON AIR's block (ADR 0036), by its input's group
    pub airs: Vec<(usize, AirGeo)>,
    /// a MIMIC's block, by its input's group
    pub mims: Vec<(usize, MimGeo)>,
    /// an ON AIR's key, under its screen beside REMOVE: what it is, a click to choose it
    pub hotkey: Option<[f64; 4]>,
    /// an ON AIR's NOTICE's switch, by its output's group
    pub notes: Vec<(usize, NoteGeo)>,
    /// each audio frame's meter: its group, its left edge, how far down its unit starts, and
    /// its columns (two for stereo)
    pub meters: Vec<(usize, f64, f64, usize)>,
    /// each frame's name on its band, a click on which opens its block in ENGINE: its node, and
    /// (x, y, w, h)
    pub graph: Vec<(u32, [f64; 4])>,
    /// on the rack's front, each frame's name in a field inside it at its left (docs/design/
    /// naming, front-4): its group, its left edge, how far down its unit starts, its width
    pub names: Vec<(usize, f64, f64, f64)>,
}

impl Geometry {
    /// Where group `gi`'s blocks are (from, to, how far down their unit): a DENOISE's two pieces,
    /// a MIMIC's two, a WAVEMAKER's, an AMBIENCE's, an ON AIR's, its NOTICE's.
    fn block_spans(&self, gi: usize) -> Vec<(f64, f64, f64)> {
        fn of<T: Copy>(v: &[(usize, T)], gi: usize) -> Option<T> {
            v.iter().find(|(g, _)| *g == gi).map(|(_, b)| *b)
        }
        let mut out = Vec::new();
        if let Some(f) = of(&self.fx, gi) {
            out.push((f.x, f.x + fx_w(), f.y));
            out.push((f.kx, f.kx + FX_KNOBS_W, f.ky));
        }
        if let Some(m) = of(&self.mims, gi) {
            out.push((m.x, m.x + MIM_W, m.y));
            out.push((m.kx, m.kx + MIM_KNOBS_W, m.ky));
        }
        out.extend(of(&self.gens, gi).map(|b| (b.x, b.x + GEN_W, b.y)));
        out.extend(of(&self.ambs, gi).map(|b| (b.x, b.x + AMB_W, b.y)));
        out.extend(of(&self.airs, gi).map(|b| (b.x, b.x + AIR_W, b.y)));
        out.extend(of(&self.notes, gi).map(|b| (b.x, b.x + NOTE_W, b.y)));
        out
    }
}

/// An app stream's controls, right of its jacks inside its group's frame: a VOLUME knob (GAIN
/// on an input), a BAL knob for stereo, a MUTE key under them (its meter is in `meters`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MixGeo {
    pub x: f64,
    /// how far down its unit starts (the points below are on the face, this included)
    pub y: f64,
    /// the knobs' part (its meter, when it has one, is right of it)
    pub w: f64,
    pub input: bool,
    /// the knobs' centres
    pub knob: (f64, f64),
    pub bal: Option<(f64, f64)>,
    /// the MUTE key (x, y, w, h)
    pub mute: [f64; 4],
    /// the frame's SPLIT, left of MUTE (x, y, w, h), when it is under a volume (`split_below`)
    pub split: Option<[f64; 4]>,
    /// a surround node's MASTER (ADR 0025), or a frame on the rack's front (ADR 0041): no jacks
    /// before it, so no rule; and no VOLUME heading on the band (the name runs on over the knob)
    pub bare: bool,
    /// on the rack's front, each knob says what it is over it on the frame's band, after its name:
    /// VOLUME or GAIN, BAL (docs/design/naming, N2, front-2)
    pub heads: bool,
}


/// A key in a frame's row (MUTE, SPLIT): which one is held down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RowKey {
    Mute,
    Split,
    /// a DENOISE's LEARN and BYPASS (ADR 0030)
    Learn,
    Bypass,
    /// an ON AIR's TALK (ADR 0036)
    Talk,
}

impl MixGeo {
    /// The same within its unit, as if it were the top one.
    fn local(&self) -> MixGeo {
        let mut m = *self;
        m.knob.1 -= self.y;
        m.bal = m.bal.map(|(x, y)| (x, y - self.y));
        m.mute[1] -= self.y;
        m.split = m.split.map(|[x, y, w, h]| [x, y - self.y, w, h]);
        m.y = 0.0;
        m
    }
}

/// A knob's two sizes, and no others (docs/principles.md: one size more is a decision of its own):
/// the big one (VOLUME, GAIN, FREQ, a DENOISE's) and the small one (BAL).
pub const KNOB_BIG: f64 = 14.0;
pub const KNOB_SMALL: f64 = 9.6;

/// How far from its centre a knob takes the pointer.
pub const KNOB_R: f64 = 21.0;
pub const BAL_R: f64 = 15.0;

/// The BAL knob is a push-push knob, as on an old car stereo: pushed in, it sits flush in its
/// well and can't be turned; held down, it sinks below flush; out, it stands up and turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum BalKnob {
    #[default]
    In,
    Held,
    Out,
}

/// The knob's angle for a volume: from -135° (silence) to 135° (150%).
pub(crate) fn vol_angle(v: f64) -> f64 {
    -135.0 + 270.0 * v.clamp(0.0, VOL_MAX) / VOL_MAX
}

/// The groups' colours (ADR 0014: a port's, its jack's ring here and its dot in ENGINE): MIDI,
/// MONITOR (what an output plays, to record it), PLAYBACK (a sink's inputs: speakers, headphones,
/// HDMI), CAPTURE (a source's outputs: a microphone), anything else's OUTPUT and INPUT, VIDEO.
/// (A frame's own colour is its block's kind: `kind_colour`.)
/// One lightness and one chroma (OKLCH .52 / .115), the hues spread round the circle (340, 290,
/// 195, 245, 140, 85°): none shouts over another, each is told apart. OUTPUT is an orange, as a
/// synth's painted sections (`#bb5a2a`, 2026-11-27, dark enough for its light lettering, 4:1; a warm brown `#7e5a42` before, chosen so rust
/// wouldn't read as ENGINE's error red: docs/design/apps/palette.py, B).
/// The eighth, OTHER (a port of a format Patchcord doesn't know, or of none), is NO CLASS's sand:
/// nothing is said of it.
pub const ACCENTS: [&str; 8] = ["#934c7e", "#695ca6", "#007c7d", "#206ea6", "#bb5a2a", "#427935", "#876200", "#cba553"];

/// A group's colour by its role (`graph::port_role`): its jacks' rings here, its ports in ENGINE.
pub fn role_colour(role: &str) -> &'static str {
    match role {
        "MIDI" => ACCENTS[0],
        "MONITOR" => ACCENTS[1],
        "PLAYBACK" => ACCENTS[2],
        "CAPTURE" => ACCENTS[3],
        "OUTPUT" => ACCENTS[4],
        "VIDEO" => ACCENTS[6],
        "OTHER" => ACCENTS[7],
        _ => ACCENTS[5],
    }
}

/// Which of `ACCENTS` a group has: its jacks' rings (what its ports are for).
pub fn accent_index(dev: &Device, gi: usize) -> usize {
    let g = &dev.groups[gi];
    match g.role {
        _ if g.ports.first().is_some_and(|p| p.media == Media::Midi) => 0,
        "MONITOR" => 1,
        "PLAYBACK" => 2,
        "CAPTURE" => 3,
        "VIDEO" => 6,
        "OTHER" => 7,
        _ if g.dir == Dir::Out => 4,
        _ => 5,
    }
}

/// The lettering on a coloured band.
const BAND_INK: &str = "#f3efe6";

/// A frame's printed rules (before its knobs, its MON, a section): from and to, as far below its
/// band (which ends at 36) as above its bottom (110), so they sit in the middle.
const RULE: (f64, f64) = (42.0, 104.0);

/// A frame's colour: its block's kind (`graph::block_kind`, ADR 0014), the same as the block's in
/// ENGINE. A kind with a main group of ports has that group's colour (a sink's PLAYBACK, a
/// source's CAPTURE…); DUPLEX and NO CLASS have their own (docs/design/apps/kinds.py, variant 4).
pub fn kind_colour(kind: &str) -> &'static str {
    match kind {
        "SINK" => "#007c7d",
        "SOURCE" => "#206ea6",
        "PLAYBACK STREAM" => "#bb5a2a",
        "RECORDING STREAM" => "#427935",
        "MIDI" => "#934c7e",
        "VIDEO" => "#876200",
        "DUPLEX" => "#73348d",
        _ => "#cba553",
    }
}

/// The lettering on a frame's band: light, but dark on NO CLASS's light sand.
pub fn band_ink(kind: &str) -> &'static str {
    if kind_colour(kind) == "#cba553" { "#1d1e20" } else { BAND_INK }
}

/// The width of a volume's knobs: VOLUME and BAL side by side for a stereo pair, else VOLUME.
fn knobs_w(stereo: bool) -> f64 {
    if stereo { 96.0 } else { 58.0 }
}

/// The width of a group's controls, its meter included.
/// A group's volume as this face lays it out: none on the rack's rear (its controls are on the
/// front, ADR 0041).
fn vol(dev: &Device, gi: usize) -> Option<&crate::graph::Mix> {
    if dev.rear { None } else { dev.groups[gi].mix.as_ref() }
}

fn mix_w(dev: &Device, gi: usize) -> f64 {
    // a BAL knob only for a stereo pair of jacks with a volume each (a stream may report two volumes
    // for one port, or one for two)
    let g = &dev.groups[gi];
    let knobs = match vol(dev, gi) {
        Some(_) => knobs_w(g.stereo),
        None => 0.0,
    };
    knobs + if metered(g) && host(dev, gi).is_none() { STRIP_METER } else { 0.0 }
}

/// A piece of a frame, as rows lay it out: a group (a section, its jacks and controls), or a
/// DENOISE's scope (`FX` set) or knobs (`FX_KNOBS` set) after its input's group. A frame goes
/// over to the next unit a piece at a time (docs/design/frame-break).
const FX: usize = 1 << 24;
const FX_KNOBS: usize = 1 << 25;
/// (and a WAVEMAKER's or an AMBIENCE's block, before its output's group: `GEN`)
const GEN: usize = 1 << 26;
/// (and an ON AIR's block, after its input's group: `AIR`; its NOTICE's switch, before its
/// output's: `NOTE`)
const AIR: usize = 1 << 27;
const NOTE: usize = 1 << 28;
/// (and a MIMIC's GROUP and PRESET (`MIM`) and its knobs (`MIM_KNOBS`), after its input's group)
const MIM: usize = 1 << 29;
const MIM_KNOBS: usize = 1 << 30;

/// A frame's pieces: each group, and a unit's blocks: a DENOISE's scope and knobs and a MIMIC's
/// GROUP and PRESET and knobs after its input, a WAVEMAKER's and an AMBIENCE's block before its
/// output, an ON AIR's block and its NOTICE's.
fn pieces(dev: &Device, gs: &[usize]) -> Vec<usize> {
    // (none on the rack's rear: its jacks only)
    if dev.rear {
        return gs.to_vec();
    }
    gs.iter()
        .flat_map(|&g| {
            let gr = &dev.groups[g];
            let before = if gr.wave || gr.ambience {
                Some(g | GEN)
            } else if gr.notice {
                Some(g | NOTE)
            } else {
                None
            };
            let after = if gr.denoise {
                vec![g | FX, g | FX_KNOBS]
            } else if gr.mimic {
                vec![g | MIM, g | MIM_KNOBS]
            } else if gr.onair {
                vec![g | AIR]
            } else {
                Vec::new()
            };
            before.into_iter().chain(std::iter::once(g)).chain(after)
        })
        .collect()
}

/// The group a piece is, or is a block of.
fn piece_group(p: usize) -> usize {
    p & !(FX | FX_KNOBS | GEN | AIR | NOTE | MIM | MIM_KNOBS)
}

fn piece_w(dev: &Device, p: usize, jd: &[JackDef], counts: &[usize]) -> f64 {
    if p & GEN != 0 {
        if dev.groups[piece_group(p)].ambience { AMB_W } else { GEN_W }
    } else if p & AIR != 0 {
        AIR_W
    } else if p & NOTE != 0 {
        NOTE_W + if jd.is_empty() && side_named(dev, piece_group(p)) { side_w(dev, piece_group(p)) } else { 0.0 }
    } else if p & FX != 0 {
        fx_w()
    } else if p & FX_KNOBS != 0 {
        FX_KNOBS_W
    } else if p & MIM != 0 {
        MIM_W
    } else if p & MIM_KNOBS != 0 {
        MIM_KNOBS_W
    } else {
        group_w(dev, p, jd, counts)
    }
}

/// The room after a piece: none inside a frame (between its sections, and before a DENOISE's
/// or a MIMIC's blocks), 10 after a frame.
fn piece_gap(dev: &Device, p: usize) -> f64 {
    let g = &dev.groups[piece_group(p)];
    if p & (FX | GEN | AIR | NOTE | MIM) != 0 || (!dev.rear && p & (FX_KNOBS | MIM_KNOBS) == 0 && (g.denoise || g.onair || g.mimic)) { 0.0 } else { gap_after(dev, piece_group(p)) }
}

/// Every audio frame has a meter of its own, inside it, at its right (MIDI none): a device
/// without frames (a card that is off) has none.
pub fn metered(g: &crate::graph::Group) -> bool {
    g.meter
}

/// Room for a group's own meter.
/// A line of a front frame's name in its field (`geo.names`).
const NAME_LINE: f64 = 12.0;

/// MUTE's width where it has its row to itself: the same on every frame (a mono knob's room).
const MUTE_W: f64 = 44.0;

const STRIP_METER: f64 = 22.0;

/// Where a meter's LEDs are: the left one's x, the bottom LED's y, one LED's size, the step up
/// and the step to the right column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leds {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub step: f64,
    pub col: f64,
    pub cols: usize,
}

impl Leds {
    /// A group's own meter, right of its knobs, in the unit `y` down: a column for each of its
    /// channels (one, centred, for mono), thin LEDs as MIXER's (4 wide, 2 between). Under a
    /// coloured band it is packed a little closer, so its top LED clears the band and the SIG on it.
    pub fn strip(x: f64, y: f64, cols: usize, band: bool) -> Leds {
        Leds { x: if cols == 1 { x + 5.0 } else { x + 2.0 }, y: 96.0 + y, w: 4.0, h: if band { 4.2 } else { 4.6 }, step: if band { 5.9 } else { 6.6 }, col: 6.0, cols }
    }

    /// The colour a LED lights in: green, amber near the top, red at it (as MIXER's).
    pub fn colour(i: usize) -> [u8; 3] {
        if i >= 9 {
            [0xff, 0x3b, 0x2f]
        } else if i >= 7 {
            [0xff, 0xb0, 0x2e]
        } else {
            [0x4c, 0xff, 0x6a]
        }
    }

    /// The meter as printed on the face, as MIXER's: a black slot, and in it the LEDs off, each
    /// a dark of the colour it lights in.
    fn dark(&self) -> String {
        let top = self.y - 9.0 * self.step;
        let mut s = format!(
            r##"<rect x="{}" y="{}" width="{}" height="{}" rx="3" fill="#0b0b0c"/>"##,
            self.x - 3.0,
            top - 3.0,
            (self.cols - 1) as f64 * self.col + self.w + 6.0,
            9.0 * self.step + self.h + 6.0
        );
        for c in 0..self.cols {
            for i in 0..10 {
                let dark = if i >= 9 { "#351612" } else if i >= 7 { "#2f2810" } else { "#1c2a1f" };
                let _ = write!(s, r#"<rect x="{}" y="{}" width="{}" height="{}" rx="1" fill="{dark}"/>"#, self.x + c as f64 * self.col, self.y - i as f64 * self.step, self.w, self.h);
            }
        }
        s
    }
}

struct Fin {
    base: &'static str,
    noise: f64,
    print: &'static str,
}

fn fin(f: Finish) -> Fin {
    match f {
        // ADR 0014 (docs/design/apps/paints.py, variant D): one paint a kind of device, light,
        // dark and in between, so none passes for another
        // (hardware in the top panel's own painted metal, 2026-11-23; navy since 2026-11-26, the
        // first version's paint, as it was: the light grey stood out of the rack)
        Finish::Aluminium => Fin { base: "#2b3950", noise: 0.8, print: "#dde5f0" },
        Finish::Black => Fin { base: "#232427", noise: 0.9, print: "#d5d7d9" },
        // (a dark olive since 2026-11-27: the olive stood out beside the navy and the black, and a
        // graphite green after it passed for the black)
        Finish::Olive => Fin { base: "#45512f", noise: 0.8, print: "#ebedd9" },
        // the units Patchcord makes, each a look of its own, its paint in it (`Panel`; ADR 0030,
        // 0038, 0040): WAVEMAKER instrument grey, AMBIENCE aluminium, DENOISE gunmetal, ON AIR
        // hammertone, MIMIC steel blue (a paint each first, ADR 0037: slate, dusk, petrol, maroon,
        // indigo)
        Finish::Wavemaker => Fin { base: "#b7b4aa", noise: 0.35, print: "#1d1e20" },
        Finish::Ambience => Fin { base: "#c3c6c9", noise: 0.25, print: "#1b1c1e" },
        Finish::Denoise => Fin { base: "#272c30", noise: 0.8, print: "#d5d7d9" },
        Finish::OnAir => Fin { base: "#4a5a50", noise: 1.0, print: "#efe6cf" },
        Finish::Mimic => Fin { base: "#435465", noise: 0.8, print: "#d5d7d9" },
    }
}

/// A look of its own, a unit's (ADR 0038, ADR 0030): how its frames are drawn, the print in them,
/// its rules; a red stripe, its grille, a bezel with its name standing on a plate, its screen.
pub struct Panel {
    frame: FrameLook,
    /// the rules in its frames
    rule: &'static str,
    /// a stripe at the name's height, each side of the name and over the grille (MIMIC's red)
    stripe: Option<&'static str>,
    grille: Grille,
    /// the face sunk in a rim of this colour, one piece with a plate along its top that the name
    /// stands on in raised letters (DENOISE's, docs/design/denoise, skin-3.png)
    bezel: Option<&'static str>,
    /// its screen's glass and lettering, where not the amber LCD (DENOISE's black glass, MIMIC's
    /// light one)
    lcd: Option<(&'static str, &'static str)>,
    /// how its screen is set in the face
    screen: ScreenFrame,
    /// the name on a badge standing out of the face: its colour, the name's
    badge: Option<(&'static str, &'static str)>,
    /// what the paint is like over its colour, and walnut cheeks at the face's ends
    texture: Texture,
    cheeks: bool,
    /// the face's top edge lit, its bottom edge in shadow
    edges: bool,
    inks: Inks,
}

/// How a look's screen is set in the face: in its black bezel (every face's), that bezel sunk in
/// the face, or in a cast ridge instead of it.
#[derive(Clone, Copy, PartialEq)]
enum ScreenFrame {
    Bezel,
    Sunk,
    Ridge,
    /// no screen: a plate of what the device is (a rack's rear, ADR 0041)
    Plate,
}

/// What a look's paint is like over its colour (docs/design/unit-skins).
#[derive(Clone, Copy, PartialEq)]
enum Texture {
    Plain,
    /// brushed aluminium: fine lines across
    Brushed,
    /// hammertone enamel: soft dimples
    Hammertone,
}

/// How a look's frames are drawn.
enum FrameLook {
    /// a light panel inside the frame, its band and outline (MIMIC's, docs/design/mimic, f.png)
    Light { face: &'static str, band: &'static str, edge: &'static str },
    /// the frame a raised plate, its band on it, the rest a well sunk in it (DENOISE's,
    /// docs/design/denoise, skin-2.png)
    Raised { plate: &'static str, well: &'static str },
    /// the frame a field sunk in the face, darker, the face's edge throwing a shadow in at its top
    /// and left, its bottom edge lit; its band (WAVEMAKER's, AMBIENCE's, docs/design/unit-skins)
    Sunk { field: &'static str, band: &'static str },
    /// the frame only printed, dashed, no band: a rack's rear (ADR 0041)
    Printed,
    /// the frame a cast ridge (`base`: its colour, the paint lighter), the face inside it as
    /// outside it; its band (ON AIR's, docs/design/unit-skins, ridge-ref-2.png); its screen in a
    /// ridge too
    Ridge { band: &'static str, base: &'static str },
}

/// A look's grille: long slots (MIMIC's), slots slanting at 45° (DENOISE's), round holes
/// (WAVEMAKER's), tall louvres (AMBIENCE's), chrome bars over a dark opening (ON AIR's), or the
/// honeycomb, its holes `r` round (docs/design/unit-skins, vents.png).
enum Grille {
    Slots,
    Diagonal,
    Holes,
    Louvres,
    Bars,
    Honeycomb(f64),
}

/// The inks of a frame's drawing: its print, its band's lettering, its knobs' pointers, a
/// switch's lit position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inks {
    pub print: &'static str,
    pub band: &'static str,
    pub pointer: &'static str,
    pub lit: &'static str,
}

/// What a look leaves as every face has it: no stripe, no bezel, the screen in its black bezel, the
/// name printed, the paint plain, no cheeks, its edges unmarked (the rest each look sets).
const LOOK: Panel = Panel {
    frame: FrameLook::Light { face: "#cdc7bd", band: "#243c4e", edge: "#c4c2be" },
    rule: "#2b2926",
    stripe: None,
    grille: Grille::Honeycomb(VENT_R),
    bezel: None,
    lcd: None,
    screen: ScreenFrame::Bezel,
    badge: None,
    texture: Texture::Plain,
    cheeks: false,
    edges: false,
    inks: Inks { print: "#2b2926", band: BAND_INK, pointer: AMBER, lit: AMBER },
};

const MIMIC_PANEL: Panel = Panel {
    frame: FrameLook::Light { face: "#cdc7bd", band: "#243c4e", edge: "#c4c2be" },
    rule: "#2b2926",
    stripe: Some("#c83234"),
    grille: Grille::Slots,
    // (a light screen, its lines dark, as its panel: 2026-12-02; the amber LCD first)
    lcd: Some(("#e6e2d8", "#2b2926")),
    // (lit: amber, darker, to be read on the light panel)
    inks: Inks { print: "#2b2926", band: BAND_INK, pointer: "#efe2ba", lit: "#b35f00" },
    ..LOOK
};

/// DENOISE's (ADR 0030, docs/design/denoise, skin-3.png, the style drawn by the maintainer):
/// gunmetal sunk in its rim, its frame raised, cyan where it shows the voice.
const DENOISE_PANEL: Panel = Panel {
    frame: FrameLook::Raised { plate: "#3c4248", well: "#23282c" },
    rule: "#3a4046",
    // (its slots slanting, 2026-12-02, docs/design/denoise, skin-4.png; a honeycomb of bigger holes
    // first)
    grille: Grille::Diagonal,
    bezel: Some("#3a4046"),
    lcd: Some(("#111416", "#e8ebed")),
    inks: Inks { print: "#e1e3e5", band: "#e1e3e5", pointer: CYAN, lit: AMBER },
    ..LOOK
};

/// WAVEMAKER's: a 1960s lab signal generator (docs/design/unit-skins, the second row):
/// instrument grey, its frame a field sunk in it under a black band, its name on a black badge, a
/// green phosphor screen sunk in the face, white pointers.
const WAVEMAKER_PANEL: Panel = Panel {
    frame: FrameLook::Sunk { field: "#9b988e", band: "#1f2022" },
    rule: "#1f2022",
    grille: Grille::Holes,
    lcd: Some(("#0a1a10", "#7dff9a")),
    screen: ScreenFrame::Sunk,
    badge: Some(("#1f2022", "#ecebe6")),
    edges: true,
    inks: Inks { print: "#1d1e20", band: "#ecebe6", pointer: "#f4f4f2", lit: "#a85400" },
    ..LOOK
};

/// AMBIENCE's: a 1970s hi-fi receiver: brushed aluminium between walnut cheeks, its frame black
/// glass set in the metal, a tuner dial's blue-lit screen, silver pointers.
const AMBIENCE_PANEL: Panel = Panel {
    frame: FrameLook::Sunk { field: "#2a2d31", band: "#24262a" },
    rule: "#24262a",
    grille: Grille::Louvres,
    lcd: Some(("#0b1d2e", "#9fdcff")),
    screen: ScreenFrame::Sunk,
    texture: Texture::Brushed,
    cheeks: true,
    edges: true,
    inks: Inks { print: "#dfe3e7", band: "#e9ecef", pointer: "#e9ecef", lit: AMBER },
    ..LOOK
};

/// ON AIR's: a 1950s broadcast studio: hammertone green-grey, its frames and screen in cast
/// ridges, black bands, its name on a cream enamel badge, a nixie-orange screen, cream pointers.
const ONAIR_PANEL: Panel = Panel {
    frame: FrameLook::Ridge { band: "#141516", base: "#808b84" },
    rule: "#141516",
    grille: Grille::Bars,
    lcd: Some(("#0d0907", "#ff8a3a")),
    screen: ScreenFrame::Ridge,
    badge: Some(("#e9dfc4", "#2a2420")),
    texture: Texture::Hammertone,
    edges: true,
    inks: Inks { print: "#efe6cf", band: "#efe6cf", pointer: "#efe6cf", lit: AMBER },
    ..LOOK
};

/// A rack's rear (ADR 0041, docs/design/rear-panel, rear-b.png), whatever the device's front: plain
/// metal, the frames only printed (dashed, their names), no screen but a plate of what it is.
const REAR_PANEL: Panel = Panel {
    frame: FrameLook::Printed,
    rule: REAR_PRINT,
    lcd: None,
    screen: ScreenFrame::Plate,
    edges: true,
    inks: Inks { print: REAR_PRINT, band: REAR_PRINT, pointer: AMBER, lit: AMBER },
    ..LOOK
};

/// A rear's metal and what is printed on it.
const REAR_METAL: &str = "#34373b";
const REAR_PRINT: &str = "#aeb2b7";

/// The device as its rear has it (ADR 0041): its frames without what is on the front (no volume,
/// no meter, no unit's block), so only their jacks are laid out, packed from the left.
pub fn rear_of(dev: &Device) -> Device {
    let mut d = dev.clone();
    // (its volumes and what its units are kept but not laid out, `vol`, `pieces`: a frame is
    // named, by its port, and its MONITOR goes in its frame, as on the front)
    d.rear = true;
    for g in &mut d.groups {
        g.meter = false;
    }
    d.card = None;
    d
}

/// Which of a device's sides is shown (ADR 0041): on the desk the whole of it; in the rack its
/// front (its controls, no jacks) or its rear (its jacks, no controls).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Side {
    #[default]
    Whole,
    Front,
    Rear,
}

impl Side {
    /// What of a device this side lays out: the device (its rear without the front's controls),
    /// its jacks and their cords' counts (none on the front).
    pub fn of<'a>(self, dev: &'a Device, jd: &'a [JackDef], counts: &'a [usize]) -> (Cow<'a, Device>, &'a [JackDef], &'a [usize]) {
        match self {
            Side::Whole => (Cow::Borrowed(dev), jd, counts),
            Side::Front => (Cow::Borrowed(dev), &[], &[]),
            Side::Rear => (Cow::Owned(rear_of(dev)), jd, counts),
        }
    }

    /// How many units the device takes in a rack `rack_w` wide. A side in the rack as many as the
    /// other: a device is where it is, seen from the front or from behind.
    pub fn units(self, dev: &Device, jd: &[JackDef], counts: &[usize], rack_w: f64) -> usize {
        match self {
            Side::Whole => rack_units(dev, jd, counts, rack_w),
            _ => rack_units(dev, &[], &[], rack_w).max(rack_units(&rear_of(dev), jd, counts, rack_w)),
        }
    }

    /// The narrowest a rack can be for the device (`rack_min_w`): for either side in the rack.
    pub fn min_w(self, dev: &Device, jd: &[JackDef], counts: &[usize]) -> f64 {
        match self {
            Side::Whole => rack_min_w(dev, jd, counts),
            _ => rack_min_w(dev, &[], &[]).max(rack_min_w(&rear_of(dev), jd, counts)),
        }
    }

    /// The width the device needs (`natural_w`): for either side in the rack.
    pub fn natural_w(self, dev: &Device, jd: &[JackDef], counts: &[usize], rack: bool) -> f64 {
        match self {
            Side::Whole => natural_w(dev, jd, counts, rack),
            _ => natural_w(dev, &[], &[], rack).max(natural_w(&rear_of(dev), jd, counts, rack)),
        }
    }
}

/// Where things are on a side of a device (ADR 0041). The front: as the whole, without its jacks
/// or SPLIT (HIDE still away while it has cords, on the rear). The rear: its jacks and SPLIT, no
/// keys under its screen.
pub fn geometry(dev: &Device, jd: &[JackDef], counts: &[usize], rack_w: Option<f64>, accents: bool, side: Side) -> Geometry {
    let cords = counts.iter().any(|c| *c > 0);
    // (in the rack as many units as the other side, its own at the top)
    let units = rack_w.filter(|_| side != Side::Whole).map(|w| side.units(dev, jd, counts, w.max(side.min_w(dev, jd, counts))));
    let (dev, jd, counts) = side.of(dev, jd, counts);
    let mut geo = layout(&dev, jd, counts, rack_w, accents, cords);
    if let Some(u) = units {
        // (the units it has beyond its own: vents across them, as wherever a face has nothing,
        // under its name and screen too; the rear's are left plain below)
        let own = ((geo.h + RACK_GAP) / RACK_U).round() as usize;
        let ear = EAR + PAD;
        for k in own..u {
            geo.vents.push([ear, geo.w - ear, k as f64 * RACK_U - LIFT]);
        }
        geo.h = geo.h.max(RACK_U * u as f64 - RACK_GAP);
    }
    if side == Side::Rear {
        // plain metal: no keys under a screen, no vents; SPLIT on its band (it is where the jacks
        // are)
        geo.hide = [geo.hide[0], geo.hide[1], 0.0, 0.0];
        (geo.profile, geo.port, geo.remove, geo.hotkey) = (None, None, None, None);
        (geo.vents, geo.grille) = (Vec::new(), None);
    }
    geo
}

/// DENOISE's cyan: its knobs' pointers, its scope.
pub const CYAN: &str = "#6cc8dc";

impl Panel {
    /// Its ridges' colour (`FrameLook::Ridge`).
    fn ridge_base(&self) -> &'static str {
        match self.frame {
            FrameLook::Ridge { base, .. } => base,
            _ => "#808080",
        }
    }
}

fn panel_of(f: Finish) -> Option<&'static Panel> {
    match f {
        Finish::Mimic => Some(&MIMIC_PANEL),
        Finish::Denoise => Some(&DENOISE_PANEL),
        Finish::Wavemaker => Some(&WAVEMAKER_PANEL),
        Finish::Ambience => Some(&AMBIENCE_PANEL),
        Finish::OnAir => Some(&ONAIR_PANEL),
        _ => None,
    }
}

/// The lettering on a device's screen: the amber LCD's, or its look's (`Panel::lcd`).
pub fn lcd_ink(f: Finish) -> &'static str {
    screen_of(f).map_or(LCD_INK, |l| l.1)
}

/// A look's screen, its glass and lettering (`Panel::lcd`), where not the amber LCD: a MIMIC's
/// PRESET window too.
pub fn screen_of(f: Finish) -> Option<(&'static str, &'static str)> {
    panel_of(f).and_then(|p| p.lcd)
}

/// What a frame of `kind` on a face of the paint `f` is drawn in: its panel's inks where it has
/// one, else the paint's print, the band's lettering where frames are coloured (`accents`), the
/// pointers amber.
pub fn inks(f: Finish, kind: &str, accents: bool) -> Inks {
    if let Some(p) = panel_of(f) {
        return p.inks;
    }
    let print = fin(f).print;
    Inks { print, band: if accents { band_ink(kind) } else { print }, pointer: AMBER, lit: AMBER }
}

/// A device's paint as MIXER's module wears it: what goes under its drawing (`raster`), and the
/// colour printed on it.
pub fn paint(f: Finish, w: f64, h: f64, r: f64) -> (Skin, &'static str) {
    let f = fin(f);
    (Skin { w, h, r, base: hex(f.base), noise: f.noise as f32 }, f.print)
}

/// A vent's hole: its hexagon's radius.
const VENT_R: f64 = 5.2;

/// A panel's grille's slot: its width and height (`honeycomb`).
const SLOT: (f64, f64) = (9.0, 4.5);

/// A panel's red stripe: its middle's height, the name's capitals' middle (`TITLE_Y`), and where
/// it starts from the face's left edge.
const STRIPE_Y: f64 = TITLE_Y - 5.0;
const STRIPE_IN: f64 = 3.0;

/// A bezel's plate: how far its cut slants (over its height), the plate's bottom.
const BEZEL_SLANT: f64 = 24.0;
const PLATE_Y: f64 = 27.5;

/// A face (`w` × `h`, its corners `r` round) sunk in a rim of `rim`'s colour, one piece with a
/// plate along its top to `end`, its right cut slanting down into the face (docs/design/denoise,
/// skin-3.png): the plate's shadow on the face, the face's edge, the plate's lit edge. Also where
/// its cut ends at the plate's bottom.
fn bezel_pic(w: f64, h: f64, r: f64, end: f64, rim: &str) -> (String, f64) {
    const IN: f64 = 3.5;
    let (slant, c, rr) = (BEZEL_SLANT, 5.0, (r - IN).max(1.5));
    let low = end - slant;
    let n = slant.hypot(PLATE_Y - IN);
    let (ux, uy) = (-slant / n, (PLATE_Y - IN) / n);
    // the cut, and the plate's bottom to the left edge
    let edge = format!("M{:.2},{:.2} L{:.2},{:.2} Q{low:.2},{PLATE_Y} {:.2},{PLATE_Y} H{IN}", end + c * ux, IN + c * uy, low - c * ux, PLATE_Y - c * uy, low - c);
    // the sunk face's edge: down from under the plate, round, along the top to the cut
    let well = format!(
        "M{IN},{PLATE_Y} V{:.2} a{rr},{rr} 0 0 0 {rr},{rr} H{:.2} a{rr},{rr} 0 0 0 {rr},-{rr} V{:.2} a{rr},{rr} 0 0 0 -{rr},-{rr} H{:.2} Q{end:.2},{IN} {}",
        h - IN - rr,
        w - IN - rr,
        IN + rr,
        end + c,
        &edge[1..]
    );
    let s = format!(
        r##"<path d="M{r},0 H{} a{r},{r} 0 0 1 {r},{r} V{} a{r},{r} 0 0 1 -{r},{r} H{r} a{r},{r} 0 0 1 -{r},-{r} V{r} a{r},{r} 0 0 1 {r},-{r} Z {well}Z" fill="{rim}" fill-rule="evenodd"/><path d="{edge}" fill="none" stroke="#000" stroke-opacity=".35" stroke-width="2.4" transform="translate(.4,1.4)"/><path d="{well}Z" fill="none" stroke="#0d0f11"/><path d="{edge}" fill="none" stroke="#fff" stroke-opacity=".14" stroke-width=".8" transform="translate(0,-.9)"/>"##,
        w - r,
        h - r
    );
    (s, low)
}

/// A name in raised letters on a bezel's plate, from `x` (as far as `max_x`), wide (an extended
/// face drawn from Noto Sans), in the plate's middle up and down: their shadow, their side, their
/// lit edges, their faces near flat (docs/design/denoise, skin-3.png).
fn raised_title(name: &str, x: f64, max_x: f64) -> String {
    const SIZE: f64 = 16.0;
    const WIDE: f64 = 1.3;
    const SPACING: f64 = 1.4;
    // (fitted as the plain title is, at its size: so much narrower)
    let t = esc(&fit_title(name, (max_x - x) / WIDE * TITLE / SIZE - SPACING * name.chars().count() as f64));
    let y = PLATE_Y / 2.0 + (SIZE * 0.714 - 1.2) / 2.0;
    let text = |dx: f64, dy: f64, fill: &str, op: f64| {
        format!(r#"<text transform="translate({:.2},{:.2}) scale({WIDE},1)" font-size="{SIZE}" font-weight="bold" letter-spacing="{SPACING}" fill="{fill}" opacity="{op}">{t}</text>"#, x + dx, y + dy)
    };
    format!(
        r##"<defs><linearGradient id="gName" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f3f4f5"/><stop offset="1" stop-color="#d3d7db"/></linearGradient></defs>{}{}{}{}"##,
        text(0.8, 1.1, "#000", 0.3),
        text(0.35, 0.45, "#62676d", 1.0),
        text(-0.25, -0.3, "#fff", 0.6),
        text(0.0, 0.0, "url(#gName)", 1.0)
    )
}

/// The free spans worth vents: wide ones, and a narrow one (a frame's end to the face's) that
/// runs on into a wide one in the unit over or under it, so the field goes on there; a narrow
/// one alone stays plain metal. `pitch`: a unit's.
fn keep_vents(vents: &mut Vec<[f64; 3]>, pitch: f64) {
    let wide: Vec<[f64; 3]> = vents.iter().filter(|v| v[1] - v[0] > 50.0).copied().collect();
    vents.retain(|v| v[1] - v[0] > 50.0 || wide.iter().any(|w| ((w[2] - v[2]).abs() - pitch).abs() < 1.0 && v[1].min(w[1]) - v[0].max(w[0]) > 2.0 * VENT_R));
}

/// A face's vents as a fine honeycomb (docs/design/vents, variant 1): small hexagons on the face's
/// own grid, not each unit's, so where the free space runs on from one unit into the next the
/// holes run on with it and a multi-unit device reads as one. In each unit the field is as high
/// as the frames, its first and last rows touching their top and bottom; between two units' fields
/// two rows more. Only whole holes: a hole an edge would cut is left out. `pitch`: a unit's.
/// `slots`: a panel's grille (docs/design/mimic, f.png): long slots in rows and columns, under the
/// band's height (a stripe goes over them). Slanting slots: `diagonal`.
fn honeycomb(geo: &Geometry, pitch: f64, grille: &Grille) -> String {
    let (slots, r) = match *grille {
        Grille::Honeycomb(r) => (false, r),
        _ => (matches!(grille, Grille::Slots), VENT_R),
    };
    #[allow(non_snake_case)]
    let R = r;
    // a frame's top and bottom in its unit's own numbers (slots under the band's bottom in the
    // first unit, where the stripe goes over them), and how many rows apart they are
    const TOP: f64 = 18.0;
    const BOTTOM: f64 = 110.0;
    const ROWS: usize = 8;
    const BETWEEN: usize = 3;
    let spans: Vec<[f64; 3]> = geo.grille.map(|(a, b)| [a, b, -LIFT]).into_iter().chain(geo.vents.iter().copied()).collect();
    if spans.is_empty() {
        return String::new();
    }
    let first = spans.iter().map(|v| v[2]).fold(f64::MAX, f64::min);
    let top = if slots { 36.0 } else { TOP };
    let top_of = |oy: f64| if oy == first { top } else { TOP };
    // each span as high as a frame, and where two spans one above the other overlap, the room
    // between them too
    let mut rects: Vec<[f64; 4]> = spans.iter().map(|v| [v[0], v[2] + top_of(v[2]), v[1], v[2] + BOTTOM]).collect();
    for v in &spans {
        for w in spans.iter().filter(|w| (w[2] - v[2] - pitch).abs() < 1.0) {
            let (x0, x1) = (v[0].max(w[0]), v[1].min(w[1]));
            if x1 - x0 > 2.0 * R {
                rects.push([x0, v[2] + BOTTOM - 1.0, x1, w[2] + TOP + 1.0]);
            }
        }
    }
    match grille {
        Grille::Diagonal => return diagonal(&rects),
        Grille::Holes => return holes(&rects),
        Grille::Louvres => return louvres(&rects),
        Grille::Bars => return bars(&rects),
        _ => {}
    }
    // the rows, from the first unit's down to the last's
    let units = spans.iter().map(|v| ((v[2] - first) / pitch).round() as usize).max().unwrap_or(0) + 1;
    let step = (BOTTOM - top - 2.0 * R) / ROWS as f64;
    let gap = (pitch - (BOTTOM - top) + 2.0 * R) / BETWEEN as f64;
    let mut rows = Vec::new();
    // (slots: one step all the way down, a twelfth of a unit, so every unit has its rows where
    // the others have theirs: ten in a frame's height, as far from its top as from its bottom; the
    // units' fields one grille, the rows between them the same step)
    let (half_w, half_h) = if slots { (SLOT.0 / 2.0, SLOT.1 / 2.0) } else { (R, R) };
    if slots {
        let step = pitch / 12.0;
        let margin = (BOTTOM - TOP - SLOT.1 - 9.0 * step) / 2.0;
        let end = first + (units - 1) as f64 * pitch + BOTTOM;
        rows.extend((0..).map(|j| first + TOP + half_h + margin + j as f64 * step).take_while(|y| *y + half_h <= end + 0.01));
    }
    for u in (0..units).filter(|_| !slots) {
        let y = first + u as f64 * pitch + top + R;
        rows.extend((0..=ROWS).map(|j| y + j as f64 * step));
        if u + 1 < units {
            let last = y + ROWS as f64 * step;
            rows.extend((1..BETWEEN).map(|j| last + j as f64 * gap));
        }
    }
    let on = |x: f64, y: f64| in_field(&rects, x, y);
    // (a name run on over the first unit: no hole under it, nor within a frame's gap of it)
    let under_title = |x: f64, y: f64| geo.title.is_some_and(|[tx, ty, tw, th]| x + R > tx - 10.0 && x - R < tx + tw + 10.0 && y + R > ty - 6.0 && y - R < ty + th + 6.0);
    let dx = if slots { SLOT.0 + 3.0 } else { R * 3f64.sqrt() + 2.4 };
    let (x_min, x_max) = rects.iter().fold((f64::MAX, f64::MIN), |(a, b), r| (a.min(r[0]), b.max(r[2])));
    // the hexagon's corners round its middle (a point up)
    let corners: Vec<(f64, f64)> = (0..6).map(|k| (30.0 + 60.0 * k as f64).to_radians()).map(|a| (R * a.cos(), R * a.sin())).collect();
    let mut d = String::new();
    for (j, &y) in rows.iter().enumerate() {
        let off = if j % 2 != 0 && !slots { dx / 2.0 } else { 0.0 };
        let mut i = ((x_min - off) / dx).floor() as i64;
        while i as f64 * dx + off <= x_max {
            let x = i as f64 * dx + off;
            let fits = on(x, y) && [(-half_w, -half_h), (half_w, -half_h), (-half_w, half_h), (half_w, half_h)].iter().all(|(a, b)| on(x + a, y + b)) && !under_title(x, y);
            if fits && slots {
                let ((sw, sh), r) = (SLOT, SLOT.1 / 3.0);
                let _ = write!(d, "M{:.1},{:.1} h{:.1} q{r:.1},0 {r:.1},{r:.1} v{:.1} q0,{r:.1} -{r:.1},{r:.1} h-{:.1} q-{r:.1},0 -{r:.1},-{r:.1} v-{:.1} q0,-{r:.1} {r:.1},-{r:.1}Z", x - sw / 2.0 + r, y - sh / 2.0, sw - 2.0 * r, sh - 2.0 * r, sw - 2.0 * r, sh - 2.0 * r);
            } else if fits {
                for (k, (a, b)) in corners.iter().enumerate() {
                    let _ = write!(d, "{}{:.1},{:.1}", if k == 0 { "M" } else { "L" }, x + a, y + b);
                }
                d.push('Z');
            }
            i += 1;
        }
    }
    // each hole's light edge (the light from the top left catches its far rim), then the holes
    // over it so only the rim shows
    format!(r##"<path d="{d}" fill="none" stroke="rgba(255,255,255,.12)" transform="translate(.4,.9)"/><path d="{d}" fill="#0b0c0d"/>"##)
}

/// A grille of slots slanting up to the right at 45° over a field made of `rects` (x0, y0, x1, y1),
/// one beside or under another (docs/design/denoise, skin-4.png, vents-2u.png): each slot a line
/// x + y = c on the face's own grid, cut where it leaves the field, so a slot going out of a
/// unit's field at its bottom goes on in the next one's; its ends round, a little in from the
/// field's edge; a piece too short for a slot a round hole. Lit at its far rim, as the honeycomb.
fn diagonal(rects: &[[f64; 4]]) -> String {
    const W: f64 = 4.6;
    const STEP: f64 = 14.0;
    const IN: f64 = 3.0;
    let lo = rects.iter().map(|r| r[0] + r[1]).fold(f64::MAX, f64::min);
    let hi = rects.iter().map(|r| r[2] + r[3]).fold(f64::MIN, f64::max);
    let (mut d, mut dots) = (String::new(), String::new());
    let end = W / 2.0 + IN;
    let mut c = (lo / STEP).ceil() * STEP;
    while c <= hi {
        // where the line is in each rect (by x), joined where they touch
        for (a, b) in joined(rects.iter().map(|&[x0, y0, x1, y1]| (x0.max(c - y1), x1.min(c - y0))).filter(|(a, b)| a < b).collect()) {
            let (a2, b2) = (a + end, b - end);
            if b2 > a2 {
                let _ = write!(d, "M{a2:.2},{:.2} L{b2:.2},{:.2}", c - a2, c - b2);
            } else if b - a > W * 0.9 {
                let m = (a + b) / 2.0;
                let _ = write!(dots, r#"<circle cx="{m:.2}" cy="{:.2}" r="{:.2}"/>"#, c - m, W * 0.4);
            }
        }
        c += STEP;
    }
    format!(
        r##"<g transform="translate(.4,.9)" opacity=".12"><path d="{d}" fill="none" stroke="#fff" stroke-width="{W}" stroke-linecap="round"/><g fill="#fff">{dots}</g></g><path d="{d}" fill="none" stroke="#08090a" stroke-width="{W}" stroke-linecap="round"/><g fill="#08090a">{dots}</g>"##
    )
}

/// Whether (x, y) is in a field made of `rects` (x0, y0, x1, y1).
fn in_field(rects: &[[f64; 4]], x: f64, y: f64) -> bool {
    rects.iter().any(|r| r[0] <= x && x <= r[2] && r[1] - 0.01 <= y && y <= r[3] + 0.01)
}

/// A field's bounds (x0, y0, x1, y1), round its `rects`.
fn bounds(rects: &[[f64; 4]]) -> [f64; 4] {
    rects.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, r| [b[0].min(r[0]), b[1].min(r[1]), b[2].max(r[2]), b[3].max(r[3])])
}

/// Spans along a line (from, to), those that touch or overlap joined into one, in order.
fn joined(mut spans: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    for (a, b) in spans {
        match out.last_mut() {
            Some(m) if a <= m.1 + 0.01 => m.1 = m.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

/// Round holes in rows and columns over a field made of `rects` (a lab instrument's perforation,
/// WAVEMAKER's), on the face's own grid so a field going on into the next unit goes on with it;
/// whole holes only, each lit at its far rim.
fn holes(rects: &[[f64; 4]]) -> String {
    const R: f64 = 2.6;
    const STEP: f64 = 7.4;
    let [x0, y0, x1, y1] = bounds(rects);
    let mut d = String::new();
    let mut y = (y0 / STEP).ceil() * STEP;
    while y <= y1 {
        let mut x = (x0 / STEP).ceil() * STEP;
        while x <= x1 {
            if [(-R, -R), (R, -R), (-R, R), (R, R)].iter().all(|(a, b)| in_field(rects, x + a, y + b)) {
                let _ = write!(d, "M{:.1},{y:.1} a{R},{R} 0 1 0 {},0 a{R},{R} 0 1 0 -{},0", x - R, 2.0 * R, 2.0 * R);
            }
            x += STEP;
        }
        y += STEP;
    }
    format!(r##"<path d="{d}" fill="#fff" fill-opacity=".18" transform="translate(.3,.7)"/><path d="{d}" fill="#0b0c0d"/>"##)
}

/// Tall narrow slots side by side over a field made of `rects` (a hi-fi receiver's louvres,
/// AMBIENCE's), each one slot from the field's top to its bottom, on through the next unit's where
/// the field goes on; their ends round, a little in from its edge.
fn louvres(rects: &[[f64; 4]]) -> String {
    const W: f64 = 3.2;
    const STEP: f64 = 7.0;
    const IN: f64 = 3.0;
    let end = IN + W / 2.0;
    let [x0, _, x1, _] = bounds(rects);
    let mut d = String::new();
    let mut x = (x0 / STEP).ceil() * STEP;
    while x <= x1 {
        for (a, b) in joined(rects.iter().filter(|r| r[0] + end <= x && x <= r[2] - end).map(|r| (r[1], r[3])).collect()).into_iter().filter(|(a, b)| b - a > 2.0 * end) {
            let _ = write!(d, "M{x:.1},{:.1} V{:.1}", a + end, b - end);
        }
        x += STEP;
    }
    format!(
        r##"<path d="{d}" stroke="#fff" stroke-opacity=".16" stroke-width="{W}" stroke-linecap="round" transform="translate(.4,.8)"/><path d="{d}" stroke="#0b0c0d" stroke-width="{W}" stroke-linecap="round"/>"##
    )
}

/// A dark opening the shape of a field made of `rects`, its corners round, behind chrome bars
/// across it (an old radio's speaker grille, ON AIR's): one opening through the units it goes on
/// through.
fn bars(rects: &[[f64; 4]]) -> String {
    let clip: String = rects.iter().map(|r| format!(r#"<rect x="{}" y="{}" width="{}" height="{}" rx="5"/>"#, r[0], r[1], r[2] - r[0], r[3] - r[1])).collect();
    let [x0, y0, x1, y1] = bounds(rects);
    let mut b = String::new();
    let mut y = y0 + 5.0;
    while y < y1 - 3.0 {
        let _ = write!(b, r##"<rect x="{x0}" y="{y:.1}" width="{}" height="3.4" fill="url(#gBar)"/><path d="M{x0},{:.1} H{x1}" stroke="#000" stroke-opacity=".6" stroke-width=".9"/>"##, x1 - x0, y + 4.2);
        y += 7.0;
    }
    format!(
        r##"<defs><linearGradient id="gBar" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f4f5f6"/><stop offset=".45" stop-color="#a7abaf"/><stop offset=".6" stop-color="#6e7276"/><stop offset="1" stop-color="#cfd2d5"/></linearGradient><clipPath id="grille">{clip}</clipPath></defs><g clip-path="url(#grille)"><rect x="{x0}" y="{y0}" width="{}" height="{}" fill="#0a0b0c"/>{b}</g>"##,
        x1 - x0,
        y1 - y0
    )
}

/// How many jacks a mult shows for `count` cords: one each, and a free one.
pub fn slots(count: usize) -> usize {
    count + 1
}

/// Whether a frame is named (docs/design/naming, N1): only where its device can have more than
/// one. A unit Patchcord makes of one frame (WAVEMAKER, DENOISE, MIMIC) has none: its plate says
/// what it is. (AMBIENCE's NATURE stays: it is its switch's heading.)
fn named(dev: &Device, gi: usize) -> bool {
    let node = dev.groups[gi].node;
    !dev.groups.iter().any(|g| g.node == node && (g.wave || g.denoise || g.mimic))
}

/// On the rack's front, whether a frame's name has a field of its own at its left (docs/design/
/// naming, front-4): a named frame's first section; not AMBIENCE's NATURE (its switch's heading).
fn side_named(dev: &Device, gi: usize) -> bool {
    sections(dev, gi).first() == Some(&gi) && !dev.groups[gi].ambience && !frame_name(dev, gi).is_empty()
}

/// The words of a frame's name, a line each in its field (its ` · ` dropped: INPUT · MASTER is
/// INPUT, MASTER).
fn name_words(dev: &Device, gi: usize) -> Vec<String> {
    frame_name(dev, gi).split_whitespace().filter(|w| *w != "·").map(str::to_owned).collect()
}

/// A front frame's name field's width: its longest word and room round it.
fn side_w(dev: &Device, gi: usize) -> f64 {
    (name_words(dev, gi).iter().map(|w| label_w(w)).fold(0.0, f64::max) + 18.0).ceil()
}

/// A frame's name as its face prints it: none where it isn't named (`named`).
fn frame_name(dev: &Device, gi: usize) -> String {
    if named(dev, gi) { name(dev, gi) } else { String::new() }
}

fn label_w(t: &str) -> f64 {
    SECTION.width(t)
}

/// Rows of a split stereo group: L above R, each mult running to the right.
const ROWS: [f64; 2] = [50.0, 84.0];
/// With the coloured bands the rows sit lower, so the L jack clears the band.
const ROWS_BAND: [f64; 2] = [54.0, 88.0];
/// In a split stereo group, the first jack of each row: right of its tag (IN L, OUT R).
const ROW_X: f64 = 62.0;

/// A frame's name (ADR 0020). A card's: the port in use as a word (SPEAKERS, HEADPHONES, HDMI),
/// when no other frame of the device has that word; else PipeWire's short name for its node
/// (`node.nick`: HDMI 1, DIGITAL MICROPHONE), when no other node of the device shares it (a
/// desktop card's sink and source both say ALC287 ANALOG: the codec's) and it isn't the device's
/// own name; else the word, or what it is (SOUND OUT, SOUND IN). A program's or the system's:
/// what its node is called, or which way its sound goes. Two frames of a device still of one
/// name: the second is numbered (HDMI 2).
pub fn name(dev: &Device, gi: usize) -> String {
    // a surround node's part (ADR 0025): its node's name (its MASTER's) and the part
    if let Some(part) = &dev.groups[gi].part {
        let g = &dev.groups[gi];
        let master = dev.groups.iter().position(|o| o.node == g.node && o.part.as_deref() == Some(crate::graph::MASTER)).unwrap_or(gi);
        return format!("{} · {part}", base_name(dev, master));
    }
    let n = base_name(dev, gi);
    let counted = |i: usize| matches!(dev.groups[i].role, "PLAYBACK" | "CAPTURE");
    if !counted(gi) {
        return n;
    }
    let before = (0..gi).filter(|&i| counted(i) && base_name(dev, i) == n).count();
    if before > 0 { format!("{n} {}", before + 1) } else { n }
}

/// The port in use as a word; with none in use (HDMI with nothing plugged in), the word all its
/// ports share.
fn port_word_of(g: &crate::graph::Group) -> Option<&'static str> {
    let active = g.mix.as_ref().and_then(|m| m.route).and_then(|r| g.ports_to.iter().find(|p| p.index == r.index));
    let words: Vec<&str> = g.ports_to.iter().filter_map(|p| port_word(&p.name, g.dir == Dir::Out)).collect();
    active.and_then(|p| port_word(&p.name, g.dir == Dir::Out)).or(words.first().copied().filter(|w| words.iter().all(|x| x == w)))
}

/// A frame's name before two of a name are numbered (`name`).
fn base_name(dev: &Device, gi: usize) -> String {
    let g = &dev.groups[gi];
    // the other nodes' frames of this device
    let others = || dev.groups.iter().enumerate().filter(move |(i, o)| *i != gi && o.node != g.node).map(|(_, o)| o);
    let word = port_word_of(g);
    if let Some(w) = word
        && others().all(|o| port_word_of(o) != Some(w))
    {
        return w.to_owned();
    }
    // a name of its own: what its program named its node, a MIDI client's
    if g.label != g.role {
        return g.label.clone();
    }
    // hardware's: what PipeWire calls its node, when that tells it apart
    if dev.finish == Finish::Aluminium
        && matches!(g.role, "PLAYBACK" | "CAPTURE")
        && let Some(nick) = g.nick.as_deref().map(str::trim).filter(|n| !n.is_empty())
        && !nick.eq_ignore_ascii_case(dev.name.trim())
        && others().all(|o| !o.nick.as_deref().is_some_and(|x| x.trim().eq_ignore_ascii_case(nick)))
    {
        return nick.to_uppercase();
    }
    if let Some(w) = word {
        return w.to_owned();
    }
    let card = dev.card.is_some();
    // no port to go by (a Bluetooth headset's microphone in its hi-fi profile): what it is
    let headset = dev.model.contains("HEADSET") || dev.model.contains("HEADPHONE");
    match g.role {
        "PLAYBACK" if headset => "HEADPHONES",
        "CAPTURE" if headset => "MIC",
        "PLAYBACK" if card => "SOUND OUT",
        "PLAYBACK" => "INPUT",
        "CAPTURE" if card => "SOUND IN",
        "CAPTURE" => "OUTPUT",
        "MONITOR" => "MONITOR",
        _ => g.label.as_str(),
    }
    .to_owned()
}

/// A short word for a card's port, from PipeWire's name for it (the same in every language;
/// its description is translated): `analog-output-speaker` is SPEAKERS.
fn port_word(name: &str, input: bool) -> Option<&'static str> {
    let n = name.to_lowercase();
    let has = |s: &str| n.contains(s);
    Some(if input {
        if has("internal") {
            "BUILT-IN MIC"
        } else if has("line") {
            "LINE IN"
        } else if has("mic") || has("headset") || has("hands") {
            "MIC"
        } else {
            return None;
        }
    } else if has("speaker") {
        "SPEAKERS"
    } else if has("headphone") || has("headset") || has("hands") {
        "HEADPHONES"
    } else if has("hdmi") {
        "HDMI"
    } else if has("spdif") || has("iec958") {
        "S/PDIF"
    } else if has("line") {
        "LINE OUT"
    } else {
        return None;
    })
}

/// A MONITOR's host: the output whose copy it carries (on the same node). Its MONITOR jack sits
/// in that output's frame, after a thin rule, instead of a frame of its own.
pub fn host(dev: &Device, gi: usize) -> Option<usize> {
    let g = &dev.groups[gi];
    if g.role != "MONITOR" {
        return None;
    }
    // (a surround node's: its part's, ADR 0025)
    dev.groups.iter().position(|o| o.dir == Dir::In && o.mix.is_some() && o.node == g.node && o.part == g.part)
}

/// The MONITOR whose MONITOR sits in group `gi`'s frame.
fn rec_of(dev: &Device, gi: usize) -> Option<usize> {
    (0..dev.groups.len()).find(|m| host(dev, *m) == Some(gi))
}

/// Room for MONITOR in a frame: its jacks and the rule before them.
fn rec_w(dev: &Device, gi: usize, jd: &[JackDef], counts: &[usize]) -> f64 {
    rec_of(dev, gi).filter(|m| has_jacks(jd, *m)).map_or(0.0, |m| {
        let mine = || jd.iter().enumerate().filter(|(_, j)| j.group == m).map(|(i, _)| slots(counts[i]));
        if stacked(dev, m, jd) {
            // split with its input: L over R, its tags at their left, the longest row
            mon_row_x() + (mine().max().unwrap_or(1) - 1) as f64 * JP + 26.0
        } else {
            jd.iter().enumerate().filter(|(_, j)| j.group == m).map(|(i, _)| cell_w(dev, m, jd, i, slots(counts[i]))).sum::<f64>() + 18.0
        }
    })
}

/// A split pair's row's tag (IN L, or with its pair's name, IN · PROBE L).
fn row_tag(dev: &Device, gi: usize, label: &str) -> String {
    let g = &dev.groups[gi];
    let word = if host(dev, gi).is_some() { "MON" } else if g.dir == Dir::In { "IN" } else { "OUT" };
    match &g.client {
        Some(c) => format!("{word} · {c} {label}"),
        None => format!("{word} {label}"),
    }
}

/// A split MONITOR's first jack in each row, from the rule before it: room for its tag (MON L).
fn mon_row_x() -> f64 {
    9.0 + SMALL.width("MON L") + 10.0 + 6.0 + 21.0
}

/// A split pair's rows: where its jacks stand from its left edge, after their tags (IN L, or a
/// pair's with its name, IN · PROBE L: the jacks further in).
fn row_x(dev: &Device, gi: usize) -> f64 {
    let g = &dev.groups[gi];
    let word = if g.dir == Dir::In { "IN" } else { "OUT" };
    g.client.as_ref().map_or(ROW_X, |c| ROW_X.max(27.0 + SMALL.width(&format!("{word} · {c} L")) + 10.0 + 4.0))
}

/// A stereo group whose switch is on SPLIT: its L and R stand one above the other.
fn stacked(dev: &Device, gi: usize, jd: &[JackDef]) -> bool {
    dev.groups[gi].stereo && jd.iter().filter(|j| j.group == gi).count() == 2
}

/// A group's whole width: its jacks and its controls.
fn group_w(dev: &Device, gi: usize, jd: &[JackDef], counts: &[usize]) -> f64 {
    jacks_w(dev, gi, jd, counts) + mix_w(dev, gi)
}

/// The tag under jack `i` of group `gi`: what the port is (IN, OUT, MON in its input's frame)
/// and, inside it, a MIDI client's name (IN · HYDROGEN) or, in a group of several jacks side by
/// side, its channel (OUT · OUT5, MON · FC).
fn jack_tag(dev: &Device, gi: usize, jd: &[JackDef], i: usize) -> String {
    let g = &dev.groups[gi];
    // (MON: the monitor's tag short, as IN and OUT are, 2026-11-26)
    let word = if host(dev, gi).is_some() { "MON" } else if g.dir == Dir::In { "IN" } else { "OUT" };
    if let Some(c) = &g.client {
        format!("{word} · {c}")
    } else if jd.iter().filter(|j| j.group == gi).count() > 1 && !stacked(dev, gi, jd) {
        format!("{word} · {}", jd[i].label)
    } else {
        word.to_owned()
    }
}

/// Jack `i`'s room in a row: its mult (a jack a cord, and a free one), or its tag, the wider.
fn cell_w(dev: &Device, gi: usize, jd: &[JackDef], i: usize, slots_n: usize) -> f64 {
    let jacks = slots_n as f64 * JP;
    let t = jack_tag(dev, gi, jd, i);
    if t.contains(" · ") { jacks.max(SMALL.width(&t) + 18.0) } else { jacks }
}

fn jacks_w(dev: &Device, gi: usize, jd: &[JackDef], counts: &[usize]) -> f64 {
    let mine = || jd.iter().enumerate().filter(|(_, j)| j.group == gi).map(|(i, _)| slots(counts[i]));
    let jacks = if !has_jacks(jd, gi) {
        // (none on this face: the rack's front; a MIMIC's OUT keeps room on its band for BYPASS
        // before OUT, `mim_bypass`)
        let node = dev.groups[gi].node;
        if dev.groups[gi].dir == Dir::Out && dev.groups.iter().any(|g| g.node == node && g.mimic) { MIM_BYPASS_W + 14.0 } else { 0.0 }
    } else if stacked(dev, gi, jd) {
        // the longest row
        row_x(dev, gi) + (mine().max().unwrap_or(1) - 1) as f64 * JP + 36.0
    } else {
        jd.iter().enumerate().filter(|(_, j)| j.group == gi).map(|(i, _)| cell_w(dev, gi, jd, i, slots(counts[i]))).sum::<f64>() + 14.0
    };
    // the rack's front (a face with no jacks at all, docs/design/naming front-4): the band for
    // the controls' headings only, the frame's name in a field at its left (a NOTICE's in its
    // block's room, `piece_w`), its controls after it
    if jd.is_empty() {
        // (a gap after the field's rule, so a meter right after it doesn't cover it)
        // (a section with only a meter, a little room before it too, as after a field)
        let g = &dev.groups[gi];
        let field = if side_named(dev, gi) && !g.notice {
            side_w(dev, gi) + 8.0
        } else if vol(dev, gi).is_none() && metered(g) {
            6.0
        } else {
            0.0
        };
        return (field + jacks).max(4.0);
    }
    // a surround node's MASTER (ADR 0025): no jacks, and its name runs on over its knob (it has no
    // heading) to SIG; only what it needs beyond that before the knob
    let g = &dev.groups[gi];
    if g.part.as_deref() == Some(crate::graph::MASTER) {
        let knobs = knobs_w(g.stereo);
        return (label_w(&name(dev, gi)) + 21.0 - knobs).max(4.0).ceil();
    }
    // a frame of one section with no jacks on this face (the rack's front, ADR 0041): as MASTER,
    // its name runs on over its knobs (no heading, no rule), after a key on its band
    // the name spans the MON too: room for it is found over both
    let rec = rec_w(dev, gi, jd, counts);
    // room on the band for SPLIT and the name (a frame of several sections has them once,
    // across them all)
    let n = sections(dev, gi).len().max(1) as f64;
    let keys = band_key_w(dev, gi, jd);
    // (9 before the name; after it 12 to what is on the band at its right, the volume's heading or
    // SIG, or 25 to the frame's edge where nothing is)
    let g = &dev.groups[gi];
    let after = if vol(dev, gi).is_some() || metered(g) { 21.0 } else { 34.0 };
    let mut named = ((label_w(&frame_name(dev, gi)) + keys + after) / n).ceil();
    // the name may run on over the knobs, up to their heading (VOLUME · BAL, centred over them):
    // only what it needs beyond that widens the jacks' part
    if n == 1.0
        && let Some(m) = vol(dev, gi)
    {
        let knobs = knobs_w(g.stereo);
        let heading = format!("{}{}", if m.gain { "GAIN" } else { "VOLUME" }, if g.balanced() { " · BAL" } else { "" });
        named -= ((knobs - label_w(&heading)) / 2.0 - 6.0).max(0.0);
    }
    (jacks + rec).max(named)
}


/// The section of a frame whose row of keys holds the frame's SPLIT, left of MUTE: its first
/// stereo pair with a volume. A frame with none has its SPLIT on its band (2026-11-30: whether a
/// frame has a volume says where, not which of its sections comes first).
fn split_holder(dev: &Device, gi: usize) -> Option<usize> {
    sections(dev, gi).into_iter().find(|s| vol(dev, *s).is_some() && dev.groups[*s].stereo)
}

/// Whether a frame's SPLIT is under a volume (`split_holder`) rather than on its band.
fn split_below(dev: &Device, gi: usize) -> bool {
    split_holder(dev, gi).is_some()
}

/// Whether a frame has a SPLIT key: one of its sections is a stereo pair whose jacks are on this
/// face (none on the rack's front: SPLIT is where the jacks are, ADR 0041).
fn splits(dev: &Device, gi: usize, jd: &[JackDef]) -> bool {
    sections(dev, gi).iter().any(|s| dev.groups[*s].stereo && has_jacks(jd, *s))
}

/// Whether group `gi` is on this face: it has something here, jacks, a volume, a meter or a
/// unit's block. In the rack a frame with nothing on a side is left off it (docs/design/naming,
/// N4): MIDI on the front (its jacks are on the rear), a surround node's MASTER on the rear (it
/// has no ports).
fn shown(dev: &Device, gi: usize, jd: &[JackDef]) -> bool {
    let g = &dev.groups[gi];
    has_jacks(jd, gi) || vol(dev, gi).is_some() || metered(g) || (!dev.rear && (g.wave || g.ambience || g.onair || g.notice || g.denoise || g.mimic))
}

/// Whether group `gi` has jacks on this face (none on the rack's front).
fn has_jacks(jd: &[JackDef], gi: usize) -> bool {
    jd.iter().any(|j| j.group == gi)
}

/// Room on a frame's band for a key there besides its name: its SPLIT, at the frame's right end.
fn band_key_w(dev: &Device, gi: usize, jd: &[JackDef]) -> f64 {
    if splits(dev, gi, jd) && !split_below(dev, gi) { split_key_w() + 8.0 } else { 0.0 }
}

/// A MIMIC's BYPASS's width (docs/design/mimic, e.png).
const MIM_BYPASS_W: f64 = 52.0;

/// At most this many frames (inputs, outputs, monitors…) side by side: the next starts a new
/// unit under them, as a 2U or 3U device.
pub const PER_ROW: usize = 4;

/// A unit of a multi-unit face: its inputs (at its left) and its outputs (at its right).
struct Row {
    /// what takes sound in (IN jacks: SPEAKERS, HEADPHONES, an app's INPUT), at its left
    left: Vec<usize>,
    /// what sends it out (OUT jacks: an app's OUTPUT, a MIC), at its right
    right: Vec<usize>,
}

/// The groups in their units, balanced: as few units as up to `PER_ROW` frames side by side allow,
/// the frames spread evenly over them (8: 4 + 4, 7: 4 + 3, 5: 3 + 2), so no unit is left half
/// empty. What takes sound in fills from the top-left, what sends it out the room left at the rows'
/// right ends, so sound flows from left to right as on a 1U face.
fn rows(dev: &Device) -> Vec<Row> {
    let (ins, outs) = sides(dev);
    if framed(dev) {
        // a node's frames stay on one unit: whole blocks, up to PER_ROW frames a unit (more when
        // one block is wider)
        let mut rows: Vec<Row> = Vec::new();
        for b in blocks(dev, &pieces(dev, &ins)) {
            match rows.last_mut() {
                Some(r) if r.left.len() + b.len() <= PER_ROW && !(fresh(dev, &b) && !r.left.is_empty()) => r.left.extend(b),
                _ => rows.push(Row { left: b, right: Vec::new() }),
            }
        }
        if rows.is_empty() {
            rows.push(Row { left: Vec::new(), right: Vec::new() });
        }
        return rows;
    }
    let n = ins.len() + outs.len();
    let units = n.div_ceil(PER_ROW).max(1);
    let cap = n.div_ceil(units);
    // the first rows take one more when they don't divide evenly (10: 4 3 3)
    let full = n - (cap.saturating_sub(1)) * units;
    let (mut i, mut o) = (0, 0);
    (0..units)
        .map(|u| {
            let k = if u < full { cap } else { cap.saturating_sub(1) };
            let a = k.min(ins.len() - i);
            let b = (k - a).min(outs.len() - o);
            let row = Row { left: ins[i..i + a].to_vec(), right: outs[o..o + b].to_vec() };
            (i, o) = (i + a, o + b);
            row
        })
        .collect()
}

/// A face's two sides, so that sound flows through it from left to right: the groups that take
/// sound in (IN jacks: SPEAKERS, HEADPHONES with their MONITOR inside, an app's INPUT) for the
/// left, and those that send it out (OUT jacks: an app's OUTPUT, a MIC) for the right. A program
/// of several nodes keeps its groups in the order its sound goes through them, all from the left.
fn sides(dev: &Device) -> (Vec<usize>, Vec<usize>) {
    if framed(dev) {
        let mut all: Vec<usize> = (0..dev.groups.len()).filter(|g| host(dev, *g).is_none()).collect();
        if !dev.chain {
            // node by node: those that take sound in first, then those that only send it out
            let first = |g: usize| (0..dev.groups.len()).position(|o| dev.groups[o].node == dev.groups[g].node).unwrap_or(g);
            let only_out = |g: usize| sections(dev, g).iter().all(|o| dev.groups[*o].dir == Dir::Out);
            all.sort_by_key(|g| (only_out(*g), first(*g)));
        }
        return (all, Vec::new());
    }
    let take = (0..dev.groups.len()).filter(|g| dev.groups[*g].dir == Dir::In).collect();
    let make = (0..dev.groups.len()).filter(|g| dev.groups[*g].dir == Dir::Out && host(dev, *g).is_none()).collect();
    (take, make)
}

/// A multi-unit face is one grid: a row's inputs in its first columns, its outputs in its last
/// (a short row's gap falls between them). Each group's column, and each column's width (its
/// widest frame).
fn grid(dev: &Device, jd: &[JackDef], counts: &[usize], rows: &[Row]) -> (Vec<Vec<(usize, usize)>>, Vec<f64>) {
    let n = rows.iter().map(|r| r.left.len() + r.right.len()).max().unwrap_or(0);
    let at: Vec<Vec<(usize, usize)>> = rows.iter().map(|r| r.left.iter().enumerate().map(|(c, g)| (*g, c)).chain(r.right.iter().enumerate().map(|(j, g)| (*g, n - r.right.len() + j))).collect()).collect();
    let w = (0..n).map(|c| at.iter().flatten().filter(|(_, k)| *k == c).map(|(g, _)| group_w(dev, *g, jd, counts)).fold(0.0, f64::max)).collect();
    (at, w)
}

/// In the rack a face is as wide as the rack: its frames go in order (what takes sound in, then
/// what sends it out), each unit's from its left edge, on as few units as fit. The lower units
/// (the whole width, `more`, under the name and screen too) fill first, from the last frame back;
/// the unit beside the name and screen (`room`) takes only what is left over, so a 2U face is its
/// name over a row of frames, not frames stepping down. A face of three units or more is a grid
/// already, frames over frames: its first unit takes what fits beside the name and screen, the
/// rest follow on, a unit filled after another (docs/design/rack-top, variant B). (All of a
/// unit's frames are in `left`.)
fn rack_rows(dev: &Device, jd: &[JackDef], counts: &[usize], room: f64, more: f64) -> Vec<Row> {
    let (ins, outs) = sides(dev);
    let (ins, outs): (Vec<usize>, Vec<usize>) = (ins.into_iter().filter(|g| shown(dev, *g, jd)).collect(), outs.into_iter().filter(|g| shown(dev, *g, jd)).collect());
    let all: Vec<usize> = pieces(dev, &ins.into_iter().chain(outs).collect::<Vec<_>>());
    // a frame's pieces side by side, whole on one unit where they can be
    let blocks = blocks(dev, &all);
    let pw = |p: usize| piece_w(dev, p, jd, counts);
    let width = |b: &[usize]| b.iter().map(|p| pw(*p) + piece_gap(dev, *p)).sum::<f64>() - piece_gap(dev, b[b.len() - 1]);
    let fresh: Vec<bool> = blocks.iter().map(|b| fresh(dev, b)).collect();
    let whole = from_below(&blocks, &fresh, &width, room, more).map(|rows| {
        if rows.len() >= 3 {
            let top = from_above(&blocks, &fresh, &width, room, more);
            if top.len() <= rows.len() { top } else { rows }
        } else {
            rows
        }
    });
    // a frame torn over two units only where whole it would take a unit more
    // (docs/design/frame-break)
    let torn = torn_rows(&blocks, &fresh, &pw, room, more);
    let rows = match whole {
        Some(w) if w.len() <= torn.len() => w,
        _ => torn,
    };
    rows.into_iter().map(|left| Row { left, right: Vec::new() }).collect()
}

/// The blocks on as few units as fit, the lower units filled first from the last block back, the
/// first unit (`room` wide) taking what is left over; none if a block fits no unit. A `fresh`
/// block starts its unit: nothing goes before it there.
fn from_below(blocks: &[Vec<usize>], fresh: &[bool], width: &dyn Fn(&[usize]) -> f64, room: f64, more: f64) -> Option<Vec<Vec<usize>>> {
    for n in 1..=blocks.len() + 1 {
        let mut rows: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut used = vec![0.0; n];
        let mut k = n - 1;
        let mut whole = true;
        // the unit `k` has a fresh block first: the next goes to the unit over it
        let mut closed = false;
        for (bi, b) in blocks.iter().enumerate().rev() {
            let gw = width(b);
            loop {
                let cap = if k == 0 { room } else { more };
                let need = if rows[k].is_empty() { gw } else { used[k] + 10.0 + gw };
                if need <= cap + 1e-6 && !closed {
                    rows[k].splice(0..0, b.iter().copied());
                    used[k] = need;
                    closed = fresh[bi];
                    break;
                }
                closed = false;
                if k == 0 {
                    whole = false;
                    break;
                }
                k -= 1;
            }
            if !whole {
                break;
            }
        }
        if whole {
            return Some(rows);
        }
    }
    None
}

/// The frames (`blocks` of pieces) a unit after another, from the first (`room` wide), where a
/// frame may go on into the next unit a piece at a time (docs/design/frame-break). Whole is
/// better: a frame that doesn't fit what is left of a unit goes whole to the next when that takes
/// no more units in the end, else it is torn there. As few units as can be, then as few tears.
fn torn_rows(blocks: &[Vec<usize>], fresh: &[bool], pw: &dyn Fn(usize) -> f64, room: f64, more: f64) -> Vec<Vec<usize>> {
    Tear { blocks, fresh, pw, room, more }.go(0, vec![Vec::new()], 0.0).2
}

/// What `torn_rows` lays out, and the room it has.
struct Tear<'a> {
    blocks: &'a [Vec<usize>],
    fresh: &'a [bool],
    pw: &'a dyn Fn(usize) -> f64,
    room: f64,
    more: f64,
}

impl Tear<'_> {
    fn cap(&self, rows: &[Vec<usize>]) -> f64 {
        if rows.len() == 1 { self.room } else { self.more }
    }

    /// (units, tears, rows) from frame `i` on, the last of `rows` filled `used` so far.
    fn go(&self, i: usize, rows: Vec<Vec<usize>>, used: f64) -> (usize, usize, Vec<Vec<usize>>) {
        if i == self.blocks.len() {
            return (rows.len(), 0, rows);
        }
        let b = &self.blocks[i];
        let w: f64 = b.iter().map(|p| (self.pw)(*p)).sum();
        let empty = rows.last().is_none_or(Vec::is_empty);
        // the unit beside the name, empty, too narrow for the frame's first piece: the frame
        // starts on the next unit, that one left to the name (2026-11-30: it went there anyway,
        // past the face's edge, in a narrow window)
        if empty && rows.len() == 1 && b.first().is_some_and(|p| (self.pw)(*p) > self.room + 1e-6) {
            return self.go(i, vec![Vec::new(), Vec::new()], 0.0);
        }
        let gap = if empty { 0.0 } else { 10.0 };
        // whole, here
        if used + gap + w <= self.cap(&rows) + 1e-6 && (empty || !self.fresh[i]) {
            let mut r = rows;
            r.last_mut().expect("a unit").extend(b.iter().copied());
            return self.go(i + 1, r, used + gap + w);
        }
        let mut best: Option<(usize, usize, Vec<Vec<usize>>)> = None;
        let mut keep = |c: (usize, usize, Vec<Vec<usize>>)| {
            if best.as_ref().is_none_or(|b| (c.0, c.1) < (b.0, b.1)) {
                best = Some(c);
            }
        };
        // whole, on the next unit, where it fits (a frame of one piece wider than a unit gets one
        // of its own, as before; one of several is torn instead); from the unit beside the name
        // too while it is empty, if the frame doesn't fit there (2026-11-30: it went there anyway,
        // past the face's edge, in a narrow window)
        let first = rows.len() == 1;
        if (!empty || first) && (w <= self.more + 1e-6 || b.len() == 1) {
            let mut r = rows.clone();
            r.push(b.clone());
            keep(self.go(i + 1, r, w));
        }
        // torn: what fits here, the rest on the next units, a piece at a time; only if some of
        // it stays on the unit it starts on
        if !self.fresh[i] && b.len() > 1 {
            let mut r = rows.clone();
            let mut u = used + gap;
            let mut tears = 0;
            for &p in b {
                let pwid = (self.pw)(p);
                if u + pwid > self.cap(&r) + 1e-6 && !r.last().is_none_or(Vec::is_empty) {
                    r.push(Vec::new());
                    u = 0.0;
                    tears += 1;
                }
                r.last_mut().expect("a unit").push(p);
                u += pwid;
            }
            if tears > 0 && r[rows.len() - 1].len() > rows[rows.len() - 1].len() {
                let (n, t, rr) = self.go(i + 1, r, u);
                keep((n, t + tears, rr));
            }
        }
        best.unwrap_or_else(|| {
            let mut r = rows;
            r.last_mut().expect("a unit").extend(b.iter().copied());
            self.go(i + 1, r, used + gap + w)
        })
    }
}

/// The blocks a unit after another, from the first (`room` wide, beside the name and screen):
/// each unit takes what fits, the next block starts the next unit. A block wider than any unit
/// has one of its own. A `fresh` block starts a unit of its own (the first, if that is empty).
fn from_above(blocks: &[Vec<usize>], fresh: &[bool], width: &dyn Fn(&[usize]) -> f64, room: f64, more: f64) -> Vec<Vec<usize>> {
    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut used = 0.0;
    for (bi, b) in blocks.iter().enumerate() {
        let gw = width(b);
        let cap = if rows.len() == 1 { room } else { more };
        let empty = rows[rows.len() - 1].is_empty();
        let need = if empty { gw } else { used + 10.0 + gw };
        if (need <= cap + 1e-6 && (empty || !fresh[bi])) || (rows.len() > 1 && empty) {
            rows.last_mut().expect("a unit").extend(b.iter().copied());
            used = need;
        } else {
            rows.push(b.clone());
            used = gw;
        }
    }
    rows
}

/// A block that starts a unit of its own: a surround node's MASTER, so the node's frames start
/// a unit with it (ADR 0025); a node of one or two channels stays beside the frame before.
fn fresh(dev: &Device, b: &[usize]) -> bool {
    dev.groups[piece_group(b[0])].part.as_deref() == Some(crate::graph::MASTER)
}

/// Groups in a row, in blocks: a frame's groups together (a node's, or a surround node's part's,
/// ADR 0025: its parts are frames of their own and wrap onto units as any frames do).
fn blocks(dev: &Device, gs: &[usize]) -> Vec<Vec<usize>> {
    let frame = |g: usize| (dev.groups[piece_group(g)].node, dev.groups[piece_group(g)].part.as_deref());
    let mut out: Vec<Vec<usize>> = Vec::new();
    for &g in gs {
        match out.last_mut() {
            Some(b) if frame(b[0]) == frame(g) => b.push(g),
            _ => out.push(vec![g]),
        }
    }
    out
}

/// A frame is a node (ADR 0014), or a surround node's part (ADR 0025): group `gi`'s frame's
/// sections, its node's (part's) groups side by side (its inputs, then its outputs; a MONITOR
/// inside the input it copies, not a section).
pub fn sections(dev: &Device, gi: usize) -> Vec<usize> {
    let g = &dev.groups[gi];
    (0..dev.groups.len()).filter(|o| dev.groups[*o].node == g.node && dev.groups[*o].part == g.part && host(dev, *o).is_none()).collect()
}

/// A face with a frame of several sections (a node both ways, a MIDI bridge's clients, a
/// program's chain): its frames go node by node from the left, each whole on one unit.
fn framed(dev: &Device) -> bool {
    dev.chain || (0..dev.groups.len()).any(|g| host(dev, g).is_none() && sections(dev, g).len() > 1)
}

/// The room after a group before the next: none between a frame's sections.
fn gap_after(dev: &Device, gi: usize) -> f64 {
    let s = sections(dev, gi);
    if s.len() > 1 && s.last() != Some(&gi) { 0.0 } else { 10.0 }
}

/// What a face beside its name and screen has in the rack, `rack_w` wide; and in its other
/// units, the whole width.
fn rack_room(rack_w: f64) -> (f64, f64) {
    let all = rack_w - 2.0 * (EAR + PAD);
    (all - IDW - 14.0, all)
}

/// The narrowest a rack can be for this face (a narrower window scrolls sideways): its name and
/// screen, or the widest piece of a frame (a section, a DENOISE's block): a frame wider than a unit
/// goes on into the next (docs/design/frame-break).
pub fn rack_min_w(dev: &Device, jd: &[JackDef], counts: &[usize]) -> f64 {
    // (2026-11-30: a frame goes on into the next unit a piece at a time, so its widest piece)
    let gs: Vec<usize> = (0..dev.groups.len()).filter(|gi| host(dev, *gi).is_none() && shown(dev, *gi, jd)).collect();
    let widest = pieces(dev, &gs).into_iter().map(|p| piece_w(dev, p, jd, counts)).fold(0.0, f64::max);
    2.0 * (EAR + PAD) + widest.max(IDW)
}

/// How many units the face takes in a rack `rack_w` wide.
pub fn rack_units(dev: &Device, jd: &[JackDef], counts: &[usize], rack_w: f64) -> usize {
    let (room, more) = rack_room(rack_w.max(rack_min_w(dev, jd, counts)));
    rack_rows(dev, jd, counts, room, more).len().max(1)
}

/// Width the face needs; a rack is as wide as its widest device.
pub fn natural_w(dev: &Device, jd: &[JackDef], counts: &[usize], rack: bool) -> f64 {
    let rows = rows(dev);
    if framed(dev) {
        // each unit's frames from its left: beside the name and screen, then under them
        let row_w = |r: &Row| r.left.iter().map(|p| piece_w(dev, *p, jd, counts) + piece_gap(dev, *p)).sum::<f64>() - 10.0;
        let widest = rows.iter().enumerate().map(|(u, r)| row_w(r) + if u == 0 { IDW + 14.0 } else { 0.0 }).fold(IDW, f64::max);
        return 2.0 * if rack { EAR } else { 0.0 } + 2.0 * PAD + widest;
    }
    let groups: f64 = if rows.len() > 1 {
        grid(dev, jd, counts, &rows).1.iter().map(|w| w + 10.0).sum()
    } else {
        // (a monitor's MONITOR is inside its output's frame: no room of its own)
        (0..dev.groups.len()).filter(|gi| host(dev, *gi).is_none()).map(|gi| group_w(dev, gi, jd, counts) + gap_after(dev, gi)).sum()
    };
    2.0 * if rack { EAR } else { 0.0 } + 2.0 * PAD + IDW + 14.0 + groups - 10.0
}

/// Where everything goes, without drawing it.
/// `cords`: whether the device has cords (HIDE is away then).
fn layout(dev: &Device, jd: &[JackDef], counts: &[usize], rack_w: Option<f64>, accents: bool, cords: bool) -> Geometry {
    let mut geo = layout_at(dev, jd, counts, rack_w, accents, cords);
    // a frame's SPLIT on its band at the frame's right end, on the unit it is on (docs/design/
    // naming, rear.png): where its frame ends is known once all its sections are placed
    for (gi, r) in geo.switches.iter_mut().filter(|(gi, _)| !split_below(dev, *gi)) {
        let oy = geo.groups[*gi].3;
        let right = sections(dev, *gi).into_iter().map(|s| geo.groups[s]).filter(|g| g.3 == oy && g.1 > 0.0).map(|g| g.0 + g.1).fold(r[0] + r[2] + 7.0, f64::max);
        r[0] = right - 7.0 - r[2];
    }
    geo
}

fn layout_at(dev: &Device, jd: &[JackDef], counts: &[usize], rack_w: Option<f64>, accents: bool, cords: bool) -> Geometry {
    let rack = rack_w.is_some();
    let ear = if rack { EAR } else { 0.0 };
    let natural = natural_w(dev, jd, counts, rack);
    // (in the rack as wide as it, or its widest frame if the rack is narrower still)
    let w = rack_w.map_or(natural, |r| r.max(rack_min_w(dev, jd, counts)));
    let ports = dev.card.is_some() && dev.groups.iter().any(|g| g.ports_to.len() > 1);
    // (no HIDE while it has cords: it can't be hidden then, the key isn't there, and PROFILE and
    // PORT take its room)
    let hide = [ear + PAD + KEY_IN, KEY_Y, if cords { 0.0 } else { HIDE_W }, if cords { 0.0 } else { KEY_H }];
    let taken = if cords { 0.0 } else { HIDE_W + KEY_GAP };
    let (kx, room) = (hide[0] + taken, IDW - 2.0 * KEY_IN - taken);
    let (profile, port) = if ports {
        let kw = (room - KEY_GAP) / 2.0;
        (Some([kx, KEY_Y, kw, KEY_H]), Some([kx + kw + KEY_GAP, KEY_Y, kw, KEY_H]))
    } else {
        (dev.card.is_some().then_some([kx, KEY_Y, room, KEY_H]), None)
    };
    // (an ON AIR's key after it, ADR 0036: the room shared, the two as wide, as PROFILE and PORT)
    let air = dev.groups.iter().any(|g| g.onair);
    let half = (room - KEY_GAP) / 2.0;
    let remove = dev.groups.iter().any(|g| g.wave || g.ambience || g.denoise || g.mimic || g.onair).then_some(if air { [kx, KEY_Y, half, KEY_H] } else { [kx, KEY_Y, room, KEY_H] });
    let hotkey = air.then_some([kx + half + KEY_GAP, KEY_Y, half, KEY_H]);
    let rows_of = if rack {
        let (room, more) = rack_room(w);
        rack_rows(dev, jd, counts, room, more)
    } else {
        rows(dev)
    };
    // (in the rack a face fills its units but for the gap to the next one)
    let units = rows_of.len().max(1) as f64;
    let h = if rack { RACK_U * units - RACK_GAP } else { DEV_H * units };
    let mut geo = Geometry { w, h, jacks: vec![(0.0, 0.0); jd.len()], switches: Vec::new(), hide, left: ear, groups: vec![(0.0, 0.0, 0.0, 0.0); dev.groups.len()], grille: None, profile, remove, port, mix: Vec::new(), fx: Vec::new(), gens: Vec::new(), ambs: Vec::new(), airs: Vec::new(), mims: Vec::new(), hotkey, notes: Vec::new(), meters: Vec::new(), vents: Vec::new(), title_w: IDW, title: None, graph: Vec::new(), names: Vec::new() };
    // in the rack, a first unit with no frames: the name on over it to the right edge
    if rack && rows_of.first().is_none_or(|r| r.left.is_empty() && r.right.is_empty()) {
        geo.title_w = w - 2.0 * (ear + PAD);
        let tw = text::width(text::BLACK, &fit_title(&dev.name, geo.title_w), TITLE, 0.0);
        if tw > IDW {
            geo.title = Some([ear + PAD, TITLE_Y - TITLE, tw, TITLE + 3.0]);
        }
    }
    // a group at `x`, in the unit `oy` down
    let place = |gi: usize, x: f64, oy: f64, geo: &mut Geometry| -> f64 {
        let (gw, jw) = (group_w(dev, gi, jd, counts), jacks_w(dev, gi, jd, counts));
        let cells: f64 = jd.iter().enumerate().filter(|(_, j)| j.group == gi).map(|(i, _)| cell_w(dev, gi, jd, i, slots(counts[i]))).sum();
        let rw = rec_w(dev, gi, jd, counts);
        // the left edge of the next jack's room
        // (on the rack's rear a frame with its MONITOR inside halved between the two where both fit,
        // each in the middle of its half; else MONITOR at the right, the input the rest)
        let rows = stacked(dev, gi, jd);
        let mon = if dev.rear && !rows && rw > 0.0 && cells <= jw / 2.0 && rw <= jw / 2.0 { x + jw / 2.0 } else { x + jw - rw };
        let mut jx = x + (mon - x - cells) / 2.0;
        // MONITOR: after a thin rule at the right of the jacks (between the rows when split)
        if let Some(m) = rec_of(dev, gi) {
            let r = if accents { ROWS_BAND } else { ROWS };
            let ry = oy + if rows { (r[0] + r[1]) / 2.0 } else { 62.0 };
            let mut mx = mon + (x + jw - mon - rw) / 2.0 + 9.0;
            let split = stacked(dev, m, jd);
            for (k, (i, _)) in jd.iter().enumerate().filter(|(_, j)| j.group == m).enumerate() {
                if split {
                    // split with its input (one SPLIT a frame): L over R, as the input's rows
                    geo.jacks[i] = (mon + mon_row_x(), oy + r[k.min(1)]);
                } else {
                    // (its mult in the middle of its room, as the input's)
                    let (k, cw) = (slots(counts[i]), cell_w(dev, m, jd, i, slots(counts[i])));
                    geo.jacks[i] = (mx + (cw - k as f64 * JP) / 2.0 + JP / 2.0, ry);
                    mx += cw;
                }
            }
            geo.groups[m] = (mon, x + jw - mon, x + jw - mon, oy);
        }
        for (r, (i, _)) in jd.iter().enumerate().filter(|(_, j)| j.group == gi).enumerate() {
            if rows {
                // (its rows in the middle of their room, as one row's jacks are)
                // (what shows: its tags at the left, 31 from their jacks, the longest row's jacks)
                let longest = jd.iter().enumerate().filter(|(_, j)| j.group == gi).map(|(i, _)| slots(counts[i])).max().unwrap_or(1);
                let tw = jd.iter().filter(|j| j.group == gi).map(|j| SMALL.width(&row_tag(dev, gi, &j.label))).fold(0.0, f64::max);
                let lead = 31.0 + tw;
                let off = ((mon - x - (lead + (longest - 1) as f64 * JP + 21.0)) / 2.0).max(0.0);
                geo.jacks[i] = (x + off + lead, oy + if accents { ROWS_BAND } else { ROWS }[r]);
            } else {
                // (its mult in the middle of its room)
                let (k, cw) = (slots(counts[i]), cell_w(dev, gi, jd, i, slots(counts[i])));
                geo.jacks[i] = (jx + (cw - k as f64 * JP) / 2.0 + JP / 2.0, oy + 62.0);
                jx += cw;
            }
        }
        let g = &dev.groups[gi];
        // a stream's controls, right of its jacks
        // a column for each of a stereo pair's channels, and for each of two channels that don't
        // say which they are (a JACK app's out1, out2)
        let two = g.stereo || (g.ports.len() == 2 && g.ports.iter().all(|p| p.media == Media::Audio));
        let cols = if two { 2 } else { 1 };
        let metered_here = metered(g) && host(dev, gi).is_none();
        if vol(dev, gi).is_some() {
            // (a stereo pair's width, for SPLIT and MUTE side by side; its BAL only with a volume
            // a side: without, VOLUME alone in the middle)
            let (ox, stereo, bal) = (x + jw, g.stereo, g.balanced());
            let w = knobs_w(stereo);
            // MUTE under the knobs; the frame's SPLIT beside it at the left, the two halves of
            // the row (as MIXER's keys)
            let first = split_holder(dev, gi) == Some(gi) && splits(dev, gi, jd);
            // a surround node's part has no MUTE (PipeWire mutes only the node, its MASTER does):
            // SPLIT has the row to itself, or there is none (ADR 0025)
            let muted = !g.channels_part();
            // (side by side in a block, as MIXER's: 2 of the hole's dark between them)
            let kw = if first && muted { (w - 14.0 - 2.0) / 2.0 } else { w - 14.0 };
            if first {
                geo.switches.push((gi, [ox + 7.0, oy + 89.0, kw, 14.0]));
            }
            let mx0 = ox + 7.0 + if first { kw + if muted { 2.0 } else { 0.0 } } else { 0.0 };
            // (MUTE alone in its row: one size everywhere, in the middle under the knobs)
            let mute = match (muted, first) {
                (false, _) => [mx0, oy + 89.0, 0.0, 0.0],
                (true, true) => [mx0, oy + 89.0, kw, 14.0],
                // (in the middle under its knobs: between VOLUME and BAL where both are)
                (true, false) => [(if bal { ox + (33.0 + 75.0) / 2.0 } else { ox + w / 2.0 }) - MUTE_W / 2.0, oy + 89.0, MUTE_W, 14.0],
            };
            // (the rack's front, a face with no jacks at all: each knob's heading over it on the
            // band; a frame with none, a surround MASTER, is bare on the desk too)
            let front = jd.is_empty();
            geo.mix.push((gi, MixGeo {
                x: ox,
                y: oy,
                w,
                input: g.mix.as_ref().is_some_and(|m| m.gain),
                knob: (if bal { ox + 33.0 } else { ox + w / 2.0 }, oy + 60.0),
                bal: bal.then_some((ox + 75.0, oy + 56.0)),
                mute,
                split: first.then_some([ox + 7.0, oy + 89.0, kw, 14.0]),
                bare: g.part.as_deref() == Some(crate::graph::MASTER) || !has_jacks(jd, gi),
                heads: front,
            }));
        }
        // its meter: after its knobs, or (without) right of its jacks
        if metered_here {
            // (on the rack's front, without a volume, in the middle of its room: as far from the
            // name's rule, or the meter before it, as from the frame's edge)
            let mx = if vol(dev, gi).is_some() {
                x + jw + mix_w(dev, gi) - STRIP_METER + 1.0
            } else if jd.is_empty() {
                // (its room from the name's rule, or the section's own start, to its end; the
                // meter's dark housing is centred 7 right of `mx`, whatever its columns)
                let start = x + if side_named(dev, gi) && !g.notice { side_w(dev, gi) } else { 0.0 };
                (start + x + jw + STRIP_METER) / 2.0 - 7.0
            } else {
                x + jw - 2.0
            };
            geo.meters.push((gi, mx, oy, cols));
        }
        geo.groups[gi] = (x, gw, jw, oy);
        // a frame's first section: its name on the band (`graph`; a click on it opens ENGINE
        // with this block, it was a key, #180), and, on a frame without a volume, the frame's one
        // SPLIT before it (every stereo pair in the frame)
        // (a WAVEMAKER's, an AMBIENCE's and a NOTICE's name is in its block's, but on the rear)
        if sections(dev, gi).first() == Some(&gi) && (dev.rear || (!dev.groups[gi].wave && !dev.groups[gi].ambience && !dev.groups[gi].notice)) {
            let band = splits(dev, gi, jd) && !split_below(dev, gi);
            let nx = x + 9.0;
            if jd.is_empty() && side_named(dev, gi) {
                // (the rack's front: its name in its field at its left, `names`)
                let sw = side_w(dev, gi);
                geo.names.push((gi, x, oy, sw));
                geo.graph.push((dev.groups[gi].node, [x, oy + 38.0, sw, 70.0]));
            } else if named(dev, gi) && !jd.is_empty() {
                geo.graph.push((dev.groups[gi].node, [nx - 3.0, oy + 20.0, label_w(&name(dev, gi)) + 6.0, 14.0]));
            }
            if band {
                geo.switches.push((gi, [x + 7.0, oy + 20.0, split_key_w(), KEY_H]));
            }
        }
        x + gw + piece_gap(dev, gi)
    };
    // a piece at `x`: a group, or a DENOISE's block (ADR 0030), after its input's meter or at the
    // start of the next unit
    let put = |p: usize, x: f64, oy: f64, geo: &mut Geometry| -> f64 {
        let gi = piece_group(p);
        if p & GEN != 0 {
            // (the frame's name at its left, a click on it opens ENGINE: as a first section's)
            if named(dev, gi) {
                geo.graph.push((dev.groups[gi].node, [x + 6.0, oy + 20.0, label_w(&name(dev, gi)) + 6.0, 14.0]));
            }
            if dev.groups[gi].ambience {
                geo.ambs.push((gi, AmbGeo::at(x, oy)));
                return x + AMB_W;
            }
            geo.gens.push((gi, GenGeo::at(x, oy)));
            return x + GEN_W;
        }
        if p & AIR != 0 {
            geo.airs.push((gi, AirGeo::at(x, oy)));
            return x + AIR_W;
        }
        if p & NOTE != 0 {
            // (the frame's name at its left, a click on it opens ENGINE: as a first section's; on
            // the rack's front in its field, the block after it)
            if jd.is_empty() && side_named(dev, gi) {
                let sw = side_w(dev, gi);
                geo.names.push((gi, x, oy, sw));
                geo.graph.push((dev.groups[gi].node, [x, oy + 38.0, sw, 70.0]));
                geo.notes.push((gi, NoteGeo::at(x + sw, oy)));
                return x + sw + NOTE_W;
            }
            geo.graph.push((dev.groups[gi].node, [x + 6.0, oy + 20.0, label_w(&name(dev, gi)) + 6.0, 14.0]));
            geo.notes.push((gi, NoteGeo::at(x, oy)));
            return x + NOTE_W;
        }
        if p & FX != 0 {
            geo.fx.push((gi, FxGeo::at(x, oy)));
            return x + fx_w();
        }
        if p & FX_KNOBS != 0 {
            if let Some((_, f)) = geo.fx.iter_mut().find(|(g, _)| *g == gi) {
                f.knobs_at(x, oy);
            }
            return x + FX_KNOBS_W + gap_after(dev, gi);
        }
        if p & MIM != 0 {
            geo.mims.push((gi, MimGeo::at(x, oy)));
            return x + MIM_W;
        }
        if p & MIM_KNOBS != 0 {
            if let Some((_, m)) = geo.mims.iter_mut().find(|(g, _)| *g == gi) {
                m.knobs_at(x, oy);
            }
            return x + MIM_KNOBS_W + gap_after(dev, gi);
        }
        place(p, x, oy, geo)
    };
    // in the rack each unit on its own: its frames from the left (beside the name and screen in
    // the first unit, under them in the others), vents after them; a face with nothing to show,
    // vents all along
    if rack || framed(dev) {
        let right = w - ear - PAD;
        for (u, row) in rows_of.iter().enumerate() {
            let oy = u as f64 * if rack { RACK_U } else { DEV_H } - LIFT;
            let x0 = if u == 0 { ear + PAD + IDW + 14.0 } else { ear + PAD };
            let mut a = x0;
            for &p in &row.left {
                a = put(p, a, oy, &mut geo);
            }
            // (after a frame torn here: the gap a frame has after it)
            if row.left.last().is_some_and(|p| piece_gap(dev, *p) == 0.0) {
                a += 10.0;
            }
            let span: f64 = row.right.iter().map(|g| group_w(dev, *g, jd, counts) + 10.0).sum();
            let mut b = right + 10.0 - span;
            let b0 = b;
            for &gi in &row.right {
                b = place(gi, b, oy, &mut geo);
            }
            geo.vents.push([a, b0 - 10.0, oy]);
        }
        mim_bypass(dev, jd, counts, &mut geo);
        keep_vents(&mut geo.vents, if rack { RACK_U } else { DEV_H });
        return geo;
    }
    // more than one unit: one grid, a unit for each row; inputs on their column's left edge,
    // outputs on its right one. Vents where a face has nothing to show: under the name and screen
    // from the second unit down, and between a short row's inputs and outputs
    if rows_of.len() > 1 {
        let (at, cw) = grid(dev, jd, counts, &rows_of);
        let x0 = ear + PAD + IDW + 14.0;
        let cx: Vec<f64> = cw.iter().scan(x0, |x, w| {
            let here = *x;
            *x += w + 10.0;
            Some(here)
        }).collect();
        let right = w - ear - PAD;
        for (u, row) in rows_of.iter().enumerate() {
            let oy = u as f64 * DEV_H - LIFT;
            for &(gi, c) in &at[u] {
                let x = if dev.groups[gi].dir == Dir::In { cx[c] } else { cx[c] + cw[c] - group_w(dev, gi, jd, counts) };
                place(gi, x, oy, &mut geo);
            }
            let (k, m) = (row.left.len(), row.right.len());
            let a = if k > 0 { cx[k - 1] + cw[k - 1] + 10.0 } else { x0 };
            // (to where its first output starts: it sits at its column's right edge, its column
            // may be wider)
            let b = if m > 0 { row.right.iter().map(|&g| geo.groups[g].0).fold(f64::MAX, f64::min) - 10.0 } else { right };
            if u > 0 && k == 0 {
                geo.vents.push([ear + PAD, b, oy]);
            } else {
                if u > 0 {
                    geo.vents.push([ear + PAD, ear + PAD + IDW, oy]);
                }
                geo.vents.push([a, b, oy]);
            }
        }
        keep_vents(&mut geo.vents, DEV_H);
        return geo;
    }
    // what takes sound in on the left, what sends it out on the right; in a rack against the
    // right edge
    let (ins, outs) = sides(dev);
    let span: f64 = outs.iter().map(|g| group_w(dev, *g, jd, counts) + 10.0).sum::<f64>();
    let mut x = ear + PAD + IDW + 14.0;
    for g in &ins {
        x = place(*g, x, -LIFT, &mut geo);
    }
    let gx0 = x;
    // (in a rack, against the right edge)
    let mut ox = if rack { w - ear - PAD + 10.0 - span } else { x };
    if rack && ox - 10.0 - gx0 > 50.0 {
        geo.grille = Some((gx0, ox - 10.0));
    }
    for g in &outs {
        ox = place(*g, ox, -LIFT, &mut geo);
    }
    geo
}

/// A MIMIC's BYPASS: on the band of the unit its OUT is on (the second when the frame is torn
/// before it), centred over OUT's jacks (the middle of its mult's outline), as wide as the
/// mockup's (docs/design/mimic, e.png) and as high as SPLIT's.
fn mim_bypass(dev: &Device, jd: &[JackDef], counts: &[usize], geo: &mut Geometry) {
    for (gi, m) in &mut geo.mims {
        let node = dev.groups[*gi].node;
        let Some(out) = dev.groups.iter().position(|g| g.node == node && g.dir == Dir::Out) else { continue };
        // (no jacks to stand over, the rack's front: at the band's right end, before OUT over its
        // meter, as SPLIT is at a frame's right end; docs/design/naming, N6)
        if !has_jacks(jd, out) {
            if let Some(&(_, mx, oy, _)) = geo.meters.iter().find(|(g, ..)| *g == out) {
                m.bypass = [mx + 7.0 - SMALL.width("OUT") / 2.0 - 8.0 - MIM_BYPASS_W, oy + 20.5, MIM_BYPASS_W, 13.0];
            }
            continue;
        }
        let (lo, hi) = jd.iter().enumerate().filter(|(_, j)| j.group == out).fold((f64::MAX, f64::MIN), |(lo, hi), (i, _)| {
            let jx = geo.jacks[i].0;
            (lo.min(jx), hi.max(jx + (slots(counts[i]) - 1) as f64 * JP))
        });
        if lo > hi {
            continue;
        }
        let oy = geo.groups[out].3;
        m.bypass = [(lo + hi) / 2.0 - MIM_BYPASS_W / 2.0, oy + 20.5, MIM_BYPASS_W, 13.0];
    }
}

/// A knob's shadow on the panel, the same for every knob (the rack's, MIXER's): lit from the top
/// left, down and a little right of it, as far as it stands out (`lift`).
pub(crate) fn knob_shadow(x: f64, y: f64, r: f64, lift: f64) -> String {
    format!(r##"<circle cx="{}" cy="{}" r="{}" fill="#000" opacity=".5"/>"##, x + 0.5 * lift, y + lift, r + 0.3 * lift)
}

/// A knob `r` round at (x, y), its pointer at `a` (degrees from straight up), the rack's and
/// MIXER's alike (its gradient `gVol`).
pub(crate) fn knob(x: f64, y: f64, r: f64, a: f64) -> String {
    knob_with(x, y, r, a, AMBER)
}

/// `knob`, its pointer `pointer`'s colour.
fn knob_with(x: f64, y: f64, r: f64, a: f64, pointer: &str) -> String {
    format!(
        r##"<circle cx="{x}" cy="{y}" r="{r}" fill="url(#gVol)" stroke="#0c0c0d"/><circle cx="{x}" cy="{y}" r="{}" fill="none" stroke="rgba(255,255,255,.08)"/><path d="M{} L{}" stroke="{pointer}" stroke-width="{}" stroke-linecap="round"/>"##,
        r * 0.75,
        polar(x, y, a, r * 0.29),
        polar(x, y, a, r * 0.86),
        if r > 12.0 { 2.4 } else { 2.0 }
    )
}

/// A point `r` from (x, y) at angle `a` (degrees, 0 straight up, clockwise).
pub(crate) fn polar(x: f64, y: f64, a: f64, r: f64) -> String {
    let a = a.to_radians();
    format!("{:.2},{:.2}", x + r * a.sin(), y - r * a.cos())
}

/// A torn edge's offsets down a frame (y from its top, how far in or out), the same on both
/// parts so the eye joins them: uneven, as torn paper (docs/design/frame-break, variant B).
fn rip(seed: u64) -> Vec<(f64, f64)> {
    let mut x = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407) | 1;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut out = vec![(0.0, 0.0)];
    let mut y = 0.0;
    while y < 92.0 {
        y = (y + 1.6 + 2.6 * next()).min(92.0);
        out.push((y, -3.2 + 6.4 * next()));
    }
    out
}

/// A frame's part on a unit (`oy` down), from `x` `w` wide: its outline (rounded where it is
/// whole, torn on a side where it goes on into the next unit or comes from the one above), its
/// band in its kind's colour (`acc`) clipped to it; on a face with a `panel`, the panel inside it,
/// the band and the outline the panel's. Its `node` seeds the rip, `k` which part.
#[allow(clippy::too_many_arguments)]
fn frame_part(x: f64, w: f64, oy: f64, cut_left: bool, cut_right: bool, acc: Option<&str>, panel: Option<&Panel>, node: u32, k: usize) -> String {
    let (y0, h) = (18.0 + oy, 92.0);
    let r = rip(node as u64);
    let mut d = format!("M{},{y0} H{} ", x + if cut_left { 0.0 } else { 6.0 }, x + w - if cut_right { 0.0 } else { 6.0 });
    if cut_right {
        for (y, dx) in &r {
            let _ = write!(d, "L{:.2},{:.2} ", x + w + dx, y0 + y);
        }
    } else {
        let _ = write!(d, "a6,6 0 0 1 6,6 V{} a6,6 0 0 1 -6,6 ", y0 + h - 6.0);
    }
    let _ = write!(d, "H{} ", x + if cut_left { 0.0 } else { 6.0 });
    if cut_left {
        for (y, dx) in r.iter().rev() {
            let _ = write!(d, "L{:.2},{:.2} ", x + dx, y0 + y);
        }
        d.push('Z');
    } else {
        let _ = write!(d, "a6,6 0 0 1 -6,-6 V{} a6,6 0 0 1 6,-6 Z", y0 + 6.0);
    }
    let id = format!("fp{node}_{k}");
    // where it is torn, a tear, not a frame: its edge (an outline, a ridge, a plate's rim) stops a
    // little short of the tear (`edge`), and the tear is a thin rough line of its own (`tear`)
    let torn = cut_left || cut_right;
    let (ex0, ex1) = (if cut_left { x + 3.6 } else { x - 20.0 }, if cut_right { x + w - 3.6 } else { x + w + 20.0 });
    let edge = |e: String| if torn { format!(r#"<clipPath id="{id}t"><rect x="{ex0}" y="{}" width="{}" height="{}"/></clipPath><g clip-path="url(#{id}t)">{e}</g>"#, y0 - 20.0, ex1 - ex0, h + 40.0) } else { e };
    let mut tear = String::new();
    for (on, side) in [(cut_left, x), (cut_right, x + w)] {
        if on {
            let pts: Vec<String> = r.iter().map(|(y, dx)| format!("{:.2},{:.2}", side + dx, y0 + y)).collect();
            let _ = write!(tear, r##"<polyline points="{}" fill="none" stroke="#000" stroke-opacity=".4" stroke-width=".8" stroke-linejoin="round"/>"##, pts.join(" "));
        }
    }
    // a raised frame: its shadow, the plate, lit along its top, the well sunk in it (dark at its
    // top edge, lit at its bottom), clipped to the frame's outline where it is torn
    if let Some(FrameLook::Raised { plate, well }) = panel.map(|p| &p.frame) {
        let (wx, wy) = (x + if cut_left { 0.0 } else { 4.0 }, y0 + 19.0);
        let (ww, wh) = (w - if cut_left { 0.0 } else { 4.0 } - if cut_right { 0.0 } else { 4.0 }, h - 23.0);
        return format!(
            r##"<path d="{d}" fill="#000" opacity=".45" transform="translate(.5,1.8)"/><path d="{d}" fill="{plate}"/>{}{tear}<path d="M{},{} H{}" stroke="#fff" stroke-opacity=".22" stroke-width=".9"/><clipPath id="{id}"><path d="{d}"/></clipPath><g clip-path="url(#{id})"><rect x="{wx}" y="{wy}" width="{ww}" height="{wh}" rx="5" fill="{well}"/><path d="M{},{} H{}" stroke="#000" stroke-opacity=".6" stroke-width="1.2"/><path d="M{},{} H{}" stroke="#fff" stroke-opacity=".14" stroke-width=".8"/></g>"##,
            edge(format!(r##"<path d="{d}" fill="none" stroke="#121416" stroke-width=".9"/>"##)),
            x + 7.0,
            y0 + 0.9,
            x + w - 7.0,
            wx + 5.0,
            wy + 0.6,
            wx + ww - 5.0,
            wx + 5.0,
            wy + wh + 0.5,
            wx + ww - 5.0
        );
    }
    let mut s = String::new();
    // its look's fill under it, its band, its outline (none for a ridge: the ridge is its edge)
    let (band, outline) = match panel.map(|p| &p.frame) {
        Some(&FrameLook::Light { face, band, edge }) => {
            let _ = write!(s, r#"<path d="{d}" fill="{face}"/>"#);
            (Some(band), Some(edge))
        }
        Some(&FrameLook::Sunk { field, band }) => {
            // the field, the face's edge throwing a shadow in at its top and left, its bottom (and
            // right, where it ends) edge lit
            // (where torn, no edge: no shadow down its left, no light down its right)
            let right = if cut_right { String::new() } else { format!(" M{},{} V{}", x + w + 0.8, y0 + 6.0, y0 + h - 6.0) };
            let left = if cut_left { String::new() } else { format!(" M{},{y0} V{}", x + 1.6, y0 + h) };
            let _ = write!(
                s,
                r##"<path d="{d}" fill="{field}"/><clipPath id="{id}s"><path d="{d}"/></clipPath><g clip-path="url(#{id}s)"><path d="M{},{} H{}{left}" stroke="#000" stroke-opacity=".5" stroke-width="3.2"/><path d="M{},{} H{}" stroke="#000" stroke-opacity=".18" stroke-width="2"/></g><path d="M{},{} H{}{right}" stroke="#fff" stroke-opacity=".45" stroke-width="1.1"/>"##,
                x - 2.0,
                y0 + 1.6,
                x + w + 2.0,
                x - 2.0,
                y0 + 3.6,
                x + w + 2.0,
                x + 6.0,
                y0 + h + 0.8,
                x + w - 6.0
            );
            (Some(band), Some(band))
        }
        // (no band: its name printed in it)
        Some(&FrameLook::Printed) => return edge(format!(r#"<path d="{d}" fill="none" stroke="{REAR_PRINT}" stroke-opacity=".55" stroke-dasharray="4 3"/>"#)) + &tear,
        Some(&FrameLook::Ridge { band, .. }) => {
            s.push_str(&edge(ridge(&d, &id, panel.map_or("#808080", |p| p.ridge_base()))));
            (Some(band), None)
        }
        _ => {
            s.push_str(&edge(format!(r#"<path d="{d}" fill="none" stroke="rgba(0,0,0,.3)"/>"#)));
            let _ = write!(s, r#"<path d="M{},{} h{}" stroke="rgba(255,255,255,.14)"/>"#, x + 6.0, y0 + h + 0.6, w - 12.0);
            (None, None)
        }
    };
    let acc = band.or(acc);
    if let Some(c) = acc {
        let _ = write!(
            s,
            r#"<clipPath id="{id}"><path d="{d}"/></clipPath><rect x="{}" y="{y0}" width="{}" height="18" fill="{c}" clip-path="url(#{id})"/><path d="M{},{} H{}" stroke="rgba(0,0,0,.35)" clip-path="url(#{id})"/>"#,
            x - 5.0,
            w + 10.0,
            x - 5.0,
            y0 + 18.5,
            x + w + 5.0
        );
        // (its outline: its look's, else its band's colour; none round a ridge)
        if panel.is_none() || outline.is_some() {
            s.push_str(&edge(format!(r#"<path d="{d}" fill="none" stroke="{}" stroke-width="1.2" stroke-linejoin="round" opacity=".9"/>"#, outline.unwrap_or(c))));
        }
    }
    s + &tear
}

/// A cast frame's width (`ridge`).
const RIDGE: f64 = 4.0;

/// A cast frame round an opening whose edge is `d`, outside it, the face inside it as outside it
/// (ON AIR's, docs/design/unit-skins, ridge-ref-2.png): a band of metal the same width all round,
/// `base` (the paint, lighter), its edges crisp (a dark line along each, a light one just inside
/// its outer edge), its hard shadow straight down. Each a stroke along `d` clipped to its outside
/// (`id` names the clip), the band's lines laid over one another from the outside in. (Its slopes
/// shaded across it first, uneven and soft, and small screws in its corners.)
fn ridge(d: &str, id: &str, base: &str) -> String {
    let stroke = |colour: &str, op: f64, half: f64| format!(r#"<path d="{d}" fill="none" stroke="{colour}" stroke-opacity="{op}" stroke-width="{:.2}"/>"#, 2.0 * half);
    format!(
        r##"<defs><clipPath id="{id}r" clip-rule="evenodd"><path d="M-9999,-9999 H9999 V9999 H-9999 Z {d}"/></clipPath></defs><g clip-path="url(#{id}r)"><path d="{d}" fill="none" stroke="#000" stroke-opacity=".45" stroke-width="{:.2}" transform="translate(0,1.3)"/>{}{}{}{}{}{}</g>"##,
        2.0 * RIDGE,
        stroke(base, 1.0, RIDGE),
        stroke("#000", 0.6, RIDGE),
        stroke(base, 1.0, RIDGE - 0.8),
        stroke("#fff", 0.35, RIDGE - 0.95),
        stroke(base, 1.0, RIDGE - 1.65),
        stroke("#000", 0.6, 0.8)
    )
}

/// A look's paint over its colour, the face `w` × `h` (`r` round): brushed aluminium's fine lines,
/// or hammertone's dimples.
fn texture(t: Texture, w: f64, h: f64, r: f64) -> String {
    let clip = format!(r#"<clipPath id="tex"><rect width="{w}" height="{h}" rx="{r}"/></clipPath>"#);
    match t {
        Texture::Plain => String::new(),
        Texture::Brushed => {
            // (lines at three strengths, light and dark, uneven)
            let mut d = [String::new(), String::new(), String::new()];
            let n = (h * 2.2) as usize;
            for k in 0..n {
                let _ = write!(d[k % 3], "M0,{:.2} H{w}", k as f64 / 2.2);
            }
            format!(
                r##"{clip}<g clip-path="url(#tex)" stroke-width=".35"><path d="{}" stroke="#000" stroke-opacity=".07"/><path d="{}" stroke="#fff" stroke-opacity=".09"/><path d="{}" stroke="#fff" stroke-opacity=".05"/></g>"##,
                d[0], d[1], d[2]
            )
        }
        Texture::Hammertone => {
            let (mut light, mut dark) = (String::new(), String::new());
            for k in 0..(w * h / 160.0) as usize {
                // (scattered evenly, no rows: the plastic numbers' sequence)
                let x = (0.5 + k as f64 * 0.754_877_666_2).fract() * w;
                let y = (0.5 + k as f64 * 0.569_840_291_0).fract() * h;
                let r = 2.2 + (k * 7 % 5) as f64 * 0.45;
                let d = if k % 2 == 1 { &mut light } else { &mut dark };
                let _ = write!(d, "M{:.1},{y:.1} a{r:.1},{r:.1} 0 1 0 {:.1},0 a{r:.1},{r:.1} 0 1 0 -{:.1},0", x - r, 2.0 * r, 2.0 * r);
            }
            format!(r##"{clip}<g clip-path="url(#tex)"><path d="{light}" fill="#fff" fill-opacity=".05"/><path d="{dark}" fill="#000" fill-opacity=".05"/></g>"##)
        }
    }
}

/// Walnut cheeks at the ends of a face `w` × `h` (a hi-fi's wooden sides), their grain running
/// down, standing out of the metal: their shadow on it.
fn cheeks(w: f64, h: f64) -> String {
    const CHEEK: f64 = 7.0;
    let cheek = |x0: f64| {
        let mut s = format!(r##"<rect x="{x0}" y="0" width="{CHEEK}" height="{h}" fill="#7a4a2c"/>"##);
        for k in 0..11 {
            let x = x0 + 0.4 + k as f64 * (CHEEK - 0.8) / 10.0;
            let _ = write!(
                s,
                r#"<path d="M{x:.2},0 C{:.2},{:.0} {:.2},{:.0} {:.2},{h}" stroke="{}" stroke-opacity=".45" stroke-width=".45" fill="none"/>"#,
                x + 0.5,
                h * 0.3,
                x - 0.6,
                h * 0.65,
                x + 0.2,
                if k % 2 == 1 { "#3d200f" } else { "#a06a43" }
            );
        }
        s
    };
    format!(
        r##"<rect x="{CHEEK}" y="0" width="3" height="{h}" fill="#000" opacity=".25"/><rect x="{}" y="0" width="3" height="{h}" fill="#000" opacity=".12"/>{}{}<path d="M{},0 V{h} M{},0 V{h}" stroke="#000" stroke-opacity=".55"/><path d="M{},0 V{h} M{},0 V{h}" stroke="#fff" stroke-opacity=".12"/>"##,
        w - CHEEK - 3.0,
        cheek(0.0),
        cheek(w - CHEEK),
        CHEEK + 0.5,
        w - CHEEK - 0.5,
        CHEEK - 0.4,
        w - CHEEK + 0.4
    )
}

/// A badge the name `t` (at `x`, on the title's baseline) stands on, out of the face, `fill`: its
/// hard shadow straight down, between it and the screen's frame under it (so it stands above that
/// frame, not level with it), its bevel (docs/design/unit-skins).
fn badge(x: f64, t: &str, fill: &str) -> String {
    let tw = text::width(text::BLACK, t, TITLE, 0.0);
    let (bx, by, bw, bh) = (x - 6.0, TITLE_Y - 13.2, tw + 12.0, 16.0);
    format!(
        r##"<rect x="{bx}" y="{}" width="{bw}" height="{bh}" rx="2.5" fill="#000" opacity=".65"/><rect x="{bx}" y="{by}" width="{bw}" height="{bh}" rx="2.5" fill="{fill}"/><path d="M{},{} H{}" stroke="#fff" stroke-opacity=".35" stroke-width=".8"/><path d="M{},{} H{}" stroke="#000" stroke-opacity=".4" stroke-width=".8"/>"##,
        by + 2.2,
        bx + 2.5,
        by + 0.6,
        bx + bw - 2.5,
        bx + 2.5,
        by + bh - 0.5,
        bx + bw - 2.5
    )
}

/// The screen's frame on a face whose screen starts at `x0`: its black bezel (every face's), that
/// bezel sunk in the face (a shadow round it, the face lit under it), or a cast ridge hugging the
/// glass instead of it (its look's `ScreenFrame`).
fn screen_frame(panel: Option<&Panel>, x0: f64) -> String {
    let bezel = format!(r##"<rect x="{}" y="{}" width="{}" height="{}" rx="4" fill="#111214"/>"##, x0 - 1.5, LCD_Y - 3.0, IDW + 3.0, LCD_H + 6.0);
    let (ix, iw) = (x0 + 1.5, IDW - 3.0);
    match panel.map_or(ScreenFrame::Bezel, |p| p.screen) {
        ScreenFrame::Bezel => bezel,
        ScreenFrame::Sunk => format!(
            r##"<rect x="{}" y="{}" width="{}" height="{}" rx="4" fill="#000" opacity=".22"/><path d="M{},{} H{}" stroke="#fff" stroke-opacity=".3"/>{bezel}"##,
            ix - 5.0,
            LCD_Y - 5.0,
            iw + 10.0,
            LCD_H + 10.0,
            ix - 1.0,
            LCD_Y + LCD_H + 4.6,
            ix + iw + 1.0
        ),
        ScreenFrame::Plate => String::new(),
        ScreenFrame::Ridge => {
            // (round the glass, no gap between: under it, the keys' row)
            let (rx, ry, rw, rh, c) = (ix, LCD_Y, iw, LCD_H, 2.0);
            let d = format!("M{},{ry} H{} a{c},{c} 0 0 1 {c},{c} V{} a{c},{c} 0 0 1 -{c},{c} H{} a{c},{c} 0 0 1 -{c},-{c} V{} a{c},{c} 0 0 1 {c},-{c} Z", rx + c, rx + rw - c, ry + rh - c, rx + c, ry + c);
            ridge(&d, "scr", panel.map_or("#808080", |p| p.ridge_base()))
        }
    }
}

/// The rack's free unit under its last device (ADR 0033, docs/design/add-unit, variant D): no
/// panel, the rack's dark as it is; its outline in dashed lines, two more where a device's ears
/// end; ADD DEVICE ▾ in its middle, a dark key as those under a screen (`held`: down). An SVG
/// document `w` wide, a unit high.
pub fn free_unit(w: f64, rail: f64, held: bool) -> String {
    let h = RACK_U - RACK_GAP;
    // (inside the rails: `rail` is how far in from the unit's edge a rail reaches)
    let (x0, x1) = (rail + 4.0, w - rail - 4.0);
    let [kx, ky, kw, kh] = free_unit_key(w);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" font-family="Noto Sans" font-weight="bold"><defs>{GKEY}</defs><rect x="{x0}" y="4" width="{}" height="{}" rx="4" fill="none" stroke="#4a4c50" stroke-width="1.2" stroke-dasharray="6 5"/><path d="M{},14 v{} M{},14 v{}" stroke="#3a3c40" stroke-dasharray="2 4"/>{}</svg>"##,
        x1 - x0,
        h - 8.0,
        x0 + 40.0,
        h - 28.0,
        x1 - 40.0,
        h - 28.0,
        key_hole([kx, ky, kw, kh]) + &dark_face([kx, ky, kw, kh], DarkKey::Add, DarkKey::Add.label(), held)
    )
}

/// ADD DEVICE ▾ on the free unit (x, y, w, h), from its top left.
pub fn free_unit_key(w: f64) -> [f64; 4] {
    let (kw, kh) = (150.0, 20.0);
    [(w - kw) / 2.0, (RACK_U - RACK_GAP - kh) / 2.0, kw, kh]
}

/// The amber of what is lit: a knob's pointer, a switch's position, a value.
const AMBER: &str = "#ffb02e";

/// A knob's gradient (`knob`'s `gVol`), for a picture's defs.
const GVOL: &str = r##"<radialGradient id="gVol" cx=".38" cy=".3" r=".8"><stop offset="0" stop-color="#5a5b5f"/><stop offset="1" stop-color="#151618"/></radialGradient>"##;

/// A block's picture as an SVG document, from `x` `w` wide, `MIX_Y` down and `MIX_H` high: the
/// knobs' gradient in its defs, and the keys' glass with `glass`.
fn block_svg(x: f64, w: f64, body: &str, glass: bool) -> String {
    format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{MIX_H}" viewBox="{x} {MIX_Y} {w} {MIX_H}"><defs>{GVOL}{}</defs>{body}</svg>"##, if glass { super::mixer::glass_defs() } else { "" })
}

/// A rule down a frame at `x`, in the frame's own colour (`edge`), as far from the band as from
/// its bottom (`RULE`).
fn rule(x: f64, edge: &str) -> String {
    format!(r#"<path d="M{x},{} V{}" stroke="{edge}" stroke-width="1.2" stroke-opacity=".9"/>"#, RULE.0, RULE.1)
}

/// What is drawn as on the top unit, moved down to its own (`oy` down).
fn on_unit(s: String, oy: f64) -> String {
    if oy != 0.0 { format!(r#"<g transform="translate(0,{oy})">{s}</g>"#) } else { s }
}

/// A big or small knob (`r`) at its centre with its shadow (`lift`), its pointer 0…1 of its way
/// (`at`), and what it is at under it; printed in `print`, its pointer `pointer`.
fn knob_pic(s: &mut String, (cx, cy): (f64, f64), r: f64, lift: f64, at: f64, value: &str, (print, pointer): (&str, &str)) {
    s.push_str(&knob_shadow(cx, cy, r, lift));
    s.push_str(&knob_with(cx, cy, r, -135.0 + 270.0 * at.clamp(0.0, 1.0), pointer));
    s.push_str(&SMALL.text(cx, KEY_ROW + 2.8, print, "middle", value));
}

/// A big knob's printed scale round its centre (its ends longer), its ends' words (`ends`) by
/// them, and its name on the band.
fn knob_scale(s: &mut String, (cx, cy): (f64, f64), (lo, hi): (&str, &str), name: &str, print: &str, band: &str) {
    for i in 0..=12 {
        let a = -135.0 + 22.5 * i as f64;
        let end = i == 0 || i == 12;
        let _ = write!(s, r#"<path d="M{} L{}" stroke="{print}" stroke-width="{}" opacity="{}"/>"#, polar(cx, cy, a, KNOB_BIG + 3.5), polar(cx, cy, a, KNOB_BIG + if end { 7.0 } else { 5.5 }), if end { 1.4 } else { 0.9 }, if end { 1.0 } else { 0.6 });
    }
    knob_ends(s, (cx, cy), (lo, hi), print);
    s.push_str(&SECTION.text(cx, 31.0, band, "middle", name));
}

/// A big knob's ends' words (`ends`) by its scale's ends.
fn knob_ends(s: &mut String, (cx, cy): (f64, f64), (lo, hi): (&str, &str), print: &str) {
    let (lx, ly) = polar_xy(cx, cy, -135.0, KNOB_BIG + 9.0);
    let (hx, hy) = polar_xy(cx, cy, 135.0, KNOB_BIG + 9.0);
    s.push_str(&SMALL.text(lx + 1.0, ly + 7.0, print, "end", lo));
    s.push_str(&SMALL.text(hx - 1.0, hy + 7.0, print, "start", hi));
}

/// A dark key under a device's screen, or ADD DEVICE (ADR 0039): its hole (`key_hole`), its cap
/// and what is on it (`dark_face`; docs/design/keys, 2026-12-02; a flat cap outlined light first).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DarkKey {
    Hide,
    Profile,
    Port,
    Remove,
    /// an ON AIR's key (ADR 0036)
    Hotkey,
    /// ADD DEVICE ▾ on the rack's free unit (ADR 0033): not a device's
    Add,
}

impl DarkKey {
    pub const ALL: [DarkKey; 5] = [DarkKey::Hide, DarkKey::Profile, DarkKey::Port, DarkKey::Remove, DarkKey::Hotkey];

    /// What it says (HIDE an eye struck through; an ON AIR's key its key's name, `hotkey_pic`).
    pub fn label(self) -> &'static str {
        match self {
            DarkKey::Hide | DarkKey::Hotkey => "",
            DarkKey::Profile => "PROFILE",
            DarkKey::Port => "PORT",
            DarkKey::Remove => "REMOVE",
            DarkKey::Add => "ADD DEVICE ▾",
        }
    }
}

impl Geometry {
    /// Where its dark key `k` is (x, y, w, h), if it has it.
    pub fn dark_key(&self, k: DarkKey) -> Option<[f64; 4]> {
        match k {
            DarkKey::Hide => Some(self.hide).filter(|r| r[2] > 0.0),
            DarkKey::Profile => self.profile,
            DarkKey::Port => self.port,
            DarkKey::Remove => self.remove,
            DarkKey::Hotkey => self.hotkey,
            DarkKey::Add => None,
        }
    }
}

/// A dark key's cap and what is on it (`label`; HIDE's eye; PROFILE's and PORT's ▾, their lists),
/// up or down (`held`: its cap lower and darker, what is on it a little lower).
fn dark_face(r: [f64; 4], k: DarkKey, label: &str, held: bool) -> String {
    let [x, y, w, h] = r;
    let dy = if held { 0.7 } else { 0.0 };
    let ink = "#e6e7e8";
    let mut s = key_face(r, held);
    match k {
        DarkKey::Hide => {
            // an eye struck through
            let (ex, ey) = (x + w / 2.0, y + h / 2.0 + dy);
            let _ = write!(
                s,
                r##"<path d="M{},{ey} q6,-6 12,0 q-6,6 -12,0z" fill="none" stroke="{ink}" stroke-width="1.1"/><circle cx="{ex}" cy="{ey}" r="1.7" fill="{ink}"/><path d="M{},{} L{},{}" stroke="#25282b" stroke-width="2.6"/><path d="M{},{} L{},{}" stroke="{ink}" stroke-width="1.1"/>"##,
                ex - 6.0,
                ex - 5.5, ey + 4.5, ex + 5.5, ey - 4.5,
                ex - 5.5, ey + 4.5, ex + 5.5, ey - 4.5
            );
        }
        DarkKey::Profile | DarkKey::Port => {
            // a small arrow after it, as the SPLIT switches'
            let tx = x + w / 2.0 - 3.0;
            s.push_str(&SWITCH.text(tx, y + h / 2.0 + 2.8 + dy, ink, "middle", label));
            let _ = write!(s, r##"<path d="M{},{} l3.2,0 l-1.6,2.2 z" fill="{ink}"/>"##, tx + SWITCH.width(label) / 2.0 + 3.0, y + h / 2.0 - 1.0 + dy);
        }
        DarkKey::Remove | DarkKey::Hotkey | DarkKey::Add => s.push_str(&SWITCH.text(x + w / 2.0, y + h / 2.0 + 2.8 + dy, ink, "middle", label)),
    }
    s
}

/// A dark key under a screen held down (`k` at `r`, saying `label`), as an SVG document covering
/// it, over the face's: drawn while it is held.
pub fn dark_key_pic(r: [f64; 4], k: DarkKey, label: &str) -> String {
    let [x, y, w, h] = r;
    format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{x} {y} {w} {h}" font-family="Noto Sans" font-weight="bold"><defs>{GKEY}</defs>{}</svg>"##, dark_face(r, k, label, true))
}

/// A dark key's hole in the panel, a little bigger than its cap, the panel's lip under it catching
/// the light.
fn key_hole([x, y, w, h]: [f64; 4]) -> String {
    format!(
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="3.6" fill="#08090a"/><path d="M{},{} H{}" stroke="#fff" stroke-opacity=".09" stroke-width=".8"/>"##,
        x - 1.3,
        y - 1.3,
        w + 2.6,
        h + 2.6,
        x + 2.0,
        y + h + 2.2,
        x + w - 2.0
    )
}

/// A dark key's cap: its face lighter at the top than at the bottom (`gKey`), its top edge lit,
/// its bottom edge dark; held down (`held`), sunk in its hole: darker (`gKeyDown`), its top edge
/// in shadow, its bottom edge catching the light.
fn key_face([x, y, w, h]: [f64; 4], held: bool) -> String {
    let (fill, top, bottom) = if held { ("gKeyDown", ("#000", ".55"), ("#fff", ".1")) } else { ("gKey", ("#fff", ".2"), ("#000", ".45")) };
    format!(
        r##"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="2.8" fill="url(#{fill})"/><path d="M{},{} H{}" stroke="{}" stroke-opacity="{}" stroke-width=".8"/><path d="M{},{} H{}" stroke="{}" stroke-opacity="{}" stroke-width=".8"/>"##,
        x + 2.6,
        y + 0.55,
        x + w - 2.6,
        top.0,
        top.1,
        x + 2.6,
        y + h - 0.5,
        x + w - 2.6,
        bottom.0,
        bottom.1
    )
}

/// A dark key's gradients, up and held down (`key_face`), for a document's defs.
const GKEY: &str = r##"<linearGradient id="gKey" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2d3034"/><stop offset="1" stop-color="#1a1d20"/></linearGradient><linearGradient id="gKeyDown" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#16181b"/><stop offset="1" stop-color="#202326"/></linearGradient>"##;

/// A vertical lever switch (a WAVEMAKER's RANGE and WAVE, an AMBIENCE's scene, an ON AIR's MODE,
/// its NOTICE's sound): its slot's x, and its positions' heights, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lever<const N: usize> {
    pub x: f64,
    pub ys: [f64; N],
}

/// A position's little picture: its index, its left and middle, its ink and opacity.
type Glyph = fn(usize, f64, f64, &str, f64) -> String;

/// How a lever switch's positions are printed and found: the tick's length, the name's x from the
/// slot and its baseline from the position, a little picture after it (its x from the slot), and
/// how far right of the slot and above or below a position a click finds it.
struct LeverLook {
    tick: f64,
    name_dx: f64,
    name_dy: f64,
    glyph: Option<(f64, Glyph)>,
    reach: f64,
    half: f64,
}

const RANGE_LOOK: LeverLook = LeverLook { tick: 5.0, name_dx: 16.0, name_dy: 2.8, glyph: None, reach: 58.0, half: 9.0 };
const WAVE_LOOK: LeverLook = LeverLook { tick: 6.0, name_dx: 18.0, name_dy: 2.8, glyph: Some((62.0, wave_glyph)), reach: 82.0, half: 6.5 };
const SCENE_LOOK: LeverLook = LeverLook { tick: 5.0, name_dx: 16.0, name_dy: 2.6, glyph: Some((66.0, scene_glyph)), reach: 84.0, half: 5.25 };
const MODE_LOOK: LeverLook = LeverLook { tick: 5.0, name_dx: 16.0, name_dy: 2.8, glyph: None, reach: 52.0, half: 10.0 };
const SOUND_LOOK: LeverLook = LeverLook { tick: 5.0, name_dx: 16.0, name_dy: 2.6, glyph: Some((70.0, sound_glyph)), reach: 90.0, half: 5.5 };
const GROUP_LOOK: LeverLook = LeverLook { tick: 5.0, name_dx: 16.0, name_dy: 2.6, glyph: None, reach: 66.0, half: 5.25 };
/// (PRESET's names are on its window, beside it: a click there finds them too)
const PRESET_LOOK: LeverLook = LeverLook { tick: 5.0, name_dx: 16.0, name_dy: 2.6, glyph: None, reach: 94.0, half: 7.0 };

impl<const N: usize> Lever<N> {
    /// Its slot, printed on the face.
    fn slot(&self) -> String {
        let (x, top, bottom) = (self.x, self.ys[0], self.ys[N - 1]);
        format!(
            r##"<rect x="{}" y="{}" width="8" height="{}" rx="4" fill="#0b0c0d"/><path d="M{},{} v{}" stroke="#000" stroke-opacity=".5"/><path d="M{},{} v{}" stroke="#fff" stroke-opacity=".12"/>"##,
            x - 4.0,
            top - 5.0,
            bottom - top + 10.0,
            x - 2.5,
            top - 3.0,
            bottom - top + 6.0,
            x + 3.5,
            top - 3.0,
            bottom - top + 6.0
        )
    }

    /// Its positions, each named (`names`) in `print`, the one it is at (`at`) lit in `lit`, and
    /// its lever there.
    fn pic(&self, at: usize, names: [&str; N], (print, lit): (&str, &str), look: &LeverLook) -> String {
        let mut s = String::new();
        for (k, &y) in self.ys.iter().enumerate() {
            let on = k == at;
            let ink = if on { lit } else { print };
            let op = if on { 1.0 } else { 0.7 };
            let _ = write!(s, r#"<path d="M{},{y} h{}" stroke="{ink}" stroke-width="{}" opacity="{op}"/>"#, self.x + 8.0, look.tick, if on { 1.4 } else { 0.9 });
            s.push_str(&SMALL.text(self.x + look.name_dx, y + look.name_dy, ink, "start", names[k]));
            if let Some((dx, glyph)) = look.glyph {
                s.push_str(&glyph(k, self.x + dx, y, ink, op));
            }
        }
        let (x, ly) = (self.x, self.ys[at.min(N - 1)]);
        let _ = write!(
            s,
            r##"<rect x="{}" y="{}" width="18" height="10" rx="2" fill="#000" opacity=".5"/><rect x="{}" y="{}" width="18" height="10" rx="2" fill="url(#gVol)" stroke="#0c0c0d"/><path d="M{},{ly} h12" stroke="{AMBER}" stroke-width="1.4"/>"##,
            x - 8.2,
            ly - 3.4,
            x - 9.0,
            ly - 5.0,
            x - 6.0
        );
        s
    }

    /// The position at (lx, ly) on its unit.
    fn hit(&self, lx: f64, ly: f64, look: &LeverLook) -> Option<usize> {
        if lx < self.x - 10.0 || lx > self.x + look.reach {
            return None;
        }
        self.ys.iter().position(|y| (ly - y).abs() <= look.half)
    }
}

/// A WAVEMAKER's block (ADR 0032, docs/design/testtone, freq-3.png), before its OUT: FREQ (its
/// values round the knob, beside their ticks; what it is at under it), RANGE (a switch of three
/// decades), WAVE (a switch of five waves, each named, its picture beside its name).
pub const GEN_W: f64 = 310.0;

/// Where a WAVEMAKER's block has its parts, on its unit (`y` down: add it for the face).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GenGeo {
    pub x: f64,
    pub y: f64,
    /// FREQ's knob's centre
    pub knob: (f64, f64),
    /// RANGE's switch (`wave::RANGES`' order), WAVE's (`wave::WAVES`' order)
    pub range: Lever<3>,
    pub wave: Lever<5>,
}

/// What of a WAVEMAKER's block is where: its knob, a value round it (`wave::stops`' index), a
/// RANGE or a WAVE position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GenHit {
    Knob,
    Stop(usize),
    Range(usize),
    Wave(usize),
}

impl GenGeo {
    fn at(x: f64, y: f64) -> GenGeo {
        GenGeo { x, y, knob: (x + 66.0, 64.0), range: Lever { x: x + 136.0, ys: [54.0, 72.0, 90.0] }, wave: Lever { x: x + 220.0, ys: [48.0, 61.0, 74.0, 87.0, 100.0] } }
    }

    /// What is at (lx, ly) on its unit, with the knob's values for the decade `range`.
    pub fn hit(&self, lx: f64, ly: f64, range: usize) -> Option<GenHit> {
        let (cx, cy) = self.knob;
        if (lx - cx).hypot(ly - cy) <= KNOB_R {
            return Some(GenHit::Knob);
        }
        for (k, (hz, a)) in crate::wave::stops(range).into_iter().enumerate() {
            let (sx, sy) = polar_xy(cx, cy, a, 26.0);
            let w = SMALL.width(&crate::wave::stop_text(hz)) + 4.0;
            let x0 = if a < -5.0 { sx - w } else if a > 5.0 { sx } else { sx - w / 2.0 };
            if lx >= x0 - 2.0 && lx <= x0 + w + 2.0 && (ly - (sy + 0.5)).abs() <= 6.0 {
                return Some(GenHit::Stop(k));
            }
        }
        if let Some(k) = self.range.hit(lx, ly, &RANGE_LOOK) {
            return Some(GenHit::Range(k));
        }
        self.wave.hit(lx, ly, &WAVE_LOOK).map(GenHit::Wave)
    }
}

/// The printed part of a WAVEMAKER's block: the frame's name and its blocks' names on the band,
/// the rules between FREQ, RANGE, WAVE and its OUT, FREQ's scale, the two switches' slots. (The
/// knob, its values, what it is at, and where the switches are, are a picture of their own,
/// `gen_pic`.)
fn gen_panel(g: &GenGeo, name: &str, edge: &str, band: &str) -> String {
    let mut s = SECTION.text(g.x + 9.0, 31.0, band, "start", name);
    s.push_str(&SECTION.text(g.knob.0, 31.0, band, "middle", "FREQ"));
    s.push_str(&SECTION.text(g.range.x + 22.0, 31.0, band, "middle", "RANGE"));
    s.push_str(&SECTION.text(g.wave.x + 34.0, 31.0, band, "middle", "WAVE"));
    s += &(rule(g.x + 118.0, edge) + &rule(g.x + 198.0, edge) + &rule(g.x + GEN_W, edge));
    s += &g.range.slot();
    s += &g.wave.slot();
    on_unit(s, g.y)
}

/// A wave's little picture, 16 wide and 5 high, its middle at (x, y): a period and a half of it.
fn wave_glyph(w: usize, x: f64, y: f64, ink: &str, op: f64) -> String {
    let h = 2.5;
    let pts: Vec<(f64, f64)> = match w {
        0 => (0..=32).map(|i| (x + 16.0 * i as f64 / 32.0, y - h * (i as f64 / 32.0 * 3.0 * std::f64::consts::PI).sin())).collect(),
        1 => vec![(x, y + h), (x, y - h), (x + 5.3, y - h), (x + 5.3, y + h), (x + 10.6, y + h), (x + 10.6, y - h), (x + 16.0, y - h)],
        2 => vec![(x, y + h), (x + 5.3, y - h), (x + 5.3, y + h), (x + 10.6, y - h), (x + 10.6, y + h), (x + 16.0, y - h)],
        // the noises: white jumps every step, pink wanders (fixed, so the picture stays put)
        3 => [0.3, -0.9, 0.7, -0.2, 0.95, -0.6, 0.1, -0.85, 0.5, 0.9, -0.4, 0.2, -0.95, 0.6, -0.1, 0.8, -0.5].iter().enumerate().map(|(i, v)| (x + i as f64, y - h * v)).collect(),
        _ => [0.1, 0.3, 0.2, 0.5, 0.4, 0.1, -0.2, -0.1, -0.4, -0.3, -0.5, -0.2, 0.0, 0.2, 0.1, 0.3, 0.2].iter().enumerate().map(|(i, v)| (x + i as f64, y - h * v)).collect(),
    };
    let d: Vec<String> = pts.iter().map(|(px, py)| format!("{px:.2},{py:.2}")).collect();
    format!(r#"<path d="M{}" fill="none" stroke="{ink}" stroke-width="1" stroke-linejoin="round" opacity="{op}"/>"#, d.join(" L"))
}

/// A WAVEMAKER's knob (0…1 of its way across the decade `range`), its values round it (the one
/// it is at lit), what it is at under it (`hz`), and the RANGE and WAVE switches where they are
/// (their position lit), as an SVG document covering its block (`MIX_Y` down, `MIX_H` high):
/// drawn again as they change, without the face. FREQ dimmed for a noise (no pitch).
pub fn gen_pic(g: &GenGeo, at: f64, hz: f32, range: usize, wave: usize, inks: Inks) -> String {
    let (print, lit) = (inks.print, inks.lit);
    let mut f = String::new();
    let (cx, cy) = g.knob;
    let stops = crate::wave::stops(range);
    for i in 0..=12 {
        let a = -135.0 + 22.5 * i as f64;
        let stop = stops.iter().find(|(_, sa)| (sa - a).abs() < 0.1);
        let on = stop.is_some_and(|(shz, _)| (shz - hz).abs() < 0.5);
        let _ = write!(
            f,
            r#"<path d="M{} L{}" stroke="{}" stroke-width="{}" opacity="{}"/>"#,
            polar(cx, cy, a, 17.5),
            polar(cx, cy, a, if stop.is_some() { 21.0 } else { 19.5 }),
            if on { lit } else { print },
            if on { 1.4 } else { 0.9 },
            if on { 1.0 } else { 0.6 }
        );
    }
    for (shz, a) in stops {
        let on = (shz - hz).abs() < 0.5;
        let (lx, ly) = polar_xy(cx, cy, a, 26.0);
        let anchor = if a < -5.0 { "end" } else if a > 5.0 { "start" } else { "middle" };
        f.push_str(&SMALL.text(lx, ly + 2.8, if on { lit } else { print }, anchor, &crate::wave::stop_text(shz)));
    }
    knob_pic(&mut f, g.knob, KNOB_BIG, 2.5, at, &crate::wave::hz_text(hz), (print, inks.pointer));
    let mut s = if wave >= 3 { format!(r#"<g opacity=".35">{f}</g>"#) } else { f };
    s += &g.range.pic(range, crate::wave::RANGES.map(|r| r.2), (print, lit), &RANGE_LOOK);
    s += &g.wave.pic(wave, crate::wave::WAVES, (print, lit), &WAVE_LOOK);
    block_svg(g.x, GEN_W, &s, false)
}

/// An AMBIENCE's block (ADR 0034, docs/design/ambience, a.png), before its OUT: the scene on a
/// vertical switch (each named, its picture beside its name), then INTENSITY, TONE and WIDTH (their
/// names on the band, their ends round them, what they are at under them).
pub const AMB_W: f64 = 112.0 + 3.0 * 90.0;

/// Where an AMBIENCE's block has its parts, on its unit (`y` down: add it for the face).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AmbGeo {
    pub x: f64,
    pub y: f64,
    /// the scene switch (`ambience::SCENES`' order)
    pub scene: Lever<6>,
    /// INTENSITY, TONE, WIDTH: their centres
    pub knobs: [(f64, f64); 3],
}

/// What of an AMBIENCE's block is where: a scene's position, a knob (`ambience::KNOBS`' index).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AmbHit {
    Scene(usize),
    Knob(usize),
}

impl AmbGeo {
    fn at(x: f64, y: f64) -> AmbGeo {
        AmbGeo { x, y, scene: Lever { x: x + 20.0, ys: std::array::from_fn(|k| 46.0 + 10.5 * k as f64) }, knobs: std::array::from_fn(|k| (x + 157.0 + 90.0 * k as f64, 60.0)) }
    }

    /// What is at (lx, ly) on its unit.
    pub fn hit(&self, lx: f64, ly: f64) -> Option<AmbHit> {
        if let Some(k) = self.knobs.iter().position(|(cx, cy)| (lx - cx).hypot(ly - cy) <= KNOB_R) {
            return Some(AmbHit::Knob(k));
        }
        self.scene.hit(lx, ly, &SCENE_LOOK).map(AmbHit::Scene)
    }
}

/// The printed part of an AMBIENCE's block: the frame's name and the knobs' names on the band, the
/// rules before the knobs and before its OUT, the switch's slot, the knobs' scales and ends. (The
/// switch's positions and lever, the knobs and what they are at, are a picture of their own,
/// `amb_pic`.)
fn amb_panel(a: &AmbGeo, name: &str, print: &str, edge: &str, band: &str) -> String {
    let mut s = SECTION.text(a.x + 9.0, 31.0, band, "start", name);
    s += &(rule(a.x + 112.0, edge) + &rule(a.x + AMB_W, edge));
    s += &a.scene.slot();
    for (n, &c) in a.knobs.iter().enumerate() {
        knob_scale(&mut s, c, crate::ambience::KNOB_ENDS[n], crate::ambience::KNOBS[n], print, band);
    }
    on_unit(s, a.y)
}

/// A scene's little picture, 16 wide and about 6 high, its middle at y (`ambience::SCENES`' order).
fn scene_glyph(k: usize, x: f64, y: f64, ink: &str, op: f64) -> String {
    let st = format!(r#"fill="none" stroke="{ink}" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" opacity="{op}""#);
    match k {
        // WIND: two gusts, lines curling at their ends
        0 => format!(r#"<path d="M{x},{} h10 a2,2 0 1 0 -2,-2" {st}/><path d="M{},{} h11 a1.8,1.8 0 1 1 -1.8,1.8" {st}/>"#, y - 1.5, x + 2.0, y + 2.0),
        // SEA: a wave rolling over the water
        1 => {
            let pts: Vec<String> = (0..=24).map(|i| format!("{:.2},{:.2}", x + 16.0 * i as f64 / 24.0, y + 1.2 - 2.2 * (i as f64 / 24.0 * std::f64::consts::TAU).sin())).collect();
            format!(r#"<polyline points="{}" {st}/><path d="M{x},{} h16" {st} stroke-dasharray="2 2"/>"#, pts.join(" "), y + 3.5)
        }
        // RAIN: falling drops
        2 => (0..4).map(|i| format!(r#"<path d="M{},{} l-1.5,3.5" {st}/>"#, x + 2.0 + 4.0 * i as f64, y - 3.0 + (i % 2) as f64 * 1.5)).collect(),
        // STREAM: bubbles
        3 => [(2.5, 1.0, 1.6), (7.5, -1.0, 2.2), (13.0, 1.2, 1.4)].iter().map(|(cx, cy, r)| format!(r#"<circle cx="{}" cy="{}" r="{r}" {st}/>"#, x + cx, y + cy)).collect(),
        // FIRE: a flame
        4 => format!(r#"<path d="M{},{} c-5,0 -5,-4 -1,-7 c0,2 1,3 2,3 c0,-2 1,-3 2,-4 c2,3 2,8 -3,8 Z" {st}/>"#, x + 8.0, y + 3.5),
        // CRICKETS: chirps, short bursts of a pulse
        _ => (0..3).map(|k| format!(r#"<path d="M{},{y} l.6,-2.5 l.6,2.5 l.6,-2.5 l.6,2.5 l.6,-2.5" {st}/>"#, x + 1.0 + 5.5 * k as f64)).collect(),
    }
}

/// An AMBIENCE's switch where it is (its position lit, its lever there) and its knobs (0…1 of
/// their way) with what they are at under them, as an SVG document covering its block (`MIX_Y`
/// down, `MIX_H` high): drawn again as they change, without the face.
pub fn amb_pic(a: &AmbGeo, scene: usize, at: [f64; 3], text: &[String; 3], inks: Inks) -> String {
    let mut s = a.scene.pic(scene, crate::ambience::SCENES, (inks.print, inks.lit), &SCENE_LOOK);
    for (k, v) in at.into_iter().enumerate() {
        knob_pic(&mut s, a.knobs[k], KNOB_BIG, 2.5, v, &text[k], (inks.print, inks.pointer));
    }
    block_svg(a.x, AMB_W, &s, false)
}

/// An ON AIR's block (ADR 0036, docs/design/on-air, a.png), after its IN: its sign, TALK under it;
/// TAIL; MODE on a vertical switch.
pub const AIR_W: f64 = 272.0;

/// Where an ON AIR's block has its parts, on its unit (`y` down: add it for the face).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirGeo {
    pub x: f64,
    pub y: f64,
    /// the sign, and TALK under it
    pub sign: [f64; 4],
    pub talk: [f64; 4],
    /// TAIL's knob's centre
    pub tail: (f64, f64),
    /// MODE's switch (`onair::MODES`' order)
    pub mode: Lever<3>,
}

/// What of an ON AIR's block is where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AirHit {
    Talk,
    Tail,
    Mode(usize),
}

impl AirGeo {
    fn at(x: f64, y: f64) -> AirGeo {
        AirGeo { x, y, sign: [x + 12.0, 46.0, 100.0, 26.0], talk: [x + 32.0, 89.0, 60.0, KEY_H], tail: (x + 156.0, 64.0), mode: Lever { x: x + 214.0, ys: [52.0, 72.0, 92.0] } }
    }

    /// What is at (lx, ly) on its unit.
    pub fn hit(&self, lx: f64, ly: f64) -> Option<AirHit> {
        if super::inside(self.talk, lx, ly) {
            return Some(AirHit::Talk);
        }
        if (lx - self.tail.0).hypot(ly - self.tail.1) <= KNOB_R {
            return Some(AirHit::Tail);
        }
        self.mode.hit(lx, ly, &MODE_LOOK).map(AirHit::Mode)
    }
}

/// The printed part of an ON AIR's block: the rules before it (none where it starts a torn frame's
/// part) and between its parts, the sign's bezel and glass, TALK's hole, TAIL's scale and ends and
/// its name on the band, MODE's slot and its name. (The sign's letters, TALK, TAIL's knob and what
/// it is at, MODE's positions and lever are a picture of their own, `air_pic`.)
fn air_panel(a: &AirGeo, print: &str, edge: &str, band: &str, first_rule: bool) -> String {
    let mut s = if first_rule { rule(a.x + 1.0, edge) } else { String::new() };
    s += &(rule(a.x + 124.0, edge) + &rule(a.x + 188.0, edge));
    let [x, y, w, h] = a.sign;
    let _ = write!(s, r##"<rect x="{}" y="{}" width="{}" height="{}" rx="4" fill="#0b0c0d"/><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="3" fill="#160707"/><path d="M{},{} h{}" stroke="#fff" stroke-opacity=".08"/>"##, x - 2.0, y - 2.0, w + 4.0, h + 4.0, x + 2.0, y + 1.5, w - 4.0);
    super::mixer::key_hole(&mut s, a.talk);
    let (cx, cy) = a.tail;
    for i in 0..=8 {
        let ang = -135.0 + 33.75 * i as f64;
        let end = i == 0 || i == 8;
        let _ = write!(s, r#"<path d="M{} L{}" stroke="{print}" stroke-width=".9" opacity="{}"/>"#, polar(cx, cy, ang, KNOB_SMALL + 2.0), polar(cx, cy, ang, KNOB_SMALL + if end { 4.4 } else { 3.4 }), if end { 1.0 } else { 0.6 });
    }
    let (lx, ly) = polar_xy(cx, cy, -135.0, KNOB_SMALL + 7.5);
    let (hx, hy) = polar_xy(cx, cy, 135.0, KNOB_SMALL + 7.5);
    s.push_str(&SWITCH.text(lx, ly + 6.0, print, "end", "0"));
    s.push_str(&SWITCH.text(hx, hy + 6.0, print, "start", "1 s"));
    s.push_str(&SECTION.text(cx, 31.0, band, "middle", "TAIL"));
    s += &a.mode.slot();
    s.push_str(&SECTION.text(a.x + 228.0, 31.0, band, "middle", "MODE"));
    on_unit(s, a.y)
}

/// What an ON AIR's block shows: whether it is heard, TALK lit (its key or TALK held) and down
/// (TALK held), TAIL (0…1) and what it is at, its MODE.
pub struct AirShows<'a> {
    pub heard: bool,
    pub talk_lit: bool,
    pub held: bool,
    pub tail: f64,
    pub tail_text: &'a str,
    pub mode: usize,
}

/// An ON AIR's sign (lit red while it is heard, dark red when not: no glow), TALK (lit blue while
/// held, as CUE's glass; down while `held`), TAIL's knob (0…1 of its way) and what it is at, MODE's
/// position lit and its lever, as an SVG document covering its block (`MIX_Y` down, `MIX_H` high):
/// drawn again as they change, without the face.
pub fn air_pic(a: &AirGeo, on: &AirShows, inks: Inks) -> String {
    let mut s = String::new();
    let [x, y, w, h] = a.sign;
    s.push_str(&Style { size: 15.0, spacing: 2.4 }.text(x + w / 2.0, y + h / 2.0 + 5.4, if on.heard { "#ff3b2f" } else { "#3a1513" }, "middle", "ON AIR"));
    super::mixer::lit_key(&mut s, a.talk, "TALK", "#5fd4ff", on.talk_lit, on.held);
    knob_pic(&mut s, a.tail, KNOB_SMALL, 2.0, on.tail, on.tail_text, (inks.print, inks.pointer));
    s += &a.mode.pic(on.mode, crate::onair::MODES, (inks.print, inks.lit), &MODE_LOOK);
    block_svg(a.x, AIR_W, &s, true)
}

/// An ON AIR's NOTICE's block (ADR 0036, docs/design/on-air, a.png), before its OUT: its SOUND on
/// a vertical switch, each named, its picture beside it.
pub const NOTE_W: f64 = 112.0;

/// Where a NOTICE's switch is, on its unit (`y` down: add it for the face).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoteGeo {
    pub x: f64,
    pub y: f64,
    /// its switch (`onair::SOUNDS`' order)
    pub sound: Lever<5>,
}

impl NoteGeo {
    fn at(x: f64, y: f64) -> NoteGeo {
        NoteGeo { x, y, sound: Lever { x: x + 20.0, ys: std::array::from_fn(|k| 50.0 + 11.0 * k as f64) } }
    }

    /// The sound's position at (lx, ly) on its unit.
    pub fn hit(&self, lx: f64, ly: f64) -> Option<usize> {
        self.sound.hit(lx, ly, &SOUND_LOOK)
    }
}

/// The printed part of a NOTICE's block: the frame's name on the band, the switch's slot, the rule
/// before its OUT. (Its positions and lever: `note_pic`.)
fn note_panel(a: &NoteGeo, name: &str, edge: &str, band: &str) -> String {
    let mut s = SECTION.text(a.x + 9.0, 31.0, band, "start", name);
    s += &rule(a.x + NOTE_W, edge);
    s += &a.sound.slot();
    on_unit(s, a.y)
}

/// A NOTICE sound's little picture, 16 wide and about 6 high, its middle at y: what it does in time.
fn sound_glyph(k: usize, x: f64, y: f64, ink: &str, op: f64) -> String {
    let st = format!(r#"fill="none" stroke="{ink}" stroke-width="1" stroke-linecap="round" stroke-linejoin="round" opacity="{op}""#);
    match k {
        // CLICK: a tick on air, one off
        0 => format!(r#"<path d="M{x},{y} h3 l1,-3 l1,6 l1,-3 h5 l1,-2 l1,4 l1,-2 h2" {st}/>"#),
        // SQUELCH: a rush of noise off air, dying away
        1 => {
            let pts = [(0.0, 0.0), (2.0, 0.0), (3.0, -3.0), (4.0, 3.0), (5.0, -3.0), (6.0, 2.6), (7.0, -2.4), (8.0, 2.0), (9.0, -1.6), (10.0, 1.2), (11.0, -0.8), (12.0, 0.5), (13.0, -0.3), (16.0, 0.0)];
            let d: Vec<String> = pts.iter().map(|(px, py)| format!("{:.1},{:.1}", x + px, y + py)).collect();
            format!(r#"<path d="M{}" {st}/>"#, d.join(" L"))
        }
        // ROGER: a beep at the end
        2 => format!(r#"<path d="M{x},{y} h9 v-3 h4 v3 h3" {st}/>"#),
        // QUINDAR: a tone at the start, a tone at the end
        3 => format!(r#"<path d="M{x},{y} v-3 h3 v3 h7 v-3 h3 v3 h3" {st}/>"#),
        // BLIP: two soft notes
        _ => format!(r#"<circle cx="{}" cy="{y}" r="1.4" {st}/><circle cx="{}" cy="{y}" r="1.4" {st}/>"#, x + 5.0, x + 11.0),
    }
}

/// A NOTICE's switch where it is: its sound lit, its lever there, as an SVG document covering its
/// block (`MIX_Y` down, `MIX_H` high): drawn again as it changes, without the face.
pub fn note_pic(a: &NoteGeo, sound: usize, inks: Inks) -> String {
    block_svg(a.x, NOTE_W, &a.sound.pic(sound, crate::onair::SOUNDS, (inks.print, inks.lit), &SOUND_LOOK), false)
}

/// An ON AIR's key under its screen: a dark key, as REMOVE, saying KEY: and the key's name (SET
/// while it has none; KEY printed outside it first), as an SVG document covering it: drawn again as
/// it changes.
pub fn hotkey_pic(r: [f64; 4], key: &str, held: bool) -> String {
    let [x, y, w, h] = r;
    let mut t = format!("KEY: {}", if key.is_empty() { "SET".to_owned() } else { key.to_uppercase() });
    while SWITCH.width(&t) > w - 10.0 && t.chars().count() > 4 {
        let mut c: Vec<char> = t.trim_end_matches('…').chars().collect();
        c.pop();
        t = c.into_iter().collect::<String>() + "…";
    }
    // (its hole is the face's, `face`: this is its cap, up or held down)
    format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{x} {y} {w} {h}" font-family="Noto Sans" font-weight="bold"><defs>{GKEY}</defs>{}</svg>"##, dark_face(r, DarkKey::Hotkey, &t, held))
}

/// A MIMIC's block (docs/design/mimic, a.png): two pieces after its input, each whole on a unit:
/// GROUP and PRESET (two vertical switches, PRESET's names on an amber window beside it, the
/// chosen one dark on amber, as a radio's band switch and its dial); then AMOUNT, CHARACTER, MIX
/// (their names on the band, their ends round them, what they are at under them; CHARACTER's ends
/// and name its character's own: 90 apart, as AMBIENCE's, so its ends have room beside theirs).
pub const MIM_W: f64 = 202.0;
pub const MIM_KNOBS_W: f64 = 270.0;

/// The ink on the amber window, and a chosen name's on it (as the LCD's).
const LCD_INK: &str = "#3a2408";
const LCD_LIT: &str = "#ffb956";

/// Where a MIMIC's block has its parts. GROUP and PRESET are on the unit `y` down, its knobs on the
/// unit `ky` down (the same, or the next when the frame is torn between them); the points are on
/// their unit (add its offset for the face).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MimGeo {
    pub x: f64,
    pub y: f64,
    /// GROUP's switch (`mimic::GROUPS`' order), PRESET's (its group's four)
    pub group: Lever<5>,
    pub preset: Lever<4>,
    /// PRESET's window (x, y, w, h)
    pub window: [f64; 4],
    /// the knobs' piece, from `kx` on the unit `ky` down; AMOUNT's, CHARACTER's and MIX's centres
    pub kx: f64,
    pub ky: f64,
    pub knobs: [(f64, f64); 3],
    /// BYPASS on the frame's band, over OUT's jacks (docs/design/mimic, e.png): on the face (its
    /// unit's offset in it), set once OUT is placed (`mim_bypass`)
    pub bypass: [f64; 4],
}

/// What of a MIMIC's block is where: a GROUP or a PRESET position, a knob (`mimic::KNOBS`),
/// BYPASS.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MimHit {
    Group(usize),
    Preset(usize),
    Knob(usize),
    Bypass,
}

impl MimGeo {
    /// GROUP and PRESET at `x` on the unit `y` down (its knobs beside them until `knobs_at`).
    fn at(x: f64, y: f64) -> MimGeo {
        let preset = Lever { x: x + 98.0, ys: std::array::from_fn(|k| 51.0 + 14.0 * k as f64) };
        let mut m = MimGeo {
            x,
            y,
            group: Lever { x: x + 20.0, ys: std::array::from_fn(|k| 51.0 + 10.5 * k as f64) },
            preset,
            window: [x + 114.0, preset.ys[0] - 7.0, 76.0, preset.ys[3] - preset.ys[0] + 14.0],
            kx: 0.0,
            ky: 0.0,
            knobs: [(0.0, 0.0); 3],
            bypass: [0.0; 4],
        };
        m.knobs_at(x + MIM_W, y);
        m
    }

    /// Its knobs' piece at `x` on the unit `y` down.
    fn knobs_at(&mut self, x: f64, y: f64) {
        (self.kx, self.ky) = (x, y);
        self.knobs = std::array::from_fn(|k| (x + 45.0 + 90.0 * k as f64, 60.0));
    }

    /// What is at (lx, ly) on the face (its pieces' units taken off here).
    pub fn hit(&self, lx: f64, ly: f64) -> Option<MimHit> {
        if self.bypass[2] > 0.0 && super::inside(self.bypass, lx, ly) {
            return Some(MimHit::Bypass);
        }
        let ky = ly - self.ky;
        if let Some(k) = self.knobs.iter().position(|(cx, cy)| (lx - cx).hypot(ky - cy) <= KNOB_R) {
            return Some(MimHit::Knob(k));
        }
        let y = ly - self.y;
        if let Some(k) = self.group.hit(lx, y, &GROUP_LOOK) {
            return Some(MimHit::Group(k));
        }
        self.preset.hit(lx, y, &PRESET_LOOK).map(MimHit::Preset)
    }
}

/// The printed part of a MIMIC's block: the rules before its pieces (none where a piece starts a
/// torn frame's part), GROUP and PRESET on the band, their slots, the window's bezel; the knobs'
/// names on the band, their scales and ends (CHARACTER's name and ends are its character's,
/// `mim_knobs_pic`).
/// (The levers, their positions and the window's names are a picture of their own, `mim_pic`.)
fn mim_panel(m: &MimGeo, print: &str, edge: &str, band: &str, rules: [bool; 2]) -> String {
    let mut s = if rules[0] { rule(m.x + 1.0, edge) } else { String::new() };
    s.push_str(&SECTION.text(m.x + 40.0, 31.0, band, "middle", "GROUP"));
    let [wx, wy, ww, wh] = m.window;
    s.push_str(&SECTION.text(wx + ww / 2.0 - 8.0, 31.0, band, "middle", "PRESET"));
    s += &m.group.slot();
    s += &m.preset.slot();
    let _ = write!(s, r##"<rect x="{}" y="{}" width="{}" height="{}" rx="3" fill="#0b0c0d"/>"##, wx - 2.0, wy - 2.0, ww + 4.0, wh + 4.0);
    let mut k = if rules[1] { rule(m.kx, edge) } else { String::new() };
    for (n, &c) in m.knobs.iter().enumerate() {
        // (CHARACTER's name on the band is what it does in the character: `mim_knobs_pic`)
        knob_scale(&mut k, c, crate::mimic::KNOB_ENDS[n], if n == 1 { "" } else { crate::mimic::KNOBS[n] }, print, band);
    }
    // BYPASS's hole on the band, over OUT (the key itself a picture of its own, `mim_bypass_pic`)
    let mut b = String::new();
    if m.bypass[2] > 0.0 {
        super::mixer::key_hole(&mut b, m.bypass);
    }
    on_unit(s, m.y) + &on_unit(k, m.ky) + &b
}

/// A MIMIC's GROUP and PRESET where they are (their positions lit, their levers there), and its
/// group's four characters on PRESET's window, the chosen one on a bar, as an SVG document
/// covering its piece (`MIX_Y` down, `MIX_H` high), in its frame's `inks`, the window as its
/// face's screen (`screen`: its look's glass and lettering, else amber): drawn again as they
/// change, without the face.
pub fn mim_pic(m: &MimGeo, group: usize, preset: usize, inks: Inks, screen: Option<(&str, &str)>) -> String {
    let mut s = m.group.pic(group, crate::mimic::GROUPS, (inks.print, inks.lit), &GROUP_LOOK);
    s += &m.preset.pic(preset, [""; 4], (inks.print, inks.lit), &PRESET_LOOK);
    let [wx, wy, ww, wh] = m.window;
    // (the chosen one in the glass's colour on a bar of the lettering's)
    let (ink, lit) = match screen {
        Some((glass, ink)) => {
            let _ = write!(s, r##"<rect x="{wx}" y="{wy}" width="{ww}" height="{wh}" rx="2" fill="{glass}"/>"##);
            (ink, glass)
        }
        None => {
            let _ = write!(s, r##"<linearGradient id="gWin" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f7bb62"/><stop offset="1" stop-color="#e38c2a"/></linearGradient><rect x="{wx}" y="{wy}" width="{ww}" height="{wh}" rx="2" fill="url(#gWin)"/>"##);
            (LCD_INK, LCD_LIT)
        }
    };
    let names = crate::mimic::PRESETS[group.min(4)];
    for (k, &y) in m.preset.ys.iter().enumerate() {
        let on = k == preset;
        if on {
            let _ = write!(s, r#"<rect x="{}" y="{}" width="{}" height="11" rx="1" fill="{ink}"/>"#, wx + 2.0, y - 5.5, ww - 4.0);
        }
        let _ = write!(s, r#"<text x="{}" y="{}" font-family="Noto Sans Mono" font-size="8" font-weight="bold" fill="{}">{}</text>"#, wx + 6.0, y + 3.0, if on { lit } else { ink }, esc(names[k]));
    }
    block_svg(m.x, MIM_W, &s, false)
}

/// A MIMIC's knobs (0…1 of their way) and what they are at under them (CHARACTER's value, or a
/// dash), CHARACTER's name on the band (`name`: what it does in the character, NOISE) and its ends
/// its character's, as an SVG document covering its knobs' piece: drawn again as they change,
/// without the face, in its frame's `inks`.
pub fn mim_knobs_pic(m: &MimGeo, at: [f64; 3], text: &[String; 3], name: &str, ends: (&str, &str), inks: Inks) -> String {
    let mut s = String::new();
    s.push_str(&SECTION.text(m.knobs[1].0, 31.0, inks.band, "middle", name));
    knob_ends(&mut s, m.knobs[1], ends, inks.print);
    for (k, v) in at.into_iter().enumerate() {
        knob_pic(&mut s, m.knobs[k], KNOB_BIG, 2.5, v, &text[k], (inks.print, inks.pointer));
    }
    block_svg(m.kx, MIM_KNOBS_W, &s, false)
}

/// A DENOISE's block (ADR 0030, docs/design/denoise, variant G as drawn in
/// docs/design/frame-break): two pieces after its input, each whole on a unit: the scope of the
/// last 8 s (THRESHOLD a line on it to drag) with BYPASS, LEARN and the lamps in the row of keys
/// under it; then its knobs HOLD, RANGE, MIX (their names on the band, their ends round them,
/// what they are at under them).
pub const FX_KNOBS_W: f64 = 200.0;

/// The scope's piece's width: the scope as wide as the row of keys and lamps under it.
pub fn fx_w() -> f64 {
    10.0 + fx_scope_w() + 12.0
}

/// The scope's width: BYPASS, LEARN and the lamps with their names, at least 266.
fn fx_scope_w() -> f64 {
    let lamps: f64 = FX_LAMPS.iter().map(|(n, _)| 4.4 + 7.0 + SMALL.width(n) + 10.0).sum::<f64>() - 10.0;
    (104.0 + lamps).max(266.0).ceil()
}

/// The lamps under the scope, left to right: what each says, and its colour lit.
pub const FX_LAMPS: [(&str, &str); 3] = [("CUTS WORDS", "#ff4a32"), ("OK", "#5cff7a"), ("NOISE LEAKS", AMBER)];

/// Where a DENOISE's block has its parts. The scope's piece is on the unit `y` down, its knobs'
/// on the unit `ky` down (the same, or the next when the frame is torn between them); the points
/// are on their unit (add its offset for the face). Its knobs are the big ones, as VOLUME (they
/// had a size of their own, 12, for a day).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FxGeo {
    pub x: f64,
    pub y: f64,
    /// the scope's glass (x, y, w, h), and OUT's strip under it
    pub scope: [f64; 4],
    pub strip: [f64; 4],
    pub bypass: [f64; 4],
    pub learn: [f64; 4],
    /// the lamps' centres
    pub lamps: [(f64, f64); 3],
    /// the knobs' piece, from `kx` on the unit `ky` down; HOLD's, RANGE's and MIX's centres
    pub kx: f64,
    pub ky: f64,
    pub knobs: [(f64, f64); 3],
}

impl FxGeo {
    /// The scope's piece at `x` on the unit `y` down (its knobs beside it until `knobs_at`).
    fn at(x: f64, y: f64) -> FxGeo {
        let sx = x + 10.0;
        let (sw, sy, sh) = (fx_scope_w(), 42.0, 38.0);
        let mut lamps = [(0.0, 0.0); 3];
        let mut lx = sx + 104.0 + 4.4;
        for (k, (name, _)) in FX_LAMPS.iter().enumerate() {
            lamps[k] = (lx, KEY_ROW);
            lx += 7.0 + SMALL.width(name) + 10.0 + 4.4;
        }
        let mut f = FxGeo { x, y, scope: [sx, sy, sw, sh], strip: [sx, sy + sh + 3.0, sw, 3.5], bypass: [sx, 89.0, 44.0, KEY_H], learn: [sx + 50.0, 89.0, 44.0, KEY_H], lamps, kx: 0.0, ky: 0.0, knobs: [(0.0, 0.0); 3] };
        f.knobs_at(x + fx_w(), y);
        f
    }

    /// Its knobs' piece at `x` on the unit `y` down.
    fn knobs_at(&mut self, x: f64, y: f64) {
        (self.kx, self.ky) = (x, y);
        self.knobs = [(x + 34.0, 60.0), (x + 98.0, 60.0), (x + 162.0, 60.0)];
    }
}

/// The printed part of a DENOISE's block: the rules before its pieces (none where a piece starts
/// a torn frame's part: `rules`), the scope's bezel and glass and its grid, OUT's strip, the keys'
/// holes, the lamps' dark LEDs and names; the knobs' names on the band (`band` its lettering),
/// their scales and ends. (The keys, the lit lamps, the knobs and what they are at are pictures of
/// their own, `fx_keys_pic` and `fx_knobs_pic`; the scope's trace another, drawn as it runs.)
fn fx_panel(f: &FxGeo, print: &str, edge: &str, band: &str, rules: [bool; 2]) -> String {
    let mut s = if rules[0] { rule(f.x + 1.0, edge) } else { String::new() };
    let [x, y, w, h] = f.scope;
    // (cyan on black glass, DENOISE's look: docs/design/denoise, skin-3.png; green first)
    let _ = write!(s, r##"<rect x="{}" y="{}" width="{}" height="{}" rx="3" fill="#0b0c0d"/><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="2" fill="#0b0f12"/>"##, x - 2.0, y - 2.0, w + 4.0, h + 4.0);
    for k in 1..4 {
        let _ = write!(s, r##"<path d="M{x},{:.2} h{w}" stroke="#18262c" stroke-width=".5"/>"##, y + h * k as f64 / 4.0);
    }
    for k in 1..8 {
        let _ = write!(s, r##"<path d="M{:.2},{y} v{h}" stroke="#18262c" stroke-width=".5"/>"##, x + w * k as f64 / 8.0);
    }
    s.push_str(&SMALL.text(x + 3.0, y + 8.0, CYAN, "start", "VOICE"));
    // what is set on it, on the band over it, as the knobs' names over them (2026-11-30)
    s.push_str(&SECTION.text(x + w / 2.0, 31.0, band, "middle", "THRESHOLD"));
    let [x, y, w, h] = f.strip;
    let _ = write!(s, r##"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="1" fill="#0d0e0f"/>"##);
    super::mixer::key_hole(&mut s, f.bypass);
    super::mixer::key_hole(&mut s, f.learn);
    for (k, (name, _)) in FX_LAMPS.iter().enumerate() {
        let (lx, ly) = f.lamps[k];
        let _ = write!(s, r##"<circle cx="{lx}" cy="{ly}" r="4.4" fill="#0b0c0d"/><circle cx="{lx}" cy="{ly}" r="3.2" fill="#1c2a1f"/>"##);
        s.push_str(&SMALL.text(lx + 7.0, ly + 2.8, print, "start", name));
    }
    let mut k = if rules[1] { rule(f.kx, edge) } else { String::new() };
    for (n, &c) in f.knobs.iter().enumerate() {
        knob_scale(&mut k, c, crate::denoise::KNOB_ENDS[n], crate::denoise::KNOBS[n], print, band);
    }
    on_unit(s, f.y) + &on_unit(k, f.ky)
}

/// `polar` as numbers.
fn polar_xy(x: f64, y: f64, a: f64, r: f64) -> (f64, f64) {
    let a = a.to_radians();
    (x + r * a.sin(), y - r * a.cos())
}

/// A DENOISE's keys (BYPASS lit red while on, LEARN lit while it runs; the one `held` down), the
/// lamp lit (`FX_LAMPS`' index) and the threshold's % by its handle inside the scope (none while
/// it learns), as an SVG document covering its scope's piece (`MIX_Y` down, `MIX_H` high): drawn
/// again as they change, without the face, over the scope's trace.
pub fn fx_keys_pic(f: &FxGeo, bypass: bool, learning: bool, held: Option<RowKey>, lit: Option<usize>, threshold: Option<f32>) -> String {
    let mut s = String::new();
    if let Some(t) = threshold {
        // (over its line, or under it near the top; as `scene::scope_layer` places the line)
        let [sx, sy, sw, sh] = f.scope;
        let ty = sy + sh - 2.0 - t as f64 * (sh - 4.0);
        let y = if ty > sy + 12.0 { ty - 3.0 } else { ty + 9.0 };
        s.push_str(&SMALL.text(sx + sw - 4.0, y, CYAN, "end", &format!("{:.0}%", t * 100.0)));
    }
    super::mixer::lit_key(&mut s, f.bypass, "BYPASS", "#ff4a32", bypass, held == Some(RowKey::Bypass));
    super::mixer::lit_key(&mut s, f.learn, "LEARN", AMBER, learning, held == Some(RowKey::Learn));
    if let Some(k) = lit
        && let Some((lx, ly)) = f.lamps.get(k)
    {
        let _ = write!(s, r##"<circle cx="{lx}" cy="{ly}" r="3.2" fill="{}"/><circle cx="{}" cy="{}" r="1.1" fill="#fff" opacity=".55"/>"##, FX_LAMPS[k].1, lx - 0.9, ly - 1.0);
    }
    let w = fx_w();
    format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{MIX_H}" viewBox="{} {MIX_Y} {w} {MIX_H}"><defs>{}</defs>{s}</svg>"##, f.x, super::mixer::glass_defs())
}

/// A DENOISE's knobs (0…1 of their way) and what they are at under them, as an SVG document
/// covering its knobs' piece, in its frame's `inks`: drawn again as they move, without the face.
pub fn fx_knobs_pic(f: &FxGeo, at: [f64; 3], text: &[String; 3], inks: Inks) -> String {
    let mut s = String::new();
    for (k, v) in at.into_iter().enumerate() {
        knob_pic(&mut s, f.knobs[k], KNOB_BIG, 2.5, v, &text[k], (inks.print, inks.pointer));
    }
    block_svg(f.kx, FX_KNOBS_W, &s, false)
}

/// The printed part of a stream's controls, inside its group's frame after a rule: the scales,
/// the MUTE key and its own meter's dark LEDs (the knobs and the lit LEDs are pictures of their
/// own, see `mix_pic`). On an output the knob is the VOLUME it plays at; on an input, the GAIN it
/// records with, as on a mixer's input channel.
fn mix_panel(m: &MixGeo, print: &str, band: bool, edge: &str) -> String {
    let oy = m.y;
    let m = &m.local();
    let name = if m.input { "GAIN" } else { "VOLUME" };
    // on a coloured band the heading is in its light lettering, and the rule starts below it: a
    // line in the frame's own colour, as its edge (`edge`; 2026-11-26: a groove pressed in)
    // (as far from the band, or the heading, as from the frame's bottom: RULE)
    let (ink, gy) = if band { (BAND_INK, RULE.0) } else { (print, 26.0) };
    let mut s = if m.bare {
        String::new()
    } else {
        format!(
            r#"<path d="M{x},{gy} V{}" stroke="{edge}" stroke-width="1.2" stroke-opacity=".9"/>{}"#,
            RULE.1,
            SECTION.text(m.x + m.w / 2.0, 31.0, ink, "middle", &if m.bal.is_some() { format!("{name} · BAL") } else { name.to_owned() }),
            x = m.x
        )
    };
    // (the rack's front: each knob's name over it, docs/design/naming A)
    if m.heads {
        s.push_str(&SECTION.text(m.knob.0, 31.0, ink, "middle", name));
        if let Some((bx, _)) = m.bal {
            s.push_str(&SECTION.text(bx, 31.0, ink, "middle", "BAL"));
        }
    }
    // VOLUME: silence to 150%, a long tick at 100% and red past it (louder than the app plays it:
    // it can clip)
    let (cx, cy) = m.knob;
    let _ = write!(s, r##"<path d="M{} A19.5,19.5 0 0 1 {}" fill="none" stroke="#d2402f" stroke-width="2.2" opacity=".85"/>"##, polar(cx, cy, vol_angle(1.0), 19.5), polar(cx, cy, vol_angle(VOL_MAX), 19.5));
    for i in 0..=12 {
        let a = vol_angle(i as f64 / 12.0 * VOL_MAX);
        let _ = write!(s, r#"<path d="M{} L{}" stroke="{print}" stroke-width=".9" opacity=".6"/>"#, polar(cx, cy, a, 17.5), polar(cx, cy, a, if i % 4 == 0 { 21.0 } else { 19.5 }));
    }
    let _ = write!(s, r#"<path d="M{} L{}" stroke="{print}" stroke-width="1.6"/>"#, polar(cx, cy, vol_angle(1.0), 16.5), polar(cx, cy, vol_angle(1.0), 23.5));
    // BAL: centre straight up with a long tick, L and R at the ends, and the knob's well
    if let Some((bx, by)) = m.bal {
        for i in -4i32..=4 {
            let a = i as f64 * 33.75;
            let _ = write!(s, r#"<path d="M{} L{}" stroke="{print}" stroke-width="{}" opacity="{}"/>"#, polar(bx, by, a, 11.5), polar(bx, by, a, if i == 0 { 16.0 } else { 13.5 }), if i == 0 { 1.5 } else { 0.9 }, if i == 0 { 1.0 } else { 0.6 });
        }
        let _ = write!(s, r#"<circle cx="{bx}" cy="{by}" r="10.8" fill="url(#gHole)" stroke="rgba(255,255,255,.12)" stroke-width=".7"/>{}{}"#, SMALL.text(bx - 12.0, by + 17.0, print, "middle", "L"), SMALL.text(bx + 12.0, by + 17.0, print, "middle", "R"));
    }
    // the hole milled for the row of keys (SPLIT and MUTE, or MUTE): the keys themselves in
    // `mix_pic`, which is drawn again as they change or are pressed
    let [kx, ky, kw, kh] = m.mute;
    let row = m.split.map_or([kx, ky, kw, kh], |[sx, ..]| [sx, ky, kx + kw - sx, kh]);
    // (none: a surround part without SPLIT has no keys)
    if row[2] > 0.0 {
        super::mixer::key_hole(&mut s, row);
    }
    on_unit(s, oy)
}

/// Whether a frame's SPLIT (`geo.switches`) is on its band, drawn by `band_key_pic`.
/// (On a rack's rear always: no volume there to have it under, ADR 0041.)
pub fn band_split(dev: &Device, gi: usize, side: Side) -> bool {
    side == Side::Rear || !split_below(dev, gi)
}

/// A frame's SPLIT on its band, as an SVG document covering the key (`[x, y, w, h]` on the face),
/// down while held, drawn again as it changes, without the face. A dark key as those under a screen (docs/design/naming, rear-split.png): the top panel's red
/// LED at its left, lit while split, as much room at its right, so SPLIT is in its middle.
pub fn band_key_pic(r: [f64; 4], on: bool, held: bool) -> String {
    let [x, y, w, h] = r;
    let dy = if held { 0.7 } else { 0.0 };
    let (lx, ly) = (x + 8.0, y + h / 2.0 + dy);
    let led = if on { format!(r##"<circle cx="{lx}" cy="{ly}" r="5" fill="#ff4a32" opacity=".35"/><circle cx="{lx}" cy="{ly}" r="2.6" fill="#ff4a32"/>"##) } else { format!(r##"<circle cx="{lx}" cy="{ly}" r="2.6" fill="#3a1512"/>"##) };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{x} {y} {w} {h}" font-family="Noto Sans" font-weight="bold"><defs>{GKEY}</defs>{}{led}{}</svg>"#,
        key_face(r, held),
        SWITCH.text(x + w / 2.0, y + h / 2.0 + 2.8 + dy, "#e6e7e8", "middle", "SPLIT")
    )
}

/// SPLIT's width on a band: its name, and an LED's room at each side.
fn split_key_w() -> f64 {
    2.0 * 15.0 + SWITCH.width("SPLIT")
}

/// A MIMIC's BYPASS on its band, over OUT (docs/design/mimic, e.png): lit red while on (as
/// DENOISE's), down while held. As `band_key_pic`.
pub fn mim_bypass_pic(r: [f64; 4], on: bool, held: bool) -> String {
    band_lit_key(r, "BYPASS", "#ff4a32", on, held)
}

fn band_lit_key([x, y, w, h]: [f64; 4], label: &str, colour: &str, on: bool, held: bool) -> String {
    let mut s = String::new();
    super::mixer::lit_key(&mut s, [x, y, w, h], label, colour, on, held);
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{x} {y} {w} {h}"><defs>{}</defs>{s}</svg>"#, super::mixer::glass_defs())
}

/// The knobs and the MUTE LED of a VOLUME section, as an SVG document covering the section
/// (`MIX_Y` down from the face's top, `MIX_H` high), its knobs' pointers `tip`: drawn again
/// whenever they move, without the face.
#[allow(clippy::too_many_arguments)]
pub fn mix_pic(m: &MixGeo, volume: f64, balance: f64, mute: bool, bal: BalKnob, split: bool, held: Option<RowKey>, tip: &str) -> String {
    let m = &m.local();
    let (cx, cy) = m.knob;
    let mut s = knob_shadow(cx, cy, KNOB_BIG, 2.5) + &knob_with(cx, cy, KNOB_BIG, vol_angle(volume), tip);
    if let Some((bx, by)) = m.bal {
        let a = balance.clamp(-1.0, 1.0) * 135.0;
        let pointer = |dy: f64, color: &str, w: f64, r0: f64, r1: f64| format!(r#"<path d="M{} L{}" stroke="{color}" stroke-width="{w}" stroke-linecap="round"/>"#, polar(bx, by + dy, a, r0), polar(bx, by + dy, a, r1));
        s += &match bal {
            // held down: below flush, deeper in its well
            BalKnob::Held => format!(r##"<circle cx="{bx}" cy="{}" r="8.3" fill="#151618" stroke="#050506"/><circle cx="{bx}" cy="{}" r="8.6" fill="none" stroke="rgba(0,0,0,.7)" stroke-width="1.6"/>{}"##, by + 0.6, by - 0.4, pointer(0.6, "#6a5028", 1.7, 2.4, 6.6)),
            // out: a taller cap with a shadow under it
            BalKnob::Out => format!(r##"{}<circle cx="{bx}" cy="{}" r="{KNOB_SMALL}" fill="#0d0e0f"/>{}"##, knob_shadow(bx, by, KNOB_SMALL, 2.5), by + 2.0, knob_with(bx, by, KNOB_SMALL, a, tip)),
            // in: flush, a dim pointer
            BalKnob::In => format!(r##"<circle cx="{bx}" cy="{by}" r="9" fill="#202124" stroke="#0c0c0d"/>{}"##, pointer(0.0, "#8a6a32", 1.8, 2.6, 7.4)),
        };
    }
    if m.mute[2] > 0.0 {
        super::mixer::lit_key(&mut s, m.mute, "MUTE", "#ff4a32", mute, held == Some(RowKey::Mute));
    }
    if let Some(r) = m.split {
        super::mixer::lit_key(&mut s, r, "SPLIT", AMBER, split, held == Some(RowKey::Split));
    }
    block_svg(m.x, m.w, &s, true)
}

/// Where the VOLUME section's picture starts, down from the top of its unit, and how high it is.
pub const MIX_Y: f64 = 18.0;
pub const MIX_H: f64 = 92.0;

/// The name in capitals at one size, on one line, ending in "…" when it doesn't fit (the LCD
/// scrolls the full name).
fn fit_title(name: &str, max_w: f64) -> String {
    let mut t = name.to_uppercase();
    let w = |s: &str| text::width(text::BLACK, s, TITLE, 0.0);
    if w(&t) <= max_w {
        return t;
    }
    // a number at the end (the second of two programs of one name) stays: cut before it
    let tail = match t.rsplit_once(' ') {
        Some((head, n)) if !head.is_empty() && !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) => format!(" {n}"),
        _ => String::new(),
    };
    t.truncate(t.len() - tail.len());
    while !t.is_empty() && w(&format!("{t}…{tail}")) > max_w {
        t.pop();
    }
    format!("{}…{tail}", t.trim_end())
}

/// The shadow a face of width `w` casts on the desk, as an SVG document the size of the face's
/// picture. It is all blur, so it is drawn small and stretched, and only again when the face's
/// size changes: blurring at full size cost more than drawing the rest of the face.
pub fn shadow(w: f64, h: f64, rack: bool) -> String {
    let (dw, dh) = (w + 2.0 * SHADOW, h + 2.0 * SHADOW);
    let r = if rack { 3.0 } else { 12.0 };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{dw}" height="{dh}" viewBox="0 0 {dw} {dh}">
<filter id="sh" filterUnits="userSpaceOnUse" x="0" y="0" width="{dw}" height="{dh}"><feGaussianBlur stdDeviation="7"/></filter>
<rect x="{SHADOW}" y="{}" width="{w}" height="{h}" rx="{r}" fill="#000" opacity=".5" filter="url(#sh)"/>
</svg>"##,
        SHADOW + 10.0
    )
}

/// Half the size of a jack's picture: its bushing and edge fit inside.
pub const PIC: f64 = 22.0;

/// The plus badge at the corner of a mult's free jack, as an SVG document `2 PIC` square centred
/// on it. It and the jacks (`jack_pic_ring`) are laid over the faces as pictures of their own,
/// so that while a plug is in the hand the ones it can't go into can fade without the faces
/// being drawn again.
pub fn badge_pic() -> String {
    let s = 2.0 * PIC;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}"><circle cx="{PIC}" cy="{}" r="6.2" fill="#000" opacity=".35"/><circle cx="{PIC}" cy="{PIC}" r="5.8" fill="#1b1c1e" stroke="#f2f2f2" stroke-opacity=".35" stroke-width=".8"/><path d="M{},{PIC} h6 M{PIC},{} v6" stroke="#f2f2f2" stroke-width="1.6" stroke-linecap="round"/></svg>"##,
        PIC + 0.8,
        PIC - 3.0,
        PIC - 3.0
    )
}

/// A jack as a small amp's panel-mount one, flush with the face (ADR 0023; it had a hex nut): a
/// wide bushing in its group's colour, and inside it the jack: a black bezel, nickel round the deep
/// hole; the same for mono, stereo and MIDI (its colour tells MIDI; its tag, a stereo pair).
pub fn jack_pic_ring(color: &str) -> String {
    let s = 2.0 * PIC;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">{}<circle cx="{PIC}" cy="{PIC}" r="14.6" fill="none" stroke="#000" stroke-opacity=".35" stroke-width="1.2"/><circle cx="{PIC}" cy="{PIC}" r="14" fill="{color}"/><use href="#jack" x="{PIC}" y="{PIC}"/></svg>"##,
        jack_defs()
    )
}

/// Half the size of a cue mark's picture: the ring round a jack listened to, and the
/// headphones on it.
pub const CUE_PIC: f64 = 27.0;

/// A jack kept on (clicked in CUE mode): a cyan disc out to the ring, laid under the jack, so the
/// jack's bushing lies on it.
pub fn cue_disc_pic() -> String {
    let s = 2.0 * CUE_PIC;
    format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}"><circle cx="{CUE_PIC}" cy="{CUE_PIC}" r="21.1" fill="#5fd4ff"/><circle cx="{CUE_PIC}" cy="{CUE_PIC}" r="20.7" fill="none" stroke="#000" stroke-opacity=".35" stroke-width=".8"/></svg>"##)
}

/// Half a jack kept on: the left (FL) or the right (FR) half of the disc under a stereo jack, when
/// only one of its two channels is kept on (from ENGINE).
pub fn cue_half_pic(right: bool) -> String {
    let s = 2.0 * CUE_PIC;
    let (c, r) = (CUE_PIC, 21.1);
    let sweep = right as u8;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}"><path d="M{c},{} A{r},{r} 0 0 {sweep} {c},{} Z" fill="#5fd4ff"/><path d="M{c},{} A{},{} 0 0 {sweep} {c},{}" fill="none" stroke="#000" stroke-opacity=".35" stroke-width=".8"/></svg>"##,
        c - r,
        c + r,
        c - r + 0.4,
        r - 0.4,
        r - 0.4,
        c + r - 0.4
    )
}

/// How far the R jack of a split stereo frame sits under its L jack.
pub const SPLIT_DY: f64 = ROWS[1] - ROWS[0];

/// A split pair (L over R) both kept on, or both listened to: one disc, or one ring with one
/// badge, round the two, so that their marks don't run into each other. Centred on the L jack,
/// `SPLIT_DY` longer down.
pub fn cue_pair_pic(ring: bool, red: bool) -> String {
    let (w, h) = (2.0 * CUE_PIC, 2.0 * CUE_PIC + SPLIT_DY);
    let c = if red { "#ff503c" } else { "#5fd4ff" };
    let body = if ring {
        let (bx, by) = (CUE_PIC + 17.0, CUE_PIC - 17.0);
        format!(
            r##"<rect x="{}" y="{}" width="40" height="{}" rx="20" fill="none" stroke="{c}" stroke-width="2.2"/>{}"##,
            CUE_PIC - 20.0,
            CUE_PIC - 20.0,
            40.0 + SPLIT_DY,
            phones_badge(c, bx, by)
        )
    } else {
        format!(
            r##"<rect x="{}" y="{}" width="42.2" height="{}" rx="21.1" fill="{c}"/><rect x="{}" y="{}" width="41.4" height="{}" rx="20.7" fill="none" stroke="#000" stroke-opacity=".35" stroke-width=".8"/>"##,
            CUE_PIC - 21.1,
            CUE_PIC - 21.1,
            42.2 + SPLIT_DY,
            CUE_PIC - 20.7,
            CUE_PIC - 20.7,
            41.4 + SPLIT_DY
        )
    };
    format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{body}</svg>"##)
}

/// The headphones of the CUE key on a dark badge at (bx, by), in colour `c`.
fn phones_badge(c: &str, bx: f64, by: f64) -> String {
    format!(r##"<circle cx="{bx}" cy="{by}" r="8.5" fill="#121315" stroke="{c}" stroke-width="1.4"/><g transform="translate({bx},{by}) scale(.4583) translate(-12,-12.5)"><path d="M4 15v-3a8 8 0 0 1 16 0v3" fill="none" stroke="{c}" stroke-width="2.4"/><rect x="3" y="14" width="4.5" height="7" fill="{c}"/><rect x="16.5" y="14" width="4.5" height="7" fill="{c}"/></g>"##)
}

/// A jack listened to: a ring round it and the headphones of the CUE key on a badge at its top
/// right; red for one that would feed back.
pub fn cue_ring_pic(red: bool) -> String {
    let s = 2.0 * CUE_PIC;
    let c = if red { "#ff503c" } else { "#5fd4ff" };
    let (bx, by) = (CUE_PIC + 17.0, CUE_PIC - 17.0);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}"><circle cx="{CUE_PIC}" cy="{CUE_PIC}" r="20" fill="none" stroke="{c}" stroke-width="2.2"/>{}</svg>"##,
        phones_badge(c, bx, by)
    )
}

/// Half the size of a target ring's picture: the ring and its halo.
pub const TARGET_PIC: f64 = 34.0;

/// While a cord's end is in the hand, a jack it may go into: a green ring in a soft halo (it
/// pulses through the picture's opacity); `hot`, the one it is pulled to: gold, brighter.
pub fn target_ring_pic(hot: bool) -> String {
    let s = 2.0 * TARGET_PIC;
    let (c, glow, r, w, ring) = if hot { ("#ffc85a", 0.75, 19.0, 3.5, 0.95) } else { ("#78eb96", 0.55, 17.5, 2.5, 0.9) };
    let halo = r + 14.0;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}"><defs><radialGradient id="h" cx="{TARGET_PIC}" cy="{TARGET_PIC}" r="{halo}" gradientUnits="userSpaceOnUse"><stop offset=".48" stop-color="{c}" stop-opacity="0"/><stop offset=".62" stop-color="{c}" stop-opacity="{glow}"/><stop offset="1" stop-color="{c}" stop-opacity="0"/></radialGradient></defs><circle cx="{TARGET_PIC}" cy="{TARGET_PIC}" r="{halo}" fill="url(#h)"/><circle cx="{TARGET_PIC}" cy="{TARGET_PIC}" r="{r}" fill="none" stroke="{c}" stroke-opacity="{ring}" stroke-width="{w}"/></svg>"##
    )
}

/// Where the badge sits from the centre of the free jack it marks.
pub const BADGE: (f64, f64) = (11.5, -11.5);

/// What lies under a face's drawing, put straight onto its pixels (see `raster`): its base paint,
/// and its noise. Drawn through the SVG these took most of a face's time
/// (a pattern sampled at every pixel of a face as wide as the rack).
#[derive(Clone, Copy, Debug)]
pub struct Skin {
    w: f64,
    h: f64,
    r: f64,
    base: [u8; 3],
    noise: f32,
}

fn hex(c: &str) -> [u8; 3] {
    let v = u32::from_str_radix(c.trim_start_matches('#'), 16).unwrap_or(0);
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

/// A rectangle with round corners, `r` round.
fn rounded(w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0);
    // (a quarter circle as a cubic)
    let k = r * (1.0 - 0.552_284_8);
    let mut p = PathBuilder::new();
    p.move_to(r, 0.0);
    p.line_to(w - r, 0.0);
    p.cubic_to(w - k, 0.0, w, k, w, r);
    p.line_to(w, h - r);
    p.cubic_to(w, h - k, w - k, h, w - r, h);
    p.line_to(r, h);
    p.cubic_to(k, h, 0.0, h - k, 0.0, h - r);
    p.line_to(0.0, r);
    p.cubic_to(0.0, k, k, 0.0, r, 0.0);
    p.close();
    p.finish()
}

/// The paint's noise, as pixels.
fn noise() -> Option<&'static Pixmap> {
    static T: OnceLock<Option<Pixmap>> = OnceLock::new();
    T.get_or_init(|| Pixmap::decode_png(include_bytes!("../../assets/noise.png")).ok()).as_ref()
}

/// A face's picture at `scale`: its `Skin` put straight onto the pixels (the base, then its noise
/// in 128-unit tiles), then its SVG drawn over it. (No light of its own: one light lies over all the faces, `scene::light_layer`.)
pub fn raster(opt: &usvg::Options, svg: &str, skin: &Skin, scale: f64) -> Option<Pixmap> {
    let tree = match usvg::Tree::from_str(svg, opt) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("patchcord: svg error: {e}");
            return None;
        }
    };
    let s = scale as f32;
    let size = tree.size();
    let mut pm = Pixmap::new((size.width() * s).ceil().max(1.0) as u32, (size.height() * s).ceil().max(1.0) as u32)?;
    let at = Transform::from_row(s, 0.0, 0.0, s, FACE_PAD as f32 * s, FACE_PAD as f32 * s);
    if let Some(path) = rounded(skin.w as f32, skin.h as f32, skin.r as f32) {
        let mut base = Paint { anti_alias: true, ..Default::default() };
        base.set_color_rgba8(skin.base[0], skin.base[1], skin.base[2], 255);
        pm.fill_path(&path, &base, FillRule::Winding, at, None);
        if let Some(t) = noise().filter(|_| skin.noise > 0.0) {
            let k = 128.0 / t.width() as f32;
            let shader = Pattern::new(t.as_ref(), SpreadMode::Repeat, FilterQuality::Bilinear, skin.noise, Transform::from_scale(k, k));
            pm.fill_path(&path, &Paint { shader, anti_alias: true, ..Default::default() }, FillRule::Winding, at, None);
        }
    }
    resvg::render(&tree, Transform::from_scale(s, s), &mut pm.as_mut());
    Some(pm)
}

/// The face as an SVG document, `FACE_PAD` larger on every side than the face itself, and what
/// goes under it (`Skin`: draw the two with `raster`). `rack_w`: in a rack, the rack's width (the
/// face fills it). `accents`: each group on a band of its kind's colour.
pub fn face(dev: &Device, jd: &[JackDef], counts: &[usize], rack_w: Option<f64>, accents: bool, side: Side) -> (String, Geometry, Skin) {
    // (the side shown, ADR 0041: the front without jacks; the rear without the front's controls,
    // plain metal)
    let geo = geometry(dev, jd, counts, rack_w, accents, side);
    let (dev, jd, counts) = side.of(dev, jd, counts);
    let dev = &*dev;
    let rear = side == Side::Rear;
    let f = if rear { Fin { base: REAR_METAL, noise: 0.8, print: REAR_PRINT } } else { fin(dev.finish) };
    // (a light panel in its frames: printed dark on it, `Panel`)
    let panel = if rear { Some(&REAR_PANEL) } else { panel_of(dev.finish) };
    let print_in = panel.map_or(f.print, |p| p.inks.print);
    let rack = rack_w.is_some();
    let ear = if rack { EAR } else { 0.0 };
    let x0 = ear + PAD;
    let (w, h) = (geo.w, geo.h);
    let mut body = String::new();
    // each frame's outline and band, a part on each unit it is on (torn where it goes on into the
    // next, docs/design/frame-break); where a part starts on its unit, no rule before its piece
    let mut starts: Vec<(f64, f64)> = Vec::new();
    for gi in (0..dev.groups.len()).filter(|g| host(dev, *g).is_none() && sections(dev, *g).first() == Some(g)) {
        let mut spans: Vec<(f64, f64, f64)> = Vec::new();
        for s in sections(dev, gi).into_iter().filter(|s| shown(dev, *s, jd)) {
            let (x, gw, _, oy) = geo.groups[s];
            spans.push((x, x + gw, oy));
            spans.extend(geo.block_spans(s));
            // (its name's field on the rack's front, before a NOTICE's block too)
            spans.extend(geo.names.iter().filter(|n| n.0 == s).map(|&(_, nx, noy, sw)| (nx, nx + sw, noy)));
        }
        let mut parts: Vec<(f64, f64, f64)> = Vec::new();
        for (a, b, oy) in spans {
            match parts.iter_mut().find(|p| p.2 == oy) {
                Some(p) => (p.0, p.1) = (p.0.min(a), p.1.max(b)),
                None => parts.push((a, b, oy)),
            }
        }
        parts.sort_by(|a, b| a.2.total_cmp(&b.2));
        let acc = accents.then(|| kind_colour(dev.groups[gi].kind));
        let n = parts.len();
        for (k, &(a, b, oy)) in parts.iter().enumerate() {
            if k > 0 {
                starts.push((a, oy));
            }
            body.push_str(&frame_part(a, b - a, oy, k > 0, k + 1 < n, acc, panel, dev.groups[gi].node, k));
        }
    }
    // (a face of several units is one panel: no groove between its units, 2026-11-27; it made it
    // look like two devices stacked)
    for (gi, g) in dev.groups.iter().enumerate() {
        let (x, _, _, oy) = geo.groups[gi];
        // MONITOR, inside its host's frame: a dotted rule, and under its jacks their name (nothing
        // without its jacks: the rack's front); a group not on this face, nothing
        if (host(dev, gi).is_some() && !has_jacks(jd, gi)) || (host(dev, gi).is_none() && !shown(dev, gi, jd)) {
            continue;
        }
        if let Some(hg) = host(dev, gi) {
            // the rule halfway between the input's jacks (their mult's outline) and MONITOR's
            let mut ends = jd.iter().enumerate().filter(|(_, j)| j.group == hg).map(|(i, _)| geo.jacks[i].0 + (slots(counts[i]) - 1) as f64 * JP + 21.0);
            let end = ends.next().map_or(x, |e| ends.fold(e, f64::max));
            let start = if stacked(dev, gi, jd) {
                x + 15.0
            } else {
                jd.iter().enumerate().filter(|(_, j)| j.group == gi).map(|(i, _)| geo.jacks[i].0 - 21.0).fold(f64::MAX, f64::min)
            };
            // (on the rack's rear at the border of the two, each its jacks in the middle of its own
            // part, docs/design/naming)
            let rx = if rear {
                x
            } else if start < f64::MAX && start > end {
                (end + start) / 2.0
            } else {
                x + 2.0
            };
            // (printed, as the tags are, dashed: what it copies is the input's own sound)
            let mut s = format!(r#"<path d="M{rx},{} V{}" stroke="{print_in}" stroke-width=".9" stroke-dasharray="4 3"/>"#, if accents || panel.is_some() { RULE.0 } else { 34.0 }, RULE.1);
            for (i, _) in jd.iter().enumerate().filter(|(_, j)| j.group == gi) {
                let k = slots(counts[i]);
                let (jx, jy) = (geo.jacks[i].0, geo.jacks[i].1 - oy);
                let split = stacked(dev, gi, jd);
                let hm = if split { 32.0 } else { 42.0 };
                if k > 1 {
                    let _ = write!(s, r#"<rect x="{}" y="{}" width="{}" height="{hm}" rx="{}" fill="rgba(0,0,0,.08)" stroke="{print_in}" stroke-width=".9" opacity=".5"/>"#, jx - hm / 2.0, jy - hm / 2.0, (k - 1) as f64 * JP + hm, hm / 2.0);
                }
                // split with its input: its rows' tags at their left, MON L, MON R
                if split {
                    let t = format!("MON {}", jd[i].label);
                    s.push_str(&port_tag(jx - 21.0 - (SMALL.width(&t) + 10.0) / 2.0, jy, &t, print_in));
                    continue;
                }
                // what it is, under it (ADR 0014); several (5.1): each its channel in the tag
                let cx = jx + (k - 1) as f64 * JP / 2.0;
                s.push_str(&port_tag(cx, KEY_ROW, &jack_tag(dev, gi, jd, i), print_in));
            }
            body.push_str(&on_unit(s, oy));
            continue;
        }
        // drawn as in the top unit, then moved down to its own
        let at = body.len();
        let acc = accents.then(|| kind_colour(g.kind));
        // (the rear's print on the rear: its frames printed, no bands)
        let ink = if rear { REAR_PRINT } else { inks(dev.finish, g.kind, accents).band };
        // a frame is a node (ADR 0014): its first section draws the frame round them all, the band
        // in its block's colour, the name once; the others a dotted rule before them
        let secs = sections(dev, gi);
        // (not on the rack's front: there its name is in its field, `geo.names`)
        if secs.first() == Some(&gi) && !jd.is_empty() && (rear || (!g.wave && !g.ambience && !g.notice)) {
            // (its outline and band: `frame_part`, above)
            let fx = x;
            // the name at the left, after SPLIT when that is on the band: a click on it opens ENGINE
            // with this frame's block (`geo.graph`)
            let nx = fx + 9.0;
            body.push_str(&SECTION.text(nx, 31.0, ink, "start", &frame_name(dev, gi)));
        } else if !starts.contains(&(x, oy)) {
            // (between its sections, IN and OUT: in the frame's own colour, as its edge and the
            // rule before its knobs; none where a torn frame's part starts its unit)
            body.push_str(&rule(x, panel.map_or(acc.unwrap_or(f.print), |p| p.rule)));
        }
        // under its jacks, what each port is: IN, OUT, outlined (ADR 0014); a split group's
        // rows IN L, IN R at their left; a MIDI client's name, or a channel, under the tag
        let rows = stacked(dev, gi, jd);
        for (i, j) in jd.iter().enumerate().filter(|(_, j)| j.group == gi) {
            let k = slots(counts[i]);
            let (jx, jy) = (geo.jacks[i].0, geo.jacks[i].1 - oy);
            // parallel jacks of one port get a printed outline, like a mult on a patch bay (lower
            // in a row of a split stereo group, which has less room)
            let h = if rows { 32.0 } else { 42.0 };
            if k > 1 {
                let _ = write!(body, r#"<rect x="{}" y="{}" width="{}" height="{h}" rx="{}" fill="rgba(0,0,0,.08)" stroke="{print_in}" stroke-width=".9" opacity=".5"/>"#, jx - h / 2.0, jy - h / 2.0, (k - 1) as f64 * JP + h, h / 2.0);
            }
            // the jacks themselves are pictures of their own, laid over the face (see `jack_pic`)
            if rows {
                // (a pair's name too, beside a frame's other pair: IN · PROBE L)
                let t = row_tag(dev, gi, &j.label);
                body.push_str(&port_tag(jx - 21.0 - (SMALL.width(&t) + 10.0) / 2.0, jy, &t, print_in));
            } else {
                let cx = jx + (k - 1) as f64 * JP / 2.0;
                // in one row with the keys, below a mult's outline (21 under the jacks' centre); a
                // MIDI client's name, or a channel, in the tag (IN · HYDROGEN, OUT · OUT5)
                body.push_str(&port_tag(cx, KEY_ROW, &jack_tag(dev, gi, jd, i), print_in));
            }
        }
        if oy != 0.0 {
            body.insert_str(at, &format!(r#"<g transform="translate(0,{oy})">"#));
            body.push_str("</g>");
        }
    }
    // a frame's SPLIT without a volume: at its band's right end, a dark key in its hole as those
    // under a screen, its LED lit while the frame's pairs are split (docs/design/naming)
    for (gi, r) in &geo.switches {
        if split_below(dev, *gi) {
            continue;
        }
        // (the key itself a picture of its own, `band_key_pic`: it goes down while held)
        body.push_str(&key_hole(*r));
    }
    for (gi, m) in &geo.mix {
        // the rule before its knobs in the frame's own colour, as its edge (the print without bands)
        let edge = panel.map_or(if accents { kind_colour(dev.groups[*gi].kind) } else { f.print }, |p| p.rule);
        body.push_str(&mix_panel(m, print_in, accents, edge));
    }
    // a block's rules in its frame's own colour, its names on the band in the band's lettering
    // (the print without bands)
    let tones = |gi: usize| {
        let kind = dev.groups[gi].kind;
        let edge = panel.map_or(if accents { kind_colour(kind) } else { f.print }, |p| p.rule);
        (edge, inks(dev.finish, kind, accents).band)
    };
    for (gi, x) in &geo.gens {
        let (edge, band) = tones(*gi);
        body.push_str(&gen_panel(x, &frame_name(dev, *gi), edge, band));
    }
    for (gi, a) in &geo.ambs {
        let (edge, band) = tones(*gi);
        body.push_str(&amb_panel(a, &name(dev, *gi), print_in, edge, band));
    }
    for (gi, a) in &geo.airs {
        let (edge, band) = tones(*gi);
        body.push_str(&air_panel(a, print_in, edge, band, !starts.contains(&(a.x, a.y))));
    }
    for (gi, a) in &geo.notes {
        let (edge, band) = tones(*gi);
        let n = if jd.is_empty() { String::new() } else { name(dev, *gi) };
        body.push_str(&note_panel(a, &n, edge, band));
    }
    for (gi, x) in &geo.fx {
        let (edge, band) = tones(*gi);
        body.push_str(&fx_panel(x, print_in, edge, band, [!starts.contains(&(x.x, x.y)), !starts.contains(&(x.kx, x.ky))]));
    }
    for (gi, m) in &geo.mims {
        let (edge, band) = tones(*gi);
        body.push_str(&mim_panel(m, print_in, edge, band, [!starts.contains(&(m.x, m.y)), !starts.contains(&(m.kx, m.ky))]));
    }
    // on the rack's front each named frame's name in a field at its left, under its band: a word a
    // line, the lines in the middle of the frame's height, a rule after it in the frame's colour
    // (docs/design/naming, front-4)
    for &(gi, x, oy, sw) in &geo.names {
        let words = name_words(dev, gi);
        let edge = panel.map_or(if accents { kind_colour(dev.groups[gi].kind) } else { f.print }, |p| p.rule);
        let y0 = 73.0 - (words.len() as f64 - 1.0) * NAME_LINE / 2.0 + 3.2;
        let mut s = format!(r#"<path d="M{},{} V{}" stroke="{edge}" stroke-width="1.2" stroke-opacity=".9"/>"#, x + sw, RULE.0, RULE.1);
        for (k, w) in words.iter().enumerate() {
            s.push_str(&SECTION.text(x + sw / 2.0, y0 + k as f64 * NAME_LINE, print_in, "middle", w));
        }
        body.push_str(&on_unit(s, oy));
    }
    // every audio frame's meter: its IN or OUT on its heading, the dark LEDs (lit ones are layers
    // of their own)
    for &(gi, mx, oy, cols) in &geo.meters {
        let ink = inks(dev.finish, dev.groups[gi].kind, accents).band;
        // which way the sound it measures goes (docs/design/naming, N3): IN on what comes in (a
        // sink's, a recording's, an effect's input), OUT on what goes out; never over the name
        let secs: Vec<usize> = sections(dev, gi).into_iter().filter(|s| shown(dev, *s, jd)).collect();
        let what = if dev.groups[gi].dir == Dir::In { "IN" } else { "OUT" };
        let first = secs.first().map_or(gi, |f| *f);
        let (fx, _, _, foy) = geo.groups[first];
        // (after the name where it would run into it: a little right of its meter, else none)
        let name_end = fx + 9.0 + label_w(&frame_name(dev, first)) + 6.0;
        let half = SMALL.width(what) / 2.0;
        // (on the rack's front the name isn't on the band: nothing to keep clear of)
        let lx = if foy != oy || frame_name(dev, first).is_empty() || jd.is_empty() { mx + 7.0 } else { (mx + 7.0).max(name_end + half) };
        let sig = if lx <= mx + 7.0 + 12.0 { SMALL.text(lx, 31.0, ink, "middle", what) } else { String::new() };
        let _ = write!(body, r#"<g transform="translate(0,{oy})">{sig}{}</g>"#, Leds::strip(mx, 0.0, cols, accents).dark());
    }
    // the vents: between a 1U device's inputs and outputs in a rack, and wherever a multi-unit
    // face has nothing to show (docs/design/vents, variant 1)
    let grille = honeycomb(&geo, if rack { RACK_U } else { DEV_H }, panel.map_or(&Grille::Honeycomb(VENT_R), |p| &p.grille));
    // the first frame's left on the first unit (or past the screen, where it has none)
    let first = geo.groups.iter().filter(|g| g.1 > 0.0 && g.3 == -LIFT).map(|g| g.0).fold(x0 + IDW + 1.5 + 10.0, f64::min);
    // a panel's red stripe at the name's height: from the face's edge to the name, from it to the
    // first frame, and over the grille on the first unit (docs/design/mimic, f.png)
    let stripe = panel.and_then(|p| p.stripe).map_or(String::new(), |colour| {
        let tw = text::width(text::BLACK, &fit_title(&dev.name, geo.title_w), TITLE, 0.0);
        let over = geo.grille.into_iter().chain(geo.vents.iter().filter(|v| v[2] == -LIFT).map(|v| (v[0], v[1])));
        // (in the rack not under the screws: from the rail's side of the face on; pieces closer than
        // a frame's gap joined, so no break where the screen's room meets the grille)
        let left = if rack { ear + 2.0 } else { STRIPE_IN };
        let mut parts: Vec<(f64, f64)> = [(left, x0 - 6.0), (x0 + tw + 6.0, first - 6.0)].into_iter().chain(over).filter(|(a, b)| b - a > 4.0).collect();
        parts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut joined: Vec<(f64, f64)> = Vec::new();
        for (a, b) in parts {
            match joined.last_mut() {
                Some(l) if a - l.1 < 16.0 && a > x0 + tw => l.1 = l.1.max(b),
                _ => joined.push((a, b)),
            }
        }
        let d: String = joined.iter().map(|(a, b)| format!("M{a:.1},{STRIPE_Y} H{b:.1}")).collect();
        format!(r#"<path d="{d}" stroke="{colour}" stroke-width="4"/>"#)
    });

    let r = if rack { 3.0 } else { 12.0 };
    // a bezel: the rim and the name's plate, the face sunk in them; the name in raised letters on
    // the plate (docs/design/denoise, skin-3.png)
    let (bezel, title) = match panel.and_then(|p| p.bezel) {
        Some(rim) => {
            let (b, low) = bezel_pic(w, h, r, first - 6.0, rim);
            (b, raised_title(&dev.name, x0 + 3.5, low - 8.0))
        }
        None => {
            let t = fit_title(&dev.name, geo.title_w);
            match panel.and_then(|p| p.badge) {
                // the rear: its name stencilled small, a plate of what it is where its screen is
                // the rear: its name only, as big as the front's, stencilled (docs/design/naming,
                // rear.png); where the front's screen is, plain metal
                _ if rear => (String::new(), format!(r#"<text x="{x0}" y="{TITLE_Y}" font-size="{TITLE}" letter-spacing="1" font-weight="bold">{}</text>"#, esc(&t))),
                Some((fill, ink)) => (badge(x0, &t, fill), format!(r#"<text x="{x0}" y="{TITLE_Y}" font-size="{TITLE}" fill="{ink}">{}</text>"#, esc(&t))),
                None => (String::new(), format!(r#"<text x="{x0}" y="{TITLE_Y}" font-size="{TITLE}">{}</text>"#, esc(&t))),
            }
        }
    };
    // its look's paint (its texture, walnut cheeks, its edges lit and in shadow), under the rest
    let finish = panel.map_or(String::new(), |p| {
        let mut s = texture(p.texture, w, h, r);
        if p.cheeks {
            s += &cheeks(w, h);
        }
        if p.edges {
            // (between its round corners: not out past them)
            let _ = write!(s, r##"<path d="M{r},.8 H{}" stroke="#fff" stroke-opacity=".28"/><path d="M{r},{} H{}" stroke="#000" stroke-opacity=".45"/>"##, w - r, h - 0.8, w - r);
        }
        s
    });
    let screen_frame = screen_frame(panel, x0);
    // the dark keys under the screen, each in its hole (ADR 0039): HIDE (not there while the
    // device has cords: only an unused one can be hidden, `geometry`), a card's PROFILE and
    // PORT, REMOVE on a device Patchcord made, an ON AIR's KEY (its cap a picture of its own,
    // `hotkey_pic`); a key held down is a picture of its own over it (`dark_key_pic`)
    let key: String = DarkKey::ALL
        .iter()
        .filter_map(|&k| geo.dark_key(k).map(|r| (k, r)))
        .map(|(k, r)| if k == DarkKey::Hotkey { key_hole(r) } else { key_hole(r) + &dark_face(r, k, k.label(), false) })
        .collect();
    // in the rack the screws go through the face into the rails' holes, and are as big as those;
    // on the desk a face has none (nothing to screw it to; they sat over its name)
    // (none on a rack's rear: gear is screwed to the rack at its front)
    let screws: String = if !rack || rear {
        String::new()
    } else {
        let (inset, sy, big) = (RACK_SCREW_X, RACK_SCREW_Y, RACK_SCREW_R / 5.2);
        [(inset, sy), (w - inset, sy), (inset, h - sy), (w - inset, h - sy)]
            .iter()
            .enumerate()
            .map(|(i, (sx, sy))| {
                // the head lit from the top left whichever way it turned; its cross turned, its
                // recess lit on the side away from the light
                let a = (i * 37 + dev.name.len() * 11) % 90;
                format!(
                    r##"<g transform="translate({sx},{sy}) scale({big})"><use href="#screwHead"/><use href="#screwCross" fill="#fff" fill-opacity=".55" transform="translate(.45,.45) rotate({a})"/><use href="#screwCross" fill="#2a2b2f" transform="rotate({a})"/></g>"##
                )
            })
            .collect::<String>()
            // a line printed down each side from one screw to the other, a little room round
            // their heads (the idea of a border round the face, its sides only: docs/ROADMAP.md)
            + &{
                let (y0, y1) = (sy + RACK_SCREW_R + 3.0, h - sy - RACK_SCREW_R - 3.0);
                format!(r#"<path d="M{inset},{y0} V{y1} M{},{y0} V{y1}" stroke="{}" stroke-width=".9"/>"#, w - inset, f.print)
            }
    };
    // paint: solid base and its texture, put under the drawing (`Skin`)
    let under = Skin { w, h, r, base: hex(f.base), noise: f.noise as f32 };
    let (dw, dh) = (w + 2.0 * FACE_PAD, h + 2.0 * FACE_PAD);
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{dw}" height="{dh}" viewBox="0 0 {dw} {dh}" font-family="Noto Sans" font-weight="bold">
{defs}
<g transform="translate({FACE_PAD},{FACE_PAD})">
<g>
<rect x="{a}" y=".75" width="{b}" height="{c}" rx="{r}" fill="none" stroke="rgba(255,255,255,.2)"/>
<rect x="0" y="0" width="{w}" height="{h}" rx="{r}" fill="none" stroke="rgba(0,0,0,.65)"/>
</g>
{finish}{bezel}{stripe}{screws}
<g font-weight="900" fill="{print}">{title}</g>
{screen_frame}
{glass}
{key}
{body}{grille}
</g>
</svg>"##,
        defs = defs(),
        // (its look's glass, or the amber LCD with its rim; none on a rear)
        glass = match panel.and_then(|p| p.lcd) {
            _ if rear => String::new(),
            Some((glass, _)) => format!(r#"<rect x="{}" y="{LCD_Y}" width="{}" height="{LCD_H}" rx="2" fill="{glass}"/>"#, x0 + 1.5, IDW - 3.0),
            None => format!(r#"<rect x="{0}" y="{LCD_Y}" width="{1}" height="{LCD_H}" rx="2" fill="url(#gLcd)"/><rect x="{0}" y="{LCD_Y}" width="{1}" height="{LCD_H}" rx="2" fill="none" stroke="rgba(110,45,0,.35)" stroke-width="3"/>"#, x0 + 1.5, IDW - 3.0),
        },
        a = 0.75,
        b = w - 1.5,
        c = h - 1.5,
        print = f.print,
    );
    (svg, geo, under)
}

/// A port's tag under its jacks, centred on (cx, cy): IN, OUT, MONITOR alike, outlined in the
/// frame's print (a filled one passed for a key, as SPLIT and MUTE).
fn port_tag(cx: f64, cy: f64, t: &str, print: &str) -> String {
    let w = SMALL.width(t) + 10.0;
    // as high as the keys (SPLIT, MUTE), so under the jacks they make one row with them
    let (x, y) = (cx - w / 2.0, cy - KEY_H / 2.0);
    format!(r#"<rect x="{x}" y="{y}" width="{w}" height="{KEY_H}" rx="2.5" fill="none" stroke="{print}" stroke-width=".9"/>{}"#, SMALL.text(cx, cy + 2.8, print, "middle", t))
}

/// The row of a frame's keys (SPLIT, MUTE: `oy + 89`, `KEY_H` high): its middle, where the tags
/// under the jacks go too.
const KEY_ROW: f64 = 89.0 + KEY_H / 2.0;

/// The LCD's three lines of text, as a document the size of the LCD's text area: the top one bold,
/// in `ink` (`lcd_ink`).
pub fn lcd(lines: [&str; 3], ink: &str) -> String {
    let (h, y1, step) = (LCD_H, 13.0, 13.5);
    let mut out = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="{LCD_W}" height="{h}" viewBox="0 0 {LCD_W} {h}" font-family="Noto Sans Mono" fill="{ink}" xml:space="preserve">"##);
    for (i, l) in lines.iter().enumerate() {
        let bold = if i == 0 { r#" font-weight="bold""# } else { "" };
        out += &format!(r#"<text x="7.5" y="{}" font-size="10.5"{bold}>{}</text>"#, y1 + i as f64 * step, esc(l));
    }
    out + "</svg>"
}

/// What the screen's first line says (what it is, its state), small under the name on a rack's
/// rear, which has no screen (ADR 0041): as an SVG document where the LCD would be.
pub fn rear_line(line: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{LCD_W}" height="{LCD_H}" viewBox="0 0 {LCD_W} {LCD_H}" font-family="Noto Sans" font-weight="bold">{}</svg>"##,
        SMALL.text(0.5, 7.0, "#8d9196", "start", line)
    )
}

/// A line too long for the LCD, scrolling, pausing at the start.
pub fn marquee(name: &str, ms: u128) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= LCD_CH {
        return name.to_owned();
    }
    let looped: Vec<char> = format!("{name}   ·  {name}").chars().collect();
    let period = chars.len() + 6 + 8;
    let pos = ((ms / 280) as usize % period).saturating_sub(8);
    looped[pos..(pos + LCD_CH).min(looped.len())].iter().collect()
}

/// The painted-metal texture, as a data URI for SVG documents.
pub fn paint_uri() -> &'static str {
    static URI: OnceLock<String> = OnceLock::new();
    URI.get_or_init(|| format!("data:image/png;base64,{}", base64(include_bytes!("../../assets/paint.png"))))
}

/// The shared pieces of the faces' SVG: the LCD's glow, the screws, and the dark of a knob's well
/// (the paint and its noise go under the drawing, `raster`; the jacks are pictures of their own,
/// `jack_defs`; the keys lit in `mix_pic`, with their own).
fn defs() -> &'static str {
    static DEFS: OnceLock<String> = OnceLock::new();
    DEFS.get_or_init(|| {
        format!(
            r##"<defs>
<linearGradient id="gLcd" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f7bb62"/><stop offset="1" stop-color="#e38c2a"/></linearGradient>
<radialGradient id="gScrew" cx=".38" cy=".32" r=".75"><stop offset="0" stop-color="#f4f5f6"/><stop offset=".45" stop-color="#b7babe"/><stop offset=".85" stop-color="#6d7075"/><stop offset="1" stop-color="#55585d"/></radialGradient>
<g id="screwHead"><circle r="5.5" fill="#000" opacity=".45" transform="translate(.7,1.2)"/><circle r="5.2" fill="url(#gScrew)" stroke="#2c2d30" stroke-width=".6"/><circle r="4.3" fill="none" stroke="#fff" stroke-opacity=".28" stroke-width=".5"/></g>
<path id="screwCross" d="M-3,-.75 H-.75 V-3 H.75 V-.75 H3 V.75 H.75 V3 H-.75 V.75 H-3 Z"/>
{HOLE}{GKEY}</defs>"##
        )
    })
}

/// Only what a jack's picture needs (without the faces' textures, a hundred kilobytes and more
/// each picture would parse again).
fn jack_defs() -> &'static str {
    static DEFS: OnceLock<String> = OnceLock::new();
    DEFS.get_or_init(|| format!("<defs>\n{JACK_PARTS}</defs>"))
}

/// The dark of a hole (BAL's well).
const HOLE: &str = r##"<radialGradient id="gHole" cx=".5" cy=".62" r=".6"><stop offset="0" stop-color="#000"/><stop offset=".7" stop-color="#0a0a0b"/><stop offset="1" stop-color="#3c3d40"/></radialGradient>"##;

/// What is inside a jack's coloured bushing (`jack_pic_ring`): a black bezel, the jack's nickel and
/// the deep hole.
const JACK_PARTS: &str = r##"<linearGradient id="gNickel" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fff"/><stop offset=".45" stop-color="#b9bcc1"/><stop offset="1" stop-color="#55585d"/></linearGradient>
<radialGradient id="gBezel" cx=".45" cy=".35" r=".8"><stop offset="0" stop-color="#2c2d30"/><stop offset="1" stop-color="#0c0c0d"/></radialGradient>
<radialGradient id="gDeep" cx=".5" cy=".55" r=".6"><stop offset="0" stop-color="#000"/><stop offset=".8" stop-color="#050506"/><stop offset="1" stop-color="#262729"/></radialGradient>
<g id="jack"><circle r="10.4" fill="url(#gBezel)"/><circle r="8.2" fill="url(#gNickel)"/><circle r="6.2" fill="url(#gDeep)"/></g>
"##;

fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        o.push(T[(n >> 18) as usize & 63] as char);
        o.push(T[(n >> 12) as usize & 63] as char);
        o.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        o.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    o
}

#[cfg(test)]
mod tests {

    /// A MIMIC's CHARACTER, whatever its character, has its ends' words beside AMOUNT's and MIX's,
    /// not over them.
    #[test]
    fn a_mimic_s_ends_have_room() {
        let m = super::MimGeo::at(0.0, 0.0);
        let lo = |c: (f64, f64), w: &str| super::polar_xy(c.0, c.1, -135.0, super::KNOB_BIG + 9.0).0 + 1.0 - super::SMALL.width(w);
        let reach = |c: (f64, f64), w: &str| super::polar_xy(c.0, c.1, 135.0, super::KNOB_BIG + 9.0).0 - 1.0 + super::SMALL.width(w);
        let [a, c, x] = m.knobs;
        for ch in crate::mimic::CHARACTERS {
            assert!(reach(a, "MAX") + 2.0 < lo(c, ch.ends.0), "{} {}", ch.name, ch.ends.0);
            assert!(reach(c, ch.ends.1) + 2.0 < lo(x, "DRY"), "{} {}", ch.name, ch.ends.1);
        }
    }

    /// The rules of a torn frame (docs/design/frame-break, rules.png): whole on the next unit
    /// when that takes no more units; torn only where whole it would need another.
    #[test]
    fn a_frame_is_torn_only_where_whole_it_needs_another_unit() {
        let widths = [200.0, 230.0, 110.0, 110.0];
        let pw = |p: usize| widths[p];
        let blocks = vec![vec![0], vec![1, 2], vec![3]];
        let rows = torn_rows(&blocks, &[false; 3], &pw, 488.0, 700.0);
        assert_eq!(rows, vec![vec![0], vec![1, 2, 3]], "OUTPUT 2 whole on the second unit, not torn");
        let widths = [200.0, 230.0, 260.0, 250.0];
        let pw = |p: usize| widths[p];
        let blocks = vec![vec![0], vec![1, 2, 3]];
        let rows = torn_rows(&blocks, &[false; 2], &pw, 488.0, 700.0);
        assert_eq!(rows, vec![vec![0, 1], vec![2, 3]], "torn: whole it is wider than a unit");
    }

    use super::*;

    /// A surround node's MASTER starts a unit of its own, from the bottom up and from the top
    /// down; the frames after it stay beside it.
    #[test]
    fn a_master_starts_a_unit() {
        let blocks = vec![vec![0], vec![1], vec![2]];
        let fresh = [false, true, false];
        let width = |_: &[usize]| 100.0;
        assert_eq!(from_below(&blocks, &fresh, &width, 1000.0, 1000.0), Some(vec![vec![0], vec![1, 2]]));
        assert_eq!(from_above(&blocks, &fresh, &width, 1000.0, 1000.0), vec![vec![0], vec![1, 2]]);
        // first, it stays beside the name and screen
        assert_eq!(from_above(&blocks, &[true, false, false], &width, 1000.0, 1000.0), vec![vec![0, 1, 2]]);
    }


    /// A narrow free span keeps its vents when a wide one runs on from it in the unit over or
    /// under it; alone, it is plain metal.
    #[test]
    fn a_narrow_span_keeps_its_vents_beside_a_field() {
        let mut v = vec![[900.0, 940.0, 0.0], [700.0, 940.0, RACK_U], [100.0, 140.0, 2.0 * RACK_U]];
        keep_vents(&mut v, RACK_U);
        assert_eq!(v, vec![[900.0, 940.0, 0.0], [700.0, 940.0, RACK_U]]);
    }
    use crate::pw::{Avail, Event, Kind, Profile, Props, Route};

    /// A card's nodes (id, class, node.nick, card.profile.device), and its routes in use
    /// (device, port name) when `routes`: its frames' names.
    fn card_frames(nodes: &[(u32, &str, &str, i32)], routes: Option<&[(i32, &str)]>) -> Vec<String> {
        let mut g = crate::graph::Graph::default();
        let props = |kv: &[(&str, &str)]| kv.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Props>();
        g.apply(&Event::Added { id: 1, kind: Kind::Device, props: props(&[("device.name", "alsa_card.x"), ("device.description", "Some HD Audio Controller"), ("media.class", "Audio/Device"), ("device.api", "alsa")]) });
        if let Some(rs) = routes {
            g.apply(&Event::Profiles { id: 1, list: vec![Profile { index: 1, name: "hifi".into(), description: "HiFi".into(), available: Avail::Yes, priority: 1 }], current: Some(1) });
            let route = |i: usize, (dev, name): (i32, &str)| Route { index: i as u32, output: name.contains("Out") || name.contains("output"), device: Some(dev), name: name.into(), description: name.into(), available: Avail::Yes, devices: vec![dev], profiles: vec![1], volumes: Some(vec![1.0, 1.0]), mute: false, latency_ns: 0 };
            let all: Vec<Route> = rs.iter().enumerate().map(|(i, r)| route(i, *r)).collect();
            g.apply(&Event::Routes { id: 1, all: all.clone(), active: all });
        }
        for &(id, class, nick, dev) in nodes {
            let dev = dev.to_string();
            let p = props(&[("media.class", class), ("node.name", &format!("alsa.{id}")), ("node.nick", nick), ("device.id", "1"), ("card.profile.device", &dev), ("factory.name", "api.alsa.pcm.sink")]);
            g.apply(&Event::Added { id, kind: Kind::Node, props: p.clone() });
            g.apply(&Event::Info { id, props: p, state: Some("suspended") });
            let (dir, name) = if class == "Audio/Sink" { ("in", "playback") } else { ("out", "capture") };
            for (j, ch) in ["FL", "FR"].iter().enumerate() {
                let pp = props(&[("node.id", &id.to_string()), ("port.direction", dir), ("port.name", &format!("{name}_{ch}")), ("format.dsp", "32 bit float mono audio"), ("audio.channel", ch)]);
                g.apply(&Event::Added { id: id * 100 + j as u32, kind: Kind::Port, props: pp });
            }
        }
        let devs = g.devices();
        let d = devs.iter().find(|d| d.finish == Finish::Aluminium).expect("the card");
        (0..d.groups.len()).filter(|&i| matches!(d.groups[i].role, "PLAYBACK" | "CAPTURE")).map(|i| name(d, i)).collect()
    }

    /// A card's frame: the port in use as a word while no other frame has it; else PipeWire's
    /// short name for the node, when it tells the frames apart; else SOUND OUT / SOUND IN (ADR 0020).
    #[test]
    fn a_cards_frames_are_named_by_port_then_nick() {
        // a laptop's card in its HiFi profile (Fedora's Meteor Lake): a node a port, in the card's own order (`card.profile.device`), not by id
        let hifi = [(62, "Audio/Sink", "Headphones", 0), (63, "Audio/Sink", "HDMI 3", 5), (82, "Audio/Sink", "HDMI 1", 3), (83, "Audio/Sink", "HDMI 2", 4), (80, "Audio/Source", "Digital Microphone", 6), (81, "Audio/Source", "Headphones Mic", 7)];
        let routes = [(0, "[Out] Headphones"), (5, "[Out] HDMI3"), (3, "[Out] HDMI1"), (4, "[Out] HDMI2"), (6, "[In] Mic1"), (7, "[In] Mic2")];
        assert_eq!(card_frames(&hifi, Some(&routes)), ["HEADPHONES", "HDMI 1", "HDMI 2", "HDMI 3", "DIGITAL MICROPHONE", "HEADPHONES MIC"]);
        // the same with no routes known (a report saved before STATE)
        assert_eq!(card_frames(&hifi, None), ["HEADPHONES", "HDMI 1", "HDMI 2", "HDMI 3", "DIGITAL MICROPHONE", "HEADPHONES MIC"]);
        // a desktop card: its sink and source share the codec's name, which tells nothing
        let acp = [(51, "Audio/Sink", "ALC287 Analog", 1), (45, "Audio/Source", "ALC287 Analog", 2)];
        assert_eq!(card_frames(&acp, Some(&[(1, "analog-output-speaker"), (2, "analog-input-internal-mic")])), ["SPEAKERS", "BUILT-IN MIC"]);
        assert_eq!(card_frames(&acp, Some(&[])), ["SOUND OUT", "SOUND IN"]);
        // two HDMI outputs with no nick: numbered
        let two = [(70, "Audio/Sink", "", 1), (71, "Audio/Sink", "", 2)];
        assert_eq!(card_frames(&two, Some(&[(1, "hdmi-output-0"), (2, "hdmi-output-1")])), ["HDMI", "HDMI 2"]);
    }

    /// A long name is cut to fit, its number (the second of two programs of one name) kept.
    #[test]
    fn a_cut_name_keeps_its_number() {
        let t = fit_title("VLC media player (LibVLC 4.0.0-dev) 2", IDW);
        assert!(t.starts_with("VLC MEDIA") && t.ends_with("… 2"), "{t}");
        assert_eq!(fit_title("BLE MIDI 1", IDW), "BLE MIDI 1");
    }

    /// A jack's picture, drawn with only the jacks' defs, is the same as with the faces' too.
    #[test]
    fn jack_pictures_need_only_the_jacks_defs() {
        let opt = text::svg_options();
        for c in ACCENTS {
            let small = jack_pic_ring(c);
            let full = small.replacen(jack_defs(), &format!("{}{}", defs(), jack_defs()), 1);
            assert_ne!(small, full);
            let (a, b) = (super::super::scene::rasterize(&opt, &small, 2.0).unwrap(), super::super::scene::rasterize(&opt, &full, 2.0).unwrap());
            assert!(a.data().iter().any(|&v| v > 0), "a {c} jack draws nothing");
            assert_eq!(a.data(), b.data(), "a {c} jack draws differently without the faces' defs");
        }
    }
}
