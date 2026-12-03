//! Everything on the patch field that doesn't need a window: the devices and where they are,
//! the cords and their physics, and the pictures to draw. The window (app.rs) and the
//! `--render` snapshot both use it.

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use resvg::tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Rect, Transform};
use resvg::usvg;

use super::cord::{Cord, Held, RATE, Slot};
use super::face::{self, BADGE, BAL_R, BalKnob, DEV_H, Geometry, KNOB_R, Leds, MIX_H, MIX_Y, JP, JackDef, LCD_H, LCD_W, LCD_X, LCD_Y, FACE_PAD, PIC, RACK_GAP, RACK_MIN, RACK_SCREW_X, RACK_U, SHADOW};
use super::{ease, paint, painter, text};
use crate::config::Preset;

/// A change to the links, for undo and redo: the (output, input) port pairs added and removed.
type Change = (Vec<(u32, u32)>, Vec<(u32, u32)>);
use crate::graph::{Device, Dir, Graph, Media, VOL_MAX, volume_text};
use super::panel::PortSection;
use crate::pw::{Cmd, Event};

/// What the pointer is over, for highlighting cords and the tooltip.
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Hover {
    #[default]
    None,
    /// a jack, or a plug in it: by jack key
    Jack(String),
    /// a cord, by number
    Cord(u64),
    /// a device, by key
    Device(String),
}

/// A picture of something on the field: (x, y, w, h) is the world area it covers.
pub struct Layer {
    /// unique for every picture made, so the GPU knows which textures it already has
    pub id: u64,
    /// the pixels, until the GPU has them
    pub pm: Option<Pixmap>,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// The box round some cords' points (world units).
fn cords_box<'a>(cords: impl Iterator<Item = &'a Cord>) -> Option<(f64, f64, f64, f64)> {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in cords.flat_map(|c| &c.pts) {
        (x0, y0, x1, y1) = (x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y));
    }
    [x0, y0, x1, y1].iter().all(|v| v.is_finite() && v.abs() < 1e6).then_some((x0 as f64, y0 as f64, x1 as f64, y1 as f64))
}

/// The rails' pictures at one scale (see `Scene::rails`): [left, right, left first, right first]
/// units, and the units' numbers, made as they come into sight.
struct Rails {
    scale: f64,
    tiles: [Layer; 4],
    nums: Vec<Layer>,
}

impl Rails {
    fn new(opt: &usvg::Options, scale: f64) -> Self {
        let tile = |right: bool, first: bool| {
            let svg = rail_svg(right, first);
            Layer { id: next_id(), pm: rasterize(opt, &svg, scale), x: 0.0, y: 0.0, w: RAIL_W, h: RACK_U }
        };
        Rails { scale, tiles: [tile(false, false), tile(true, false), tile(false, true), tile(true, true)], nums: Vec::new() }
    }

    fn ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.tiles.iter().chain(&self.nums).map(|l| l.id)
    }
}

/// A unit of a rail, its outer edge at x 0 (the right rail's mirrored): dark steel, three square
/// holes cut through it (the window's background shows in them; a notch by the middle one, as on
/// real rails), a white line over the unit (none over the first: the panel is there).
fn rail_svg(right: bool, first: bool) -> String {
    let (w, h) = (RAIL_W, RACK_U);
    let (hx, hs) = (RAIL_NUMS + RACK_SCREW_X, RAIL_HOLE);
    // the holes, as a mask cut out of the steel
    let mut cut = String::new();
    let mut edges = String::new();
    for (k, cy) in RAIL_PITCH.iter().enumerate() {
        let (x, y) = (hx - hs / 2.0, cy - hs / 2.0);
        let _ = std::fmt::Write::write_fmt(&mut cut, format_args!(r##"<rect x="{x}" y="{y}" width="{hs}" height="{hs}" rx="1.2" fill="#000"/>"##));
        if k == 1 {
            let _ = std::fmt::Write::write_fmt(&mut cut, format_args!(r##"<circle cx="{x}" cy="{cy}" r="2.6" fill="#000"/>"##));
        }
        // the steel's cut edge: dark round the hole, catching the light along its bottom
        let _ = std::fmt::Write::write_fmt(
            &mut edges,
            format_args!(r##"<rect x="{x}" y="{y}" width="{hs}" height="{hs}" rx="1.2" fill="none" stroke="#000" stroke-width=".6" opacity=".6"/><path d="M{},{} h{}" stroke="#5a5d61" stroke-width=".7" opacity=".8"/>"##, x + 1.0, y + hs + 0.35, hs - 2.0),
        );
    }
    let mut g = format!(
        r##"<defs><mask id="holes" maskUnits="userSpaceOnUse" x="0" y="0" width="{w}" height="{h}"><rect width="{w}" height="{h}" fill="#fff"/>{cut}</mask></defs><g mask="url(#holes)"><rect width="{w}" height="{h}" fill="url(#steel)"/><rect x=".3" width=".8" height="{h}" fill="#6b6e72" opacity=".7"/><rect x="{}" width=".7" height="{h}" fill="#55585c" opacity=".6"/><rect x="{}" width=".9" height="{h}" fill="#0d0d0e" opacity=".75"/>{edges}</g>"##,
        w - 1.6,
        w - 0.9
    );
    if !first {
        let _ = std::fmt::Write::write_fmt(&mut g, format_args!(r##"<rect x="3" y="0" width="{}" height="1.3" fill="#e6e6e6" opacity=".9"/>"##, hx - hs / 2.0 - 3.0));
    }
    if right {
        g = format!(r#"<g transform="translate({w},0) scale(-1,1)">{g}</g>"#);
    }
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><defs><linearGradient id="steel" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#2c2d30"/><stop offset=".5" stop-color="#36373a"/><stop offset="1" stop-color="#28292b"/></linearGradient></defs>{g}</svg>"##
    )
}

/// A unit's number, for the strip outside a rail.
fn rail_number_svg(n: usize) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{RAIL_NUMS}" height="16" viewBox="0 0 {RAIL_NUMS} 16"><text x="{}" y="12" font-family="Noto Sans" font-weight="bold" font-size="11" fill="#e8e8e8" text-anchor="middle">{n}</text></svg>"##,
        RAIL_NUMS / 2.0
    )
}

pub fn next_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// The rack's rails, at the window's sides: a strip with the units' numbers outside, then the
/// steel the faces are screwed to, its square holes in proportion to a unit (0.375", 0.25",
/// 0.875" and 1.5" into a 1.75" unit), a thin rim beside them inside.
pub const RAIL_NUMS: f64 = 20.0;
const RAIL_HOLE: f64 = RACK_U * 0.375 / 1.75;
const RAIL_PITCH: [f64; 3] = [RACK_U * 0.25 / 1.75, RACK_U * 0.875 / 1.75, RACK_U * 1.5 / 1.75];
const RAIL_RIM: f64 = 8.0;
/// a rail's width, from the window's edge; the faces start `RAIL_NUMS` in
const RAIL_W: f64 = RAIL_NUMS + RACK_SCREW_X + RAIL_HOLE / 2.0 + RAIL_RIM;
/// How far in from a unit's edge a rail reaches (its holes and rim over the face's ears).
const RAIL_IN: f64 = RAIL_W - RAIL_NUMS;
/// From one rack's left edge to the next one's: its faces and a rail's numbers either side.
fn rack_pitch(rack_w: f64) -> f64 {
    rack_w + 2.0 * RAIL_NUMS
}

/// The devices' heights, in order, into `n` racks, each a run of them: where each one goes, so the
/// tallest rack is as short as can be.
fn columns(hs: &[f64], n: usize) -> Vec<usize> {
    let fill = |cap: f64| {
        let (mut col, mut used, mut at) = (0, 0.0, Vec::with_capacity(hs.len()));
        for &h in hs {
            if used > 0.0 && used + h > cap + 1e-6 {
                col += 1;
                used = 0.0;
            }
            used += h;
            at.push(col);
        }
        at
    };
    let (mut lo, mut hi) = (hs.iter().copied().fold(0.0, f64::max), hs.iter().sum::<f64>());
    for _ in 0..50 {
        let mid = (lo + hi) / 2.0;
        if fill(mid).last().is_none_or(|c| *c < n) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    fill(hi).into_iter().map(|c| c.min(n.saturating_sub(1))).collect()
}

/// where unit `k` (from 0) starts: half a gap down, so the first face is a gap below the top
fn unit_top(k: i64) -> f64 {
    RACK_GAP / 2.0 + k as f64 * RACK_U
}
/// Where the ringed jacks start in `Scene::jack_pics` (after the plus badge): a jack for each
/// group colour of `face::ACCENTS` (mono, stereo and MIDI look alike: ADR 0023).
const JACK_PICS: usize = 1;
/// Where the cue's marks start in `Scene::jack_pics`: the disc under a jack kept on, the ring,
/// the red ring.
pub const CUE_PICS: usize = JACK_PICS + face::ACCENTS.len();
/// Where the target rings start in `Scene::jack_pics`: green, then gold.
pub const TARGET_PICS: usize = CUE_PICS + 3;
/// Where the half discs start (left, right): one channel of a stereo jack kept on.
pub const HALF_PICS: usize = TARGET_PICS + 2;
/// Where a split pair's marks start: the disc, the ring, the red ring.
pub const PAIR_PICS: usize = HALF_PICS + 2;

/// A jack picture as a layer centred on its jack: the cue's marks and the target rings are
/// larger than a jack.
fn pic_layer(i: usize, pm: Option<Pixmap>) -> Layer {
    if i >= PAIR_PICS {
        // centred on the L jack, reaching down past the R one
        let c = face::CUE_PIC;
        return Layer { id: next_id(), pm, x: -c, y: -c, w: 2.0 * c, h: 2.0 * c + face::SPLIT_DY };
    }
    let h = if i >= HALF_PICS { face::CUE_PIC } else if i >= TARGET_PICS { face::TARGET_PIC } else if i >= CUE_PICS { face::CUE_PIC } else { PIC };
    Layer { id: next_id(), pm, x: -h, y: -h, w: 2.0 * h, h: 2.0 * h }
}
/// pixels per world unit for the faces' shadows, whatever the zoom
const SHADE_SCALE: f64 = 0.5;

/// World → window pixels: `x * s + (x, y)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub x: f64,
    pub y: f64,
    pub s: f64,
}

pub struct DevView {
    pub dev: Device,
    /// stereo groups shown as separate L and R jacks
    pub split: Vec<bool>,
    pub defs: Vec<JackDef>,
    /// cords plugged into each jack (its mult has one more jack, free)
    pub counts: Vec<usize>,
    pub geo: Geometry,
    pub x: f64,
    pub y: f64,
    pub tx: f64,
    pub ty: f64,
    /// its place on the desk, kept while it sits in the rack
    pub dx: f64,
    pub dy: f64,
    pub face: Option<Layer>,
    /// its shadow on the desk, and the width it was drawn for
    pub shade: Option<(u64, Layer)>,
    /// what the face was drawn for (jack counts, split switches…) and at what scale
    face_sig: u64,
    face_scale: f64,
    /// a face being drawn (see `painter`): its sig, what it is drawn from, at what scale, its size
    face_want: Option<(u64, u64, f64, f64, f64)>,
    /// its face on the other screen (the desk's in the rack, the rack's on the desk): what it was
    /// drawn for, at what scale. The GPU keeps it, so going back shows it at once.
    spare: Option<(u64, f64, Layer)>,
    /// a shadow being drawn: what for, its size
    shade_want: Option<(u64, f64, f64)>,
    /// the LCD, and what it was drawn from (its text, place and scale)
    pub lcd: Option<(u64, Layer)>,
    /// an LCD, and knobs by group, being drawn: what from, where
    lcd_want: Option<(u64, f64)>,
    mix_want: HashMap<usize, (u64, f64, f64, f64)>,
    /// each app stream's volume, balance and mute as last set here (by group), shown until
    /// PipeWire has caught up
    mix_local: HashMap<usize, (Instant, (f64, f64, bool))>,
    /// what the LCD's second line says for a moment after a volume changes, and until when
    mix_note: Option<(Instant, String)>,
    /// each BAL knob (by group): pushed in, held down or out
    pub bal: HashMap<usize, BalKnob>,
    /// each group's knobs and MUTE LED, and what they were drawn for
    mix_pics: Vec<(usize, u64, Layer)>,
    /// each band SPLIT's key (`face::band_key_pic`): its frame's group, the state it shows
    key_pics: Vec<(usize, u64, Layer)>,
    /// a group's own meter (on a device with two app streams): its lit LEDs, falling smoothly
    glevel: HashMap<usize, [f32; 2]>,
    /// a key in a frame's row held down (the frame's group, which key): it shows pressed, and
    /// does what it does when let go over it
    pub pressed: Option<(usize, face::RowKey)>,
    /// a dark key under its screen held down (ADR 0039): it shows pressed (`dark_pic`), and does
    /// what it does when let go over it
    pub dark_held: Option<face::DarkKey>,
    dark_pic: Option<(u64, Layer)>,
    gmeters: Vec<(usize, (u8, u8), Layer)>,
    /// a DENOISE's knobs, LEARN and lamps (`face::fx_keys_pic`, `fx_knobs_pic`), and its scope as it runs: by its
    /// input's group, what they show
    fx_pics: Vec<(usize, u64, Layer)>,
    scopes: Vec<(usize, u64, Layer)>,
    /// the lamp each DENOISE lit (by its input's group), and the scope's head and threshold it
    /// was found for
    fx_lamps: HashMap<usize, (usize, u32, Option<usize>)>,
    /// a WAVEMAKER's block (`face::gen_pic`): by its output's group, what it shows
    gen_pics: Vec<(usize, u64, Layer)>,
    /// an AMBIENCE's block (`face::amb_pic`): by its output's group, what it shows
    amb_pics: Vec<(usize, u64, Layer)>,
    /// a MIMIC's GROUP and PRESET (`face::mim_pic`) and its knobs (`face::mim_knobs_pic`): by its
    /// input's group (`gi * 2 + part`), what they show
    mim_pics: Vec<(usize, u64, Layer)>,
    /// an ON AIR's block (`face::air_pic`), and its key under its screen (`face::hotkey_pic`)
    air_pics: Vec<(usize, u64, Layer)>,
    hotkey_pic: Option<(u64, Layer)>,
    /// an ON AIR's NOTICE switch (`face::note_pic`)
    note_pics: Vec<(usize, u64, Layer)>,
}

/// How long a volume set here is shown before PipeWire's own is, and the LCD shows it.
const MIX_HOLD: Duration = Duration::from_millis(600);
const MIX_NOTE: Duration = Duration::from_millis(1500);

impl DevView {
    /// What its face is drawn from: drawn again when this changes.
    fn sig(&self, rack_w: Option<f64>, accents: bool, side: face::Side) -> u64 {
        let mut h = DefaultHasher::new();
        (&self.counts, &self.split, &self.dev.name, &self.dev.model, self.dev.state, rack_w.map(f64::to_bits), accents, self.dev.chain, side).hash(&mut h);
        self.dev.groups.iter().for_each(|g| g.mix.as_ref().map(|m| m.volumes.len()).hash(&mut h));
        // the frames' names: they follow the port in use (SPEAKERS, HEADPHONES…), and the
        // layout their width
        (0..self.dev.groups.len()).for_each(|gi| face::name(&self.dev, gi).hash(&mut h));
        self.defs.iter().for_each(|j| (&j.key, &j.label).hash(&mut h));
        h.finish()
    }

    /// A device as first seen: at `at`, nothing drawn yet.
    fn new(dev: Device, split: Vec<bool>, geo: Geometry, (x, y): (f64, f64)) -> Self {
        DevView { dev, split, defs: Vec::new(), counts: Vec::new(), geo, x, y, tx: x, ty: y, dx: x, dy: y, face: None, shade: None, face_sig: 0, face_scale: 0.0, face_want: None, spare: None, shade_want: None, lcd: None, lcd_want: None, mix_want: HashMap::new(), mix_local: HashMap::new(), mix_note: None, bal: HashMap::new(), mix_pics: Vec::new(), key_pics: Vec::new(), glevel: HashMap::new(), pressed: None, gmeters: Vec::new(), fx_pics: Vec::new(), scopes: Vec::new(), fx_lamps: HashMap::new(), gen_pics: Vec::new(), amb_pics: Vec::new(), mim_pics: Vec::new(), air_pics: Vec::new(), hotkey_pic: None, note_pics: Vec::new(), dark_held: None, dark_pic: None }
    }

    /// What frame `gi` is drawn in (`face::inks`): its look's, or the paint's print.
    fn inks(&self, gi: usize, accents: bool) -> face::Inks {
        face::inks(self.dev.finish, self.dev.groups[gi].kind, accents)
    }

    /// How high the face is: a unit for each row of frames (one before it is first drawn).
    pub fn h(&self) -> f64 {
        if self.geo.h > 0.0 { self.geo.h } else { DEV_H }
    }

    /// A group's volume, balance and mute: as last set here, else as PipeWire has them.
    pub fn mix(&self, gi: usize) -> Option<(f64, f64, bool)> {
        let g = self.dev.groups.get(gi)?;
        let m = g.mix.as_ref()?;
        match self.mix_local.get(&gi) {
            Some((at, v)) if at.elapsed() < MIX_HOLD => Some(*v),
            // only a stereo pair has a balance
            _ => Some((m.volume(), if g.balanced() { m.balance() } else { 0.0 }, m.mute)),
        }
    }

    /// A group's own meter: its lit LEDs (0…10), L and R.
    pub fn level(&self, gi: usize) -> [f32; 2] {
        self.glevel.get(&gi).copied().unwrap_or_default()
    }

    /// A group's BAL knob.
    pub fn bal(&self, gi: usize) -> BalKnob {
        self.bal.get(&gi).copied().unwrap_or_default()
    }

    /// Its pictures, bottom to top.
    pub fn layers(&self) -> impl Iterator<Item = &Layer> {
        [self.shade.as_ref().map(|(_, l)| l), self.face.as_ref(), self.lcd.as_ref().map(|(_, l)| l)]
            .into_iter()
            .flatten()
            .chain(self.mix_pics.iter().map(|(_, _, l)| l))
            .chain(self.key_pics.iter().map(|(_, _, l)| l))
            .chain(self.scopes.iter().map(|(_, _, l)| l))
            .chain(self.fx_pics.iter().map(|(_, _, l)| l))
            .chain(self.gen_pics.iter().map(|(_, _, l)| l))
            .chain(self.amb_pics.iter().map(|(_, _, l)| l))
            .chain(self.mim_pics.iter().map(|(_, _, l)| l))
            .chain(self.air_pics.iter().map(|(_, _, l)| l))
            .chain(self.hotkey_pic.iter().map(|(_, l)| l))
            .chain(self.dark_pic.iter().map(|(_, l)| l))
            .chain(self.note_pics.iter().map(|(_, _, l)| l))
            .chain(self.gmeters.iter().map(|(_, _, l)| l))
    }

    pub fn layers_mut(&mut self) -> impl Iterator<Item = &mut Layer> {
        [self.shade.as_mut().map(|(_, l)| l), self.face.as_mut(), self.lcd.as_mut().map(|(_, l)| l)]
            .into_iter()
            .flatten()
            .chain(self.mix_pics.iter_mut().map(|(_, _, l)| l))
            .chain(self.key_pics.iter_mut().map(|(_, _, l)| l))
            .chain(self.scopes.iter_mut().map(|(_, _, l)| l))
            .chain(self.fx_pics.iter_mut().map(|(_, _, l)| l))
            .chain(self.gen_pics.iter_mut().map(|(_, _, l)| l))
            .chain(self.amb_pics.iter_mut().map(|(_, _, l)| l))
            .chain(self.mim_pics.iter_mut().map(|(_, _, l)| l))
            .chain(self.air_pics.iter_mut().map(|(_, _, l)| l))
            .chain(self.hotkey_pic.iter_mut().map(|(_, l)| l))
            .chain(self.dark_pic.iter_mut().map(|(_, l)| l))
            .chain(self.note_pics.iter_mut().map(|(_, _, l)| l))
            .chain(self.gmeters.iter_mut().map(|(_, _, l)| l))
    }
}

/// The rack's one light, as a picture stretched over all its devices: the room's light falling
/// from the top left, so the corner nearer it is lighter and the far one darker, evenly across
/// every device (each face's own sheen made the light go in waves down a stack).
pub(crate) fn light_layer() -> Layer {
    let n = 64u32;
    let pm = Pixmap::new(n, n).map(|mut pm| {
        for y in 0..n {
            for x in 0..n {
                // along the diagonal from the light: the paint as it is nearest it, falling into
                // shade further off (only shade: a light added made the paint look milky, as if
                // one saw through it)
                let t = (x as f32 + y as f32) / (2.0 * (n - 1) as f32);
                let a8 = (0.26 * t.powf(1.2) * 255.0).round() as u8;
                if let Some(p) = resvg::tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, a8) {
                    pm.pixels_mut()[(y * n + x) as usize] = p;
                }
            }
        }
        pm
    });
    Layer { id: next_id(), pm, x: 0.0, y: 0.0, w: 1.0, h: 1.0 }
}

/// The volume as the LCD shows it: "VOL  85%  -4.23 dB" ("GAIN" on an input), or MUTED.
fn vol_text(volume: f64, mute: bool, input: bool) -> String {
    if mute {
        return "MUTED".into();
    }
    let (pct, db) = volume_text(volume);
    format!("{} {pct:>4}  {db:>9}", if input { "GAIN" } else { "VOL" })
}

/// The balance as the LCD shows it: each channel's volume, as the volume is shown, L then R
/// ("BAL  L  60%  R  85%"), or CENTRE.
fn bal_text(volume: f64, balance: f64) -> String {
    if balance.abs() < 0.005 {
        return "BAL CENTRE".into();
    }
    let l = if balance > 0.0 { volume * (1.0 - balance) } else { volume };
    let r = if balance < 0.0 { volume * (1.0 + balance) } else { volume };
    // (as wide whatever the numbers: nothing on the line jumps as it turns)
    format!("BAL  L {:>4}  R {:>4}", volume_text(l).0, volume_text(r).0)
}

/// A note on a device's screen while something on it is turned or set (ADR 0005, its rules): its
/// second line what (a frame's name and the control: HEADPHONES · VOLUME), its third the value.
fn lcd_note(what: &str, value: &str) -> String {
    let fit = |t: &str| text::cut(t, face::LCD_CH);
    format!("{}\n{}", fit(what), fit(value))
}

/// What the LCD says when a frame's volume, balance or mute is set: what the hand turns.
#[derive(Clone, Copy, PartialEq)]
enum Says {
    Volume,
    Balance,
    /// whichever changed (a preset put back, two faders apart)
    Changed,
}

/// What a meter measures for: the frames whose meters show it (`groups`). One measuring
/// what a recording app takes in has its channels mapped to the app's (`map`).
///
/// A meter shows the sound after the frame's volume or gain, everywhere (turned down, it falls;
/// muted, nothing): `vol_of`, the frame whose volume is put on a level measured before it (an
/// output's monitor, what comes into an app that records); `mute_of`, the frame whose mute
/// silences it (a monitor carries the sound even when muted).
#[derive(Clone, Debug, PartialEq)]
struct MeterFor {
    dev: String,
    /// the frames whose meters show it
    groups: Vec<usize>,
    /// measured before this group's volume (an output's monitor, what comes into an app that
    /// records): its volume is put on what is shown, so the meter falls with the fader as
    /// everywhere else (measured after it, an app's output, a microphone: shown as it is)
    vol_of: Option<usize>,
    mute_of: Option<usize>,
    map: Vec<usize>,
}

pub struct Scene {
    pub graph: Graph,
    /// each DENOISE's knobs and points, by its node (ADR 0030)
    pub fx: HashMap<u32, Arc<crate::denoise::Shared>>,
    /// each WAVEMAKER's settings, by its node (ADR 0032)
    pub waves: HashMap<u32, Arc<crate::wave::Shared>>,
    /// each AMBIENCE's settings, by its node (ADR 0034)
    pub ambiences: HashMap<u32, Arc<crate::ambience::Shared>>,
    /// each MIMIC's character and knobs, by its node
    pub mimics: HashMap<u32, Arc<crate::mimic::Shared>>,
    /// each ON AIR, by its input's node (ADR 0036)
    pub onair: HashMap<u32, OnAir>,
    /// the rack's free unit under its last device (x, y, w, h: ADR 0033), and its picture
    pub slot: Option<[f64; 4]>,
    slot_pic: Option<(u64, Layer)>,
    /// ADD DEVICE ▾ held down (ADR 0039): it shows pressed, and opens its list when let go over it
    pub slot_held: bool,
    /// an ON AIR's inner links asked for, not yet in the graph: when (`onair_inner`)
    inner_asked: HashMap<(u32, u32), Instant>,
    /// a DENOISE learning (LEARN), by its node: the point it started at
    pub learning: HashMap<u32, usize>,
    /// in drawing order: the last is on top
    pub devs: Vec<DevView>,
    /// jack key → (device, jack)
    jacks: HashMap<String, (usize, usize)>,
    /// PipeWire port → jack key
    port_jack: HashMap<u32, String>,
    pub cords: Vec<Cord>,
    seq: u64,
    slot_seq: u64,
    /// devices have been placed once (after the first full graph)
    pub laid_out: bool,
    /// physics time not yet stepped
    acc: f32,
    opt: Arc<usvg::Options<'static>>,
    /// commands for PipeWire (meters to start and stop), sent by whoever owns the connection
    pub outbox: Vec<Cmd>,
    /// meter id by the ports it measures, and what each meter is for, and its peaks
    meters: HashMap<Vec<u32>, u32>,
    meter_dev: HashMap<u32, MeterFor>,
    peaks: HashMap<u32, Vec<f32>>,
    next_meter: u32,
    /// young streams waiting to be shown, at the last look
    young: usize,
    /// cords: 0 shown, 1 faded, 2 hidden
    pub cables: u8,
    /// where devices sat last time (settings) or in a preset, used when they appear
    pub saved_pos: HashMap<String, (f64, f64)>,
    /// devices in a 19" rack instead of on the desk; the rack's order, width and height
    pub rack: bool,
    /// the rack seen from behind: its jacks and cords; from the front, its controls (ADR 0041)
    pub rear: bool,
    pub rack_order: Vec<String>,
    rack_w: Option<f64>,
    /// how far down the devices reach in the rack: the bottom of the last one's units (of the
    /// tallest rack)
    rack_h: f64,
    /// how wide and tall the window's field is (its units): the rack is as wide; racks go side
    /// by side when the devices don't fit its height in one, the devices going down the first and
    /// on into the next
    rack_room: (f64, f64),
    racks: usize,
    /// the rails' pictures at a scale: a unit of the left and the right rail, each also without
    /// the line over it (the first unit's: the panel is there), and the units' numbers
    rails: Option<Rails>,
    /// faces and shadows being drawn on the painter's threads
    inbox: painter::Inbox,
    /// a device on the desk grew (more jacks): the ones it now lies over make room on the next tick
    crowded: bool,
    /// while a device is dragged on the desk, the lines it is aligned along: (x0, y0, x1, y1)
    pub guides: Vec<[f64; 4]>,
    /// where the dragged device sticks (x, y), each while the hand keeps near it
    snapped: (Option<f64>, Option<f64>),
    /// devices dragged on the desk stick to each other's edges and centres (else they go
    /// exactly where they are held)
    pub align: bool,
    /// each group on a band of its kind's colour (K)
    pub accents: bool,
    /// pictures laid over the faces: the plus badge of a mult's free jack, then (from
    /// `JACK_PICS`) a jack ringed in each group colour of `face::ACCENTS`; then, from `CUE_PICS`, the cue's marks: the disc under a jack kept on, the ring
    /// round a jack heard, and the red ring of one that would feed back; then the rings round
    /// the jacks a cord's end in the hand may go into (`TARGET_PICS`): green, and gold for the
    /// one it is pulled to; last the halves of a disc (`HALF_PICS`: left, right) and a split
    /// pair's marks (`PAIR_PICS`: disc, ring, red ring)
    pub jack_pics: [Option<Layer>; PAIR_PICS + 3],
    /// the one light over the whole rack (`rack_light`), laid over its devices
    pub light: Layer,
    /// counts what PipeWire said (but the levels) and the devices made from it: what is worked
    /// out from them is worked out again when it moves on
    pub rev: u64,
    /// what the last `tick` spent on each of its parts, for the frame log
    pub spent: Vec<(&'static str, Duration)>,
    /// what the last `prepare` spent on each of its parts, for the frame log
    pub prep_spent: Vec<(&'static str, Duration)>,
    pics_scale: f64,
    /// what the pointer is over; its cords stand out, the others fade (`lit` eases in and out,
    /// `lit_for` keeps what was hovered while it fades out)
    pub hover: Hover,
    lit_for: Hover,
    lit: f32,
    /// the links changed since the last preset was saved or loaded
    pub edited: bool,
    /// PipeWire's settings (clock.rate, clock.quantum…) and version
    pub settings: HashMap<String, String>,
    pub version: Option<String>,
    /// jack pairs just pulled apart, not to be plugged back in from links PipeWire hasn't removed yet
    suppress: Vec<((String, String), f32)>,
    /// link changes, for undo and redo: (added, removed) port pairs
    undo: Vec<Change>,
    redo: Vec<Change>,
    /// devices hidden by hand (by key), and those of them PipeWire has now
    pub hidden: Vec<String>,
    pub hidden_devs: Vec<Device>,
    /// hidden devices that came back by themselves (they got a cord), by name, for the app to say
    pub shown_again: Vec<String>,
    /// a light runs inside each cord that carries sound (W)
    pub flow: bool,
    /// the window's desk area (logical pixels): ARRANGE shapes its rows to it
    pub view_w: f64,
    pub view_h: f64,
}


/// How close devices on the desk may come to each other.
const GAP: f64 = 8.0;
/// How long the light takes along a cord, in seconds.
const FLOW_TRIP: f32 = 1.4;
/// ARRANGE's spacing, on one step U: between devices (in a row, between rows) U; between kinds 2U;
/// between flow columns (room for cords) 4U; between the patched devices and the rest, and round
/// the whole desk when fitted, 2U. Close enough that the faces fill the window, apart enough to
/// read as separate gear.
const U: f64 = 12.0;
const ROW_GAP: f64 = U;
const DEV_GAP: f64 = U;
const KIND_GAP: f64 = 2.0 * U;
const COL_GAP: f64 = 4.0 * U;
pub const EDGE: f64 = 2.0 * U;
/// How near (in pixels on the screen) an edge or centre of a dragged device must come to
/// another's to stick to it, and how far the hand must then pull it to come free.
const SNAP: f64 = 16.0;
const UNSNAP: f64 = 32.0;

/// Whether two devices on the desk, at (x, y), `w` wide and `h` high, are at least `gap` apart.
fn apart((ax, ay, aw, ah): (f64, f64, f64, f64), (bx, by, bw, bh): (f64, f64, f64, f64), gap: f64) -> bool {
    ax + aw + gap <= bx || bx + bw + gap <= ax || ay + ah + gap <= by || by + bh + gap <= ay
}

/// The furthest point on the way from `from` to `to` where `free` still holds (`from` must).
fn reach(free: &impl Fn((f64, f64)) -> bool, from: (f64, f64), to: (f64, f64)) -> (f64, f64) {
    let at = |m: f64| (from.0 + (to.0 - from.0) * m, from.1 + (to.1 - from.1) * m);
    if free(to) {
        return to;
    }
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..14 {
        let m = (lo + hi) / 2.0;
        if free(at(m)) { lo = m } else { hi = m }
    }
    at(lo)
}

impl Scene {
    pub fn new() -> Self {
        Scene {
            graph: Graph::default(),
            fx: HashMap::new(),
            waves: HashMap::new(),
            ambiences: HashMap::new(),
            mimics: HashMap::new(),
            onair: HashMap::new(),
            slot: None,
            slot_pic: None,
            slot_held: false,
            inner_asked: HashMap::new(),
            learning: HashMap::new(),
            devs: Vec::new(),
            jacks: HashMap::new(),
            port_jack: HashMap::new(),
            cords: Vec::new(),
            seq: 0,
            slot_seq: 0,
            laid_out: false,
            acc: 0.0,
            opt: text::svg_options(),
            outbox: Vec::new(),
            meters: HashMap::new(),
            meter_dev: HashMap::new(),
            peaks: HashMap::new(),
            next_meter: 1,
            young: 0,
            cables: 0,
            saved_pos: HashMap::new(),
            rack: false,
            rear: false,
            rack_order: Vec::new(),
            rack_w: None,
            rack_h: 0.0,
            rack_room: (0.0, 0.0),
            racks: 1,
            rails: None,
            inbox: painter::Inbox::default(),
            crowded: false,
            guides: Vec::new(),
            snapped: (None, None),
            align: true,
            accents: true,
            jack_pics: std::array::from_fn(|_| None),
            light: light_layer(),
            spent: Vec::new(),
            prep_spent: Vec::new(),
            pics_scale: 0.0,
            hover: Hover::None,
            lit_for: Hover::None,
            lit: 0.0,
            edited: false,
            settings: HashMap::new(),
            version: None,
            suppress: Vec::new(),
            undo: Vec::new(),
            redo: Vec::new(),
            hidden: Vec::new(),
            hidden_devs: Vec::new(),
            shown_again: Vec::new(),
            flow: true,
            rev: 0,
            view_w: 1400.0,
            view_h: 820.0,
        }
    }

    /// Takes in what PipeWire reported; true when something to draw changed.
    pub fn apply(&mut self, events: impl IntoIterator<Item = Event>) -> bool {
        let mut changed = false;
        let mut graph = false;
        for ev in events {
            if !matches!(ev, Event::Levels(_) | Event::Profile(_)) {
                self.rev += 1;
            }
            match &ev {
                Event::Error(e) => eprintln!("patchcord: {e}"),
                Event::Levels(l) => {
                    for (id, p) in l {
                        self.peaks.insert(*id, p.clone());
                    }
                    if std::env::var_os("PATCHCORD_DEBUG").is_some() && l.iter().any(|(_, p)| p.iter().any(|v| *v > 0.001)) {
                        let named: Vec<String> = l.iter().map(|(id, p)| format!("{}={:.2?}", self.meter_dev.get(id).map_or("?", |m| m.dev.as_str()), p)).collect();
                        eprintln!("levels: {}", named.join(" "));
                    }
                    changed = true;
                }
                Event::Setting { key, value } => {
                    self.settings.insert(key.clone(), value.clone());
                    changed = true;
                }
                Event::Version(v) => {
                    self.version = Some(v.clone());
                    changed = true;
                }
                Event::Denoise { id, shared } => {
                    self.fx.insert(*id, shared.clone());
                    changed = true;
                }
                Event::Wave { id, shared } => {
                    self.waves.insert(*id, shared.clone());
                    changed = true;
                }
                Event::Ambience { id, shared } => {
                    self.ambiences.insert(*id, shared.clone());
                    changed = true;
                }
                Event::Mimic { id, shared } => {
                    self.mimics.insert(*id, shared.clone());
                    changed = true;
                }
                Event::OnAir { id, n } => {
                    self.onair.insert(*id, OnAir { n: *n, gate: crate::onair::Gate::default(), key: String::new(), sound: crate::onair::START_SOUND });
                    changed = true;
                }
                Event::Removed(id) => {
                    self.fx.remove(id);
                    self.waves.remove(id);
                    self.ambiences.remove(id);
                    self.mimics.remove(id);
                    self.onair.remove(id);
                    self.learning.remove(id);
                }
                _ => {}
            }
            graph |= self.graph.apply(&ev);
        }
        if graph && self.graph.synced {
            self.sync();
        }
        changed || graph
    }

    /// Devices and cords to match the graph: devices keep their place and switches.
    fn sync(&mut self) {
        self.rev += 1;
        let order: Vec<String> = self.devs.iter().map(|d| d.dev.key.clone()).collect();
        let mut old: HashMap<String, DevView> = self.devs.drain(..).map(|d| (d.dev.key.clone(), d)).collect();
        let mut fresh = Vec::new();
        // devices hidden by hand stay out, unless one has a cord now (to a device that is shown
        // or hidden; a meter or the cue doesn't count): a cord must never lead nowhere
        let devices = self.graph.devices();
        let ports_of = |d: &Device| -> HashSet<u32> { d.groups.iter().flat_map(|g| g.ports.iter().map(|p| p.id)).collect() };
        let all: HashSet<u32> = devices.iter().flat_map(ports_of).collect();
        let links = self.graph.links();
        self.hidden_devs.clear();
        for dev in devices {
            if self.hidden.contains(&dev.key) {
                let mine = ports_of(&dev);
                let linked = links.iter().any(|l| (mine.contains(&l.out_port) && all.contains(&l.in_port)) || (mine.contains(&l.in_port) && all.contains(&l.out_port)));
                if !linked {
                    self.hidden_devs.push(dev);
                    continue;
                }
                self.hidden.retain(|k| *k != dev.key);
                self.shown_again.push(dev.name.clone());
            }
            let dv = match old.remove(&dev.key) {
                Some(mut dv) => {
                    if dv.split.len() != dev.groups.len() {
                        dv.split = vec![false; dev.groups.len()];
                    }
                    // (its cords' colour stays)
                    let color = dv.dev.color;
                    dv.dev = dev;
                    dv.dev.color = color;
                    dv
                }
                None => {
                    let split = vec![false; dev.groups.len()];
                    fresh.push(dev.key.clone());
                    DevView::new(dev, split, Geometry::default(), (0.0, 0.0))
                }
            };
            self.devs.push(dv);
        }
        // a new device's colour: one no other device has (its own first), else the one fewest
        // have, so no two look alike while there are colours to go round
        for key in &fresh {
            let mut count = [0usize; crate::graph::PALETTE.len()];
            for d in self.devs.iter().filter(|d| !fresh.contains(&d.dev.key) || fresh.iter().position(|k| *k == d.dev.key) < fresh.iter().position(|k| k == key)) {
                if let Some(i) = crate::graph::PALETTE.iter().position(|c| *c == d.dev.color) {
                    count[i] += 1;
                }
            }
            let Some(d) = self.devs.iter_mut().find(|d| d.dev.key == *key) else { continue };
            let own = crate::graph::PALETTE.iter().position(|c| *c == d.dev.color).unwrap_or(0);
            let n = count.len();
            let best = (0..n).map(|k| (own + k) % n).min_by_key(|i| count[*i]).unwrap_or(own);
            d.dev.color = crate::graph::PALETTE[best];
        }
        // keep the drawing order the user made by dragging
        self.devs.sort_by_key(|d| order.iter().position(|k| *k == d.dev.key).unwrap_or(usize::MAX));
        self.follow_splits();
        self.index();
        self.meters();
        self.onair_inner();
        self.reconcile();
        self.slots();
        if !self.laid_out {
            self.laid_out = true;
            self.arrange();
        } else {
            self.place_new(&fresh);
        }
        // devices that have a remembered place go back to it, unless another device sits there
        // now (an app that comes back after the others moved): then it goes below them all
        let bottom = self.devs.iter().filter(|d| !fresh.contains(&d.dev.key)).map(|d| d.ty + d.h() + 46.0).fold(40.0, f64::max);
        let mut below = bottom;
        for i in 0..self.devs.len() {
            if !fresh.contains(&self.devs[i].dev.key) {
                continue;
            }
            if let Some(&(x, y)) = self.saved_pos.get(&self.devs[i].dev.key) {
                let (w, h) = (self.devs[i].geo.w, self.devs[i].h());
                let taken = !self.others(i).all(|o| apart((x, y, w, h), (o.tx, o.ty, o.geo.w, o.h()), 0.0));
                if taken {
                    (self.devs[i].tx, self.devs[i].ty) = (40.0, below);
                    below += h + 46.0;
                } else {
                    (self.devs[i].tx, self.devs[i].ty) = (x, y);
                }
            }
            let d = &mut self.devs[i];
            (d.dx, d.dy) = (d.tx, d.ty);
        }
        if self.rack {
            self.layout_rack(None);
        }
        for d in self.devs.iter_mut().filter(|d| fresh.contains(&d.dev.key)) {
            (d.x, d.y) = (d.tx, d.ty);
        }
        self.crowded = true;
    }

    /// The stereo group (device, group) of each port of a stereo jack shown.
    fn stereo_groups(&self) -> HashMap<u32, (usize, usize)> {
        let mut group_of = HashMap::new();
        for (di, d) in self.devs.iter().enumerate() {
            for (gi, g) in d.dev.groups.iter().enumerate().filter(|(_, g)| g.stereo) {
                for p in &g.ports {
                    group_of.insert(p.id, (di, gi));
                }
            }
        }
        group_of
    }

    /// A stereo jack that links tie channel by channel to a split pair is split too (a stream
    /// that starts playing to split headphones, say): as one jack it would show two cords that
    /// each carry only L or R. A jack linked to L with both its channels (a cord pulled from L
    /// into it) stays whole.
    fn follow_splits(&mut self) {
        let links = self.graph.links();
        let group_of = self.stereo_groups();
        let split = |devs: &[DevView], (di, gi): (usize, usize)| devs[di].split.get(gi).copied().unwrap_or(false);
        for l in &links {
            let (Some(&a), Some(&b)) = (group_of.get(&l.out_port), group_of.get(&l.in_port)) else { continue };
            for (x, px, y) in [(a, l.out_port, b), (b, l.in_port, a)] {
                // how many of y's channels the split side's port is linked to
                let to_y = links.iter().filter(|m| (m.out_port == px && group_of.get(&m.in_port) == Some(&y)) || (m.in_port == px && group_of.get(&m.out_port) == Some(&y))).count();
                if split(&self.devs, x) && !split(&self.devs, y) && to_y == 1 {
                    self.devs[y.0].split[y.1] = true;
                }
            }
        }
    }

    /// Faces' geometry. In the rack every face is as wide as the rack: the window between its rails
    /// (vents take what a face's frames don't need, frames that don't fit go on to more units); as
    /// many racks side by side as there is room for 19" ones (and each as wide as the widest frame
    /// needs). Without a window (pictures): as wide as the widest face needs.
    fn regeo(&mut self) {
        self.rack_w = self.rack.then(|| {
            let side = self.side();
            let least = self.devs.iter().map(|d| side.min_w(&d.dev, &d.defs, &d.counts)).fold(0.0, f64::max);
            let (room, tall) = self.rack_room;
            if room <= 0.0 {
                self.racks = 1;
                return self.devs.iter().map(|d| side.natural_w(&d.dev, &d.defs, &d.counts, true)).fold(RACK_MIN, f64::max);
            }
            // one rack while the devices fit the window's height in it; else as many side by side
            // as it takes to fit (each still as wide as its widest device needs), or, if no number
            // of them does, the number whose tallest rack is the shortest
            let fit = |n: usize| room / n as f64 - 2.0 * RAIL_NUMS;
            let order = self.rack_keys();
            let tallest = |n: usize| {
                let hs: Vec<f64> = order.iter().filter_map(|k| self.devs.iter().find(|d| d.dev.key == *k)).map(|d| side.units(&d.dev, &d.defs, &d.counts, fit(n)) as f64 * RACK_U).collect();
                let col = columns(&hs, n);
                (0..n).map(|c| hs.iter().zip(&col).filter(|(_, k)| **k == c).map(|(h, _)| h).sum::<f64>()).fold(0.0, f64::max) + RACK_GAP / 2.0
            };
            let (mut n, mut best) = (1, tallest(1));
            let mut k = 2;
            while best > tall && k <= self.devs.len() && fit(k) >= least {
                let t = tallest(k);
                if t < best - 0.5 {
                    (n, best) = (k, t);
                }
                k += 1;
            }
            self.racks = n;
            fit(n).max(least)
        });
        let side = self.side();
        for d in &mut self.devs {
            d.geo = face::geometry(&d.dev, &d.defs, &d.counts, self.rack_w, self.accents, side);
        }
    }

    /// Which side of the devices shows: on the desk the whole of them; in the rack the front or
    /// the rear (ADR 0041).
    pub fn side(&self) -> face::Side {
        match (self.rack, self.rear) {
            (false, _) => face::Side::Whole,
            (true, false) => face::Side::Front,
            (true, true) => face::Side::Rear,
        }
    }

    /// Whether cords show (and are taken in the hand): not on the rack's front (ADR 0041).
    pub fn cords_shown(&self) -> bool {
        self.side() != face::Side::Front
    }

    /// The rack seen from behind (its jacks and cords) or from the front (its controls), at once:
    /// no animation; the cords come at rest (ADR 0041).
    pub fn set_rear(&mut self, on: bool) {
        if on == self.rear {
            return;
        }
        self.rear = on;
        self.regeo();
        if self.rack {
            self.layout_rack(None);
            for d in &mut self.devs {
                (d.x, d.y) = (d.tx, d.ty);
            }
        }
    }

    /// The devices' keys in the rack's order (the new ones last).
    fn rack_keys(&self) -> Vec<String> {
        let mut order: Vec<String> = self.rack_order.iter().filter(|k| self.devs.iter().any(|d| d.dev.key == **k)).cloned().collect();
        for d in &self.devs {
            if !order.contains(&d.dev.key) {
                order.push(d.dev.key.clone());
            }
        }
        order
    }

    /// Stacks the devices in the rack in its order. While one is dragged (`dragged`), it goes where
    /// it is held and the others make room for it.
    fn layout_rack(&mut self, dragged: Option<&str>) {
        let mut order = self.rack_keys();
        if let Some(k) = dragged
            && let Some(d) = self.devs.iter().find(|d| d.dev.key == k)
        {
            // within its own rack it trades places with a neighbour only once carried past that
            // neighbour's middle (its top above the one above's, its bottom below the one below's):
            // the others stay put while it is only touched or nudged
            let h_of = |o: &str| self.devs.iter().find(|x| x.dev.key == o).map_or(DEV_H, DevView::h) + RACK_GAP;
            let hs: Vec<f64> = order.iter().map(|o| h_of(o)).collect();
            let col = columns(&hs, self.racks);
            let pitch = rack_pitch(self.rack_w.unwrap_or(RACK_MIN));
            let held = (((d.x + d.geo.w / 2.0) / pitch).floor().max(0.0) as usize).min(self.racks.max(1) - 1);
            if let Some(at) = order.iter().position(|o| o == k)
                && col[at] == held
            {
                // where each one's slot is now, the dragged one in its own
                let mut tops = vec![0.0; order.len()];
                let mut y = RACK_GAP;
                for i in 0..order.len() {
                    if i > 0 && col[i] != col[i - 1] {
                        y = RACK_GAP;
                    }
                    tops[i] = y;
                    y += hs[i];
                }
                let (top, bottom) = (d.y, d.y + d.h());
                let mut to = at;
                if at > 0 && col[at - 1] == held && top < tops[at - 1] + (hs[at - 1] - RACK_GAP) / 2.0 {
                    to = at - 1;
                } else if at + 1 < order.len() && col[at + 1] == held && bottom > tops[at + 1] + (hs[at + 1] - RACK_GAP) / 2.0 {
                    to = at + 1;
                }
                if to != at {
                    order.swap(at, to);
                }
                return self.place_rack(order, dragged);
            }
            // into another rack: the others stacked without it (down the racks as they would go),
            // and it put before the first one past it there
            order.retain(|o| o != k);
            let hs: Vec<f64> = order.iter().map(|o| self.devs.iter().find(|x| x.dev.key == *o).map_or(DEV_H, DevView::h) + RACK_GAP).collect();
            let col = columns(&hs, self.racks);
            let pitch = rack_pitch(self.rack_w.unwrap_or(RACK_MIN));
            let held = (((d.x + d.geo.w / 2.0) / pitch).floor().max(0.0) as usize).min(self.racks.max(1) - 1);
            let mid = d.y + d.h() / 2.0;
            let (mut y, mut idx) = (RACK_GAP, order.len());
            for i in 0..order.len() {
                if i > 0 && col[i] != col[i - 1] {
                    y = RACK_GAP;
                }
                if col[i] > held || (col[i] == held && mid < y + (hs[i] - RACK_GAP) / 2.0) {
                    idx = i;
                    break;
                }
                y += hs[i];
            }
            order.insert(idx, k.to_owned());
        }
        self.place_rack(order, dragged);
    }

    /// Puts the devices in the rack in `order`, but for the one being dragged (it goes where it
    /// is held).
    fn place_rack(&mut self, order: Vec<String>, dragged: Option<&str>) {
        // each face in its units, a gap below the one above (and the first a gap below the top);
        // down the first rack and on into the next
        // (and the free unit after the last, ADD DEVICE ▾ on it, ADR 0033: it goes down the racks
        // as a device of one unit would)
        let mut hs: Vec<f64> = order.iter().map(|k| self.devs.iter().find(|d| d.dev.key == *k).map_or(DEV_H, DevView::h) + RACK_GAP).collect();
        hs.push(RACK_U);
        let col = columns(&hs, self.racks);
        hs.pop();
        let pitch = rack_pitch(self.rack_w.unwrap_or(RACK_MIN));
        let (mut y, mut bottom) = (RACK_GAP, 0.0f64);
        for (i, k) in order.iter().enumerate() {
            if i > 0 && col[i] != col[i - 1] {
                y = RACK_GAP;
            }
            if let Some(d) = self.devs.iter_mut().find(|d| d.dev.key == *k)
                && Some(k.as_str()) != dragged
            {
                (d.tx, d.ty) = (col[i] as f64 * pitch, y);
            }
            y += hs[i];
            bottom = bottom.max(y);
        }
        let last = col[order.len()];
        if order.last().is_some_and(|_| col[order.len() - 1] != last) {
            y = RACK_GAP;
        }
        self.slot = Some([last as f64 * pitch, y, self.rack_w.unwrap_or(RACK_MIN), RACK_U - RACK_GAP]);
        bottom = bottom.max(y + RACK_U);
        self.rack_order = order;
        self.rack_h = bottom.max(RACK_GAP) - RACK_GAP / 2.0;
    }

    /// Where the one light goes (world units): over the whole rack, from its top left to its
    /// bottom right (where a device is carried doesn't move it); on the desk, over all the
    /// devices, from the top left of the first to the bottom right of the last.
    pub fn rack_light(&self) -> Option<[f64; 4]> {
        if self.devs.is_empty() {
            return None;
        }
        if let Some((l, r, _)) = self.rack_extent() {
            return Some([l, 0.0, r - l, self.rack_h.max(RACK_U)]);
        }
        let (x0, y0) = self.devs.iter().fold((f64::MAX, f64::MAX), |a, d| (a.0.min(d.x), a.1.min(d.y)));
        let (x1, y1) = self.devs.iter().fold((f64::MIN, f64::MIN), |a, d| (a.0.max(d.x + d.geo.w), a.1.max(d.y + d.h())));
        Some([x0, y0, x1 - x0, y1 - y0])
    }

    /// Lays the one light (`rack_light`) on each device in `out`, and not between them, as the
    /// window does: for pictures without a GPU. `to_px`: world point to the picture's pixels;
    /// `scale`: its pixels a world unit.
    pub fn draw_light(&self, out: &mut Pixmap, to_px: impl Fn(f64, f64) -> (f32, f32), scale: f64) {
        let (Some(pm), Some(whole)) = (&self.light.pm, self.rack_light()) else { return };
        let (gx, gy) = to_px(whole[0], whole[1]);
        let (sx, sy) = ((whole[2] * scale) as f32 / pm.width() as f32, (whole[3] * scale) as f32 / pm.height() as f32);
        let shader = resvg::tiny_skia::Pattern::new(pm.as_ref(), resvg::tiny_skia::SpreadMode::Pad, resvg::tiny_skia::FilterQuality::Bilinear, 1.0, Transform::from_row(sx, 0.0, 0.0, sy, gx, gy));
        let paint = Paint { shader, ..Default::default() };
        for d in &self.devs {
            let (x, y) = to_px(d.x, d.y);
            if let Some(r) = Rect::from_xywh(x, y, (d.geo.w * scale) as f32, (d.h() * scale) as f32) {
                out.fill_rect(r, &paint, Transform::identity(), None);
            }
        }
    }

    /// The ids of every picture of the desk or rack (to keep on the GPU while ENGINE shows).
    pub fn layer_ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.devs.iter().flat_map(|d| d.layers().map(|l| l.id)).chain(self.pic_ids()).chain(self.rails.iter().flat_map(Rails::ids)).chain([self.light.id]).chain(self.slot_pic.iter().map(|(_, l)| l.id))
    }

    /// The rack's free unit's picture and where it is (world units), in the rack only.
    pub fn slot_layer(&self) -> Option<(&Layer, [f64; 4])> {
        let r = self.slot.filter(|_| self.rack)?;
        self.slot_pic.as_ref().map(|(_, l)| (l, r))
    }

    /// Whether ADD DEVICE ▾ on the free unit is under a world point; its rectangle (world units).
    pub fn slot_key(&self) -> Option<[f64; 4]> {
        let [x, y, w, _] = self.slot.filter(|_| self.rack)?;
        let [kx, ky, kw, kh] = face::free_unit_key(w);
        Some([x + kx, y + ky, kw, kh])
    }

    pub fn slot_key_at(&self, x: f64, y: f64) -> bool {
        self.slot_key().is_some_and(|k| super::inside(k, x, y))
    }

    /// The ids of the pictures laid over the faces now and then (the spare devices', the jacks'
    /// and their marks): kept on the GPU between the frames that show them.
    pub fn pic_ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.spare_ids().chain(self.jack_pics.iter().flatten().map(|l| l.id))
    }

    /// The faces kept for the other screen: the GPU keeps them.
    pub fn spare_ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.devs.iter().filter_map(|d| d.spare.as_ref().map(|(_, _, l)| l.id))
    }

    /// Devices into the rack, or back to their places on the desk.
    pub fn set_rack(&mut self, on: bool) {
        if on == self.rack {
            return;
        }
        self.rack = on;
        self.regeo();
        if on {
            self.layout_rack(None);
        } else {
            for d in &mut self.devs {
                (d.tx, d.ty) = (d.dx, d.dy);
            }
        }
        // straight to their places: no gliding between the desk and the rack
        for d in &mut self.devs {
            (d.x, d.y) = (d.tx, d.ty);
        }
    }

    /// A device dragged by the hand towards (x, y). On the desk devices don't go over each other:
    /// one pushed against another stops at it and slides along its edge. One that already lies
    /// over another (from an older version) moves freely until it is clear.
    /// `px`: how much of the world one pixel of the screen shows.
    pub fn drag_device(&mut self, key: &str, x: f64, y: f64, px: f64) {
        let Some(i) = self.devs.iter().position(|d| d.dev.key == key).filter(|_| !self.rack) else {
            return self.move_device(key, x, y);
        };
        let from = (self.devs[i].dx, self.devs[i].dy);
        let mut to = self.snap(i, (x, y), px);
        let free = |at: (f64, f64)| self.free_at(i, at);
        if free(from) && !free(to) {
            // as far as it goes straight, then along the edge it met, whichever way goes further
            let s = reach(&free, from, to);
            let (ax, ay) = (reach(&free, s, (x, s.1)), reach(&free, s, (s.0, y)));
            to = if (ax.0 - s.0).abs() >= (ay.1 - s.1).abs() { ax } else { ay };
        }
        self.guides = self.guides_at(i, to);
        self.move_device(key, to.0, to.1);
    }

    /// The devices other than device `i`.
    fn others(&self, i: usize) -> impl Iterator<Item = &DevView> {
        self.devs.iter().enumerate().filter(move |(j, _)| *j != i).map(|(_, o)| o)
    }

    /// Whether device `i` at `at` on the desk keeps clear of the others.
    fn free_at(&self, i: usize, (x, y): (f64, f64)) -> bool {
        let (w, h) = (self.devs[i].geo.w, self.devs[i].h());
        self.others(i).all(|o| apart((x, y, w, h), (o.dx, o.dy, o.geo.w, o.h()), GAP))
    }

    /// Where device `i`, held at `at` on the desk, settles: lined up with another device by the
    /// left edges, centres or right edges, or by the tops, or just beside, above or below one
    /// (as close as devices may come). It sticks there lightly when the hand brings it near,
    /// and holds while the hand stays near (so it doesn't flicker between stuck and free),
    /// until pulled well away. Only places where it keeps clear of the others count.
    fn snap(&mut self, i: usize, at: (f64, f64), px: f64) -> (f64, f64) {
        if !self.align {
            self.snapped = (None, None);
            return at;
        }
        let (w, h) = (self.devs[i].geo.w, self.devs[i].h());
        let (mut xs, mut ys) = (Vec::new(), Vec::new());
        for o in self.others(i) {
            xs.extend([o.dx, o.dx + (o.geo.w - w) / 2.0, o.dx + o.geo.w - w, o.dx + o.geo.w + GAP, o.dx - GAP - w]);
            ys.extend([o.dy, o.dy + o.h() + GAP, o.dy - h - GAP]);
        }
        // the choices on each axis, nearest first: where it already sticks, those near, or none
        let choices = |held: Option<f64>, raw: f64, all: &[f64]| {
            let mut near: Vec<f64> = all.iter().copied().filter(|v| (v - raw).abs() < SNAP * px).collect();
            near.sort_by(|a, b| (a - raw).abs().total_cmp(&(b - raw).abs()));
            let mut c: Vec<Option<f64>> = held.filter(|h| (h - raw).abs() < UNSNAP * px).into_iter().chain(near).map(Some).collect();
            c.push(None);
            c
        };
        let (cx, cy) = (choices(self.snapped.0, at.0, &xs), choices(self.snapped.1, at.1, &ys));
        let pick = cx.iter().flat_map(|x| cy.iter().map(move |y| (*x, *y))).find(|(x, y)| self.free_at(i, (x.unwrap_or(at.0), y.unwrap_or(at.1))));
        self.snapped = pick.unwrap_or((None, None));
        (self.snapped.0.unwrap_or(at.0), self.snapped.1.unwrap_or(at.1))
    }

    /// The guide lines for device `i` at `at`: every edge or centre it shares with another
    /// device on the axis it sticks on, drawn across both.
    fn guides_at(&self, i: usize, at: (f64, f64)) -> Vec<[f64; 4]> {
        let (w, h) = (self.devs[i].geo.w, self.devs[i].h());
        let lines = |x: f64, w: f64| [x, x + w / 2.0, x + w];
        let same = |a: f64, b: f64| (a - b).abs() < 0.5;
        let mut guides = Vec::new();
        for o in self.others(i) {
            let (y0, y1) = (at.1.min(o.dy) - 14.0, (at.1 + h).max(o.dy + o.h()) + 14.0);
            let (x0, x1) = (at.0.min(o.dx) - 14.0, (at.0 + w).max(o.dx + o.geo.w) + 14.0);
            if self.snapped.0.is_some_and(|s| same(s, at.0)) {
                for v in lines(at.0, w).into_iter().filter(|v| lines(o.dx, o.geo.w).iter().any(|t| same(*t, *v))) {
                    guides.push([v, y0, v, y1]);
                }
            }
            if self.snapped.1.is_some_and(|s| same(s, at.1)) && same(at.1, o.dy) {
                for v in lines(at.1, h.min(o.h())) {
                    guides.push([x0, v, x1, v]);
                }
            }
        }
        guides
    }

    /// Devices on the desk that lie over one another (one grew when its jacks were split, or got
    /// another cord) move apart: of two, the one further right moves right, or the lower one
    /// down, whichever is the shorter way, and on along the line they push. They glide there.
    fn make_room(&mut self) {
        for _ in 0..200 {
            let mut moved = false;
            for i in 0..self.devs.len() {
                for j in 0..self.devs.len() {
                    let (a, b) = (&self.devs[i], &self.devs[j]);
                    if i == j || (b.dx, b.dy) < (a.dx, a.dy) || apart((a.dx, a.dy, a.geo.w, a.h()), (b.dx, b.dy, b.geo.w, b.h()), GAP) {
                        continue;
                    }
                    // how far b must go right, or down, to clear a
                    let right = a.dx + a.geo.w + GAP - b.dx;
                    let down = a.dy + a.h() + GAP - b.dy;
                    let push_down = b.dy >= a.dy && down < right;
                    let b = &mut self.devs[j];
                    if push_down {
                        b.dy += down;
                    } else {
                        b.dx += right;
                    }
                    if !self.rack {
                        (b.tx, b.ty) = (b.dx, b.dy);
                    }
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
    }

    /// A device dragged to (x, y): on the desk that is its place; in the rack the others make room.
    pub fn move_device(&mut self, key: &str, x: f64, y: f64) {
        if let Some(d) = self.devs.iter_mut().find(|d| d.dev.key == key) {
            (d.x, d.y, d.tx, d.ty) = (x, y, x, y);
            if !self.rack {
                (d.dx, d.dy) = (x, y);
            }
        }
        if self.rack {
            self.layout_rack(Some(key));
        }
    }

    /// A dragged device let go: in the rack it slides into its slot.
    pub fn drop_device(&mut self) {
        self.guides.clear();
        self.snapped = (None, None);
        if self.rack {
            self.layout_rack(None);
        }
    }

    fn index(&mut self) {
        // (the jacks change: what is worked out from them is worked out again)
        self.rev += 1;
        self.jacks.clear();
        self.port_jack.clear();
        for (di, d) in self.devs.iter_mut().enumerate() {
            d.defs = face::jacks(&d.dev, &d.split);
            d.counts = vec![0; d.defs.len()];
            for (ji, j) in d.defs.iter().enumerate() {
                self.jacks.insert(j.key.clone(), (di, ji));
                for p in &j.ports {
                    self.port_jack.insert(*p, j.key.clone());
                }
            }
        }
        self.regeo();
    }

    /// Each ON AIR's inner links (ADR 0036): its input side's monitor into its virtual source, a
    /// channel each, made as soon as both are there with their ports, and again if one goes (asked
    /// again after a while if PipeWire hasn't made it).
    fn onair_inner(&mut self) {
        let now = Instant::now();
        let links = self.graph.links();
        let sides: Vec<String> = self
            .graph
            .objects()
            .filter(|(_, k, p)| *k == crate::pw::Kind::Node && crate::graph::is_onair_in(p))
            .filter_map(|(_, _, p)| p.get("node.name").cloned())
            .collect();
        self.inner_asked.retain(|pair, t| now.duration_since(*t) < Duration::from_secs(3) && !links.iter().any(|l| (l.out_port, l.in_port) == *pair));
        for rx in sides {
            let Some(tx) = rx.strip_suffix(".in") else { continue };
            for ch in ["FL", "FR"] {
                let (Some(o), Some(i)) = (self.graph.find_port(&rx, &format!("monitor_{ch}")), self.graph.find_port(tx, &format!("input_{ch}"))) else { continue };
                if links.iter().any(|l| l.out_port == o && l.in_port == i) || self.inner_asked.contains_key(&(o, i)) {
                    continue;
                }
                let (Some(on), Some(inn)) = (self.graph.port_node(o), self.graph.port_node(i)) else { continue };
                self.inner_asked.insert((o, i), now);
                self.outbox.push(Cmd::Link { out_node: on, out_port: o, in_node: inn, in_port: i });
            }
        }
    }

    /// Meters for the groups that have one: started for new ones, stopped for those gone.
    fn meters(&mut self) {
        // by the ports measured: the device, (node, port) of each, and the channel names
        type Want = (MeterFor, Vec<(u32, u32)>, Vec<String>);
        let mut want: HashMap<Vec<u32>, Want> = HashMap::new();
        let links = self.graph.links();
        for d in &self.devs {
            // a frame muted: the meters it silences would only measure what is never shown, so
            // there are none (unmuted, they come again)
            let muted = |gi: Option<usize>| gi.and_then(|gi| d.dev.groups.get(gi)).and_then(|g| g.mix.as_ref()).is_some_and(|m| m.mute);
            for (gi, g) in d.dev.groups.iter().enumerate() {
                // (a surround node's MASTER has no ports: its meter shows its parts', below)
                if !face::metered(g) || g.ports.is_empty() {
                    continue;
                }
                let gain = g.mix.as_ref().is_some_and(|m| m.gain);
                // an output's monitor: the sound before the output's volume, its level shown on that
                // output (PLAYBACK) too; silent when the output is muted
                let output = face::host(&d.dev, gi);
                // a surround node's part (ADR 0025): its level on its MASTER too (the loudest
                // part's), and silent when MASTER is muted
                let master = g.part.is_some().then(|| d.dev.groups.iter().position(|o| o.node == g.node && o.part.as_deref() == Some(crate::graph::MASTER))).flatten();
                // what leaves: measured on its own ports (what an app sends, a device's input after
                // its gain, an output's monitor, a filter's output)
                if g.dir == Dir::Out {
                    let ports: Vec<u32> = g.ports.iter().map(|p| p.id).collect();
                    let targets = g.ports.iter().map(|p| (p.node, p.id)).collect();
                    let channels = g.ports.iter().map(|p| if p.channel.is_empty() { "MONO".to_owned() } else { p.channel.clone() }).collect();
                    let map = (0..g.ports.len()).collect();
                    let groups = std::iter::once(gi).chain(output).chain(master).collect();
                    // an output's monitor is before the output's volume: that volume put on it; anything
                    // else measured after its own (an app's output, a microphone)
                    let vol_of = output;
                    let mute_of = master.or(output).or(g.mix.is_some().then_some(gi));
                    if muted(mute_of) {
                        continue;
                    }
                    want.insert(ports, (MeterFor { dev: d.dev.key.clone(), groups, vol_of, mute_of, map }, targets, channels));
                    continue;
                }
                // what comes in: a device's output (PLAYBACK) shows its monitor's level (above)
                if g.mix.is_some() && !gain {
                    continue;
                }
                // a recording app: its monitor, the sum of what comes in, before its gain
                let node = g.ports[0].node;
                let mons = if gain { self.graph.monitor_ports(node) } else { Vec::new() };
                if !mons.is_empty() {
                    if muted(Some(gi)) {
                        continue;
                    }
                    let map = mons.iter().enumerate().map(|(i, (_, c))| g.ports.iter().position(|p| !c.is_empty() && p.channel == *c).unwrap_or(i)).collect();
                    let key: Vec<u32> = mons.iter().map(|(p, _)| *p).collect();
                    let targets = mons.iter().map(|(p, _)| (node, *p)).collect();
                    let channels = mons.iter().enumerate().map(|(i, (_, c))| if c.is_empty() { format!("AUX{i}") } else { c.clone() }).collect();
                    want.insert(key, (MeterFor { dev: d.dev.key.clone(), groups: vec![gi], vol_of: Some(gi), mute_of: Some(gi), map }, targets, channels));
                    continue;
                }
                // anything else: every port linked to each of its channels
                let mut targets = Vec::new();
                let mut map = Vec::new();
                for (c, p) in g.ports.iter().enumerate() {
                    for l in links.iter().filter(|l| l.in_port == p.id) {
                        if let Some(node) = self.graph.port_node(l.out_port) {
                            targets.push((node, l.out_port));
                            map.push(c);
                        }
                    }
                }
                if targets.is_empty() || muted(gain.then_some(gi)) {
                    continue;
                }
                // apart from a meter of the same ports for their own device: marked by this node
                let mut key: Vec<u32> = targets.iter().map(|(_, p)| *p).collect();
                key.extend([u32::MAX, g.ports[0].node]);
                // named as the ports it measures (MONO, FL…) when they tell and differ; AUX0… else
                let named: Vec<String> = targets.iter().map(|(_, p)| self.graph.props_of(*p).and_then(|q| q.get("audio.channel")).cloned().unwrap_or_default()).collect();
                let unique = named.iter().all(|c| !c.is_empty()) && named.iter().collect::<HashSet<_>>().len() == named.len();
                let channels = if unique { named } else { (0..targets.len()).map(|i| format!("AUX{i}")).collect() };
                want.insert(key, (MeterFor { dev: d.dev.key.clone(), groups: vec![gi], vol_of: g.mix.is_some().then_some(gi), mute_of: gain.then_some(gi), map }, targets, channels));
            }
        }
        let gone: Vec<Vec<u32>> = self.meters.keys().filter(|k| !want.contains_key(*k)).cloned().collect();
        for k in gone {
            if let Some(id) = self.meters.remove(&k) {
                self.meter_dev.remove(&id);
                self.peaks.remove(&id);
                self.outbox.push(Cmd::Unmeter(id));
            }
        }
        for (k, (dev, ports, channels)) in want {
            if let Some(id) = self.meters.get(&k) {
                self.meter_dev.insert(*id, dev);
                continue;
            }
            let id = self.next_meter;
            self.next_meter += 1;
            self.meters.insert(k, id);
            // (what it measures, as other programs' volume panels show it: the device, and its frame
            // as words are written (JLab GO Work 2, Mic); none for a unit of Patchcord's, whose
            // frames' names (TX, NOTICE) mean nothing outside it)
            let name = self.devs.iter().find(|d| d.dev.key == dev.dev).map_or_else(String::new, |d| {
                let gi = dev.groups.first().copied().unwrap_or(0);
                let unit = d.dev.groups.iter().any(|g| g.wave || g.ambience || g.denoise || g.mimic || g.onair || g.notice);
                if d.dev.groups.len() > 1 && !unit { format!("{}, {}", d.dev.name, spoken(&face::name(&d.dev, gi))) } else { d.dev.name.clone() }
            });
            self.meter_dev.insert(id, dev);
            self.outbox.push(Cmd::Meter { id, ports, channels, name });
        }
    }

    /// The device (in `devs`) a jack is on.
    pub fn jack_dev(&self, key: &str) -> Option<usize> {
        self.jacks.get(key).map(|j| j.0)
    }

    pub fn jack(&self, key: &str) -> Option<(&DevView, &JackDef)> {
        let (di, ji) = *self.jacks.get(key)?;
        let d = &self.devs[di];
        Some((d, &d.defs[ji]))
    }

    /// Where the n-th jack of a mult is, in world units.
    pub fn slot_pos(&self, key: &str, n: usize) -> Option<(f32, f32)> {
        let (di, ji) = *self.jacks.get(key)?;
        let d = &self.devs[di];
        let (lx, ly) = *d.geo.jacks.get(ji)?;
        Some(((d.x + lx + n as f64 * JP) as f32, (d.y + ly) as f32))
    }

    /// A jack's n-th slot and the corner of its device, for a cord's end.
    fn slot(&self, key: &str, n: usize) -> Option<Slot> {
        let (di, ji) = *self.jacks.get(key)?;
        let d = &self.devs[di];
        let (lx, ly) = *d.geo.jacks.get(ji)?;
        Some(Slot { at: ((d.x + lx + n as f64 * JP) as f32, (d.y + ly) as f32), dev: (d.x as f32, d.y as f32) })
    }

    /// The cords to match PipeWire's links: keep those that fit, pull out the rest, plug in what is missing.
    fn reconcile(&mut self) {
        let mut want: Vec<(String, String)> = Vec::new();
        for l in self.graph.links() {
            if let (Some(a), Some(b)) = (self.port_jack.get(&l.out_port), self.port_jack.get(&l.in_port)) {
                let pair = (a.clone(), b.clone());
                if !want.contains(&pair) {
                    want.push(pair);
                }
            }
        }
        let mut have: Vec<(String, String)> = Vec::new();
        for c in &mut self.cords {
            if c.dying.is_none()
                && let (Some(a), Some(b)) = (c.a.jack.clone().or(c.a.orig.clone()), c.b.jack.clone().or(c.b.orig.clone()))
                && (c.a.held || c.b.held)
            {
                // a plug in the hand: its links stay until it is let go
                have.push((a, b));
                continue;
            }
            if !c.live() {
                continue;
            }
            let pair = (c.a.jack.clone().unwrap(), c.b.jack.clone().unwrap());
            let here = self.jacks.contains_key(&pair.0) && self.jacks.contains_key(&pair.1);
            if want.contains(&pair) && !have.contains(&pair) && here {
                c.pending = 0.0;
                have.push(pair);
            } else if c.pending > 0.0 && here && !have.contains(&pair) {
                // just plugged in: PipeWire hasn't made the links yet
                have.push(pair);
            } else {
                // its link gone by itself: the cord goes at once (it falls only when the user pulls
                // it out, `kill`)
                c.vanish();
            }
        }
        // (gone now, not drawn once more where they were)
        self.cords.retain(|c| !c.gone());
        for (a, b) in want {
            let pair = (a.clone(), b.clone());
            if have.contains(&pair) || self.suppress.iter().any(|(p, _)| *p == pair) {
                continue;
            }
            let (Some(pa), Some(pb)) = (self.slot_pos(&a, 0), self.slot_pos(&b, 0)) else { continue };
            let color = self.jack(&a).map(|j| j.0.dev.color).unwrap();
            self.seq += 1;
            self.slot_seq += 2;
            self.cords.push(Cord::new(self.seq, (self.slot_seq - 1, self.slot_seq), (a, pa), (b, pb), color));
        }
    }

    /// One plug per jack: each cord on a port gets its own jack of the mult, in the order they
    /// were plugged in. Faces whose jack counts changed get new geometry.
    fn slots(&mut self) {
        let before: Vec<Vec<usize>> = self.devs.iter().map(|d| d.counts.clone()).collect();
        for d in &mut self.devs {
            d.counts.iter_mut().for_each(|c| *c = 0);
        }
        let mut per: HashMap<String, Vec<(u64, usize, bool)>> = HashMap::new();
        for (ci, c) in self.cords.iter().enumerate() {
            // a cord being pulled out keeps the jack its other plug is still in until it has faded
            // away: the mult closes up after it, not under it
            for (b, e) in [(false, &c.a), (true, &c.b)] {
                if e.seated() {
                    per.entry(e.jack.clone().unwrap()).or_default().push((e.slot, ci, b));
                }
            }
        }
        for list in per.values_mut() {
            list.sort();
        }
        // a split stereo group's R row in the same columns as its L row: a cord on R whose other end
        // is the R of the same frame as a cord on L stands under it, so L and R of one source read
        // as a pair (in the order they were plugged in, they come out crossed)
        let peer = |ci: usize, b: bool| {
            let other = if b { &self.cords[ci].a } else { &self.cords[ci].b };
            let &(di, ji) = self.jacks.get(other.jack.as_ref()?)?;
            Some((di, self.devs[di].defs[ji].group))
        };
        for d in &self.devs {
            for (gi, _) in d.dev.groups.iter().enumerate().filter(|(gi, g)| g.stereo && d.split.get(*gi).copied().unwrap_or(false)) {
                let rows: Vec<&String> = d.defs.iter().filter(|j| j.group == gi).map(|j| &j.key).collect();
                let [l, r] = rows[..] else { continue };
                let Some(left) = per.get(l) else { continue };
                let column: HashMap<(usize, usize), usize> = left.iter().enumerate().filter_map(|(k, &(_, ci, b))| Some((peer(ci, b)?, k))).collect();
                if let Some(right) = per.get_mut(r) {
                    right.sort_by_key(|&(slot, ci, b)| (peer(ci, b).and_then(|p| column.get(&p).copied()).unwrap_or(usize::MAX), slot));
                }
            }
        }
        for (key, list) in per {
            if let Some(&(di, ji)) = self.jacks.get(&key) {
                self.devs[di].counts[ji] = list.len();
            }
            for (rank, (_, ci, b)) in list.into_iter().enumerate() {
                let e = if b { &mut self.cords[ci].b } else { &mut self.cords[ci].a };
                e.rank = rank;
            }
        }
        if self.devs.iter().zip(&before).any(|(d, old)| d.counts != *old) {
            self.regeo();
            self.crowded = true;
            if self.rack {
                self.layout_rack(None);
            }
        }
    }

    /// Advances `dt` seconds; true while something is still moving.
    pub fn tick(&mut self, dt: f32, hand: Option<(f32, f32)>, held: Option<(u64, Held)>, dragging: bool) -> bool {
        // what each part took, for the frame log (`spent`)
        self.spent.clear();
        let mut t0 = Instant::now();
        let mut lap = |spent: &mut Vec<(&'static str, Duration)>, what: &'static str| {
            spent.push((what, t0.elapsed()));
            t0 = Instant::now();
        };
        let mut moving = false;
        self.suppress.retain_mut(|(_, t)| {
            *t -= dt;
            *t > 0.0
        });
        // new streams show once old enough: look again when one has grown up (or gone)
        let young = self.graph.young();
        if young < self.young && self.graph.synced {
            self.sync();
        }
        self.young = young;
        moving |= young > 0;
        lap(&mut self.spent, "tick.sync");
        let glide = ease(0.18, dt) as f64;
        for d in &mut self.devs {
            let (dx, dy) = (d.tx - d.x, d.ty - d.y);
            if dx.abs() + dy.abs() > 0.3 {
                d.x += dx * glide;
                d.y += dy * glide;
                moving = true;
            } else {
                (d.x, d.y) = (d.tx, d.ty);
            }
        }
        self.slots();
        lap(&mut self.spent, "tick.slots");
        // (not while a device is in the hand: it goes where it is held)
        if self.crowded && !dragging {
            self.crowded = false;
            self.make_room();
        }
        lap(&mut self.spent, "tick.room");
        // meters: peaks to lit LEDs on a dB scale (-48.6…+5.4 dB → 0…10), quick up and slow down;
        // one LED higher than -54…0 was, so that the red one lights only at a clip (0 dBFS and
        // over), not on a loud track at 100%
        let mut target: HashMap<(&str, usize), [f32; 2]> = HashMap::new();
        let index: HashMap<&str, usize> = self.devs.iter().enumerate().map(|(i, d)| (d.dev.key.as_str(), i)).collect();
        for (id, p) in &self.peaks {
            let Some(m) = self.meter_dev.get(id) else { continue };
            let led = |v: f32| if v <= 0.0 { 0.0 } else { ((20.0 * v.log10() + 48.6) / 54.0 * 10.0).clamp(0.0, 10.0) };
            // each frame channel: the loudest of what comes into it
            let mut ch = [0.0f32; 2];
            for (i, v) in p.iter().enumerate() {
                let c = m.map.get(i).copied().unwrap_or(i).min(1);
                ch[c] = ch[c].max(*v);
            }
            // what is shown is after the volume, everywhere: measured before it, the volume (as set
            // here just now, else PipeWire's) is put on it
            if let Some(gi) = m.vol_of
                && let Some(d) = index.get(m.dev.as_str()).map(|&di| &self.devs[di])
                && let (Some((vol, bal, _)), Some(mx)) = (d.mix(gi), d.dev.groups.get(gi).and_then(|g| g.mix.as_ref()))
            {
                let lin = mx.volumes_for(vol, bal);
                // and a surround node's own volume, its MASTER's (ADR 0025)
                let node = d.dev.groups.get(gi).map(|g| g.node);
                let master = d.dev.groups.iter().position(|o| Some(o.node) == node && o.part.as_deref() == Some(crate::graph::MASTER)).and_then(|mi| d.mix(mi)).map_or(1.0, |(v, _, _)| v.powi(3) as f32);
                for (c, v) in ch.iter_mut().enumerate() {
                    *v *= lin.get(c).or(lin.first()).copied().unwrap_or(1.0) * master;
                }
            }
            // muted: silent
            if let Some(gi) = m.mute_of
                && index.get(m.dev.as_str()).and_then(|&di| self.devs[di].mix(gi)).is_some_and(|(_, _, mute)| mute)
            {
                ch = [0.0; 2];
            }
            if p.len() == 1 || m.map.iter().all(|c| *c == 0) {
                ch[1] = ch[0];
            }
            for gi in &m.groups {
                // a surround node's MASTER: one column, the loudest of all
                let whole = index.get(m.dev.as_str()).and_then(|&di| self.devs[di].dev.groups.get(*gi)).is_some_and(|g| g.part.as_deref() == Some(crate::graph::MASTER));
                let (a, b) = if whole { (ch[0].max(ch[1]), ch[0].max(ch[1])) } else { (ch[0], ch[1]) };
                let t = target.entry((m.dev.as_str(), *gi)).or_default();
                (t[0], t[1]) = (t[0].max(led(a)), t[1].max(led(b)));
            }
        }
        let fall = |level: &mut f32, t: f32| {
            *level = if t >= *level { t } else { (*level - 18.0 * dt).max(t) };
            *level > 0.01
        };
        for d in &mut self.devs {
            for (gi, ..) in &d.geo.meters {
                let t = target.get(&(d.dev.key.as_str(), *gi)).copied().unwrap_or_default();
                let lv = d.glevel.entry(*gi).or_default();
                for (level, t) in lv.iter_mut().zip(t) {
                    moving |= fall(level, t);
                }
            }
        }
        lap(&mut self.spent, "tick.meters");
        // the light in each plugged-in cord, showing which way it goes: one at a time, across in
        // FLOW_TRIP seconds whatever plays (it shows the patch, not the sound); fading in and out
        for c in &mut self.cords {
            let want = if c.live() && self.flow { 1.0 } else { 0.0 };
            c.flow += (want - c.flow) * (dt * 4.0).min(1.0);
            if c.flow > 0.02 {
                c.flow_at = (c.flow_at + dt / FLOW_TRIP) % 1.0;
                moving = true;
            }
        }
        self.acc = (self.acc + dt).min(4.0 / RATE);
        let steps = (self.acc * RATE) as usize;
        self.acc -= steps as f32 / RATE;
        let cords = std::mem::take(&mut self.cords);
        let mut kept = Vec::with_capacity(cords.len());
        for mut c in cords {
            let h = held.filter(|(seq, _)| *seq == c.seq).map(|(_, h)| h);
            c.frame(dt, steps, &|k, n| self.slot(k, n), hand, h, dragging);
            moving |= c.moving();
            if !c.gone() {
                kept.push(c);
            }
        }
        self.cords = kept;
        lap(&mut self.spent, "tick.cords");
        // the hovered thing's cords light up quickly and fade back a little slower; something
        // without cords lights none, and leaves the others as they are
        let has = self.hover != Hover::None && self.cords.iter().any(|c| self.lights_for(c, &self.hover));
        if has {
            self.lit_for = self.hover.clone();
        }
        let to = if has { 1.0 } else { 0.0 };
        let was = self.lit;
        self.lit = ease_lit(self.lit, to, dt);
        moving |= self.lit != was;
        moving
    }

    /// Columns by signal flow: sources on the left, then what they feed, and so on. In the rack:
    /// sources at the top, then what they feed.
    pub fn arrange(&mut self) {
        let n = self.devs.len();
        // the devices with cords, in columns by signal flow (sources left, what they feed right)
        let patched: Vec<bool> = self.devs.iter().map(|d| d.counts.iter().any(|c| *c > 0)).collect();
        let edges: Vec<(usize, usize)> = self
            .cords
            .iter()
            .filter(|c| c.live())
            .filter_map(|c| Some((self.jacks.get(c.a.jack.as_ref()?)?.0, self.jacks.get(c.b.jack.as_ref()?)?.0)))
            .collect();
        let mut rank = vec![0usize; n];
        for _ in 0..n {
            for &(a, b) in &edges {
                if a != b && rank[b] <= rank[a] {
                    rank[b] = (rank[a] + 1).min(4);
                }
            }
        }
        // the kinds, in the order they come: hardware, programs, PipeWire's own (MIDI bridges…)
        let kind = |d: &DevView| match d.dev.finish {
            crate::graph::Finish::Aluminium => 0,
            crate::graph::Finish::Black => 1,
            crate::graph::Finish::Olive => 2,
            // (the units Patchcord makes after them)
            _ => 3,
        };
        let by_kind = |a: &usize, b: &usize| kind(&self.devs[*a]).cmp(&kind(&self.devs[*b])).then_with(|| self.devs[*a].dev.name.to_lowercase().cmp(&self.devs[*b].dev.name.to_lowercase()));
        let mut cols: Vec<Vec<usize>> = Vec::new();
        for r in 0..=4 {
            let mut col: Vec<usize> = (0..n).filter(|i| patched[*i] && rank[*i] == r).collect();
            if col.is_empty() {
                continue;
            }
            // the first column by kind and name; the next ones by where their cords come from,
            // so they cross less
            let before: Vec<usize> = cols.iter().flatten().copied().collect();
            let at = |i: usize| {
                let ys: Vec<f64> = edges.iter().filter(|(a, b)| *b == i && before.contains(a)).map(|(a, _)| before.iter().position(|x| x == a).unwrap_or(0) as f64).collect();
                if ys.is_empty() { f64::MAX } else { ys.iter().sum::<f64>() / ys.len() as f64 }
            };
            col.sort_by(|a, b| at(*a).total_cmp(&at(*b)).then_with(|| by_kind(a, b)));
            cols.push(col);
        }
        // the rest, kind by kind
        let mut rest: Vec<usize> = (0..n).filter(|i| !patched[*i]).collect();
        rest.sort_by(by_kind);
        if self.rack {
            self.rack_order = cols.iter().flatten().chain(&rest).map(|i| self.devs[*i].dev.key.clone()).collect();
            return self.layout_rack(None);
        }
        let mut x = 40.0;
        let mut bottom: f64 = 40.0;
        for col in &cols {
            let mut y = 40.0;
            let mut w: f64 = 0.0;
            for &i in col {
                let d = &mut self.devs[i];
                (d.tx, d.ty) = (x, y);
                (d.dx, d.dy) = (x, y);
                y += d.h() + ROW_GAP;
                w = w.max(d.geo.w);
            }
            bottom = bottom.max(y - ROW_GAP);
            x += w + COL_GAP;
        }
        let flow_w = if cols.is_empty() { 0.0 } else { x - COL_GAP - 40.0 };
        let y0 = if cols.is_empty() { 40.0 } else { bottom + EDGE };
        // the rest in rows, kind after kind (a wider gap between kinds), wrapping at `wide`:
        // where each goes, and how wide and high it all is
        let sizes: Vec<(f64, f64, u8)> = rest.iter().map(|&i| (self.devs[i].geo.w, self.devs[i].h(), kind(&self.devs[i]))).collect();
        let pack = |wide: f64| -> (Vec<(f64, f64)>, f64, f64) {
            let (mut rx, mut y, mut row_h, mut last, mut w) = (40.0, y0, 0.0f64, None, 0.0f64);
            let mut at = Vec::new();
            for &(dw, dh, k) in &sizes {
                let gap = match last {
                    None => 0.0,
                    Some(l) if l != k => KIND_GAP,
                    _ => DEV_GAP,
                };
                if last.is_some() && rx + gap + dw > 40.0 + wide {
                    y += row_h + ROW_GAP;
                    (rx, row_h) = (40.0, 0.0);
                } else {
                    rx += gap;
                }
                last = Some(k);
                at.push((rx, y));
                rx += dw;
                row_h = row_h.max(dh);
                w = w.max(rx - 40.0);
            }
            let h = if sizes.is_empty() { bottom } else { y + row_h } - 40.0;
            (at, w.max(flow_w), h)
        };
        // the width whose shape fits the window best: the faces as large as they can be
        let (vw, vh) = (self.view_w - 2.0 * EDGE, self.view_h - 2.0 * EDGE);
        let mut wide = sizes.iter().map(|s| s.0).fold(flow_w, f64::max);
        let mut best = (wide, 0.0);
        while wide <= 6000.0 {
            let (_, w, h) = pack(wide);
            let s = (vw / w).min(vh / h);
            if s > best.1 + 1e-9 {
                best = (wide, s);
            }
            wide += 40.0;
        }
        let (at, ..) = pack(best.0);
        for (&i, (x, y)) in rest.iter().zip(at) {
            let d = &mut self.devs[i];
            (d.tx, d.ty) = (x, y);
            (d.dx, d.dy) = (x, y);
        }
    }

    /// Hides device `di` (by hand), when it has no cords: false when it has some.
    pub fn hide(&mut self, di: usize) -> bool {
        let Some(d) = self.devs.get(di) else { return false };
        if d.counts.iter().any(|c| *c > 0) {
            return false;
        }
        self.hidden.push(d.dev.key.clone());
        self.sync();
        true
    }

    /// Where device `key` is among those shown.
    pub fn dev_index(&self, key: &str) -> Option<usize> {
        self.devs.iter().position(|d| d.dev.key == key)
    }

    /// Shows a device hidden by hand again: where it is now.
    pub fn show(&mut self, key: &str) -> Option<usize> {
        self.hidden.retain(|k| k != key);
        self.sync();
        self.dev_index(key)
    }

    /// The dark key under a screen under a world point (ADR 0039): its device, which.
    pub fn dark_key_at(&self, x: f64, y: f64) -> Option<(usize, face::DarkKey)> {
        face::DarkKey::ALL.iter().find_map(|&k| self.key_at(x, y, |d| d.geo.dark_key(k)).map(|di| (di, k)))
    }

    /// The GRAPH key under (x, y): the node whose frame it is on (ADR 0014).
    pub fn graph_key_at(&self, x: f64, y: f64) -> Option<u32> {
        self.devs.iter().rev().find_map(|d| d.geo.graph.iter().find(|(_, [kx, ky, kw, kh])| super::inside([d.x + kx, d.y + ky, *kw, *kh], x, y)).map(|(n, _)| *n))
    }

    /// Devices that appeared later go below everything else.
    fn place_new(&mut self, keys: &[String]) {
        let mut y = self.devs.iter().filter(|d| !keys.contains(&d.dev.key)).map(|d| d.dy + d.h() + 46.0).fold(40.0, f64::max);
        for d in self.devs.iter_mut().filter(|d| keys.contains(&d.dev.key)) {
            (d.tx, d.ty) = (40.0, y);
            (d.x, d.y) = (d.tx, d.ty);
            y += d.h() + 46.0;
        }
    }

    /// World area the devices take (where they are going).
    pub fn bounds(&self) -> Option<(f64, f64, f64, f64)> {
        let mut it = self.devs.iter();
        let f = it.next()?;
        let mut b = (f.tx, f.ty, f.tx + f.geo.w, f.ty + f.h());
        for d in it {
            b = (b.0.min(d.tx), b.1.min(d.ty), b.2.max(d.tx + d.geo.w), b.3.max(d.ty + d.h()));
        }
        Some(b)
    }

    /// The view that shows every device in the window area `top` pixels down, w × h pixels, as big as the window allows up to `max_scale`, with a
    /// margin of `m` (screen pixels) round them.
    /// In the rack: the rails at the window's edges, the first device at the top.
    pub fn fit(&self, w: f64, h: f64, top: f64, max_scale: f64, m: f64) -> View {
        if let Some((l, r, _)) = self.rack_extent() {
            let s = w / (r - l);
            return View { s, x: -l * s, y: top };
        }
        let Some((x0, y0, x1, y1)) = self.bounds() else { return View { x: 0.0, y: top, s: 1.0 } };
        let s = ((w - 2.0 * m) / (x1 - x0)).min((h - 2.0 * m) / (y1 - y0)).clamp(0.3, max_scale);
        View { s, x: (w - (x1 - x0) * s) / 2.0 - x0 * s, y: top + ((h - (y1 - y0) * s) / 2.0).max(m) - y0 * s }
    }

    /// How wide and tall the rack was last told the window's field is (0: not yet).
    pub fn rack_room(&self) -> (f64, f64) {
        self.rack_room
    }

    /// In the rack: how wide and tall the window's field is (its units). The rack is laid out
    /// again when it changes.
    pub fn set_rack_room(&mut self, w: f64, h: f64) {
        if (w - self.rack_room.0).abs() < 0.5 && (h - self.rack_room.1).abs() < 0.5 {
            return;
        }
        self.rack_room = (w, h);
        if self.rack {
            self.regeo();
            self.layout_rack(None);
        }
    }

    /// The rack's ends, in the rack: the left rail's outer edge, the right one's, and how far down
    /// it has something (the last device, or a cord hanging lower, but no more than one empty unit
    /// past the last device: a plug carried down doesn't take the rack on for ever). The scene
    /// never shows beyond them (but below, while the window is taller).
    pub fn rack_extent(&self) -> Option<(f64, f64, f64)> {
        let rw = self.rack_w.filter(|_| self.rack)?;
        let cords = self.cords.iter().flat_map(|c| c.pts.iter().map(|p| p.y as f64)).fold(0.0, f64::max);
        Some((-RAIL_NUMS, self.racks as f64 * rack_pitch(rw) - RAIL_NUMS, self.rack_h.max(cords).min(self.rack_h + RACK_U)))
    }

    /// The units' numbers up to the unit at `y` (world units) drawn, for `rails` to show.
    pub fn rail_numbers(&mut self, y: f64) {
        let Some(r) = &mut self.rails else { return };
        let upto = ((y - unit_top(0)) / RACK_U).ceil().max(0.0) as usize + 1;
        while r.nums.len() < upto {
            let svg = rail_number_svg(r.nums.len() + 1);
            r.nums.push(Layer { id: next_id(), pm: rasterize(&self.opt, &svg, r.scale), x: 0.0, y: 0.0, w: RAIL_NUMS, h: 16.0 });
        }
    }

    /// The rails' pictures between `y0` and `y1` (world units), and where each goes (x, y, w, h,
    /// world units): the rails run the whole way, past the last device.
    pub fn rails(&self, y0: f64, y1: f64) -> Vec<(&Layer, [f64; 4])> {
        let (Some(r), Some(rw)) = (&self.rails, self.rack_w.filter(|_| self.rack)) else { return Vec::new() };
        let first = ((y0 - unit_top(0)) / RACK_U).floor().max(-1.0) as i64;
        let last = ((y1 - unit_top(0)) / RACK_U).ceil() as i64;
        let mut out = Vec::new();
        for (l, rr) in (0..self.racks).map(|c| (c as f64 * rack_pitch(rw) - RAIL_NUMS, c as f64 * rack_pitch(rw) + rw + RAIL_NUMS)) {
            for k in first..=last {
                let y = unit_top(k);
                let t = if k <= 0 { 2 } else { 0 };
                out.push((&r.tiles[t], [l, y, RAIL_W, RACK_U]));
                out.push((&r.tiles[t + 1], [rr - RAIL_W, y, RAIL_W, RACK_U]));
                if let Some(n) = usize::try_from(k).ok().and_then(|k| r.nums.get(k)) {
                    let ny = y + RACK_U / 2.0 - 8.0;
                    out.push((n, [l, ny, RAIL_NUMS, 16.0]));
                    out.push((n, [rr - RAIL_NUMS, ny, RAIL_NUMS, 16.0]));
                }
            }
        }
        out
    }

    /// Brings the rack, faces and LCDs up to date where they are missing, out of date or drawn at
    /// another scale. `ms`: time, for the scrolling names. Faces and shadows are drawn on the
    /// painter's threads (the old ones show meanwhile, stretched or of the old shape), so a frame
    /// never waits for them; only a device seen for the first time is waited for. True while some
    /// are still being drawn.
    pub fn prepare(&mut self, scale: f64, ms: u128) -> bool {
        // faces and shadows drawn since the last frame
        for done in self.inbox.take() {
            self.install(done);
        }
        if self.pics_scale != scale {
            // the jacks' pictures: the first ones at once, side by side on all cores; at a new
            // scale on the painter's threads (the old ones stretch meanwhile)
            let mut svgs = vec![face::badge_pic()];
            svgs.extend(face::ACCENTS.iter().map(|c| face::jack_pic_ring(c)));
            svgs.extend([face::cue_disc_pic(), face::cue_ring_pic(false), face::cue_ring_pic(true), face::target_ring_pic(false), face::target_ring_pic(true)]);
            svgs.extend([face::cue_half_pic(false), face::cue_half_pic(true), face::cue_pair_pic(false, false), face::cue_pair_pic(true, false), face::cue_pair_pic(true, true)]);
            // (in the order of the indexes above: JACK_PICS, CUE_PICS, TARGET_PICS…)
            debug_assert_eq!(svgs.len(), self.jack_pics.len());
            if self.jack_pics.iter().any(Option::is_none) {
                let opt = &self.opt;
                let pms: Vec<Option<Pixmap>> = std::thread::scope(|sc| svgs.iter().map(|svg| sc.spawn(move || rasterize(opt, svg, scale))).collect::<Vec<_>>().into_iter().map(|t| t.join().ok().flatten()).collect());
                for (i, pm) in pms.into_iter().enumerate() {
                    self.jack_pics[i] = Some(pic_layer(i, pm));
                }
            } else {
                for (i, svg) in svgs.into_iter().enumerate() {
                    self.inbox.ask(painter::key("jack", i), painter::sig(i, scale), svg, scale);
                }
            }
            self.pics_scale = scale;
        }
        if self.rack && self.rails.as_ref().is_none_or(|r| r.scale != scale) {
            self.rails = Some(Rails::new(&self.opt, scale));
        }
        let links: HashMap<usize, usize> = {
            let mut m = HashMap::new();
            for c in self.cords.iter().filter(|c| c.live()) {
                for e in [&c.a, &c.b] {
                    if let Some(&(di, _)) = e.jack.as_ref().and_then(|k| self.jacks.get(k)) {
                        *m.entry(di).or_insert(0) += 1;
                    }
                }
            }
            m
        };
        // the rack's free unit (ADR 0033): small, drawn here
        if let Some([_, _, w, _]) = self.slot.filter(|_| self.rack) {
            let sig = painter::sig((w.to_bits(), self.slot_held), scale);
            if self.slot_pic.as_ref().is_none_or(|(s, _)| *s != sig) {
                let pm = rasterize(&self.opt, &face::free_unit(w, RAIL_IN, self.slot_held), scale);
                self.slot_pic = Some((sig, Layer { id: next_id(), pm, x: 0.0, y: 0.0, w, h: RACK_U - RACK_GAP }));
            }
        }
        // each device's pictures: the faces and shadows asked of the painter's threads
        let c = DevCtx { opt: &self.opt, fx: &self.fx, waves: &self.waves, ambiences: &self.ambiences, mimics: &self.mimics, onair: &self.onair, learning: &self.learning, rack_w: self.rack_w, accents: self.accents, side: self.side(), scale, ms };
        let mut t = Times::default();
        for (di, d) in self.devs.iter_mut().enumerate() {
            prepare_dev(d, links.get(&di).copied().unwrap_or(0), &c, &mut self.inbox, &mut t);
        }
        // a device seen for the first time has nothing to show meanwhile: waited for (side by
        // side on the threads), whatever else comes back first
        let waited = Instant::now();
        let until = Instant::now() + Duration::from_secs(2);
        while self.inbox.busy() && self.devs.iter().any(|d| d.face.is_none() || d.shade.is_none()) {
            let Some(left) = until.checked_duration_since(Instant::now()) else { break };
            let Some(done) = self.inbox.wait(left) else { break };
            self.install(done);
        }
        self.prep_spent = vec![("faces.svg", t.svg), ("faces.knobs", t.knobs), ("faces.lcd", t.lcd), ("faces.meters", t.meters), ("faces.wait", waited.elapsed())];
        self.inbox.busy()
    }

    /// For pictures without a window: waits until every face and shadow asked for is drawn.
    pub fn finish(&mut self) {
        while self.inbox.busy() {
            let Some(done) = self.inbox.wait(Duration::from_secs(5)) else { break };
            self.install(done);
        }
    }

    /// A face or shadow the painter has drawn, in its place if it is still the one wanted.
    fn install(&mut self, done: painter::Done) {
        if let Some(i) = (0..self.jack_pics.len()).find(|i| done.key == painter::key("jack", i) && done.sig == painter::sig(i, self.pics_scale)) {
            self.jack_pics[i] = Some(pic_layer(i, done.pm));
            return;
        }
        for d in &mut self.devs {
            if let Some((want, sig, scale, w, h)) = d.face_want
                && want == done.sig
                && done.key == painter::key("face", &d.dev.key)
            {
                let old = d.face.replace(Layer { id: next_id(), pm: done.pm, x: -FACE_PAD, y: -FACE_PAD, w, h });
                // another screen's face is kept for going back
                if d.face_sig != sig
                    && let Some(old) = old
                {
                    d.spare = Some((d.face_sig, d.face_scale, old));
                }
                (d.face_sig, d.face_scale, d.face_want) = (sig, scale, None);
                return;
            }
            if let Some((want, w, h)) = d.shade_want
                && want == done.sig
                && done.key == painter::key("shade", &d.dev.key)
            {
                d.shade = Some((want, Layer { id: next_id(), pm: done.pm, x: -SHADOW, y: -SHADOW, w, h }));
                d.shade_want = None;
                return;
            }
            if let Some((want, x)) = d.lcd_want
                && want == done.sig
                && done.key == painter::key("lcd", &d.dev.key)
            {
                d.lcd = Some((want, Layer { id: next_id(), pm: done.pm, x, y: LCD_Y, w: LCD_W, h: LCD_H }));
                d.lcd_want = None;
                return;
            }
            if let Some(gi) = d.mix_want.iter().find(|(gi, w)| w.0 == done.sig && done.key == painter::key("mix", (&d.dev.key, *gi))).map(|(gi, _)| *gi) {
                let (sig, x, y, w) = d.mix_want.remove(&gi).unwrap_or_default();
                d.mix_pics.retain(|(g, _, _)| *g != gi);
                d.mix_pics.push((gi, sig, Layer { id: next_id(), pm: done.pm, x, y, w, h: MIX_H }));
                return;
            }
        }
    }

    /// How opaque a cord is drawn: faded or hidden by the cords switch; a cord in the hand always
    /// shows, and so do the hovered thing's cords, while the others fade.
    pub fn cord_alpha(&self, c: &Cord) -> f32 {
        let fade = [1.0, 0.22, 0.0][self.cables.min(2) as usize];
        let a = if c.a.held || c.b.held || c.grab.is_some() { c.alpha } else { c.alpha * fade };
        if self.lit == 0.0 {
            a
        } else if self.lights(c) {
            a + (c.alpha - a) * self.lit
        } else {
            a * (1.0 - 0.75 * self.lit)
        }
    }

    /// The cords and their lights drawn on the CPU, in window pixels, for pictures without a GPU
    /// (on screen the GPU draws them: see `mesh`).
    pub fn cord_layer(&self, view: View, win: (u32, u32)) -> Option<(Pixmap, i32, i32)> {
        if !self.cords_shown() {
            return None;
        }
        let (x0, y0, x1, y1) = cords_box(self.cords.iter())?;
        if ![x0, y0, x1, y1].iter().all(|v| v.is_finite() && v.abs() < 1e12) {
            return None;
        }
        // room for the cords' width and their shadows (12 down, 13 wide)
        let m = 40.0;
        let s = view.s;
        let px0 = ((x0 - m) * s + view.x).floor().max(0.0) as i32;
        let py0 = ((y0 - m) * s + view.y).floor().max(0.0) as i32;
        let px1 = ((x1 + m) * s + view.x).ceil().min(win.0 as f64) as i32;
        let py1 = ((y1 + m) * s + view.y).ceil().min(win.1 as f64) as i32;
        if px1 <= px0 || py1 <= py0 {
            return None;
        }
        let mut pm = Pixmap::new((px1 - px0) as u32, (py1 - py0) as u32)?;
        let s = s as f32;
        let ts = Transform::from_row(s, 0.0, 0.0, s, view.x as f32 - px0 as f32, view.y as f32 - py0 as f32);
        paint::cords(&mut pm, &self.cords, |c| self.cord_alpha(c), ts);
        if self.cords.iter().any(|c| c.flow > 0.02) {
            paint::flow(&mut pm, &self.cords, |c| self.cord_alpha(c), ts);
        }
        Some((pm, px0, py0))
    }

    // ---------------- patching ----------------

    /// The seated plug under a world point: (cord, its input end?).
    pub fn plug_at(&self, x: f64, y: f64) -> Option<(usize, bool)> {
        if !self.cords_shown() {
            return None;
        }
        let mut best = None;
        let mut bd = 15.0f32;
        for (i, c) in self.cords.iter().enumerate() {
            if c.dying.is_some() {
                continue;
            }
            for (b, e) in [(false, &c.a), (true, &c.b)] {
                let d = ((e.x - x as f32).powi(2) + (e.y - y as f32).powi(2)).sqrt();
                if e.seated() && d < bd {
                    (bd, best) = (d, Some((i, b)));
                }
            }
        }
        best
    }

    /// The jack whose free slot is under a world point.
    pub fn free_jack_at(&self, x: f64, y: f64) -> Option<String> {
        self.jacks.iter().find_map(|(key, &(di, ji))| {
            let (sx, sy) = self.slot_pos(key, self.devs[di].counts[ji])?;
            (((sx as f64 - x).powi(2) + (sy as f64 - y).powi(2)).sqrt() < 16.0).then(|| key.clone())
        })
    }

    /// The jacks to lay over device `di`'s face: picture (in `jack_pics`), the world position of
    /// its centre, and opacity. A mult's free jack is faded, as is everything a plug in the hand
    /// (`targets`: the jacks it fits) can't go into; the free jacks it can go into are solid.
    pub fn jack_sprites(&self, di: usize, targets: Option<&[String]>) -> Vec<(usize, f64, f64, f32)> {
        let d = &self.devs[di];
        let mut v = Vec::new();
        for (ji, j) in d.defs.iter().enumerate() {
            let (Some(&(jx, jy)), Some(&n)) = (d.geo.jacks.get(ji), d.counts.get(ji)) else { continue };
            // every jack is ringed in its group's colour (K switches only the bands)
            let pic = JACK_PICS + face::accent_index(&d.dev, j.group);
            let k = face::slots(n);
            for s in 0..k {
                let (x, y) = (d.x + jx + s as f64 * JP, d.y + jy);
                let spare = k > 1 && s == k - 1;
                let a = match targets {
                    None if spare => 0.4,
                    None => 1.0,
                    Some(t) if s == n && t.contains(&j.key) => 1.0,
                    Some(_) => 0.4,
                };
                v.push((pic, x, y, a));
                // its badge; while a plug is in the hand a free jack it fits shows solid, its badge hidden
                let badge = match targets {
                    None => 1.0,
                    Some(_) if a == 1.0 => 0.0,
                    Some(_) => a,
                };
                if spare && badge > 0.0 {
                    v.push((0, x + BADGE.0, y + BADGE.1, badge));
                }
            }
        }
        v
    }

    /// Where the free slot of a jack is.
    pub fn spare(&self, key: &str) -> Option<(f32, f32)> {
        let &(di, ji) = self.jacks.get(key)?;
        self.slot_pos(key, self.devs[di].counts[ji])
    }

    /// The control of an app stream under a world point: (device, group).
    fn mix_hit(&self, x: f64, y: f64, hit: impl Fn(&face::MixGeo, f64, f64) -> bool) -> Option<(usize, usize)> {
        let di = self.device_at(x, y)?;
        let d = &self.devs[di];
        d.geo.mix.iter().find(|(_, m)| hit(m, x - d.x, y - d.y)).map(|(gi, _)| (di, *gi))
    }

    /// The VOLUME (or GAIN) knob under a world point: (device, group).
    pub fn knob_at(&self, x: f64, y: f64) -> Option<(usize, usize)> {
        self.mix_hit(x, y, |m, x, y| (x - m.knob.0).hypot(y - m.knob.1) <= KNOB_R)
    }

    /// The BAL knob under a world point.
    pub fn bal_at(&self, x: f64, y: f64) -> Option<(usize, usize)> {
        self.mix_hit(x, y, |m, x, y| m.bal.is_some_and(|(bx, by)| (x - bx).hypot(y - by) <= BAL_R))
    }


    /// A DENOISE's part under a world point (ADR 0030): its node and what (the scope: the
    /// threshold at that height; BYPASS; LEARN; a knob), and the device's index and group.
    pub fn fx_at(&self, x: f64, y: f64) -> Option<(u32, (usize, usize), FxHit)> {
        let di = self.device_at(x, y)?;
        let d = &self.devs[di];
        let (lx, ly) = (x - d.x, y - d.y);
        d.geo.fx.iter().find_map(|(gi, f)| {
            let node = d.dev.groups.get(*gi)?.node;
            let (sy0, ky0) = (ly - f.y, ly - f.ky);
            let [sx, sy, sw, sh] = f.scope;
            let inside = |k: [f64; 4]| super::inside(k, lx, sy0);
            // (the handle stands out at the scope's right)
            let hit = if lx >= sx && lx <= sx + sw + 8.0 && sy0 >= sy - 2.0 && sy0 <= sy + sh + 2.0 {
                FxHit::Scope((((sy + sh - 2.0) - sy0) / (sh - 4.0)).clamp(0.0, 1.0) as f32)
            } else if inside(f.learn) {
                FxHit::Learn
            } else if inside(f.bypass) {
                FxHit::Bypass
            } else {
                let k = f.knobs.iter().position(|(cx, cy)| (lx - cx).hypot(ky0 - cy) <= face::KNOB_BIG + 4.0)?;
                FxHit::Knob(k)
            };
            Some((node, (di, *gi), hit))
        })
    }

    /// Where a DENOISE's threshold is on its scope, in the world: the height of 0, and how far
    /// up 1 is.
    pub fn threshold_scale(&self, di: usize, gi: usize) -> (f64, f64) {
        let d = &self.devs[di];
        d.geo.fx.iter().find(|(g, _)| *g == gi).map_or((0.0, 1.0), |(_, f)| (d.y + f.y + f.scope[1] + f.scope[3] - 2.0, f.scope[3] - 4.0))
    }

    /// A DENOISE's knob `k` (`denoise::KNOBS`: HOLD, RANGE, MIX) set, 0…1 of its way; its
    /// screen says it.
    pub fn set_fx_knob(&mut self, node: u32, k: usize, v: f32) {
        let Some(sh) = self.fx.get(&node).cloned() else { return };
        sh.set_knob(k, v);
        self.fx_note(node, crate::denoise::KNOBS[k.min(2)], &sh.knob_text(k));
    }

    /// BYPASS on a DENOISE or a MIMIC pressed: the sound as it came in, or processed again.
    pub fn toggle_bypass(&mut self, node: u32) {
        if let Some(sh) = self.fx.get(&node) {
            sh.set_bypass(!sh.bypass());
        } else if let Some(sh) = self.mimics.get(&node) {
            sh.set_bypass(!sh.bypass());
        }
    }

    /// A DENOISE's threshold set (0…1); its screen says it.
    pub fn set_threshold(&mut self, node: u32, v: f32) {
        let Some(sh) = self.fx.get(&node).cloned() else { return };
        sh.set_threshold(v);
        self.fx_note(node, "THRESHOLD", &format!("{:.0}%", sh.threshold() * 100.0));
    }

    /// A note on a DENOISE's screen: what is set, and to what.
    fn fx_note(&mut self, node: u32, what: &str, value: &str) {
        self.unit_note(node, |g| g.denoise, false, what, value);
    }

    /// A note on the screen of a device Patchcord made, whose frame `is` is `node`'s: what is
    /// set, and to what; after that frame's name when `named`.
    fn unit_note(&mut self, node: u32, is: fn(&crate::graph::Group) -> bool, named: bool, what: &str, value: &str) {
        if let Some(d) = self.devs.iter_mut().find(|d| d.dev.groups.iter().any(|g| g.node == node && is(g))) {
            let what = if named {
                let gi = d.dev.groups.iter().position(is).unwrap_or(0);
                format!("{} · {what}", face::name(&d.dev, gi))
            } else {
                what.to_owned()
            };
            d.mix_note = Some((Instant::now() + MIX_NOTE, lcd_note(&what, value)));
        }
    }

    /// A block of the topmost device under a world point (`blocks`: its blocks by group) and
    /// what of it is there (`hit`, from the point on the block's unit): the group's node, the
    /// device's index and group, and what.
    fn block_at<B, H>(&self, x: f64, y: f64, blocks: impl Fn(&Geometry) -> &[(usize, B)], hit: impl Fn(u32, &B, f64, f64) -> Option<H>) -> Option<(u32, (usize, usize), H)> {
        let di = self.device_at(x, y)?;
        let d = &self.devs[di];
        blocks(&d.geo).iter().find_map(|(gi, b)| {
            let node = d.dev.groups.get(*gi)?.node;
            hit(node, b, x - d.x, y - d.y).map(|h| (node, (di, *gi), h))
        })
    }

    /// A key of a device under a world point (`key`: where it is on its face, if it has it): the
    /// device. Devices never overlap (on the desk they are kept `apart`), so one at most.
    fn key_at(&self, x: f64, y: f64, key: impl Fn(&DevView) -> Option<[f64; 4]>) -> Option<usize> {
        self.devs.iter().rposition(|d| key(d).is_some_and(|[kx, ky, kw, kh]| super::inside([d.x + kx, d.y + ky, kw, kh], x, y)))
    }

    /// A DENOISE's knob `k`, 0…1 of its way.
    pub fn fx_knob(&self, node: u32, k: usize) -> f32 {
        self.fx.get(&node).map_or(0.0, |sh| sh.knob(k))
    }

    /// LEARN on a DENOISE pressed: it starts (stay quiet, then speak), or stops if it runs.
    pub fn toggle_learn(&mut self, node: u32) {
        let Some(sh) = self.fx.get(&node) else { return };
        if self.learning.remove(&node).is_none() {
            self.learning.insert(node, sh.head());
        }
    }

    /// LEARN done where it has run its time: the threshold set from it. What happened, for the
    /// status bar (none: nothing finished).
    pub fn learnt(&mut self) -> Option<String> {
        use crate::denoise::{LEARN_QUIET, LEARN_SPEECH, learn};
        let (&node, &from) = self.learning.iter().find(|(n, from)| self.fx.get(n).is_some_and(|sh| sh.head() >= **from + LEARN_QUIET + LEARN_SPEECH))?;
        self.learning.remove(&node);
        let sh = self.fx.get(&node)?;
        let pts = sh.since(from);
        let (quiet, speech) = pts.split_at(LEARN_QUIET.min(pts.len()));
        Some(match learn(quiet, &speech[..LEARN_SPEECH.min(speech.len())]) {
            Some(l) => {
                sh.set_threshold(l.threshold);
                format!("LEARN: threshold set to {:.0}% (the quiet at {:.0} dB)", l.threshold * 100.0, l.quiet_db)
            }
            None => "LEARN: no words heard over the quiet, the threshold is as it was (press LEARN and speak after 3 s)".to_owned(),
        })
    }


    /// A WAVEMAKER's part under a world point (ADR 0032): its node, the device's index and group,
    /// and what (its knob, a value round it, a RANGE or a WAVE position).
    pub fn gen_at(&self, x: f64, y: f64) -> Option<(u32, (usize, usize), face::GenHit)> {
        self.block_at(x, y, |g| &g.gens, |node, g, lx, ly| g.hit(lx, ly - g.y, self.waves.get(&node).map_or(1, |sh| sh.range())))
    }

    /// A WAVEMAKER's FREQ set: its knob (0…1 across its decade) or a frequency; RANGE; WAVE. Its
    /// screen says it.
    pub fn set_wave_knob(&mut self, node: u32, v: f32) {
        let Some(sh) = self.waves.get(&node).cloned() else { return };
        sh.set_knob(v);
        self.wave_note(node, "FREQ", &crate::wave::hz_text(sh.freq()));
    }
    pub fn set_wave_freq(&mut self, node: u32, hz: f32) {
        let Some(sh) = self.waves.get(&node).cloned() else { return };
        sh.set_freq(hz);
        self.wave_note(node, "FREQ", &crate::wave::hz_text(sh.freq()));
    }
    pub fn set_wave_range(&mut self, node: u32, r: usize) {
        let Some(sh) = self.waves.get(&node).cloned() else { return };
        sh.set_range(r);
        self.wave_note(node, "RANGE", crate::wave::RANGES[sh.range()].2);
    }
    pub fn set_wave_wave(&mut self, node: u32, w: usize) {
        let Some(sh) = self.waves.get(&node).cloned() else { return };
        sh.set_wave(w);
        self.wave_note(node, "WAVE", crate::wave::WAVES[sh.wave()]);
    }

    /// A note on a WAVEMAKER's screen: its frame and what is set, and to what.
    fn wave_note(&mut self, node: u32, what: &str, value: &str) {
        self.unit_note(node, |g| g.wave, true, what, value);
    }

    /// An AMBIENCE's part under a world point (ADR 0034): its node, the device's index and group,
    /// and what (a scene's position, a knob).
    pub fn amb_at(&self, x: f64, y: f64) -> Option<(u32, (usize, usize), face::AmbHit)> {
        self.block_at(x, y, |g| &g.ambs, |_, a, lx, ly| a.hit(lx, ly - a.y))
    }

    /// An AMBIENCE's scene, and its knobs (0…1). Its screen says it.
    pub fn set_amb_scene(&mut self, node: u32, k: usize) {
        let Some(sh) = self.ambiences.get(&node).cloned() else { return };
        sh.set_scene(k);
        self.amb_note(node, "SCENE", crate::ambience::SCENES[sh.scene()]);
    }
    pub fn amb_knob(&self, node: u32, k: usize) -> f32 {
        self.ambiences.get(&node).map_or(0.0, |sh| sh.knob(k))
    }
    pub fn set_amb_knob(&mut self, node: u32, k: usize, v: f32) {
        let Some(sh) = self.ambiences.get(&node).cloned() else { return };
        sh.set_knob(k, v);
        self.amb_note(node, crate::ambience::KNOBS[k.min(2)], &sh.knob_text(k));
    }

    /// A note on an AMBIENCE's screen: its frame and what is set, and to what.
    fn amb_note(&mut self, node: u32, what: &str, value: &str) {
        self.unit_note(node, |g| g.ambience, true, what, value);
    }

    /// A MIMIC's part under a world point: its node, the device's index and group, and what (a
    /// GROUP or PRESET position, a knob, BYPASS).
    pub fn mim_at(&self, x: f64, y: f64) -> Option<(u32, (usize, usize), face::MimHit)> {
        self.block_at(x, y, |g| &g.mims, |_, m, lx, ly| m.hit(lx, ly))
    }

    /// A MIMIC's GROUP and PRESET (the character), and its knobs (0…1). Its screen says it.
    pub fn set_mim_group(&mut self, node: u32, k: usize) {
        let Some(sh) = self.mimics.get(&node).cloned() else { return };
        sh.set_group(k);
        self.mim_note(node, "GROUP", crate::mimic::GROUPS[sh.group()]);
    }
    pub fn set_mim_preset(&mut self, node: u32, k: usize) {
        let Some(sh) = self.mimics.get(&node).cloned() else { return };
        sh.set_preset(k);
        self.mim_note(node, "PRESET", sh.voice_name());
    }
    pub fn mim_knob(&self, node: u32, k: usize) -> f32 {
        self.mimics.get(&node).map_or(0.0, |sh| sh.knob(k))
    }
    pub fn set_mim_knob(&mut self, node: u32, k: usize, v: f32) {
        let Some(sh) = self.mimics.get(&node).cloned() else { return };
        sh.set_knob(k, v);
        // (CHARACTER by what it does here: NOISE, PITCH)
        let what = if k == 1 && sh.character().says != crate::mimic::Says::Nothing { sh.character().name } else { crate::mimic::KNOBS[k.min(2)] };
        self.mim_note(node, what, &sh.knob_text(k));
    }

    /// A note on a MIMIC's screen: what is set, and to what.
    fn mim_note(&mut self, node: u32, what: &str, value: &str) {
        self.unit_note(node, |g| g.mimic, false, what, value);
    }

    /// An ON AIR's part under a world point (ADR 0036): its input's node, the device's index and
    /// group, and what (TALK, TAIL, a MODE position).
    pub fn air_at(&self, x: f64, y: f64) -> Option<(u32, (usize, usize), face::AirHit)> {
        self.block_at(x, y, |g| &g.airs, |_, a, lx, ly| a.hit(lx, ly - a.y))
    }

    /// An ON AIR's key under its screen, under a world point: its input's node.
    pub fn hotkey_at(&self, x: f64, y: f64) -> Option<u32> {
        let di = self.key_at(x, y, |d| d.geo.hotkey)?;
        self.devs[di].dev.groups.iter().find(|g| g.onair).map(|g| g.node)
    }

    /// The ON AIR of number `n` (its key's), by its input's node.
    pub fn onair_of(&self, n: u32) -> Option<u32> {
        self.onair.iter().find(|(_, o)| o.n == n).map(|(id, _)| *id)
    }

    /// Its gate where it now is, told to PipeWire (the CLICK clicking when its key or TALK did it).
    fn air_gate(&mut self, node: u32, changed: Option<bool>, click: bool) {
        if let Some(open) = changed {
            self.outbox.push(Cmd::OnAirGate { node, open, click });
        }
    }

    /// An ON AIR's key held or let go (from the desktop), TALK held or let go (the mouse).
    pub fn air_key(&mut self, node: u32, held: bool) {
        let Some(o) = self.onair.get_mut(&node) else { return };
        let c = o.gate.set_key(held, Instant::now());
        self.air_gate(node, c, true);
    }
    pub fn air_talk(&mut self, node: u32, held: bool) {
        let Some(o) = self.onair.get_mut(&node) else { return };
        let c = o.gate.set_mouse(held, Instant::now());
        self.air_gate(node, c, true);
    }

    /// An ON AIR's NOTICE switch under a world point: the ON AIR's input's node, and the sound's
    /// position.
    pub fn note_at(&self, x: f64, y: f64) -> Option<(u32, usize)> {
        let di = self.device_at(x, y)?;
        let d = &self.devs[di];
        let node = d.dev.groups.iter().find(|g| g.onair)?.node;
        d.geo.notes.iter().find_map(|(_, a)| a.hit(x - d.x, y - d.y - a.y).map(|k| (node, k)))
    }

    /// An ON AIR's NOTICE sound chosen, and tried once. Its screen says it.
    pub fn set_air_sound(&mut self, node: u32, sound: usize) {
        let Some(o) = self.onair.get_mut(&node) else { return };
        let sound = sound.min(crate::onair::SOUNDS.len() - 1);
        if o.sound == sound {
            return;
        }
        o.sound = sound;
        self.outbox.push(Cmd::OnAirSound { node, sound });
        self.air_note(node, "NOTICE", crate::onair::SOUNDS[sound]);
    }

    /// An ON AIR's MODE and TAIL. Its screen says it.
    pub fn set_air_mode(&mut self, node: u32, mode: usize) {
        let Some(o) = self.onair.get_mut(&node) else { return };
        let c = o.gate.set_mode(mode, Instant::now());
        let m = crate::onair::MODES[o.gate.mode];
        self.air_gate(node, c, false);
        self.air_note(node, "MODE", m);
    }
    pub fn set_air_tail(&mut self, node: u32, v: f32) {
        let Some(o) = self.onair.get_mut(&node) else { return };
        o.gate.tail = v.clamp(0.0, 1.0);
        let t = o.gate.tail_text();
        self.air_note(node, "TAIL", &t);
    }

    /// Time going on: a TAIL run out shuts its ON AIR.
    pub fn air_tick(&mut self) {
        let now = Instant::now();
        let shut: Vec<(u32, Option<bool>)> = self.onair.iter_mut().map(|(id, o)| (*id, o.gate.tick(now))).collect();
        for (node, c) in shut {
            self.air_gate(node, c, true);
        }
    }
    /// When the next TAIL runs out.
    pub fn air_due(&self) -> Option<Instant> {
        self.onair.values().filter_map(|o| o.gate.due()).min()
    }

    /// A note on an ON AIR's screen: its frame and what is set, and to what.
    fn air_note(&mut self, node: u32, what: &str, value: &str) {
        self.unit_note(node, |g| g.onair, true, what, value);
    }

    /// Takes away a device Patchcord made (a WAVEMAKER, an AMBIENCE, a DENOISE, a MIMIC, an ON AIR): its
    /// node goes.
    pub fn remove_unit(&mut self, di: usize) {
        let Some(d) = self.devs.get(di) else { return };
        // (an ON AIR by its input: its NOTICE goes with it)
        let mut nodes: Vec<u32> = d.dev.groups.iter().filter(|g| g.wave || g.ambience || g.denoise || g.mimic || g.onair).map(|g| g.node).collect();
        nodes.dedup();
        for node in nodes {
            self.outbox.push(Cmd::Destroy(node));
        }
    }

    /// The MUTE key under a world point.
    pub fn mute_at(&self, x: f64, y: f64) -> Option<(usize, usize)> {
        self.mix_hit(x, y, |m, x, y| {
            super::inside(m.mute, x, y)
        })
    }

    /// Any of an app stream's controls under a world point.
    pub fn mix_control_at(&self, x: f64, y: f64) -> bool {
        self.knob_at(x, y).or(self.bal_at(x, y)).or(self.mute_at(x, y)).is_some()
    }

    /// Sets an app stream's volume, balance and mute (PipeWire is told; the LCD says what
    /// changed, and which stream on a device with two: IN or OUT).
    fn set_mix(&mut self, (di, gi): (usize, usize), volume: f64, balance: f64, mute: bool, says: Says) {
        let Some(d) = self.devs.get_mut(di) else { return };
        let Some(g) = d.dev.groups.get(gi) else { return };
        let Some(m) = &g.mix else { return };
        let input = m.gain;
        // only a stereo pair has a balance
        let balance = if g.balanced() { balance } else { 0.0 };
        let was = d.mix(gi);
        let volumes = m.volumes_for(volume, balance);
        let route = |volumes: Option<Vec<f32>>, mute: Option<bool>, r: crate::graph::RouteRef| Cmd::SetRoute { device: r.card, index: r.index, route_device: r.device, volumes, mute, latency_ns: None };
        if g.part.as_deref() == Some(crate::graph::MASTER) {
            // a surround node's MASTER (ADR 0025): the node's own volume, and its mute (a card's
            // on its port in use too)
            let master = volumes.first().copied().unwrap_or(1.0);
            self.outbox.push(Cmd::SetMix { node: m.node, volumes: Vec::new(), mute, master: Some(master) });
            if let Some(r) = m.route {
                self.outbox.push(route(None, Some(mute), r));
            }
        } else if g.channels_part() {
            // one of its parts (FRONT, CENTER…): its channels' volumes, written into all the
            // node's, with what its other parts were just set to (PipeWire may not have said yet)
            let mut all = m.all.clone();
            for (oi, o) in d.dev.groups.iter().enumerate().filter(|(oi, o)| *oi != gi && o.node == g.node && o.channels_part()) {
                if let (Some(om), Some((at, (v, b, _)))) = (&o.mix, d.mix_local.get(&oi))
                    && at.elapsed() < MIX_HOLD
                {
                    for (k, c) in om.chans.iter().enumerate() {
                        if let (Some(a), Some(x)) = (all.get_mut(*c), om.volumes_for(*v, *b).get(k)) {
                            *a = *x;
                        }
                    }
                }
            }
            let whole = crate::graph::Mix { all, ..m.clone() }.whole(&volumes);
            // (its mute is the node's, MASTER's: left as it is)
            let node_mute = d.dev.groups.iter().position(|o| o.node == g.node && o.part.as_deref() == Some(crate::graph::MASTER)).and_then(|mi| d.mix(mi)).map_or(m.mute, |x| x.2);
            self.outbox.push(match m.route {
                Some(r) => route(Some(whole), None, r),
                None => Cmd::SetMix { node: m.node, volumes: whole, mute: node_mute, master: None },
            });
        } else {
            // a card keeps it on its port in use (as pavucontrol sets it); an app or a virtual
            // device on its node
            self.outbox.push(match m.route {
                Some(r) => route(Some(volumes), Some(mute), r),
                None => Cmd::SetMix { node: m.node, volumes, mute, master: None },
            });
        }
        d.mix_local.insert(gi, (Instant::now(), (volume, balance, mute)));
        // what the hand turns, the LCD says, all the while it turns (told by what changed it
        // flickered between the two as the balance, rounded, changed or didn't)
        let bal = match says {
            Says::Balance => true,
            Says::Volume => false,
            Says::Changed => was.is_some_and(|(_, b, _)| (b - balance).abs() > 0.001),
        };
        // what: the frame (INPUT, SPEAKERS…) and its control; then its value
        let control = if bal && !mute { "BAL" } else if input { "GAIN" } else { "VOLUME" };
        let value = if mute {
            "MUTED".to_owned()
        } else if bal {
            bal_text(volume, balance).trim_start_matches("BAL").trim().to_owned()
        } else {
            vol_text(volume, false, input).trim_start_matches(if input { "GAIN" } else { "VOL" }).trim().to_owned()
        };
        d.mix_note = Some((Instant::now() + MIX_NOTE, lcd_note(&format!("{} · {control}", face::name(&d.dev, gi)), &value)));
        self.edited = true;
    }

    pub fn set_volume(&mut self, at: (usize, usize), volume: f64) {
        let Some((_, bal, mute)) = self.devs.get(at.0).and_then(|d| d.mix(at.1)) else { return };
        self.set_mix(at, (volume.clamp(0.0, VOL_MAX) * 100.0).round() / 100.0, bal, mute, Says::Volume);
    }

    pub fn set_balance(&mut self, at: (usize, usize), balance: f64) {
        let Some((vol, _, mute)) = self.devs.get(at.0).and_then(|d| d.mix(at.1)) else { return };
        self.set_mix(at, vol, (balance.clamp(-1.0, 1.0) * 100.0).round() / 100.0, mute, Says::Balance);
    }

    /// Sets a stereo pair's L and R (on the knob's scale, 1 is 100%) apart: the louder one is its
    /// volume, the quieter one its balance.
    pub fn set_channels(&mut self, at: (usize, usize), l: f64, r: f64) {
        let Some((_, _, mute)) = self.devs.get(at.0).and_then(|d| d.mix(at.1)) else { return };
        // each channel to a whole per cent, and the balance exactly from them: a balance rounded
        // on its own moved the other channel a little whenever one fader moved
        let pct = |x: f64| (x.clamp(0.0, VOL_MAX) * 100.0).round() / 100.0;
        let (l, r) = (pct(l), pct(r));
        let v = l.max(r);
        let bal = if v <= 0.0 || l == r { 0.0 } else if l > r { r / l - 1.0 } else { 1.0 - l / r };
        self.set_mix(at, v, bal, mute, Says::Changed);
    }

    pub fn toggle_mute(&mut self, at: (usize, usize)) {
        let Some((vol, bal, mute)) = self.devs.get(at.0).and_then(|d| d.mix(at.1)) else { return };
        self.set_mix(at, vol, bal, !mute, Says::Volume);
    }

    /// A card's outputs and inputs with ports to choose from, for its PORT list: group, label,
    /// ports, the one in use and its latency offset (ns).
    pub fn port_sections(&self, di: usize) -> Vec<PortSection> {
        let Some(d) = self.devs.get(di) else { return Vec::new() };
        d.dev
            .groups
            .iter()
            .enumerate()
            .filter(|(_, g)| g.ports_to.len() > 1)
            .map(|(gi, g)| {
                let r = g.mix.as_ref().and_then(|m| m.route);
                PortSection { group: gi, name: face::name(&d.dev, gi), ports: g.ports_to.clone(), current: r.map(|r| r.index), latency_ns: r.map_or(0, |r| r.latency_ns) }
            })
            .collect()
    }

    /// Switches a card's output or input to another of its ports.
    pub fn set_port(&mut self, di: usize, gi: usize, index: u32) {
        let Some(d) = self.devs.get_mut(di) else { return };
        let Some(g) = d.dev.groups.get(gi) else { return };
        let Some(r) = g.mix.as_ref().and_then(|m| m.route) else { return };
        if let Some(p) = g.ports_to.iter().find(|p| p.index == index) {
            let value = format!("{}{}", p.description.to_uppercase(), if p.unplugged { " · UNPLUGGED" } else { "" });
            d.mix_note = Some((Instant::now() + MIX_NOTE, lcd_note(&format!("{} · PORT", face::name(&d.dev, gi)), &value)));
        }
        self.outbox.push(Cmd::SetRoute { device: r.card, index, route_device: r.device, volumes: None, mute: None, latency_ns: None });
        self.edited = true;
    }

    /// Sets the latency offset of the port a card's output or input uses.
    pub fn set_latency(&mut self, di: usize, gi: usize, ns: i64) {
        let Some(d) = self.devs.get_mut(di) else { return };
        let Some(r) = d.dev.groups.get(gi).and_then(|g| g.mix.as_ref()).and_then(|m| m.route) else { return };
        d.mix_note = Some((Instant::now() + MIX_NOTE, lcd_note(&format!("{} · LATENCY", face::name(&d.dev, gi)), &format!("{:+} ms", ns as f64 / 1e6))));
        self.outbox.push(Cmd::SetRoute { device: r.card, index: r.index, route_device: r.device, volumes: None, mute: None, latency_ns: Some(ns) });
        self.edited = true;
    }

    /// The default output's or input's node.name, as PipeWire's "default" metadata says.
    pub fn default_name(&self, output: bool) -> Option<String> {
        let v = self.settings.get(if output { "default.audio.sink" } else { "default.audio.source" })?;
        json_name(v)
    }

    /// The outputs (devices' sinks) or inputs (their sources) that can be the default: device,
    /// group, node.name, and how the list names it (with the group's when a device has several).
    /// A device index past `devs` is one hidden by hand, in `hidden_devs`.
    pub fn ends(&self, output: bool) -> Vec<(usize, usize, String, String)> {
        let mut v = Vec::new();
        // the devices shown, then those hidden by hand (still there in PipeWire, and still a
        // choice: numbered after the shown ones)
        let all = self.devs.iter().map(|d| &d.dev).chain(&self.hidden_devs);
        for (di, d) in all.enumerate() {
            // (a surround node once, by its MASTER: its parts are not ends of their own)
            let of = |g: &crate::graph::Group| !g.channels_part() && g.mix.as_ref().is_some_and(|m| m.gain != output && (g.dir == Dir::In) == output);
            let n = d.groups.iter().filter(|g| of(g)).count();
            for (gi, g) in d.groups.iter().enumerate().filter(|(_, g)| of(g)) {
                let Some(name) = self.graph.node_name(g.node) else { continue };
                // a program's device of several nodes (Easy Effects' sink and source): each by its
                // node's own name, as the desktop's volume panel says it (not the program's)
                let desc = self.graph.props_of(g.node).and_then(|p| p.get("node.description")).filter(|v| !v.is_empty());
                let shown = match desc {
                    Some(desc) if d.finish == crate::graph::Finish::Black && d.nodes > 1 => desc.clone(),
                    _ if n > 1 => format!("{} · {}", d.name, face::name(d, gi)),
                    _ => d.name.clone(),
                };
                v.push((di, gi, name.to_owned(), shown));
            }
        }
        v
    }

    /// What listening to a jack (or, from ENGINE, a port: `port_key`) brings into the cue: (node,
    /// port, channel) of each output port heard: an output jack's own ports; for an input jack,
    /// what is linked into it. A port is one channel: FL left, FR right, anything else both.
    pub fn cue_sources(&self, key: &str) -> Vec<crate::pw::CueSource> {
        if let Some(id) = port_of_key(key) {
            let Some(p) = self.graph.props_of(id) else { return Vec::new() };
            let ch = ear(p.get("audio.channel").map_or("", String::as_str));
            if !self.listenable(id) {
                return Vec::new();
            }
            if p.get("port.direction").map(String::as_str) == Some("out") {
                return self.graph.port_node(id).map(|n| vec![(n, id, ch)]).unwrap_or_default();
            }
            return self.graph.links().iter().filter(|l| l.in_port == id).filter_map(|l| Some((self.graph.port_node(l.out_port)?, l.out_port, ch))).collect();
        }
        let Some((d, j)) = self.jack(key) else { return Vec::new() };
        let ch = |p: &crate::graph::Port| ear(&p.channel);
        let ports: Vec<&crate::graph::Port> = j.ports.iter().filter_map(|id| d.dev.groups.iter().flat_map(|g| &g.ports).find(|p| p.id == *id)).collect();
        if j.dir == Dir::Out {
            return ports.iter().map(|p| (p.node, p.id, ch(p))).collect();
        }
        // a device's output (PLAYBACK): what it plays, its monitor (all it gets, mixed)
        // (a surround node's part: its own part's monitor, ADR 0025)
        let node = ports.first().map(|p| p.node);
        let part = d.dev.groups.get(j.group).and_then(|g| g.part.clone());
        if let Some(mon) = d.dev.groups.iter().find(|g| g.role == "MONITOR" && Some(g.node) == node && g.part == part) {
            return mon.ports.iter().map(|p| (p.node, p.id, ch(p))).collect();
        }
        let links = self.graph.links();
        ports.iter().flat_map(|p| links.iter().filter(move |l| l.in_port == p.id).filter_map(|l| Some((self.graph.port_node(l.out_port)?, l.out_port, ch(p))))).collect()
    }

    /// What a set of heard jacks brings into the cue, each sound once: a source whose sound also
    /// reaches a heard device's monitor (an app playing into a device heard) is heard there, and
    /// one that plays in the output listened on is heard already (the cue would double it).
    pub fn cue_mix(&self, keys: &[String]) -> Vec<crate::pw::CueSource> {
        let all: Vec<crate::pw::CueSource> = keys.iter().flat_map(|k| self.cue_sources(k)).collect();
        // the devices whose monitor is heard, and the output listened on
        let mut monitored: Vec<u32> = self.devs.iter().flat_map(|d| d.dev.groups.iter().filter(|g| g.role == "MONITOR").flat_map(|g| &g.ports)).filter(|p| all.iter().any(|s| s.1 == p.id)).map(|p| p.node).collect();
        monitored.extend(self.default_output_node());
        let mut out: Vec<crate::pw::CueSource> = Vec::new();
        for s in all {
            // however far along the cords (through a device and out of its monitor, and on)
            let into_heard = self.graph.reaches(s.1).iter().any(|n| monitored.contains(n) && *n != s.0);
            if !into_heard && !out.iter().any(|o| o.1 == s.1 && o.2 == s.2) {
                out.push(s);
            }
        }
        out
    }

    /// The default output's node.
    fn default_output_node(&self) -> Option<u32> {
        let name = self.default_name(true)?;
        let (di, gi, _, _) = self.ends(true).into_iter().find(|e| e.2 == name)?;
        // (shown or hidden by hand)
        let dev = self.devs.get(di).map(|d| &d.dev).or_else(|| self.hidden_devs.get(di - self.devs.len()))?;
        dev.groups[gi].ports.first().map(|p| p.node)
    }

    /// A jack whose sound plays in the output listened on already: the cue adds nothing.
    pub fn cue_already_heard(&self, key: &str) -> bool {
        !self.cue_sources(key).is_empty() && self.cue_mix(&[key.to_owned()]).is_empty()
    }

    /// Listening to a jack of the default output, or of its monitor, would feed what it plays
    /// back into it.
    pub fn cue_blocked(&self, key: &str) -> bool {
        let port = port_of_key(key).or_else(|| self.jack(key).and_then(|(_, j)| j.ports.first().copied()));
        let node = port.and_then(|p| self.graph.port_node(p));
        self.default_name(true).is_some_and(|n| node.and_then(|node| self.graph.node_name(node)) == Some(n.as_str()))
    }

    /// How the status bar names a jack: "fooyin · OUTPUT", "Ryzen … · PLAYBACK L".
    pub fn jack_title(&self, key: &str) -> String {
        if let Some(id) = port_of_key(key) {
            let node = self.graph.port_node(id);
            let desc = node.and_then(|n| self.graph.props_of(n)).and_then(|p| p.get("node.description").or(p.get("node.name"))).map_or("?", String::as_str);
            let name = self.graph.props_of(id).and_then(|p| p.get("port.name")).map_or("?", String::as_str);
            return format!("{desc} · {name}");
        }
        let Some((d, j)) = self.jack(key) else { return "?".into() };
        let g = d.dev.groups.get(j.group);
        let split = d.defs.iter().filter(|x| x.group == j.group).count() > 1;
        format!("{} · {}{}", d.dev.name, g.map_or("", |g| g.label.as_str()), if split { format!(" {}", j.label) } else { String::new() })
    }

    /// Which half of a stereo jack a port of it is (false: the left, FL; true: the right, FR);
    /// none for a jack of one port.
    pub fn port_side(&self, jack: &str, port: u32) -> Option<bool> {
        let (_, j) = self.jack(jack)?;
        (j.ports.len() == 2).then(|| j.ports.iter().position(|p| *p == port) == Some(1))
    }

    /// The other jack of a split stereo frame (L's R, R's L), and whether this one is the L.
    pub fn split_pair(&self, jack: &str) -> Option<(String, bool)> {
        let (d, j) = self.jack(jack)?;
        if j.ports.len() != 1 || !d.dev.groups.get(j.group).is_some_and(|g| g.stereo) {
            return None;
        }
        let both: Vec<&JackDef> = d.defs.iter().filter(|x| x.group == j.group).collect();
        if both.len() != 2 {
            return None;
        }
        let first = both[0].key == jack;
        Some((if first { both[1] } else { both[0] }.key.clone(), first))
    }

    /// The jack a heard key shows on: a jack itself, or the jack a port heard from ENGINE is on
    /// (none: a port of a device not on the desk, or of no jack).
    pub fn cue_jack<'a>(&'a self, key: &'a str) -> Option<&'a str> {
        match port_of_key(key) {
            Some(id) => self.port_jack.get(&id).map(String::as_str),
            None => Some(key),
        }
    }

    /// Whether a port can be listened to: sound (no MIDI, no video), and not one of Patchcord's
    /// own (its meters, the cue).
    pub fn listenable(&self, port: u32) -> bool {
        let audio = self.graph.props_of(port).and_then(|p| p.get("format.dsp")).is_some_and(|f| f.contains("audio"));
        let node = self.graph.port_node(port).and_then(|n| self.graph.node_name(n));
        audio && node.is_some_and(|n| !n.starts_with(crate::pw::METER_PREFIX) && !n.starts_with(crate::pw::CUE_NODE))
    }

    /// The jack with a slot (a mult's spare too) nearest a world point, within `r`: in CUE mode
    /// its hole (`HOLE`) patches and the ring round it (`RING`) listens.
    pub fn jack_near(&self, x: f64, y: f64, r: f64) -> Option<String> {
        let mut best: Option<(f64, &String)> = None;
        for (key, &(di, ji)) in &self.jacks {
            let n = face::slots(self.devs[di].counts.get(ji).copied().unwrap_or(0));
            for s in 0..n {
                if let Some((sx, sy)) = self.slot_pos(key, s) {
                    let d = (sx as f64 - x).hypot(sy as f64 - y);
                    if d <= r && best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, key));
                    }
                }
            }
        }
        best.map(|(_, k)| k.clone())
    }

    /// Where a jack is (its first jack's centre), in world units.
    pub fn jack_pos(&self, key: &str) -> Option<(f32, f32)> {
        self.slot_pos(key, 0)
    }

    /// How the panel names the default output or input: the device (and group), or NONE.
    pub fn default_shown(&self, output: bool) -> String {
        match self.default_name(output) {
            Some(n) => self.ends(output).into_iter().find(|e| e.2 == n).map_or(n, |e| e.3),
            None => "NONE".to_owned(),
        }
    }

    /// Makes a node the default output or input (PipeWire moves the apps that follow the default).
    pub fn set_default(&mut self, output: bool, node_name: &str) {
        let key = if output { "default.configured.audio.sink" } else { "default.configured.audio.source" };
        self.outbox.push(Cmd::SetDefault { key: key.into(), node_name: node_name.to_owned() });
        if let Some((di, gi, ..)) = self.ends(output).into_iter().find(|e| e.2 == node_name)
            && let Some(d) = self.devs.get_mut(di)
        {
            let what = if output { "DEFAULT OUTPUT" } else { "DEFAULT INPUT" };
            d.mix_note = Some((Instant::now() + MIX_NOTE, lcd_note(what, &face::name(&d.dev, gi))));
        }
        self.edited = true;
    }

    /// The LCD still shows a volume just changed: it has to be drawn again when that ends.
    pub fn noting(&self) -> bool {
        self.devs.iter().any(|d| d.mix_note.as_ref().is_some_and(|(until, _)| Instant::now() < *until + Duration::from_millis(50)))
    }

    /// The device whose PORT key is under a world point.
    pub fn port_key_at(&self, x: f64, y: f64) -> Option<usize> {
        self.key_at(x, y, |d| d.geo.port)
    }

    /// The device whose PROFILE key is under a world point.
    pub fn profile_key_at(&self, x: f64, y: f64) -> Option<usize> {
        self.key_at(x, y, |d| d.geo.profile)
    }

    /// The SPLIT key under a world point: (device, group).
    pub fn switch_at(&self, x: f64, y: f64) -> Option<(usize, usize)> {
        self.devs.iter().enumerate().rev().find_map(|(di, d)| {
            d.geo.switches.iter().find_map(|(g, [bx, by, bw, bh])| super::inside([d.x + bx, d.y + by, *bw, *bh], x, y).then_some((di, *g)))
        })
    }

    /// One stereo jack ⇄ separate L and R jacks. The cords re-plug themselves to match.
    /// The stereo jacks its cords lead to follow, and the ones theirs lead to, and so on: else a
    /// stereo jack would show two cords that each carry only L or R and look like they carry both.
    pub fn toggle_split(&mut self, di: usize, g: usize) {
        // a frame's one SPLIT: its first stereo pair says which way they all go
        let dev = &self.devs[di].dev;
        let g = face::sections(dev, g).into_iter().find(|s| dev.groups[*s].stereo).unwrap_or(g);
        let Some(&was) = self.devs[di].split.get(g) else { return };
        let group_of = self.stereo_groups();
        // links to hidden streams (Patchcord's own meters on app outputs, say) don't count: their
        // ports aren't in `group_of`
        let links = self.graph.links();
        let mut flip = vec![(di, g)];
        let mut k = 0;
        while k < flip.len() {
            let here = flip[k];
            // a frame's one SPLIT splits every stereo pair in it, and the MONITOR inside it
            let dev = &self.devs[here.0].dev;
            let secs = face::sections(dev, here.1);
            for o in (0..dev.groups.len()).filter(|o| face::host(dev, *o) == Some(here.1) || face::host(dev, here.1) == Some(*o) || (secs.contains(o) && dev.groups[*o].stereo)) {
                if !flip.contains(&(here.0, o)) {
                    flip.push((here.0, o));
                }
            }
            for l in &links {
                let (a, b) = (group_of.get(&l.out_port), group_of.get(&l.in_port));
                let far = if a == Some(&here) { b } else if b == Some(&here) { a } else { None };
                if let Some(&f) = far
                    && !flip.contains(&f)
                {
                    flip.push(f);
                }
            }
            k += 1;
        }
        for (dj, gj) in flip {
            if let Some(v) = self.devs[dj].split.get_mut(gj) {
                *v = !was;
            }
        }
        self.index();
        // the cords are replaced, not pulled out: the old ones go at once, nothing falls (the
        // new ones come at rest)
        let dying: HashSet<u64> = self.cords.iter().filter(|c| c.dying.is_some()).map(|c| c.seq).collect();
        self.reconcile();
        self.cords.retain(|c| c.dying.is_none() || dying.contains(&c.seq));
        self.slots();
    }

    /// Plugs a cord between two jacks in the picture only, without linking them in PipeWire:
    /// for snapshots of a patch the graph doesn't have (`--render ... demo`).
    pub fn show_cord(&mut self, out: &str, inp: &str) {
        let (Some(pa), Some(pb)) = (self.spare(out), self.spare(inp)) else { return };
        let color = self.jack(out).map(|j| j.0.dev.color).unwrap();
        self.seq += 1;
        self.slot_seq += 2;
        let c = Cord::new(self.seq, (self.slot_seq - 1, self.slot_seq), (out.to_owned(), pa), (inp.to_owned(), pb), color);
        self.cords.push(c);
        self.slots();
    }

    /// Shows only the devices whose names start with one of `names`, and the cords between them
    /// (for pictures).
    pub fn keep_only(&mut self, names: &[&str]) {
        self.devs.retain(|d| names.iter().any(|n| d.dev.name.starts_with(n)));
        self.index();
        self.cords.retain(|c| [&c.a, &c.b].iter().all(|e| e.jack.as_ref().is_some_and(|k| self.jacks.contains_key(k))));
        self.slots();
    }

    /// The first output jack, for snapshots that show a plug in the hand.
    pub fn first_output(&self) -> Option<String> {
        self.devs.iter().flat_map(|d| d.defs.iter()).find(|j| j.dir == Dir::Out).map(|j| j.key.clone())
    }

    /// Pulls a new cord out of a jack's free slot, into the hand. Returns the cord's number.
    pub fn pull_new(&mut self, key: &str) -> Option<u64> {
        let at = self.spare(key)?;
        let (d, j) = self.jack(key)?;
        let output = j.dir == Dir::Out;
        // its own device's colour; plugged into an output, it takes that one's
        let color = d.dev.color;
        self.seq += 1;
        self.slot_seq += 1;
        self.cords.push(Cord::fresh(self.seq, self.slot_seq, key.to_owned(), at, color, output));
        Some(self.seq)
    }

    /// Takes a seated plug into the hand. Returns the cord's number.
    pub fn unplug(&mut self, ci: usize, b: bool) -> u64 {
        let c = &mut self.cords[ci];
        let e = if b { &mut c.b } else { &mut c.a };
        e.orig = e.jack.take();
        e.held = true;
        c.seq
    }

    fn cord_index(&self, seq: u64) -> Option<usize> {
        self.cords.iter().position(|c| c.seq == seq)
    }

    /// Jacks the plug in the hand fits: inputs for the input end, outputs for the output end,
    /// of the same kind of signal as the jack at the cord's other end, and not patched to that
    /// jack already (it takes no second cord; see `drop_held`). The jack it was pulled out of
    /// always fits.
    pub fn targets(&self, seq: u64) -> Vec<String> {
        let Some(c) = self.cord_index(seq).map(|i| &self.cords[i]) else { return Vec::new() };
        let (dir, other, orig) = if c.b.held { (Dir::In, c.a.jack.as_ref(), c.b.orig.as_ref()) } else { (Dir::Out, c.b.jack.as_ref(), c.a.orig.as_ref()) };
        let media = other.and_then(|k| self.jack(k)).map_or(Media::Audio, |(_, j)| j.media);
        let free = |k: &String| {
            Some(k) == orig
                || other.is_none_or(|o| {
                    let (x, y) = if dir == Dir::In { (o, k) } else { (k, o) };
                    !self.patched(x, y)
                })
        };
        self.jacks.keys().filter(|k| self.jack(k).is_some_and(|(_, j)| j.dir == dir && j.media == media) && free(k)).cloned().collect()
    }

    /// Whether a cord is plugged in from jack `out` to jack `inp`.
    fn patched(&self, out: &str, inp: &str) -> bool {
        self.cords.iter().any(|c| c.live() && c.a.jack.as_deref() == Some(out) && c.b.jack.as_deref() == Some(inp))
    }

    /// Port pairs one cord between two jacks stands for: L→L and R→R between stereo jacks,
    /// every combination when one side is mono (mono to both sides, or both sides summed).
    fn pairs(&self, out: &str, inp: &str) -> Vec<(u32, u32)> {
        let (Some((_, a)), Some((_, b))) = (self.jack(out), self.jack(inp)) else { return Vec::new() };
        if a.ports.len() == b.ports.len() {
            a.ports.iter().copied().zip(b.ports.iter().copied()).collect()
        } else {
            a.ports.iter().flat_map(|&o| b.ports.iter().map(move |&i| (o, i))).collect()
        }
    }

    /// The PipeWire links between two jacks now.
    fn links_between(&self, out: &str, inp: &str) -> Vec<(u32, u32)> {
        let (Some((_, a)), Some((_, b))) = (self.jack(out), self.jack(inp)) else { return Vec::new() };
        self.graph.links().into_iter().filter(|l| a.ports.contains(&l.out_port) && b.ports.contains(&l.in_port)).map(|l| (l.out_port, l.in_port)).collect()
    }

    fn link(&mut self, add: &[(u32, u32)], del: &[(u32, u32)]) {
        let links = self.graph.links();
        for &(o, i) in del {
            if let Some(l) = links.iter().find(|l| l.out_port == o && l.in_port == i) {
                self.outbox.push(Cmd::Unlink(l.id));
            }
        }
        for &(o, i) in add {
            if links.iter().any(|l| l.out_port == o && l.in_port == i) {
                continue;
            }
            if let (Some(on), Some(inn)) = (self.graph.port_node(o), self.graph.port_node(i)) {
                self.outbox.push(Cmd::Link { out_node: on, out_port: o, in_node: inn, in_port: i });
            }
        }
    }

    /// A group's ports, as its jacks have them (FL, FR).
    fn group_ports(&self, (di, gi): (usize, usize)) -> Vec<u32> {
        let Some(d) = self.devs.get(di) else { return Vec::new() };
        let Some(g) = d.dev.groups.get(gi) else { return Vec::new() };
        // a surround node's MASTER (ADR 0025): all its channels on its volume's side, its parts'
        if g.part.as_deref() == Some(crate::graph::MASTER) {
            return d.dev.groups.iter().filter(|o| o.node == g.node && o.dir == g.dir && o.channels_part() && o.mix.is_some()).flat_map(|o| o.ports.iter().map(|p| p.id)).collect();
        }
        g.ports.iter().map(|p| p.id).collect()
    }

    /// The PipeWire links from group `out`'s ports into group `inp`'s.
    /// Whether any link runs from group `out` to group `inp`, among `links` (out port, in port: the
    /// graph's links gathered once by the caller, who asks for many pairs).
    pub fn groups_linked(&self, out: (usize, usize), inp: (usize, usize), links: &HashSet<(u32, u32)>) -> bool {
        let b = self.group_ports(inp);
        self.group_ports(out).iter().any(|o| b.iter().any(|i| links.contains(&(*o, *i))))
    }

    pub fn group_links(&self, out: (usize, usize), inp: (usize, usize)) -> Vec<(u32, u32)> {
        let (a, b) = (self.group_ports(out), self.group_ports(inp));
        self.graph.links().into_iter().filter(|l| a.contains(&l.out_port) && b.contains(&l.in_port)).map(|l| (l.out_port, l.in_port)).collect()
    }

    /// Links whole groups (`add`, out → in, as a cord between their jacks would: L to L and R to R,
    /// mono to both) and takes away all links between others (`del`), as one step to undo: what
    /// MIXER's PLAY ON and RECORD FROM keys do.
    pub fn reroute(&mut self, add: &[Route], del: &[Route]) {
        let mut a = Vec::new();
        for &(o, i) in add {
            let (x, y) = (self.group_ports(o), self.group_ports(i));
            if x.len() == y.len() {
                a.extend(x.iter().copied().zip(y.iter().copied()));
            } else {
                a.extend(x.iter().flat_map(|&p| y.iter().map(move |&q| (p, q))));
            }
        }
        let links = self.graph.links();
        a.retain(|(o, i)| !links.iter().any(|l| l.out_port == *o && l.in_port == *i));
        let d: Vec<(u32, u32)> = del.iter().flat_map(|&(o, i)| self.group_links(o, i)).collect();
        self.link(&a, &d);
        self.record(a, d);
    }

    /// Links ports (`add`, output → input) and takes links away (`del`), as one step to undo:
    /// what ENGINE's links do. One already there (or not there) is left out.
    pub fn link_ports(&mut self, add: &[(u32, u32)], del: &[(u32, u32)]) {
        let links = self.graph.links();
        let there = |&(o, i): &(u32, u32)| links.iter().any(|l| l.out_port == o && l.in_port == i);
        let a: Vec<(u32, u32)> = add.iter().copied().filter(|p| !there(p)).collect();
        let d: Vec<(u32, u32)> = del.iter().copied().filter(there).collect();
        self.link(&a, &d);
        self.record(a, d);
    }

    fn record(&mut self, add: Vec<(u32, u32)>, del: Vec<(u32, u32)>) {
        if !add.is_empty() || !del.is_empty() {
            self.undo.push((add, del));
            self.redo.clear();
            self.edited = true;
        }
    }

    /// Where every device sits on the desk, by device key.
    pub fn positions(&self) -> Vec<(String, (f64, f64))> {
        self.devs.iter().map(|d| (d.dev.key.clone(), (d.dx, d.dy))).collect()
    }

    /// The patch as it is now, as a preset.
    pub fn snapshot(&self, name: &str) -> Preset {
        let mut links: Vec<_> = self.graph.links().iter().filter_map(|l| Some((self.graph.port_name(l.out_port)?, self.graph.port_name(l.in_port)?))).collect();
        links.sort();
        let split = self
            .devs
            .iter()
            .flat_map(|d| {
                d.dev.groups.iter().zip(&d.split).filter(|(_, s)| **s).map(|(g, _)| (d.dev.key.clone(), g.label.clone(), if g.dir == Dir::In { "in" } else { "out" }.to_owned()))
            })
            .collect();
        // what the faces set: the apps' volumes, the cards' profiles
        let mix = self
            .devs
            .iter()
            .flat_map(|d| d.dev.groups.iter().enumerate().filter_map(move |(gi, g)| Some(((d.dev.key.clone(), g.label.clone(), if g.dir == Dir::In { "in" } else { "out" }.to_owned()), d.mix(gi)?))))
            .collect();
        let profiles = self.devs.iter().filter_map(|d| Some((d.dev.key.clone(), d.dev.card.as_ref()?.profile()?.description.clone()))).collect();
        let dir_of = |g: &crate::graph::Group| if g.dir == Dir::In { "in" } else { "out" }.to_owned();
        let ports = self
            .devs
            .iter()
            .flat_map(|d| {
                d.dev.groups.iter().filter_map(move |g| {
                    let r = g.mix.as_ref()?.route?;
                    let p = g.ports_to.iter().find(|p| p.index == r.index)?;
                    Some(((d.dev.key.clone(), g.label.clone(), dir_of(g)), (p.description.clone(), r.latency_ns)))
                })
            })
            .collect();
        Preset { name: name.to_owned(), nodes: self.graph.node_names(), links, split, pos: self.positions().into_iter().collect(), mix, profiles, ports, default_out: self.default_name(true), default_in: self.default_name(false) }
    }

    /// Puts a preset in place: split switches, device places and links, as one undo step. Links
    /// between devices the preset knows that it doesn't have are taken away; devices it doesn't
    /// know (started later) keep theirs. Returns how many links it has, and how many it couldn't
    /// make because a device isn't here.
    pub fn apply_preset(&mut self, p: &Preset) -> (usize, usize) {
        for d in &mut self.devs {
            for (gi, g) in d.dev.groups.iter().enumerate() {
                let dir = if g.dir == Dir::In { "in" } else { "out" };
                if let Some(s) = d.split.get_mut(gi) {
                    *s = p.split.iter().any(|(k, l, di)| *k == d.dev.key && *l == g.label && di == dir);
                }
            }
            if let Some(&(x, y)) = p.pos.get(&d.dev.key) {
                (d.dx, d.dy) = (x, y);
                if !self.rack {
                    (d.tx, d.ty) = (x, y);
                }
            }
        }
        for (k, xy) in &p.pos {
            self.saved_pos.insert(k.clone(), *xy);
        }
        // cards to their profiles (by name: the numbers can change), apps to their volumes
        for d in &self.devs {
            if let (Some(c), Some(name)) = (&d.dev.card, p.profiles.get(&d.dev.key))
                && let Some(pr) = c.profiles.iter().find(|pr| pr.description == *name)
                && Some(pr.index) != c.current
            {
                self.outbox.push(Cmd::SetProfile { device: c.id, index: pr.index });
            }
        }
        // cards' ports (by name) and their latency offsets, and the default output and input
        for d in &self.devs {
            for g in &d.dev.groups {
                let key = (d.dev.key.clone(), g.label.clone(), if g.dir == Dir::In { "in" } else { "out" }.to_owned());
                if let (Some((name, ns)), Some(r)) = (p.ports.get(&key), g.mix.as_ref().and_then(|m| m.route))
                    && let Some(want) = g.ports_to.iter().find(|x| x.description == *name)
                    && (want.index != r.index || *ns != r.latency_ns)
                {
                    self.outbox.push(Cmd::SetRoute { device: r.card, index: want.index, route_device: r.device, volumes: None, mute: None, latency_ns: Some(*ns) });
                }
            }
        }
        for (output, want) in [(true, &p.default_out), (false, &p.default_in)] {
            if let Some(n) = want
                && self.default_name(output).as_ref() != Some(n)
                && self.ends(output).iter().any(|e| e.2 == *n)
            {
                let key = if output { "default.configured.audio.sink" } else { "default.configured.audio.source" };
                self.outbox.push(Cmd::SetDefault { key: key.into(), node_name: n.clone() });
            }
        }
        for di in 0..self.devs.len() {
            for gi in 0..self.devs[di].dev.groups.len() {
                let d = &self.devs[di];
                let g = &d.dev.groups[gi];
                let key = (d.dev.key.clone(), g.label.clone(), if g.dir == Dir::In { "in" } else { "out" }.to_owned());
                // only what differs (the LCD says what changed)
                if let Some(&(vol, bal, mute)) = p.mix.get(&key)
                    && d.mix(gi).is_some_and(|(v, b, m)| (v - vol).abs() > 0.005 || (b - bal).abs() > 0.005 || m != mute)
                {
                    self.set_mix((di, gi), vol.clamp(0.0, VOL_MAX), bal.clamp(-1.0, 1.0), mute, Says::Changed);
                }
            }
        }
        let mut want = Vec::new();
        let mut missing = 0;
        for ((on, op), (inn, ip)) in &p.links {
            match (self.graph.find_port(on, op), self.graph.find_port(inn, ip)) {
                (Some(o), Some(i)) => want.push((o, i)),
                _ => missing += 1,
            }
        }
        let known = |port: u32| self.graph.port_name(port).is_some_and(|(n, _)| p.nodes.contains(&n));
        let now: Vec<(u32, u32)> = self.graph.links().iter().map(|l| (l.out_port, l.in_port)).collect();
        let del: Vec<(u32, u32)> = now.iter().copied().filter(|l| !want.contains(l) && known(l.0) && known(l.1)).collect();
        let add: Vec<(u32, u32)> = want.iter().copied().filter(|l| !now.contains(l)).collect();
        self.link(&add, &del);
        self.record(add, del);
        self.edited = false;
        self.index();
        self.reconcile();
        self.slots();
        (want.len(), missing)
    }

    /// Lets go of the cord's end in the hand: into `target` when given and free to take it, else
    /// it falls out. True when it went in.
    pub fn drop_held(&mut self, seq: u64, target: Option<String>) -> bool {
        let Some(ci) = self.cord_index(seq) else { return false };
        let b = self.cords[ci].b.held;
        let (orig, other) = {
            let c = &self.cords[ci];
            if b { (c.b.orig.clone(), c.a.jack.clone()) } else { (c.a.orig.clone(), c.b.jack.clone()) }
        };
        let pair = |held: &str, other: &str| if b { (other.to_owned(), held.to_owned()) } else { (held.to_owned(), other.to_owned()) };
        // a jack pair already patched takes no second cord
        let target = target.filter(|t| {
            Some(t) == orig.as_ref()
                || other.as_ref().is_none_or(|o| {
                    let (x, y) = pair(t, o);
                    !self.patched(&x, &y)
                })
        });
        let (mut add, mut del) = (Vec::new(), Vec::new());
        if let (Some(o), Some(other)) = (&orig, &other)
            && target.as_ref() != Some(o)
        {
            let (x, y) = pair(o, other);
            del = self.links_between(&x, &y);
            self.suppress.push(((x, y), 2.0));
        }
        if let (Some(t), Some(other)) = (&target, &other)
            && Some(t) != orig.as_ref()
        {
            let (x, y) = pair(t, other);
            add = self.pairs(&x, &y);
        }
        self.link(&add, &del);
        let color = target.as_ref().filter(|_| !b).and_then(|t| self.jack(t)).map(|(d, _)| d.dev.color);
        self.slot_seq += 1;
        let slot = self.slot_seq;
        let c = &mut self.cords[ci];
        let e = if b { &mut c.b } else { &mut c.a };
        e.held = false;
        let went_in = target.is_some();
        match target {
            Some(t) => {
                if Some(&t) != e.orig.as_ref() {
                    e.slot = slot;
                }
                e.jack = Some(t);
                e.orig = None;
                if let Some(col) = color {
                    c.color = col;
                }
                if !add.is_empty() {
                    c.pending = 2.0;
                }
            }
            None => {
                e.orig = None;
                c.kill(b);
            }
        }
        self.record(add, del);
        self.slots();
        went_in
    }

    /// Pulls a cord out (double-click): its links go, the input end drops.
    pub fn pull_out(&mut self, ci: usize, b: bool) {
        let c = &self.cords[ci];
        if !c.live() {
            return;
        }
        let (x, y) = (c.a.jack.clone().unwrap(), c.b.jack.clone().unwrap());
        let del = self.links_between(&x, &y);
        self.link(&[], &del);
        self.suppress.push(((x, y), 2.0));
        self.cords[ci].kill(b);
        self.record(Vec::new(), del);
    }

    /// Undoes the last link change; true when there was one.
    pub fn undo(&mut self) -> bool {
        let Some((add, del)) = self.undo.pop() else { return false };
        self.link(&del, &add);
        self.redo.push((add, del));
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some((add, del)) = self.redo.pop() else { return false };
        self.link(&add, &del);
        self.undo.push((add, del));
        true
    }

    /// The device under a world point, topmost first.
    pub fn device_at(&self, x: f64, y: f64) -> Option<usize> {
        (0..self.devs.len()).rev().find(|&i| {
            let d = &self.devs[i];
            super::inside([d.x, d.y, d.geo.w, d.h()], x, y)
        })
    }

    /// The cord under a world point (within a few units), and its nearest point.
    pub fn cord_at(&self, x: f64, y: f64) -> Option<(usize, usize)> {
        if !self.cords_shown() {
            return None;
        }
        (0..self.cords.len()).rev().find_map(|i| {
            let c = &self.cords[i];
            if c.dying.is_some() {
                return None;
            }
            c.hit(x as f32, y as f32).filter(|(d, _)| *d < 7.0).map(|(_, k)| (i, k))
        })
    }

    /// What is under a world point: a plug or a jack (the jack, either way), a cord, a device.
    pub fn hover_at(&self, x: f64, y: f64) -> Hover {
        if let Some((ci, b)) = self.plug_at(x, y) {
            let c = &self.cords[ci];
            if let Some(k) = if b { &c.b.jack } else { &c.a.jack } {
                return Hover::Jack(k.clone());
            }
        }
        if let Some(k) = self.jack_at(x, y) {
            return Hover::Jack(k);
        }
        if self.cables < 2
            && let Some((ci, _)) = self.cord_at(x, y)
        {
            return Hover::Cord(self.cords[ci].seq);
        }
        match self.device_at(x, y) {
            Some(i) => Hover::Device(self.devs[i].dev.key.clone()),
            None => Hover::None,
        }
    }

    /// Any jack of a mult (taken or free) under a world point, on the topmost device there.
    fn jack_at(&self, x: f64, y: f64) -> Option<String> {
        let di = self.device_at(x, y)?;
        let d = &self.devs[di];
        d.defs.iter().enumerate().find_map(|(ji, j)| {
            let n = d.counts.get(ji).copied().unwrap_or(0);
            (0..face::slots(n)).find_map(|s| {
                let (sx, sy) = self.slot_pos(&j.key, s)?;
                (((sx as f64 - x).powi(2) + (sy as f64 - y).powi(2)).sqrt() < 16.0).then(|| j.key.clone())
            })
        })
    }

    /// Whether a cord belongs to what was hovered last.
    fn lights(&self, c: &Cord) -> bool {
        self.lights_for(c, &self.lit_for)
    }

    /// Whether a cord belongs to `h`: its own cord, or a cord of its jack or device.
    fn lights_for(&self, c: &Cord, h: &Hover) -> bool {
        // a plug in the hand still counts for the jack it came from
        let mut ends = [&c.a, &c.b].into_iter().filter_map(|e| e.jack.as_ref().or(e.orig.as_ref()));
        match h {
            Hover::None => false,
            Hover::Cord(seq) => c.seq == *seq,
            Hover::Jack(key) => ends.any(|k| k == key),
            Hover::Device(key) => ends.any(|k| self.jack(k).is_some_and(|(d, _)| d.dev.key == *key)),
        }
    }

    /// The tooltip for what is hovered: lines of text, the first one a title, or none.
    pub fn tooltip(&self, h: &Hover) -> Vec<String> {
        let ports = |key: &str| -> Option<(String, String, String)> {
            let (d, j) = self.jack(key)?;
            let names: Vec<&str> = j.ports.iter().filter_map(|id| d.dev.groups.iter().flat_map(|g| &g.ports).find(|p| p.id == *id)).map(|p| p.name.as_str()).collect();
            let group = if j.group < d.dev.groups.len() { face::name(&d.dev, j.group) } else { String::new() };
            Some((d.dev.name.clone(), group, names.join(" + ")))
        };
        match h {
            Hover::None => Vec::new(),
            Hover::Jack(key) => {
                let Some((dev, group, names)) = ports(key) else { return Vec::new() };
                let mut v = vec![dev, format!("{group} · {names}")];
                let out = self.jack(key).is_some_and(|(_, j)| j.dir == Dir::Out);
                for c in self.cords.iter().filter(|c| c.live()) {
                    let (a, b) = (c.a.jack.as_deref().unwrap_or(""), c.b.jack.as_deref().unwrap_or(""));
                    let other = if a == key { b } else if b == key { a } else { continue };
                    if let Some((od, _, on)) = ports(other) {
                        v.push(format!("{} {od}: {on}", if out { "to" } else { "from" }));
                    }
                }
                v
            }
            Hover::Cord(seq) => {
                let Some(c) = self.cords.iter().find(|c| c.seq == *seq) else { return Vec::new() };
                let (Some((ad, _, an)), Some((bd, _, bn))) = (c.a.jack.as_deref().and_then(&ports), c.b.jack.as_deref().and_then(&ports)) else { return Vec::new() };
                vec![format!("{ad} to {bd}"), format!("from {an}"), format!("to {bn}")]
            }
            Hover::Device(key) => {
                let Some(d) = self.devs.iter().find(|d| d.dev.key == *key) else { return Vec::new() };
                // (its full name only: what it is and its state are on its screen, 2026-12-02)
                vec![d.dev.name.clone()]
            }
        }
    }

    /// The PipeWire names of a jack's ports: "Firefox: output_FL + output_FR".
    fn jack_name(&self, key: &str) -> String {
        let Some((d, j)) = self.jack(key) else { return "?".into() };
        let names: Vec<&str> = j.ports.iter().filter_map(|id| d.dev.groups.iter().flat_map(|g| &g.ports).find(|p| p.id == *id)).map(|p| p.name.as_str()).collect();
        format!("{}: {}", d.dev.name, names.join(" + "))
    }

    /// What is under a world point, for the status bar.
    pub fn hint_at(&self, x: f64, y: f64, locked: bool) -> String {
        let cord = |c: &Cord| match (&c.a.jack, &c.b.jack) {
            (Some(a), Some(b)) => format!("{} → {}", self.jack_name(a), self.jack_name(b)),
            _ => String::new(),
        };
        if let Some((ci, _)) = self.plug_at(x, y) {
            return format!("{}  ·  drag: move or pull out, double-click: pull out", cord(&self.cords[ci]));
        }
        if let Some(k) = self.free_jack_at(x, y) {
            return format!("{}  ·  drag: pull out a cord", self.jack_name(&k));
        }
        // the rack's free unit (ADR 0033)
        if self.slot_key_at(x, y) {
            return "ADD DEVICE: a WAVEMAKER (a tone or noise), an AMBIENCE (wind, sea, rain…), a DENOISE (a mic without its noise) or an ON AIR (a mic for apps, push to talk), made here  ·  click: choose".to_owned();
        }
        // a WAVEMAKER's (ADR 0032)
        if let Some((node, _, hit)) = self.gen_at(x, y)
            && let Some(sh) = self.waves.get(&node)
        {
            let (lo, hi, _) = crate::wave::RANGES[sh.range()];
            return match hit {
                face::GenHit::Knob if !sh.pitched() => format!("FREQ {}: the noise has no pitch, it does nothing until WAVE is SINE, SQUARE or SAW", crate::wave::hz_text(sh.freq())),
                face::GenHit::Knob => format!(
                    "FREQ {}: from {} to {} (RANGE)  ·  drag up/down (Shift: fine), wheel  ·  double-click: the middle",
                    crate::wave::hz_text(sh.freq()),
                    crate::wave::hz_text(lo),
                    crate::wave::hz_text(hi)
                ),
                face::GenHit::Stop(k) => format!("click: {}", crate::wave::hz_text(crate::wave::stops(sh.range())[k].0)),
                face::GenHit::Range(k) => format!("RANGE {}: what FREQ goes across  ·  click or drag the lever, wheel", crate::wave::RANGES[k].2),
                face::GenHit::Wave(k) => format!(
                    "WAVE {}{}  ·  click or drag the lever, wheel",
                    crate::wave::WAVES[k],
                    if k >= 3 { ": noise, no pitch (FREQ does nothing)" } else { "" }
                ),
            };
        }
        // an ON AIR's (ADR 0036)
        if let Some(node) = self.hotkey_at(x, y) {
            let key = self.onair.get(&node).map_or(String::new(), |o| o.key.clone());
            return if key.is_empty() { "KEY: none yet  ·  click: choose the key that puts it on air (in the desktop's own dialog)".to_owned() } else { format!("KEY {key}: what puts it on air, wherever you are  ·  click: change it (in the desktop's own dialog)") };
        }
        if let Some((_, k)) = self.note_at(x, y) {
            return format!(
                "NOTICE {}: {}, in your own ears  ·  click or drag the lever, wheel (each tried as it is chosen)",
                crate::onair::SOUNDS[k],
                ["a radio's click on air and off", "a faint tick on air, a radio's rush of noise off it", "a beep at the end", "Apollo's tones, on air and off", "two soft notes"][k.min(4)]
            );
        }
        if let Some((node, _, hit)) = self.air_at(x, y)
            && let Some(o) = self.onair.get(&node)
        {
            return match hit {
                face::AirHit::Talk => "TALK: on air while held, as its key (in PTM: off air while held)".to_owned(),
                face::AirHit::Tail => format!("TAIL {}: how long it stays on air after the key is let go, so the last word isn't cut  ·  drag up/down (Shift: fine), wheel  ·  double-click: as it starts", o.gate.tail_text()),
                face::AirHit::Mode(k) => format!(
                    "{}: {}  ·  click or drag the lever, wheel",
                    crate::onair::MODES[k],
                    ["always on air", "on air while its key is held (push to talk)", "on air but while its key is held (push to mute)"][k.min(2)]
                ),
            };
        }
        // a MIMIC's
        if let Some((node, _, hit)) = self.mim_at(x, y)
            && let Some(sh) = self.mimics.get(&node)
        {
            return match hit {
                face::MimHit::Group(k) => format!("{}: {}  ·  click or drag the lever, wheel", crate::mimic::GROUPS[k], crate::mimic::PRESETS[k].join(", ")),
                face::MimHit::Preset(k) => format!("{}: the voice's character  ·  click or drag the lever, or click its name; wheel", crate::mimic::PRESETS[sh.group()][k]),
                face::MimHit::Knob(1) => {
                    let c = sh.character();
                    if c.says == crate::mimic::Says::Nothing {
                        format!("CHARACTER: {} has no use for it", sh.voice_name())
                    } else {
                        format!("{} {}: {}'s own, {} … {}  ·  drag up/down (Shift: fine), wheel  ·  double-click: as it starts", c.name, sh.knob_text(1), sh.voice_name(), c.ends.0, c.ends.1)
                    }
                }
                face::MimHit::Bypass => format!("BYPASS: the voice as it came in, nothing done to it, to hear the difference  ·  click: {}", if sh.bypass() { "its character again" } else { "bypass" }),
                face::MimHit::Knob(k) => {
                    let (lo, hi) = crate::mimic::KNOB_ENDS[k.min(2)];
                    let what = if k == 0 { "how much of the character" } else { "the voice as it came in against the character" };
                    format!("{} {}: {what}, {lo} … {hi}  ·  drag up/down (Shift: fine), wheel  ·  double-click: as it starts", crate::mimic::KNOBS[k.min(2)], sh.knob_text(k))
                }
            };
        }
        // an AMBIENCE's (ADR 0034)
        if let Some((node, _, hit)) = self.amb_at(x, y)
            && let Some(sh) = self.ambiences.get(&node)
        {
            return match hit {
                face::AmbHit::Scene(k) => format!("{}: what it plays  ·  click or drag the lever, wheel", crate::ambience::SCENES[k]),
                face::AmbHit::Knob(k) => {
                    let (lo, hi) = crate::ambience::KNOB_ENDS[k];
                    let what = ["how much of it", "how near it is: darker far, brighter near", "how far apart its left and right are"][k.min(2)];
                    format!(
                        "{} {}: {what}, {} … {}  ·  drag up/down (Shift: fine), wheel  ·  double-click: as it starts",
                        crate::ambience::KNOBS[k],
                        sh.knob_text(k),
                        lo,
                        hi
                    )
                }
            };
        }
        // a DENOISE's (ADR 0030)
        if let Some((node, _, hit)) = self.fx_at(x, y)
            && let Some(sh) = self.fx.get(&node)
        {
            return match hit {
                FxHit::Scope(_) => format!(
                    "THRESHOLD {:.0}%: how sure rnnoise must be that it hears a voice (the bright line) for the sound to pass  ·  drag up/down, wheel (Shift: fine)  ·  put it under the words and over the pauses",
                    sh.threshold() * 100.0
                ),
                FxHit::Learn => "LEARN: stay quiet 3 s, then speak 5 s, and the threshold is set between them  ·  click: start (again: stop)".to_owned(),
                FxHit::Bypass => format!("BYPASS: the sound as it came in, nothing done to it, to hear the difference  ·  click: {}", if sh.bypass() { "process it again" } else { "bypass" }),
                FxHit::Knob(0) => format!("HOLD {}: how long the sound stays on after a word, so its end isn't cut  ·  drag up/down, wheel  ·  double-click: 200 ms", sh.knob_text(0)),
                FxHit::Knob(1) => format!("RANGE {}: how far the sound is turned down between words (−∞: silence)  ·  drag up/down, wheel  ·  double-click: −∞", sh.knob_text(1)),
                FxHit::Knob(_) => format!("MIX {}: the cleaned sound against the raw one, DRY … WET  ·  drag up/down, wheel  ·  double-click: 100%", sh.knob_text(2)),
            };
        }
        // a frame's name: its block in ENGINE, by the node's number
        if let Some(node) = self.graph_key_at(x, y) {
            let name = self.graph.node_name(node).unwrap_or("?");
            return format!("#{node} · {name}  ·  click: open it in ENGINE");
        }
        if let Some((di, gi)) = self.knob_at(x, y)
            && let Some((v, _, mute)) = self.devs[di].mix(gi)
        {
            let g = &self.devs[di].dev.groups[gi];
            let input = g.mix.as_ref().is_some_and(|m| m.gain);
            return format!("{} · {} · {}  ·  drag up/down: {}, Shift: fine · wheel: 5% (Shift: 1%) · double-click: 100%", self.devs[di].dev.name, face::name(&self.devs[di].dev, gi), vol_text(v, mute, input), if input { "gain" } else { "volume" });
        }
        if let Some((di, gi)) = self.bal_at(x, y)
            && let Some((v, b, _)) = self.devs[di].mix(gi)
        {
            let d = &self.devs[di];
            let label = &face::name(&d.dev, gi);
            return if d.bal(gi) == BalKnob::Out {
                format!("{} · {label} · {}  ·  drag up/down: balance (up is right), Shift: fine · wheel · click: push it in", d.dev.name, bal_text(v, b))
            } else {
                format!("{} · {label} · {}  ·  click: pop the knob out to turn it", d.dev.name, bal_text(v, b))
            };
        }
        if let Some((di, gi)) = self.mute_at(x, y)
            && let Some((_, _, mute)) = self.devs[di].mix(gi)
        {
            return format!("{} · {}  ·  click: {}", self.devs[di].dev.name, face::name(&self.devs[di].dev, gi), if mute { "unmute" } else { "mute" });
        }
        if let Some(di) = self.port_key_at(x, y) {
            let now: Vec<String> = self.port_sections(di).iter().filter_map(|s| Some(format!("{}: {}", s.name, s.ports.iter().find(|p| Some(p.index) == s.current)?.description))).collect();
            return format!("{}  ·  click: choose its ports and latency offset", now.join(" · "));
        }
        if let Some(di) = self.profile_key_at(x, y) {
            let card = self.devs[di].dev.card.as_ref().map_or(String::new(), super::super::graph::Card::summary);
            return format!("{card}  ·  click: choose a profile");
        }
        if let Some((di, g)) = self.switch_at(x, y) {
            return if self.devs[di].split.get(g).copied().unwrap_or(false) { "Join L and R into one stereo jack".into() } else { "Split into separate L and R jacks".into() };
        }
        if self.cables < 2
            && let Some((ci, _)) = self.cord_at(x, y)
        {
            return format!("{}  ·  drag: swing, double-click: pull out", cord(&self.cords[ci]));
        }
        if let Some(i) = self.device_at(x, y) {
            let d = &self.devs[i].dev;
            return format!("{} · {}{}", d.name, d.model, if locked { "" } else { "  ·  drag: move" });
        }
        String::new()
    }

    /// Puts a device on top of the others.
    pub fn raise(&mut self, i: usize) -> usize {
        let d = self.devs.remove(i);
        self.devs.push(d);
        self.index_only();
        self.devs.len() - 1
    }

    /// Re-index jacks after reordering devices (keys stay, positions in the list change).
    fn index_only(&mut self) {
        self.jacks.clear();
        for (di, d) in self.devs.iter().enumerate() {
            for (ji, j) in d.defs.iter().enumerate() {
                self.jacks.insert(j.key.clone(), (di, ji));
            }
        }
    }
}

/// The name in a default's value: `{ "name": "bluez_output.02_00_00_00_00_01.1" }`.
fn json_name(v: &str) -> Option<String> {
    let rest = &v[v.find("\"name\"")? + 6..];
    let rest = &rest[rest.find('"')? + 1..];
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => out.push(chars.next()?),
            c => out.push(c),
        }
    }
    None
}

/// The hover highlight one frame on, towards `to`: up quickly, down a little slower, and still
/// once there (it used to step down from 1 and back up every frame, and the cords blinked).
fn ease_lit(lit: f32, to: f32, dt: f32) -> f32 {
    if lit < to { (lit + dt * 8.0).min(to) } else { (lit - dt * 5.0).max(to) }
}

/// What `Scene::prepare` spent on drawing in the frame itself, by part (for the frame log).
#[derive(Default)]
struct Times {
    /// faces' SVG built (and their geometry), to be rasterized on the painter's threads
    svg: Duration,
    /// knobs rasterized here
    knobs: Duration,
    /// LCDs rasterized here
    lcd: Duration,
    /// lit meters rasterized here
    meters: Duration,
}

/// A frame's name as words are written, for other programs (MIC → Mic, BUILT-IN MIC → Built-in Mic,
/// OUTPUT 2 → Output 2), short names of things kept as they are (HDMI, USB, AUX0, MIDI, LFE).
fn spoken(label: &str) -> String {
    const KEPT: [&str; 8] = ["HDMI", "USB", "MIDI", "LFE", "SPDIF", "S/PDIF", "DSP", "TV"];
    label
        .split(' ')
        .map(|w| {
            if KEPT.contains(&w) || (w.starts_with("AUX") && w[3..].chars().all(|c| c.is_ascii_digit())) || w.chars().all(|c| !c.is_alphabetic()) {
                return w.to_owned();
            }
            let low = w.to_lowercase();
            let mut c = low.chars();
            c.next().map_or_else(String::new, |f| f.to_uppercase().collect::<String>() + c.as_str())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// An ON AIR (ADR 0036): its number (its key's id is tied to it), its gate, and what the desktop
/// calls its key (empty: none chosen).
#[derive(Clone, Debug)]
pub struct OnAir {
    pub n: u32,
    pub gate: crate::onair::Gate,
    pub key: String,
    /// its NOTICE's sound (`onair::SOUNDS`' index)
    pub sound: usize,
}

/// What `Scene::prepare` hands each device's drawing: the same for all of them.
struct DevCtx<'a> {
    opt: &'a usvg::Options<'static>,
    fx: &'a HashMap<u32, Arc<crate::denoise::Shared>>,
    waves: &'a HashMap<u32, Arc<crate::wave::Shared>>,
    ambiences: &'a HashMap<u32, Arc<crate::ambience::Shared>>,
    mimics: &'a HashMap<u32, Arc<crate::mimic::Shared>>,
    onair: &'a HashMap<u32, OnAir>,
    learning: &'a HashMap<u32, usize>,
    rack_w: Option<f64>,
    accents: bool,
    /// which side of the devices shows (ADR 0041)
    side: face::Side,
    scale: f64,
    ms: u128,
}

/// A device's pictures, brought up to date (see `Scene::prepare`): its face and shadow asked of
/// the painter (the old ones show meanwhile), its knobs, LCD and meters drawn here (they are
/// small). `n`: how many cords it has.
fn prepare_dev(d: &mut DevView, n: usize, c: &DevCtx, inbox: &mut painter::Inbox, t: &mut Times) {
    let sig = d.sig(c.rack_w, c.accents, c.side);
    let want = painter::sig(sig, c.scale);
    if (d.face.is_none() || want != painter::sig(d.face_sig, d.face_scale)) && d.face_want.map(|w| w.0) != Some(want) {
        // its geometry (where its jacks and knobs are) changes at once; its picture follows
        let t0 = Instant::now();
        let (svg, geo, skin) = face::face(&d.dev, &d.defs, &d.counts, c.rack_w, c.accents, c.side);
        t.svg += t0.elapsed();
        // (by the face shown: its geometry may have changed already, as the rack's width does). Only
        // a new height moves its frames (they go on to another unit): a face only wider or
        // narrower (the rack's width following the window's) has them where they were, from its
        // left edge, so the old picture shows, at its own size, until the new one comes
        let reshaped = d.face.as_ref().is_some_and(|f| f.h != geo.h + 2.0 * FACE_PAD);
        d.geo = geo;
        // back to the other screen: its face as it was shows (scaled) until this one comes
        if d.face_sig != sig
            && let Some((ss, sc, sl)) = d.spare.take_if(|(ss, ..)| *ss == sig)
        {
            if let Some(old) = d.face.replace(sl) {
                d.spare = Some((d.face_sig, d.face_scale, old));
            }
            (d.face_sig, d.face_scale) = (ss, sc);
        }
        let (w, h) = (d.geo.w + 2.0 * FACE_PAD, d.geo.h + 2.0 * FACE_PAD);
        if reshaped && d.face_sig != sig {
            // a new shape and none kept for it: waited for (as a new device is, side by side on
            // the painter's threads), an old face of another shape would show its jacks and knobs
            // elsewhere
            if let Some(old) = d.face.take() {
                d.spare = Some((d.face_sig, d.face_scale, old));
            }
            d.face_want = Some((want, sig, c.scale, w, h));
            inbox.ask_skinned(painter::key("face", &d.dev.key), want, svg, c.scale, Some(skin));
        } else if want != painter::sig(d.face_sig, d.face_scale) {
            d.face_want = Some((want, sig, c.scale, w, h));
            inbox.ask_skinned(painter::key("face", &d.dev.key), want, svg, c.scale, Some(skin));
        }
        d.gmeters.clear();
    }
    // each group's knobs and MUTE LED, drawn again when they move
    let mut pics = Vec::new();
    for (gi, m) in &d.geo.mix {
        let Some((vol, bal, mute)) = d.mix(*gi) else { continue };
        // (its shape too: a stream gone from stereo to mono has a narrower section, without BAL)
        // its SPLIT, in the row with MUTE, and which of the two is held down
        let split_on = d.split.get(*gi).copied().unwrap_or(false);
        let held = d.pressed.filter(|(g, _)| g == gi).map(|(_, k)| k);
        let tip = d.inks(*gi, c.accents).pointer;
        let sig = painter::sig((vol.to_bits(), bal.to_bits(), mute, d.bal(*gi), m.x.to_bits(), m.y.to_bits(), m.w.to_bits(), m.bal.is_some(), m.split.is_some(), split_on, held), c.scale);
        match (d.mix_pics.iter().position(|(g, s, _)| g == gi && *s == sig), d.mix_pics.iter().position(|(g, _, _)| g == gi)) {
            (Some(i), _) => pics.push(d.mix_pics.swap_remove(i)),
            // the knobs as they were show until they are drawn as they are now, where they are now
            // (not when the section changed its width: the old one would stand out of its frame)
            (None, Some(i)) if d.mix_pics[i].2.w == m.w => {
                let mut p = d.mix_pics.swap_remove(i);
                (p.2.x, p.2.y) = (m.x, m.y + MIX_Y);
                pics.push(p);
                if d.mix_want.get(gi).map(|w| w.0) != Some(sig) {
                    d.mix_want.insert(*gi, (sig, m.x, m.y + MIX_Y, m.w));
                    inbox.ask(painter::key("mix", (&d.dev.key, gi)), sig, face::mix_pic(m, vol, bal, mute, d.bal(*gi), split_on, held, tip), c.scale);
                }
            }
            (None, other) => {
                if let Some(i) = other {
                    d.mix_pics.swap_remove(i);
                }
                let t0 = Instant::now();
                let pm = rasterize(c.opt, &face::mix_pic(m, vol, bal, mute, d.bal(*gi), split_on, held, tip), c.scale);
                t.knobs += t0.elapsed();
                pics.push((*gi, sig, Layer { id: next_id(), pm, x: m.x, y: m.y + MIX_Y, w: m.w, h: MIX_H }));
            }
        }
    }
    d.mix_pics = pics;
    // the device's ON AIR, by its input: its node, and it
    let air = d.dev.groups.iter().find(|g| g.onair).and_then(|g| c.onair.get(&g.node).map(|o| (g.node, o)));
    // each band SPLIT's key, drawn again (small: here, at once) as it is lit or held
    let mut keys = Vec::new();
    for &(gi, r) in d.geo.switches.iter().filter(|(gi, _)| face::band_split(&d.dev, *gi, c.side)) {
        let on = face::sections(&d.dev, gi).iter().find(|s| d.dev.groups[**s].stereo).and_then(|s| d.split.get(*s)).copied().unwrap_or(false);
        let held = d.pressed == Some((gi, face::RowKey::Split));
        let sig = painter::sig((on, held, r.map(f64::to_bits)), c.scale);
        keys.push(keep_or_draw(&mut d.key_pics, gi, sig, || {
            let pm = rasterize(c.opt, &face::band_key_pic(r, on, held), c.scale);
            Layer { id: next_id(), pm, x: r[0], y: r[1], w: r[2], h: r[3] }
        }));
    }
    d.key_pics = keys;
    // a DENOISE's keys and lamps, its knobs, and its scope (ADR 0030)
    let (mut fx_pics, mut scopes, mut lamps) = (Vec::new(), Vec::new(), HashMap::new());
    for &(gi, f) in &d.geo.fx {
        let Some(sh) = d.dev.groups.get(gi).and_then(|g| c.fx.get(&g.node)) else { continue };
        let learn = c.learning.get(&d.dev.groups[gi].node).map(|from| sh.head().saturating_sub(*from));
        let (head, threshold) = (sh.head(), sh.threshold());
        // the scope's points, read once, and only when its lamp or its trace is found again
        let mut pts = None;
        // (its lamp kept while the scope and the threshold stay; none while it learns)
        let lit = match d.fx_lamps.get(&gi) {
            _ if learn.is_some() => None,
            Some(&(h, t, lit)) if h == head && t == threshold.to_bits() => lit,
            _ => fx_lamp(pts.get_or_insert_with(|| sh.scope()), threshold),
        };
        if learn.is_none() {
            lamps.insert(gi, (head, threshold.to_bits(), lit));
        }
        let held = d.pressed.filter(|(g, _)| *g == gi).map(|(_, k)| k);
        let inks = d.inks(gi, c.accents);
        let bypass = sh.bypass();
        let at = [0, 1, 2].map(|k| sh.knob(k) as f64);
        // (the keys' picture is part 0, the knobs' part 1: `gi * 2 + part`)
        let thr = learn.is_none().then_some(threshold);
        let sig = painter::sig((bypass, learn.is_some(), held, lit, thr.map(f32::to_bits), f.x.to_bits(), f.y.to_bits()), c.scale);
        fx_pics.push(keep_or_draw(&mut d.fx_pics, gi * 2, sig, || {
            let t0 = Instant::now();
            let pm = rasterize(c.opt, &face::fx_keys_pic(&f, bypass, learn.is_some(), held, lit, thr), c.scale);
            t.knobs += t0.elapsed();
            Layer { id: next_id(), pm, x: f.x, y: f.y + MIX_Y, w: face::fx_w(), h: MIX_H }
        }));
        // (what they are at follows from where they are: written only when drawn)
        let sig = painter::sig((at.map(f64::to_bits), f.kx.to_bits(), f.ky.to_bits()), c.scale);
        fx_pics.push(keep_or_draw(&mut d.fx_pics, gi * 2 + 1, sig, || {
            let t0 = Instant::now();
            let text = [0, 1, 2].map(|k| sh.knob_text(k));
            let pm = rasterize(c.opt, &face::fx_knobs_pic(&f, at, &text, inks), c.scale);
            t.knobs += t0.elapsed();
            Layer { id: next_id(), pm, x: f.kx, y: f.ky + MIX_Y, w: face::FX_KNOBS_W, h: MIX_H }
        }));
        let sig = painter::sig((head, threshold.to_bits(), learn, f.x.to_bits(), f.y.to_bits()), c.scale);
        scopes.push(keep_or_draw(&mut d.scopes, gi, sig, || {
            let t0 = Instant::now();
            let l = scope_layer(&f, pts.get_or_insert_with(|| sh.scope()), threshold, learn, c.scale);
            t.meters += t0.elapsed();
            l
        }));
    }
    d.fx_pics = fx_pics;
    d.scopes = scopes;
    d.fx_lamps = lamps;
    // a WAVEMAKER's knob, values and switches (ADR 0032)
    let mut gen_pics = Vec::new();
    for &(gi, g) in &d.geo.gens {
        let Some(sh) = d.dev.groups.get(gi).and_then(|gr| c.waves.get(&gr.node)) else { continue };
        let (at, hz, range, wave) = (sh.knob() as f64, sh.freq(), sh.range(), sh.wave());
        let inks = d.inks(gi, c.accents);
        let sig = painter::sig((at.to_bits(), hz.to_bits(), range, wave, g.x.to_bits(), g.y.to_bits()), c.scale);
        gen_pics.push(keep_or_draw(&mut d.gen_pics, gi, sig, || {
            let t0 = Instant::now();
            let pm = rasterize(c.opt, &face::gen_pic(&g, at, hz, range, wave, inks), c.scale);
            t.knobs += t0.elapsed();
            Layer { id: next_id(), pm, x: g.x, y: g.y + MIX_Y, w: face::GEN_W, h: MIX_H }
        }));
    }
    d.gen_pics = gen_pics;
    // an AMBIENCE's switch and knobs (ADR 0034)
    let mut amb_pics = Vec::new();
    for &(gi, a) in &d.geo.ambs {
        let Some(sh) = d.dev.groups.get(gi).and_then(|gr| c.ambiences.get(&gr.node)) else { continue };
        let (scene, at) = (sh.scene(), [0, 1, 2].map(|k| sh.knob(k) as f64));
        let inks = d.inks(gi, c.accents);
        let sig = painter::sig((scene, at.map(f64::to_bits), a.x.to_bits(), a.y.to_bits()), c.scale);
        amb_pics.push(keep_or_draw(&mut d.amb_pics, gi, sig, || {
            let t0 = Instant::now();
            let text = [0, 1, 2].map(|k| sh.knob_text(k));
            let pm = rasterize(c.opt, &face::amb_pic(&a, scene, at, &text, inks), c.scale);
            t.knobs += t0.elapsed();
            Layer { id: next_id(), pm, x: a.x, y: a.y + MIX_Y, w: face::AMB_W, h: MIX_H }
        }));
    }
    d.amb_pics = amb_pics;
    // a MIMIC's GROUP, PRESET and window, its knobs, and BYPASS (`gi * 3 + part`)
    let mut mim_pics = Vec::new();
    for &(gi, m) in &d.geo.mims {
        let Some(sh) = d.dev.groups.get(gi).and_then(|gr| c.mimics.get(&gr.node)) else { continue };
        let (group, preset, at) = (sh.group(), sh.preset(), [0, 1, 2].map(|k| sh.knob(k) as f64));
        // (its frame's inks as the face's, `face::face`: dark on its light panel)
        let inks = d.inks(gi, c.accents);
        let sig = painter::sig((group, preset, m.x.to_bits(), m.y.to_bits()), c.scale);
        mim_pics.push(keep_or_draw(&mut d.mim_pics, gi * 3, sig, || {
            let t0 = Instant::now();
            let pm = rasterize(c.opt, &face::mim_pic(&m, group, preset, inks, face::screen_of(d.dev.finish)), c.scale);
            t.knobs += t0.elapsed();
            Layer { id: next_id(), pm, x: m.x, y: m.y + MIX_Y, w: face::MIM_W, h: MIX_H }
        }));
        // (CHARACTER's ends and its name on the band follow the character)
        let sig = painter::sig((sh.voice(), at.map(f64::to_bits), m.kx.to_bits(), m.ky.to_bits(), inks.band), c.scale);
        mim_pics.push(keep_or_draw(&mut d.mim_pics, gi * 3 + 1, sig, || {
            let t0 = Instant::now();
            let text = [0, 1, 2].map(|k| sh.knob_label(k));
            let pm = rasterize(c.opt, &face::mim_knobs_pic(&m, at, &text, sh.heading(), sh.character().ends, inks), c.scale);
            t.knobs += t0.elapsed();
            Layer { id: next_id(), pm, x: m.kx, y: m.ky + MIX_Y, w: face::MIM_KNOBS_W, h: MIX_H }
        }));
        // (BYPASS: small, drawn here at once as it is lit or held)
        let r = m.bypass;
        if r[2] > 0.0 {
            let (on, held) = (sh.bypass(), d.pressed == Some((gi, face::RowKey::Bypass)));
            let sig = painter::sig((on, held, r.map(f64::to_bits)), c.scale);
            mim_pics.push(keep_or_draw(&mut d.mim_pics, gi * 3 + 2, sig, || {
                let pm = rasterize(c.opt, &face::mim_bypass_pic(r, on, held), c.scale);
                Layer { id: next_id(), pm, x: r[0], y: r[1], w: r[2], h: r[3] }
            }));
        }
    }
    d.mim_pics = mim_pics;
    // an ON AIR's sign, TALK, TAIL and MODE, and its key (ADR 0036)
    let mut air_pics = Vec::new();
    for &(gi, a) in &d.geo.airs {
        let Some(gr) = d.dev.groups.get(gi) else { continue };
        let Some(o) = c.onair.get(&gr.node) else { continue };
        let heard = heard(&d.dev, gr.node, o);
        let lit = o.gate.held();
        let held = d.pressed.is_some_and(|(g, k)| g == gi && k == face::RowKey::Talk);
        let tail = o.gate.tail as f64;
        let inks = d.inks(gi, c.accents);
        let sig = painter::sig((heard, lit, held, tail.to_bits(), o.gate.mode, a.x.to_bits(), a.y.to_bits()), c.scale);
        air_pics.push(keep_or_draw(&mut d.air_pics, gi, sig, || {
            let t0 = Instant::now();
            let tail_text = o.gate.tail_text();
            let shows = face::AirShows { heard, talk_lit: lit, held, tail, tail_text: &tail_text, mode: o.gate.mode };
            let pm = rasterize(c.opt, &face::air_pic(&a, &shows, inks), c.scale);
            t.knobs += t0.elapsed();
            Layer { id: next_id(), pm, x: a.x, y: a.y + MIX_Y, w: face::AIR_W, h: MIX_H }
        }));
    }
    d.air_pics = air_pics;
    let held = d.dark_held == Some(face::DarkKey::Hotkey);
    d.hotkey_pic = match (d.geo.hotkey, air) {
        (Some(r), Some((_, o))) => {
            let sig = painter::sig((&o.key, held, r.map(f64::to_bits)), c.scale);
            match d.hotkey_pic.take() {
                Some((s, l)) if s == sig => Some((s, l)),
                _ => {
                    let pm = rasterize(c.opt, &face::hotkey_pic(r, &o.key, held), c.scale);
                    Some((sig, Layer { id: next_id(), pm, x: r[0], y: r[1], w: r[2], h: r[3] }))
                }
            }
        }
        _ => None,
    };
    // a dark key under the screen held down, over the face's (an ON AIR's key: its own, above)
    d.dark_pic = match d.dark_held.filter(|k| *k != face::DarkKey::Hotkey).and_then(|k| d.geo.dark_key(k).map(|r| (k, r))) {
        Some((k, r)) => {
            let sig = painter::sig((k as u8, r.map(f64::to_bits)), c.scale);
            match d.dark_pic.take() {
                Some((s, l)) if s == sig => Some((s, l)),
                _ => {
                    let pm = rasterize(c.opt, &face::dark_key_pic(r, k, k.label()), c.scale);
                    Some((sig, Layer { id: next_id(), pm, x: r[0], y: r[1], w: r[2], h: r[3] }))
                }
            }
        }
        None => None,
    };
    // its NOTICE's switch: the ON AIR is the device's, by its input
    let mut note_pics = Vec::new();
    if let Some((_, o)) = air {
        for &(gi, a) in &d.geo.notes {
            let inks = d.inks(gi, c.accents);
            let sig = painter::sig((o.sound, a.x.to_bits(), a.y.to_bits()), c.scale);
            note_pics.push(keep_or_draw(&mut d.note_pics, gi, sig, || {
                let pm = rasterize(c.opt, &face::note_pic(&a, o.sound, inks), c.scale);
                Layer { id: next_id(), pm, x: a.x, y: a.y + MIX_Y, w: face::NOTE_W, h: MIX_H }
            }));
        }
    }
    d.note_pics = note_pics;
    let wsig = d.geo.w.to_bits() ^ d.geo.h.to_bits().rotate_left(17) ^ c.rack_w.is_some() as u64;
    if d.shade.as_ref().is_none_or(|(s, _)| *s != wsig) && d.shade_want.map(|w| w.0) != Some(wsig) {
        // a blur: drawn at a small fixed scale and stretched, so zooming never redraws it
        d.shade_want = Some((wsig, d.geo.w + 2.0 * SHADOW, d.geo.h + 2.0 * SHADOW));
        inbox.ask(painter::key("shade", &d.dev.key), wsig, face::shadow(d.geo.w, d.geo.h, c.rack_w.is_some()), SHADE_SCALE);
    }
    // (the rear has no screen: under its name, the screen's first line small, ADR 0041)
    let rear = c.side == face::Side::Rear;
    // a note of two lines (which frame, then its value) takes the second line too
    let note = d.mix_note.as_ref().filter(|(until, _)| Instant::now() < *until).map(|(_, s)| s.clone());
    let (above, note) = match note.as_ref().and_then(|n| n.split_once('\n')) {
        Some((a, n)) => (Some(a.to_owned()), Some(n.to_owned())),
        None => (None, note),
    };
    let links = if d.dev.groups.is_empty() && d.dev.card.is_some() {
        "NO INPUTS OR OUTPUTS".to_owned()
    } else {
        match n {
            0 => "NO LINKS".to_owned(),
            1 => "1 LINK".to_owned(),
            n => format!("{n} LINKS"),
        }
    };
    // what it takes of PipeWire
    let usage = match (d.dev.nodes, d.dev.ports) {
        (0, _) => "NO NODES".to_owned(),
        (n, p) => format!("{n} NODE{}  {p} PORT{}", if n == 1 { "" } else { "S" }, if p == 1 { "" } else { "S" }),
    };
    // a card's profile (and codec), scrolling when long; else what it carries: a stereo pair, one
    // channel, or as many channels as its widest frame has when they don't say they're L and R
    // (a JACK app's out1, out2)
    // (a surround node's: all its channels, not its parts', ADR 0025)
    let channels = d.dev.groups.iter().map(|g| g.ports.iter().filter(|p| p.media == Media::Audio).count().max(g.mix.as_ref().map_or(0, |m| m.all.len()))).max().unwrap_or(0);
    // a DENOISE's state, when it has one to say: LEARN (what to do, how long yet), or off at
    // another rate than 48 kHz (ADR 0030)
    let fx = d.geo.fx.first().and_then(|(gi, _)| d.dev.groups.get(*gi)).and_then(|g| c.fx.get(&g.node).and_then(|sh| fx_lines(sh, c.learning.get(&g.node).map(|from| sh.head().saturating_sub(*from)))));
    let (above, note) = match (above, note, &fx) {
        (None, None, Some((a, b))) => (Some(a.clone()), b.clone()),
        (a, n, _) => (a, n),
    };
    let links = note.unwrap_or(links);
    let carries = if let Some(a) = above {
        a
    } else if d.dev.groups.iter().any(|g| g.denoise) {
        // (rnnoise: one channel, 48 kHz)
        "MONO · 48 kHz".to_owned()
    } else if let Some(sh) = d.dev.groups.iter().find(|g| g.wave).and_then(|g| c.waves.get(&g.node)) {
        // (a WAVEMAKER: one channel, and its wave)
        format!("STEREO · {}", crate::wave::WAVES[sh.wave()])
    } else if let Some((_, o)) = air {
        // (an ON AIR: two channels, and its mode)
        format!("STEREO · {}", crate::onair::MODES[o.gate.mode.min(2)])
    } else if let Some(sh) = d.dev.groups.iter().find(|g| g.ambience).and_then(|g| c.ambiences.get(&g.node)) {
        // (an AMBIENCE: two channels, and its scene)
        format!("STEREO · {}", crate::ambience::SCENES[sh.scene()])
    } else if let Some(sh) = d.dev.groups.iter().find(|g| g.mimic).and_then(|g| c.mimics.get(&g.node)) {
        // (a MIMIC: two channels, its group and its character; scrolling where it is long:
        // CREATURE · CHIPMUNK; bypassed, that, as DENOISE's)
        if sh.bypass() {
            "BYPASS · AS IT CAME IN".to_owned()
        } else {
            face::marquee(&format!("STEREO · {} · {}", crate::mimic::GROUPS[sh.group()], sh.voice_name()), c.ms)
        }
    } else {
        match &d.dev.card {
            Some(card) => face::marquee(&card.summary(), c.ms),
            None if d.dev.groups.iter().any(|g| g.ports.iter().any(|p| p.media == Media::Midi)) => "MIDI".to_owned(),
            None if channels > 2 => format!("{channels} CH"),
            None if d.dev.groups.iter().any(|g| g.stereo) => "STEREO".to_owned(),
            None if channels > 1 => format!("{channels} CH"),
            None => "MONO".to_owned(),
        }
    };
    // what it is, and its state against the right edge (the name is on the plate)
    // (an ON AIR's: whether it is heard, ADR 0036)
    let state = match air {
        Some((node, o)) if heard(&d.dev, node, o) => "ON AIR".to_owned(),
        Some(_) => "MUTED".to_owned(),
        None => d.dev.state.to_uppercase(),
    };
    let kind = format!("{:<w$}{state}", d.dev.kind, w = face::LCD_CH.saturating_sub(state.chars().count()).max(d.dev.kind.chars().count() + 1));
    // in this order: what it is, what it carries (a card's profile), what it takes of PipeWire
    // and its cords on one line (two spaces between, one where the line is full; a volume note
    // instead while it changes)
    let noted = d.mix_note.as_ref().is_some_and(|(until, _)| Instant::now() < *until) || fx.as_ref().is_some_and(|(_, b)| b.is_some());
    let third = if noted {
        links
    } else {
        let wide = format!("{usage}  {links}");
        let narrow = format!("{usage} {links}");
        // (a card with no nodes: NO INPUTS OR OUTPUTS says it, NO NODES before it ran off the
        // screen)
        if wide.chars().count() <= face::LCD_CH {
            wide
        } else if narrow.chars().count() <= face::LCD_CH {
            narrow
        } else {
            links
        }
    };
    let text = if rear { format!("{} · {state}", d.dev.kind) } else { format!("{kind}\n{carries}\n{third}") };
    let x = d.geo.left + LCD_X;
    let lsig = painter::sig((&text, x.to_bits()), c.scale);
    // the screen as it was shows where it is now until it is drawn again
    if let Some((_, l)) = &mut d.lcd {
        l.x = x;
    }
    if d.lcd.as_ref().is_none_or(|(s, _)| *s != lsig) && d.lcd_want.map(|w| w.0) != Some(lsig) {
        let l: Vec<&str> = text.split('\n').collect();
        let svg = if rear { face::rear_line(l[0]) } else { face::lcd([l[0], l[1], l[2]], face::lcd_ink(d.dev.finish)) };
        if d.lcd.is_none() {
            let t0 = Instant::now();
            let pm = rasterize(c.opt, &svg, c.scale);
            t.lcd += t0.elapsed();
            d.lcd = Some((lsig, Layer { id: next_id(), pm, x, y: LCD_Y, w: LCD_W, h: LCD_H }));
        } else {
            // the old one shows until this one is drawn
            d.lcd_want = Some((lsig, x));
            inbox.ask(painter::key("lcd", &d.dev.key), lsig, svg, c.scale);
        }
    }
    // a group's own meter
    let mut meters = Vec::new();
    for &(gi, x, oy, cols) in &d.geo.meters {
        let Some(lv) = d.glevel.get(&gi) else { continue };
        let gi = &gi;
        let lit = (lv[0].round() as u8, if cols > 1 { lv[1].round() as u8 } else { 0 });
        if lit == (0, 0) {
            continue;
        }
        match d.gmeters.iter().position(|(g, l, _)| g == gi && *l == lit) {
            Some(i) => meters.push(d.gmeters.swap_remove(i)),
            None => {
                let t0 = Instant::now();
                meters.push((*gi, lit, meter_layer(lit, Leds::strip(x, oy, cols, c.accents), c.scale)));
                t.meters += t0.elapsed();
            }
        }
    }
    d.gmeters = meters;
}

/// A picture kept from the last frame (in `old`, by its `key`) while it shows the same (`sig`),
/// else drawn again.
fn keep_or_draw(old: &mut Vec<(usize, u64, Layer)>, key: usize, sig: u64, draw: impl FnOnce() -> Layer) -> (usize, u64, Layer) {
    match old.iter().position(|(k, s, _)| *k == key && *s == sig) {
        Some(i) => old.swap_remove(i),
        None => (key, sig, draw()),
    }
}

/// Whether an ON AIR (by its input's `node`) is heard: its gate open, and the node not muted.
fn heard(dev: &Device, node: u32, o: &OnAir) -> bool {
    o.gate.open && !dev.groups.iter().any(|g| g.node == node && g.mix.as_ref().is_some_and(|m| m.mute))
}

/// A DENOISE's part (`Scene::fx_at`): the scope (the threshold at the pointer's height), LEARN,
/// BYPASS, a knob (`denoise::KNOBS`: 0 HOLD, 1 RANGE, 2 MIX).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FxHit {
    Scope(f32),
    Learn,
    Bypass,
    Knob(usize),
}

/// Which lamp a DENOISE lights (`face::FX_LAMPS`) from its scope's points: none before it has
/// heard a voice (nor while it learns: `prepare_dev`).
fn fx_lamp(scope: &[Option<crate::denoise::Point>], threshold: f32) -> Option<usize> {
    use crate::denoise::Verdict;
    let pts: Vec<crate::denoise::Point> = scope.iter().flatten().copied().collect();
    crate::denoise::verdict(&pts, threshold).map(|v| match v {
        Verdict::CutsWords => 0,
        Verdict::Ok => 1,
        Verdict::NoiseLeaks => 2,
    })
}

/// A DENOISE's state on its screen, when it has one to say (else what it carries, MONO · 48 kHz):
/// what LEARN wants (`learn`: points since it started) on the second line and how long yet on the
/// third; at another rate than 48 kHz, that it is off and why (its third line as ever).
fn fx_lines(sh: &crate::denoise::Shared, learn: Option<usize>) -> Option<(String, Option<String>)> {
    use crate::denoise::{LEARN_QUIET, LEARN_SPEECH};
    let rate = sh.rate();
    if rate != 0 && rate != crate::denoise::RATE {
        return Some((format!("OFF: NEEDS 48 kHz, NOT {}", rate / 1000), None));
    }
    if sh.bypass() {
        return Some(("BYPASS · AS IT CAME IN".to_owned(), None));
    }
    // (a point is 40 ms: 25 a second)
    let n = learn?;
    Some(if n < LEARN_QUIET {
        ("LEARN · STAY QUIET".to_owned(), Some(format!("{} s LEFT", (LEARN_QUIET - n).div_ceil(25))))
    } else {
        ("LEARN · NOW SPEAK".to_owned(), Some(format!("{} s LEFT", (LEARN_QUIET + LEARN_SPEECH).saturating_sub(n).div_ceil(25))))
    })
}

/// A DENOISE's scope as it runs (the glass, grid and strip slot are on the face): the input's
/// level dim, what the output shut shaded, rnnoise's voice certainty bright, THRESHOLD a dashed
/// line with its handle at the right; under it OUT's strip, lit where it was open. While it
/// learns (`learn`: points since it started) what it took as quiet and as speech tinted.
fn scope_layer(f: &face::FxGeo, pts: &[Option<crate::denoise::Point>], thr: f32, learn: Option<usize>, scale: f64) -> Layer {
    let [sx, sy, sw, sh] = f.scope;
    let (x0, y0) = (sx, sy + f.y);
    let (w, h) = (sw + 8.0, f.strip[1] + f.strip[3] - sy);
    let s = scale as f32;
    let mut pm = Pixmap::new((w as f32 * s).ceil() as u32, (h as f32 * s).ceil() as u32);
    if let Some(pm) = &mut pm {
        let ts = Transform::from_row(s, 0.0, 0.0, s, -(x0 as f32) * s, -(y0 as f32) * s);
        let (sx, sy, sw, sh) = (sx as f32, (sy + f.y) as f32, sw as f32, sh as f32);
        let n = pts.len().max(1) as f32;
        let dx = sw / n;
        let paint = |rgb: [u8; 3], a: u8| {
            let mut p = Paint { anti_alias: true, ..Default::default() };
            p.set_color_rgba8(rgb[0], rgb[1], rgb[2], a);
            p
        };
        let fill = |pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, p: &Paint| {
            if let Some(r) = Rect::from_xywh(x, y, w.max(0.01), h.max(0.01)) {
                pm.fill_rect(r, p, ts, None);
            }
        };
        let mid = sy + sh / 2.0;
        // (cyan, DENOISE's look: docs/design/denoise, skin-3.png; green first)
        let dim = paint([0x2b, 0x5a, 0x66], 255);
        for (i, p) in pts.iter().enumerate() {
            if let Some(p) = p {
                let half = p.level * sh * 0.46;
                fill(pm, sx + i as f32 * dx + dx * 0.1, mid - half, dx * 0.8, 2.0 * half, &dim);
            }
        }
        // runs of the same: what the output shut (shaded), and when it was open (the strip)
        let runs = |want: bool| {
            let mut out = Vec::new();
            let mut i = 0;
            while i < pts.len() {
                if pts[i].is_some_and(|p| p.open == want) {
                    let j = (i..pts.len()).find(|j| !pts[*j].is_some_and(|p| p.open == want)).unwrap_or(pts.len());
                    out.push((i, j));
                    i = j;
                } else {
                    i += 1;
                }
            }
            out
        };
        let strip_y = (f.strip[1] + f.y) as f32;
        let cyan = paint([0x6c, 0xc8, 0xdc], 255);
        for (a, b) in runs(true) {
            fill(pm, sx + a as f32 * dx, strip_y + 0.6, (b - a) as f32 * dx, f.strip[3] as f32 - 1.2, &cyan);
        }
        let amber = paint([0xff, 0xb0, 0x2e], 255);
        match learn {
            None => {
                let shade = paint([0, 0, 0], 128);
                for (a, b) in runs(false) {
                    fill(pm, sx + a as f32 * dx, sy, (b - a) as f32 * dx, sh, &shade);
                }
            }
            Some(since) => {
                // now is at the right edge: what it took moves left as time goes
                let tint = paint([0xff, 0xb0, 0x2e], 30);
                let start = n - since as f32;
                let quiet_end = start + crate::denoise::LEARN_QUIET as f32;
                for (a, b) in [(start, quiet_end.min(n)), (quiet_end, n)] {
                    let (a, b) = (a.max(0.0), b.max(0.0));
                    if b > a {
                        fill(pm, sx + a * dx, sy, (b - a) * dx, sh, &tint);
                        fill(pm, sx + a * dx, sy + 1.5, (b - a) * dx, 0.9, &amber);
                        fill(pm, sx + a * dx, sy, 0.7, sh, &amber);
                    }
                }
            }
        }
        // the voice certainty
        let vy = |v: f32| sy + sh - 2.0 - v * (sh - 4.0);
        let mut pb = PathBuilder::new();
        let mut on = false;
        for (i, p) in pts.iter().enumerate() {
            let x = sx + (i as f32 + 0.5) * dx;
            match p {
                Some(p) if on => pb.line_to(x, vy(p.vad)),
                Some(p) => {
                    pb.move_to(x, vy(p.vad));
                    on = true;
                }
                None => on = false,
            }
        }
        if let Some(path) = pb.finish() {
            let stroke = resvg::tiny_skia::Stroke { width: 1.1, line_join: resvg::tiny_skia::LineJoin::Round, ..Default::default() };
            pm.stroke_path(&path, &paint([0xa8, 0xec, 0xf7], 255), &stroke, ts, None);
        }
        if learn.is_none() {
            // THRESHOLD: dashed across, its handle at the right edge
            let ty = vy(thr);
            let mut x = sx;
            while x < sx + sw {
                fill(pm, x, ty - 0.5, 3.0f32.min(sx + sw - x), 1.0, &cyan);
                x += 5.0;
            }
            let mut pb = PathBuilder::new();
            pb.move_to(sx + sw + 1.5, ty);
            pb.line_to(sx + sw + 7.0, ty - 4.0);
            pb.line_to(sx + sw + 7.0, ty + 4.0);
            pb.close();
            if let Some(path) = pb.finish() {
                pm.fill_path(&path, &cyan, FillRule::Winding, ts, None);
            }
        }
    }
    Layer { id: next_id(), pm, x: x0, y: y0, w, h }
}

/// The lit LEDs of a signal meter (the slot and the dark ones are part of the face), as MIXER's: no glow.
fn meter_layer(lit: (u8, u8), leds: Leds, scale: f64) -> Layer {
    let (x0, y0) = (leds.x - 4.0, leds.y - 9.0 * leds.step - 4.0);
    let (w, h) = (leds.col + leds.w + 8.0, 9.0 * leds.step + leds.h + 8.0);
    let s = scale as f32;
    let mut pm = Pixmap::new((w as f32 * s).ceil() as u32, (h as f32 * s).ceil() as u32);
    if let Some(pm) = &mut pm {
        let ts = Transform::from_row(s, 0.0, 0.0, s, -(x0 as f32) * s, -(y0 as f32) * s);
        for (c, n) in [lit.0, lit.1].into_iter().enumerate() {
            for i in 0..n.min(10) {
                // lit as MIXER's: its colour, no glow
                let rgb = Leds::colour(i as usize);
                let (x, y) = ((leds.x + c as f64 * leds.col) as f32, (leds.y - i as f64 * leds.step) as f32);
                if let Some(r) = Rect::from_xywh(x, y, leds.w as f32, leds.h as f32) {
                    let mut p = Paint { anti_alias: true, ..Default::default() };
                    p.set_color_rgba8(rgb[0], rgb[1], rgb[2], 255);
                    pm.fill_path(&PathBuilder::from_rect(r), &p, FillRule::Winding, ts, None);
                }
            }
        }
    }
    Layer { id: next_id(), pm, x: x0, y: y0, w, h }
}

/// Rasterizes an SVG document at `scale`.
pub fn rasterize(opt: &usvg::Options, doc: &str, scale: f64) -> Option<Pixmap> {
    let tree = match usvg::Tree::from_str(doc, opt) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("patchcord: svg error: {e}");
            return None;
        }
    };
    let s = scale as f32;
    let size = tree.size();
    let mut pm = Pixmap::new((size.width() * s).ceil().max(1.0) as u32, (size.height() * s).ceil().max(1.0) as u32)?;
    resvg::render(&tree, Transform::from_scale(s, s), &mut pm.as_mut());
    Some(pm)
}

/// Which ear a channel is heard in: FL the left (0), FR the right (1), anything else both.
fn ear(channel: &str) -> Option<usize> {
    match channel {
        "FL" => Some(0),
        "FR" => Some(1),
        _ => None,
    }
}

/// A jack's black hole, in world units: in CUE mode it patches.
pub const HOLE: f64 = 5.5;
/// The ring round a jack heard (the cue's mark), in world units: in CUE mode all of it listens.
pub const RING: f64 = 21.1;

/// A group of a device: (device, group).
pub type At = (usize, usize);
/// Groups linked whole: from an output group into an input group.
pub type Route = (At, At);

/// The key a port heard from ENGINE goes by among the jacks heard, and back.
pub fn port_key(port: u32) -> String {
    format!("port:{port}")
}

pub fn port_of_key(key: &str) -> Option<u32> {
    key.strip_prefix("port:")?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scene with devices on the desk at (x, y), `w` wide.
    fn desk(at: &[(f64, f64, f64)]) -> Scene {
        let mut s = Scene::new();
        s.rack = false;
        for (k, &(x, y, w)) in at.iter().enumerate() {
            let dev = Device { key: format!("d{k}"), name: format!("d{k}"), model: String::new(), kind: "", finish: crate::graph::Finish::Aluminium, color: [0; 3], groups: Vec::new(), state: "idle", chain: false, nodes: 0, ports: 0, card: None, rear: false };
            let geo = Geometry { w, ..Default::default() };
            s.devs.push(DevView::new(dev, Vec::new(), geo, (x, y)));
        }
        s
    }

    fn overlap(s: &Scene) -> bool {
        let d = &s.devs;
        (0..d.len()).any(|i| (0..d.len()).any(|j| i != j && !apart((d[i].dx, d[i].dy, d[i].geo.w, d[i].h()), (d[j].dx, d[j].dy, d[j].geo.w, d[j].h()), 0.0)))
    }

    /// ARRANGE puts unused devices kind by kind, in reading order: sound cards, then apps, then
    /// MIDI, the MIDI devices next to each other; rows shaped to the window.
    #[test]
    fn arrange_puts_unused_devices_together_by_kind() {
        use crate::graph::Finish;
        let mut s = desk(&[(0.0, 0.0, 300.0), (0.0, 300.0, 300.0), (0.0, 600.0, 300.0), (0.0, 900.0, 300.0)]);
        for (d, f) in s.devs.iter_mut().zip([Finish::Olive, Finish::Aluminium, Finish::Olive, Finish::Black]) {
            d.dev.finish = f;
        }
        for (view, what) in [((1400.0, 820.0), "wide"), ((500.0, 1400.0), "tall")] {
            (s.view_w, s.view_h) = view;
            s.arrange();
            let mut order: Vec<usize> = (0..4).collect();
            order.sort_by(|a, b| s.devs[*a].ty.total_cmp(&s.devs[*b].ty).then(s.devs[*a].tx.total_cmp(&s.devs[*b].tx)));
            assert_eq!(order, [1, 3, 0, 2], "{what}: cards, apps, then MIDI");
            assert!(!overlap(&s), "{what}");
        }
        // a tall window gets them in a column, a wide one in a row
        assert!(s.devs[2].ty > s.devs[0].ty);
    }

    /// A device dragged near another's edge or centre sticks to it, with a guide to show it;
    /// pulled further it comes free.
    #[test]
    fn a_dragged_device_lines_up_with_another() {
        let mut s = desk(&[(100.0, 100.0, 400.0), (600.0, 500.0, 300.0)]);
        // left edges
        s.drag_device("d1", 106.0, 500.0, 1.0);
        assert_eq!((s.devs[1].dx, s.devs[1].dy), (100.0, 500.0));
        assert!(s.guides.iter().any(|g| g[0] == 100.0 && g[2] == 100.0), "no guide along the left edges: {:?}", s.guides);
        // from the other side too
        s.drag_device("d1", 95.0, 500.0, 1.0);
        assert_eq!(s.devs[1].dx, 100.0);
        s.drag_device("d1", 650.0, 107.0 + DEV_H + 40.0, 1.0);
        assert_eq!(s.devs[1].dx, 650.0, "far from every line, it goes where it is held");
        assert!(s.guides.is_empty());
        // tops, side by side
        s.drag_device("d1", 700.0, 94.0, 1.0);
        assert_eq!(s.devs[1].dy, 100.0);
        assert!(s.guides.iter().any(|g| g[1] == 100.0 && g[3] == 100.0));
        s.drop_device();
        assert!(s.guides.is_empty());
        // with lining up switched off it goes exactly where it is held
        s.align = false;
        s.drag_device("d1", 106.0, 500.0, 1.0);
        assert_eq!((s.devs[1].dx, s.devs[1].dy), (106.0, 500.0));
        assert!(s.guides.is_empty());
    }

    /// Once stuck, a device stays stuck while the hand wavers near the line, so the guide doesn't
    /// flicker; pulled well away it comes free. The distances are pixels on the screen.
    #[test]
    fn a_device_stays_lined_up_until_pulled_away() {
        let mut s = desk(&[(100.0, 100.0, 400.0), (600.0, 500.0, 300.0)]);
        for (x, px, want) in [(112.0, 1.0, 100.0), (125.0, 1.0, 100.0), (88.0, 1.0, 100.0), (175.0, 1.0, 175.0), (180.0, 1.0, 180.0), (125.0, 2.0, 100.0)] {
            s.drag_device("d1", x, 500.0, px);
            assert_eq!(s.devs[1].dx, want, "held at {x} (a pixel showing {px})");
            assert_eq!(s.guides.is_empty(), want != 100.0);
        }
    }

    /// Right under another device, as close as devices may come, a device still lines up with
    /// it by the centres, even with the hand a little too high.
    #[test]
    fn a_device_right_below_another_lines_up_by_the_centres() {
        let mut s = desk(&[(100.0, 100.0, 400.0), (600.0, 500.0, 300.0)]);
        let below = 100.0 + DEV_H + GAP;
        for y in [below + 6.0, below, below - 5.0] {
            s.drag_device("d1", 157.0, y, 1.0);
            assert_eq!((s.devs[1].dx, s.devs[1].dy), (150.0, below), "held at (157, {y})");
            assert!(s.guides.iter().any(|g| g[0] == 300.0 && g[2] == 300.0), "no guide along the centres: {:?}", s.guides);
        }
    }

    /// A new cord from a jack doesn't offer the jacks that jack is already patched to: they take
    /// no second cord.
    #[test]
    fn a_new_cord_is_not_offered_jacks_it_is_patched_to() {
        use crate::graph::{Group, Port};
        let group = |label: &str, dir: Dir, ids: [u32; 2]| Group {
            label: label.into(),
            client: None,
            nick: None,
            role: if label == "PLAYBACK" { "PLAYBACK" } else { "OUTPUT" },
            kind: if label == "PLAYBACK" { "SINK" } else { "PLAYBACK STREAM" },
            dir,
            ports: ids.iter().zip(["FL", "FR"]).map(|(&id, ch)| Port { id, node: id, name: format!("p{id}"), label: ch.into(), dir, media: Media::Audio, channel: ch.into() }).collect(),
            stereo: true,
            meter: true,
            mix: None,
            ports_to: Vec::new(),
            stream: 0,
            node: ids[0],
            part: None,
            wave: false,
            ambience: false,
            onair: false,
            notice: false,
            denoise: false,
            mimic: false,
        };
        let mut s = desk(&[(0.0, 0.0, 300.0), (400.0, 0.0, 300.0), (400.0, 200.0, 300.0)]);
        for (d, g) in s.devs.iter_mut().zip([group("OUTPUT", Dir::Out, [1, 2]), group("PLAYBACK", Dir::In, [3, 4]), group("PLAYBACK", Dir::In, [5, 6])]) {
            d.dev.groups = vec![g];
            d.split = vec![false];
        }
        s.index();
        let key = |s: &Scene, di: usize| s.devs[di].defs[0].key.clone();
        let (out, b, c) = (key(&s, 0), key(&s, 1), key(&s, 2));
        s.show_cord(&out, &b);
        let seq = s.pull_new(&out).unwrap();
        let t = s.targets(seq);
        assert!(t.contains(&c), "the free input is offered: {t:?}");
        assert!(!t.contains(&b), "the input it is already patched to is offered: {t:?}");
    }

    /// A frame's one SPLIT splits its input and the MONITOR inside it together, and JOIN joins both.
    #[test]
    fn one_split_splits_an_input_and_its_monitor() {
        use crate::graph::{Group, Mix, Port};
        let port = |id: u32, dir: Dir, ch: &str| Port { id, node: 1, name: format!("p{id}"), label: if ch == "FL" { "L" } else { "R" }.into(), dir, media: Media::Audio, channel: ch.into() };
        let group = |role: &'static str, dir: Dir, ids: [u32; 2], mix: bool| Group {
            label: role.into(),
            client: None,
            nick: None,
            role,
            kind: "SINK",
            dir,
            ports: vec![port(ids[0], dir, "FL"), port(ids[1], dir, "FR")],
            stereo: true,
            meter: true,
            mix: mix.then(|| Mix { node: 1, volumes: vec![1.0, 1.0], mute: false, gain: false, route: None, ..Default::default() }),
            ports_to: Vec::new(),
            stream: 0,
            node: 1,
            part: None,
            wave: false,
            ambience: false,
            onair: false,
            notice: false,
            denoise: false,
            mimic: false,
        };
        let mut s = desk(&[(0.0, 0.0, 300.0)]);
        s.devs[0].dev.groups = vec![group("PLAYBACK", Dir::In, [1, 2], true), group("MONITOR", Dir::Out, [3, 4], false)];
        s.devs[0].split = vec![false, false];
        s.index();
        s.toggle_split(0, 0);
        assert_eq!(s.devs[0].split, [true, true]);
        s.toggle_split(0, 0);
        assert_eq!(s.devs[0].split, [false, false]);
    }

    /// A plugged-in cord has its light running, sound or not, and it is drawn; off, it fades out.
    #[test]
    fn a_plugged_in_cord_glows() {
        use crate::graph::{Group, Port};
        let group = |label: &str, dir: Dir, ids: [u32; 2]| Group {
            label: label.into(),
            client: None,
            nick: None,
            role: if label == "PLAYBACK" { "PLAYBACK" } else { "OUTPUT" },
            kind: if label == "PLAYBACK" { "SINK" } else { "PLAYBACK STREAM" },
            dir,
            ports: ids.iter().zip(["FL", "FR"]).map(|(&id, ch)| Port { id, node: id, name: format!("p{id}"), label: ch.into(), dir, media: Media::Audio, channel: ch.into() }).collect(),
            stereo: true,
            meter: true,
            mix: None,
            ports_to: Vec::new(),
            stream: 0,
            node: ids[0],
            part: None,
            wave: false,
            ambience: false,
            onair: false,
            notice: false,
            denoise: false,
            mimic: false,
        };
        let mut s = desk(&[(0.0, 0.0, 300.0), (500.0, 0.0, 300.0)]);
        for (d, g) in s.devs.iter_mut().zip([group("OUTPUT", Dir::Out, [1, 2]), group("PLAYBACK", Dir::In, [3, 4])]) {
            d.dev.groups = vec![g];
            d.split = vec![false];
        }
        s.index();
        let key = |s: &Scene, di: usize| s.devs[di].defs[0].key.clone();
        let (out, inp) = (key(&s, 0), key(&s, 1));
        s.show_cord(&out, &inp);
        for _ in 0..60 {
            s.tick(1.0 / 60.0, None, None, false);
        }
        let c = &s.cords[0];
        assert!(c.flow > 0.5, "it lights up: {}", c.flow);
        assert!(c.flow_at > 0.0, "its light moves");
        let mut pm = Pixmap::new(900, 400).unwrap();
        paint::flow(&mut pm, &s.cords, |_| 1.0, Transform::identity());
        assert!(pm.pixels().iter().any(|p| p.alpha() > 0), "and it is drawn");
        s.flow = false;
        for _ in 0..90 {
            s.tick(1.0 / 60.0, None, None, false);
        }
        assert!(s.cords[0].flow < 0.02, "switched off, it fades out");
    }

    /// Devices that come to lie over one another (one grew) move apart.
    #[test]
    fn devices_that_overlap_move_apart() {
        for at in [vec![(0.0, 0.0, 500.0), (400.0, 40.0, 300.0)], vec![(0.0, 0.0, 500.0), (100.0, 100.0, 300.0), (450.0, 20.0, 300.0)], vec![(0.0, 0.0, 300.0), (0.0, 0.0, 300.0)]] {
            let mut s = desk(&at);
            s.make_room();
            assert!(!overlap(&s), "devices at {at:?} still overlap");
        }
    }

    /// The hover highlight eases to where it is going and stays there, frame after frame.
    #[test]
    fn a_default_is_read_by_its_node_name() {
        assert_eq!(json_name(r#"{ "name": "bluez_output.02_00_00_00_00_01.1" }"#).as_deref(), Some("bluez_output.02_00_00_00_00_01.1"));
        assert_eq!(json_name(r#"{"name":"a \"quoted\" sink"}"#).as_deref(), Some(r#"a "quoted" sink"#));
        assert_eq!(json_name("{}"), None);
    }

    #[test]
    fn the_hover_highlight_stays_still_once_there() {
        for to in [0.0, 1.0] {
            let mut lit = 1.0 - to;
            for _ in 0..30 {
                lit = ease_lit(lit, to, 1.0 / 60.0);
            }
            for _ in 0..10 {
                let next = ease_lit(lit, to, 1.0 / 60.0);
                assert_eq!(next, to, "the highlight moves from {lit} to {next} while it should stay at {to}");
                lit = next;
            }
        }
    }

    /// A port listened to from ENGINE: an output port is heard itself, in its own ear (FL left,
    /// FR right, MONO both); an input port, what is linked into it, in the input's ear; MIDI and
    /// Patchcord's own ports not at all.
    #[test]
    fn ports_are_heard_in_their_own_ear() {
        use crate::pw::{Event, Kind};
        let mut s = Scene::new();
        let props = |kv: &[(&str, &str)]| kv.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<crate::pw::Props>();
        let mut ev = Vec::new();
        for (id, name, class) in [(10, "vivaldi", "Stream/Output/Audio"), (20, "recorder", "Stream/Input/Audio"), (30, "patchcord-meter-1", "Stream/Input/Audio"), (40, "midi", "Midi/Bridge")] {
            let p = props(&[("node.name", name), ("node.description", name), ("media.class", class)]);
            ev.push(Event::Added { id, kind: Kind::Node, props: p.clone() });
            ev.push(Event::Info { id, props: p, state: Some("running") });
        }
        for (id, node, dir, ch, fmt) in [(11, "10", "out", "FL", "32 bit float mono audio"), (12, "10", "out", "FR", "32 bit float mono audio"), (21, "20", "in", "FR", "32 bit float mono audio"), (31, "30", "in", "FL", "32 bit float mono audio"), (41, "40", "out", "", "8 bit raw midi")] {
            ev.push(Event::Added { id, kind: Kind::Port, props: props(&[("node.id", node), ("port.direction", dir), ("audio.channel", ch), ("port.name", "p"), ("format.dsp", fmt)]) });
        }
        let l = props(&[("link.output.node", "10"), ("link.output.port", "11"), ("link.input.node", "20"), ("link.input.port", "21")]);
        ev.push(Event::Added { id: 50, kind: Kind::Link, props: l });
        ev.push(Event::Synced);
        s.apply(ev);
        assert_eq!(s.cue_sources(&port_key(12)), vec![(10, 12, Some(1))], "an output port: itself, FR in the right ear");
        assert_eq!(s.cue_sources(&port_key(21)), vec![(10, 11, Some(1))], "an input port: what comes in, in the input's ear");
        assert!(s.cue_sources(&port_key(31)).is_empty() && !s.listenable(31), "a meter's port: Patchcord's own");
        assert!(s.cue_sources(&port_key(41)).is_empty() && !s.listenable(41), "MIDI: nothing to hear");
        assert_eq!(port_of_key(&port_key(12)), Some(12));
        assert_eq!(port_of_key("device:x/out/0"), None);
    }

    /// A made-up graph: two devices, a few apps (one on several streams), the music player
    /// playing into the speakers.
    fn demo_events() -> Vec<Event> {
        use crate::pw::{Kind, Props};
        let props = |kv: &[(&str, &str)]| kv.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Props>();
        let mut ev = Vec::new();
        let mut port = 1000;
        for (id, name, class, ports) in [
            (10u32, "Speakers", "Audio/Sink", &[("in", "playback_FL"), ("in", "playback_FR")][..]),
            (11, "Microphone", "Audio/Source", &[("out", "capture_FL"), ("out", "capture_FR")][..]),
            (12, "Music player", "Stream/Output/Audio", &[("out", "output_FL"), ("out", "output_FR")][..]),
            (13, "Browser", "Stream/Output/Audio", &[("out", "output_FL"), ("out", "output_FR")][..]),
            (14, "Recorder", "Stream/Input/Audio", &[("in", "input_FL"), ("in", "input_FR")][..]),
            // an app on several streams: a frame each, more than a narrow rack has room for
            (15, "Meeting", "Stream/Output/Audio", &[("out", "output_FL"), ("out", "output_FR")][..]),
            (16, "Meeting", "Stream/Output/Audio", &[("out", "output_FL"), ("out", "output_FR")][..]),
            (17, "Meeting", "Stream/Output/Audio", &[("out", "output_FL"), ("out", "output_FR")][..]),
            (18, "Meeting", "Stream/Input/Audio", &[("in", "input_FL"), ("in", "input_FR")][..]),
        ] {
            let pid = if name == "Meeting" { "4242".to_owned() } else { id.to_string() };
            // the sink and source are hardware's, without a program
            let app = if class.starts_with("Stream/") { name } else { "" };
            let p = props(&[("node.name", name), ("node.description", name), ("media.class", class), ("application.name", app), ("application.process.id", &pid)]);
            ev.push(Event::Added { id, kind: Kind::Node, props: p.clone() });
            ev.push(Event::Info { id, props: p, state: Some("running") });
            for (dir, pname) in ports {
                port += 1;
                let nid = id.to_string();
                ev.push(Event::Added { id: port, kind: Kind::Port, props: props(&[("node.id", &nid), ("port.direction", dir), ("port.name", pname), ("format.dsp", "32 bit float mono audio")]) });
            }
        }
        // the music player into the speakers
        for (lid, op, ip) in [(500u32, "1005", "1001"), (501, "1006", "1002")] {
            let p = props(&[("link.output.node", "12"), ("link.output.port", op), ("link.input.node", "10"), ("link.input.port", ip)]);
            ev.push(Event::Added { id: lid, kind: Kind::Link, props: p.clone() });
            ev.push(Event::Info { id: lid, props: p, state: Some("active") });
        }
        ev.push(Event::Synced);
        ev
    }

    /// An HDMI sink in 5.1 (ADR 0025): its six channels in, their monitors out, a volume each and
    /// its own; as PipeWire gives it (FL FR RL RR FC LFE, ALSA's order).
    fn surround_events() -> Vec<Event> {
        sink_events("alsa_output.hdmi-surround", "HDMI Surround", &["FL", "FR", "RL", "RR", "FC", "LFE"], vec![1.0, 1.0, 0.512, 0.512, 1.0, 0.343])
    }

    /// A sink (node 30) of these channels with these volumes, its monitors too.
    fn sink_events(name: &str, description: &str, chans: &[&str], volumes: Vec<f32>) -> Vec<Event> {
        node_events(30, &[("node.name", name), ("node.description", description), ("media.class", "Audio/Sink")], &[("in", "playback", "false"), ("out", "monitor", "true")], chans, volumes)
    }

    /// A node `id` with these properties, its ports each way (direction, name's start, monitor)
    /// a channel each, and a volume a channel.
    fn node_events(id: u32, kv: &[(&str, &str)], dirs: &[(&str, &str, &str)], chans: &[&str], volumes: Vec<f32>) -> Vec<Event> {
        use crate::pw::{Kind, Props};
        let props = |kv: &[(&str, &str)]| kv.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Props>();
        let p = props(kv);
        let mut ev = vec![Event::Added { id, kind: Kind::Node, props: p.clone() }, Event::Info { id, props: p, state: Some("running") }];
        let mut port = id * 100;
        for (dir, pre, mon) in dirs {
            for (k, ch) in chans.iter().enumerate() {
                port += 1;
                ev.push(Event::Added { id: port, kind: Kind::Port, props: props(&[("node.id", &id.to_string()), ("port.id", &k.to_string()), ("port.direction", dir), ("port.name", &format!("{pre}_{ch}{k}")), ("port.monitor", mon), ("audio.channel", ch), ("format.dsp", "32 bit float mono audio")]) });
            }
        }
        ev.push(Event::Mix { id, volumes, mute: false });
        ev.push(Event::NodeVolume { id, volume: 1.0 });
        ev
    }

    /// The device holding node `id` in a scene of these events: its frames' parts, in order
    /// (none for a frame not split), and how many of the node's ports are on its face.
    fn parts_and_ports(ev: Vec<Event>, id: u32) -> (Vec<String>, usize) {
        let mut ev = ev;
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        let d = &s.devs.iter().find(|d| d.dev.groups.iter().any(|g| g.node == id)).expect("the node's device").dev;
        let parts = (0..d.groups.len()).filter(|g| d.groups[*g].node == id && face::host(d, *g).is_none()).map(|g| d.groups[g].part.clone().unwrap_or_default()).collect();
        let ports = d.groups.iter().filter(|g| g.node == id).map(|g| g.ports.len()).sum();
        (parts, ports)
    }

    /// Surround layouts by their positions (ADR 0025): 2.1, 7.1, channels of one position each
    /// a frame of its own, numbered; a stereo node one frame. Every port on the face.
    #[test]
    fn surround_layouts_by_position() {
        let cases: [(&[&str], &[&str]); 5] = [
            (&["FL", "FR", "LFE"], &["MASTER", "FRONT", "LFE"]),
            (&["FL", "FR", "FC", "LFE", "RL", "RR", "SL", "SR"], &["MASTER", "FRONT", "CENTER", "LFE", "REAR", "SIDE"]),
            (&["UNK", "UNK", "UNK"], &["MASTER", "UNK 1", "UNK 2", "UNK 3"]),
            (&["", "", ""], &["MASTER", "MONO 1", "MONO 2", "MONO 3"]),
            (&["FL", "FR"], &[""]),
        ];
        for (chans, want) in cases {
            let (parts, ports) = parts_and_ports(sink_events("alsa_output.x", "X", chans, vec![1.0; chans.len()]), 30);
            assert_eq!(parts, want, "{chans:?}");
            assert_eq!(ports, 2 * chans.len(), "{chans:?}: every port on the face");
        }
    }

    /// Not only sinks: an app's 5.1 stream, a four-channel mic array, a node both ways (its
    /// inputs and outputs of one position in one frame: a filter, its volume on its inputs).
    #[test]
    fn surround_streams_sources_and_both_ways() {
        let six = ["FL", "FR", "RL", "RR", "FC", "LFE"];
        let app = node_events(40, &[("node.name", "player"), ("media.class", "Stream/Output/Audio"), ("application.name", "Player"), ("application.process.id", "40")], &[("out", "output", "false")], &six, vec![1.0; 6]);
        assert_eq!(parts_and_ports(app, 40), (["MASTER", "FRONT", "REAR", "CENTER", "LFE"].map(String::from).to_vec(), 6));
        let quad = ["FL", "FR", "RL", "RR"];
        let mic = node_events(50, &[("node.name", "alsa_input.array"), ("node.description", "Array"), ("media.class", "Audio/Source")], &[("out", "capture", "false")], &quad, vec![1.0; 4]);
        assert_eq!(parts_and_ports(mic, 50), (["MASTER", "FRONT", "REAR"].map(String::from).to_vec(), 4));
        let both = node_events(60, &[("node.name", "filter.surround"), ("node.description", "Filter"), ("media.class", "Audio/Sink")], &[("in", "playback", "false"), ("out", "output", "false")], &six, vec![1.0; 6]);
        let mut ev = both;
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        let d = &s.devs.iter().find(|d| d.dev.groups.iter().any(|g| g.node == 60)).expect("the node").dev;
        let front: Vec<usize> = (0..d.groups.len()).filter(|g| d.groups[*g].part.as_deref() == Some("FRONT")).collect();
        let first = front.iter().copied().find(|g| face::host(d, *g).is_none()).expect("FRONT");
        let dirs: HashSet<Dir> = face::sections(d, first).iter().map(|g| d.groups[*g].dir).collect();
        assert_eq!(dirs.len(), 2, "FRONT holds its inputs and outputs");
    }

    /// A node of stereo pairs without a volume (Easy Effects' gate: FL, FR and a side input
    /// PROBE_FL, PROBE_FR) is one frame: a stereo section a pair (IN, IN · PROBE), the frame's one
    /// SPLIT on its band splitting them all.
    #[test]
    fn stereo_pairs_without_a_volume_share_a_frame() {
        let mut ev = gate_events();
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        let di = s.devs.iter().position(|d| d.dev.groups.iter().any(|g| g.node == 70)).expect("the gate");
        let d = &s.devs[di].dev;
        let mine: Vec<usize> = (0..d.groups.len()).filter(|g| d.groups[*g].node == 70).collect();
        let shown: Vec<(Dir, Option<&str>, bool)> = mine.iter().map(|g| (d.groups[*g].dir, d.groups[*g].client.as_deref(), d.groups[*g].stereo)).collect();
        assert_eq!(shown, [(Dir::In, None, true), (Dir::In, Some("PROBE"), true), (Dir::Out, None, true)]);
        assert_eq!(face::sections(d, mine[0]), mine, "one frame");
        s.toggle_split(di, mine[1]);
        assert!(mine.iter().all(|g| s.devs[di].split[*g]), "the frame's one SPLIT splits every pair");
    }

    /// Easy Effects' gate, node 70: stereo in and out without a volume, and a stereo side input
    /// PROBE_FL, PROBE_FR.
    fn gate_events() -> Vec<Event> {
        use crate::pw::{Kind, Props};
        let props = |kv: &[(&str, &str)]| kv.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Props>();
        let p = props(&[("node.name", "ee_sie_gate"), ("node.description", "Gate (Mic)")]);
        let mut ev = vec![Event::Added { id: 70, kind: Kind::Node, props: p.clone() }, Event::Info { id: 70, props: p, state: Some("running") }];
        let ports = [("in", "input_FL", "FL"), ("in", "input_FR", "FR"), ("in", "probe_FL", "PROBE_FL"), ("in", "probe_FR", "PROBE_FR"), ("out", "output_FL", "FL"), ("out", "output_FR", "FR")];
        for (k, (dir, name, ch)) in ports.iter().enumerate() {
            ev.push(Event::Added { id: 7001 + k as u32, kind: Kind::Port, props: props(&[("node.id", "70"), ("port.id", &k.to_string()), ("port.direction", dir), ("port.name", name), ("audio.channel", ch), ("format.dsp", "32 bit float mono audio")]) });
        }
        ev
    }

    /// A DENOISE Patchcord made (ADR 0030), node 80: a mono input and output, no volume; and its
    /// shared state with `pts` points played (a made-up mic: noise, words, a key's click, words).
    fn denoise_events(pts: usize) -> Vec<Event> {
        use crate::pw::{Kind, Props};
        let props = |kv: &[(&str, &str)]| kv.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Props>();
        let p = props(&[("node.name", "patchcord.denoise.1"), ("node.description", "Denoise"), ("media.type", "Audio"), ("media.class", "Stream/Input/Audio"), ("media.category", "Filter"), (crate::graph::MADE, crate::graph::DENOISE)]);
        let mut ev = vec![Event::Added { id: 80, kind: Kind::Node, props: p.clone() }, Event::Info { id: 80, props: p, state: Some("running") }];
        for (k, (dir, name)) in [("in", "input_MONO"), ("out", "output_MONO")].iter().enumerate() {
            ev.push(Event::Added { id: 8001 + k as u32, kind: Kind::Port, props: props(&[("node.id", "80"), ("port.id", "0"), ("port.direction", dir), ("port.name", name), ("audio.channel", "MONO"), ("format.dsp", "32 bit float mono audio")]) });
        }
        let shared = Arc::new(crate::denoise::Shared::default());
        shared.set_threshold(0.9);
        for i in 0..pts {
            let t = i as f32 * 0.04;
            let speech = (1.1..3.1).contains(&t) || (3.9..5.9).contains(&t);
            let click = (3.45..3.55).contains(&t);
            let syl = (t * 9.3).sin().abs().powf(0.6);
            let wob = ((i * 7919) % 13) as f32 / 13.0 - 0.5;
            let (level, vad) = if speech {
                (0.45 + 0.4 * syl + 0.04 * wob, (0.62 + 0.36 * syl + 0.04 * wob).min(1.0))
            } else if click {
                (0.62, 0.34)
            } else {
                (0.14 + 0.06 * wob, 0.07 + 0.08 * wob)
            };
            shared.push_point(crate::denoise::Point { level, vad, open: vad >= 0.9 });
        }
        ev.push(Event::Denoise { id: 80, shared });
        ev
    }

    /// A MIMIC Patchcord made, node 85: stereo in and out, no volume; its character LINE · RADIO,
    /// CHARACTER at 40% (as docs/design/mimic, a.png).
    fn mimic_events() -> Vec<Event> {
        use crate::pw::{Kind, Props};
        let props = |kv: &[(&str, &str)]| kv.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Props>();
        let p = props(&[("node.name", "patchcord.mimic.1"), ("node.description", "Mimic"), ("media.type", "Audio"), ("media.class", "Stream/Input/Audio"), ("media.category", "Filter"), (crate::graph::MADE, crate::graph::MIMIC)]);
        let mut ev = vec![Event::Added { id: 85, kind: Kind::Node, props: p.clone() }, Event::Info { id: 85, props: p, state: Some("running") }];
        for (k, (dir, name, ch)) in [("in", "input_FL", "FL"), ("in", "input_FR", "FR"), ("out", "output_FL", "FL"), ("out", "output_FR", "FR")].iter().enumerate() {
            ev.push(Event::Added { id: 8501 + k as u32, kind: Kind::Port, props: props(&[("node.id", "85"), ("port.id", &(k % 2).to_string()), ("port.direction", dir), ("port.name", name), ("audio.channel", ch), ("format.dsp", "32 bit float mono audio")]) });
        }
        let shared = Arc::new(crate::mimic::Shared::default());
        shared.set_knob(1, 0.4);
        ev.push(Event::Mimic { id: 85, shared });
        ev
    }

    /// A MIMIC: known by its mark, a unit of its own (its own look, EFFECT), its frame VOICE, stereo
    /// without a volume (SPLIT on its band), its block between its IN and OUT; its levers and knobs
    /// do what they say, its screen says its character, REMOVE takes it away.
    #[test]
    fn a_mimic_is_a_unit_of_its_own() {
        let mut ev = mimic_events();
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        let di = s.devs.iter().position(|d| d.dev.groups.iter().any(|g| g.node == 85)).expect("the MIMIC");
        let d = &s.devs[di];
        assert_eq!((d.dev.kind, d.dev.finish, d.dev.name.as_str()), ("EFFECT", crate::graph::Finish::Mimic, "Mimic"));
        assert_eq!(d.dev.groups.len(), 2);
        let g = &d.dev.groups[0];
        assert_eq!(g.label, "VOICE");
        assert!(g.mimic && !d.dev.groups[1].mimic && g.stereo && g.mix.is_none(), "stereo, no volume, the block after its input");
        assert_eq!(face::sections(&d.dev, 0), vec![0, 1], "one frame");
        let geo = face::geometry(&d.dev, &d.defs, &d.counts, Some(1600.0), true, face::Side::Whole);
        let (_, m) = geo.mims[0];
        assert!(geo.groups[0].0 < m.x && m.kx < geo.groups[1].0, "between its IN and OUT");
        assert!(geo.switches.iter().any(|(gi, _)| *gi == 0), "SPLIT on its band");
        assert!(geo.remove.is_some());
        let (x, y) = (s.devs[di].x, s.devs[di].y);
        s.devs[di].geo = geo.clone();
        // SPACE on GROUP, CAVE's name on PRESET's window, then CHARACTER's knob
        let (node, _, hit) = s.mim_at(x + m.group.x + 30.0, y + m.y + m.group.ys[2]).expect("a group");
        assert_eq!(hit, face::MimHit::Group(2));
        s.set_mim_group(node, 2);
        let (_, _, hit) = s.mim_at(x + m.window[0] + 20.0, y + m.y + m.preset.ys[2]).expect("a preset");
        assert_eq!(hit, face::MimHit::Preset(2));
        s.set_mim_preset(node, 2);
        assert_eq!(s.mimics[&85].voice_name(), "CAVE");
        let (_, _, hit) = s.mim_at(x + m.knobs[1].0, y + m.ky + m.knobs[1].1).expect("a knob");
        assert_eq!(hit, face::MimHit::Knob(1));
        s.set_mim_knob(node, 1, 0.6);
        assert_eq!((s.mimics[&85].heading(), s.mimics[&85].knob_label(1)), ("DECAY", "4.2 s".to_owned()));
        let (_, note) = s.devs[di].mix_note.clone().expect("a note");
        assert_eq!(note, lcd_note("DECAY", "4.2 s"), "the screen says what is turned");
        s.remove_unit(di);
        assert!(s.outbox.iter().any(|c| matches!(c, Cmd::Destroy(85))));
    }

    /// A MIMIC's BYPASS is on its frame's band over OUT's jacks (docs/design/mimic, e.png), on
    /// OUT's unit when the frame is torn, clear of MIX's name at any rack width; a click on it
    /// gives the voice as it came in, its screen says so.
    #[test]
    fn a_mimic_s_bypass_is_over_its_out() {
        let mut ev = mimic_events();
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        let di = s.devs.iter().position(|d| d.dev.groups.iter().any(|g| g.node == 85)).expect("the MIMIC");
        let d = &s.devs[di];
        let min = face::rack_min_w(&d.dev, &d.defs, &d.counts);
        let mix_w = crate::ui::print::SECTION.width("MIX");
        let mut torn = false;
        for w in (min as i32..2400).step_by(7) {
            let geo = face::geometry(&d.dev, &d.defs, &d.counts, Some(w as f64), true, face::Side::Whole);
            let (_, m) = geo.mims[0];
            let (ox, gw, _, oy) = geo.groups[1];
            let [bx, by, bw, bh] = m.bypass;
            assert_eq!((bw, bh, by), (52.0, 13.0, oy + 20.5), "on OUT's band at {w}");
            assert!(bx > ox && bx + bw < ox + gw, "over OUT at {w}");
            let i = d.defs.iter().position(|j| j.group == 1).expect("OUT's jacks");
            let mid = geo.jacks[i].0 + (face::slots(d.counts[i]) - 1) as f64 * face::JP / 2.0;
            assert_eq!(bx + bw / 2.0, mid, "centred over its mult at {w}");
            torn |= oy != m.ky;
            if oy == m.ky {
                // (the key's hole 1.5 round it)
                assert!(m.knobs[2].0 + mix_w / 2.0 + 4.0 < bx - 1.5, "clear of MIX at {w}");
            }
        }
        assert!(torn, "torn somewhere");
        let geo = face::geometry(&d.dev, &d.defs, &d.counts, Some(1600.0), true, face::Side::Whole);
        let [bx, by, bw, bh] = geo.mims[0].1.bypass;
        let (x, y) = (s.devs[di].x, s.devs[di].y);
        s.devs[di].geo = geo;
        let (node, _, hit) = s.mim_at(x + bx + bw / 2.0, y + by + bh / 2.0).expect("BYPASS");
        assert_eq!(hit, face::MimHit::Bypass);
        assert!(!s.mimics[&85].bypass());
        s.toggle_bypass(node);
        assert!(s.mimics[&85].bypass());
        assert!(s.hint_at(x + bx + bw / 2.0, y + by + bh / 2.0, false).starts_with("BYPASS: the voice as it came in"));
    }

    /// A DENOISE is a black unit of its own (Patchcord's node), its IN and OUT one frame with the
    /// block between them, REMOVE under its screen; its screen at rest says what it carries, and
    /// while it learns what to do and how long yet.
    #[test]
    fn a_denoise_is_a_unit_of_its_own() {
        let mut ev = denoise_events(200);
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        let d = &s.devs.iter().find(|d| d.dev.groups.iter().any(|g| g.node == 80)).expect("the DENOISE").dev;
        assert_eq!((d.kind, d.finish), ("EFFECT", crate::graph::Finish::Denoise));
        assert_eq!(d.groups.len(), 2);
        assert!(d.groups[0].denoise && !d.groups[1].denoise, "the block after its input");
        assert_eq!(face::sections(d, 0), vec![0, 1], "one frame");
        let sh = s.fx.get(&80).expect("its shared state");
        assert_eq!(fx_lines(sh, None), None, "at rest: what it carries");
        assert_eq!(fx_lines(sh, Some(10)), Some(("LEARN · STAY QUIET".to_owned(), Some("3 s LEFT".to_owned()))));
        let di = s.devs.iter().position(|d| d.dev.groups.iter().any(|g| g.node == 80)).expect("it");
        s.remove_unit(di);
        assert!(matches!(s.outbox.last(), Some(Cmd::Destroy(80))));
    }

    /// A frame too wide for its unit goes on into the next, torn (docs/design/frame-break): a
    /// DENOISE in a narrow rack has its IN and scope on the first unit, its knobs and OUT on the
    /// second; in a rack where it fits the second unit whole, it is whole there (rather than OUT
    /// torn off alone); in a wide one, beside its name and screen.
    #[test]
    fn a_frame_too_wide_for_its_unit_goes_on_into_the_next() {
        let mut ev = denoise_events(10);
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        let d = s.devs.iter().find(|d| d.dev.groups.iter().any(|g| g.node == 80)).expect("the DENOISE");
        // the units its pieces are on: IN, the scope, the knobs, OUT
        let units = |w: f64| {
            let g = face::geometry(&d.dev, &d.defs, &d.counts, Some(w), true, face::Side::Whole);
            let (fx, f) = g.fx[0];
            [g.groups[fx].3, f.y, f.ky, g.groups[1].3]
        };
        let [a, b, c, o] = units(700.0);
        assert!(a == b && b < c && c == o, "torn: IN and the scope on the first unit, the knobs and OUT on the second ({a} {b} {c} {o})");
        let [a, b, c, o] = units(850.0);
        assert!(a == b && b == c && c == o && a > 0.0, "whole on the second unit, not torn for a small tail ({a} {b} {c} {o})");
        let [a, b, c, o] = units(1600.0);
        assert!(a == b && b == c && c == o && a < 0.0, "whole beside the name and screen ({a} {b} {c} {o})");
    }

    /// The screen's rules (ADR 0005): while a control is turned, its second line says what (the
    /// frame and the control), its third the value.
    #[test]
    fn a_screen_says_what_is_turned_and_its_value() {
        let mut ev = sink_events("alsa_output.x", "X", &["FL", "FR"], vec![1.0, 1.0]);
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        let di = s.devs.iter().position(|d| d.dev.groups.iter().any(|g| g.node == 30)).expect("the sink");
        let gi = s.devs[di].dev.groups.iter().position(|g| g.mix.is_some()).expect("its volume");
        s.set_volume((di, gi), 0.5);
        let (_, note) = s.devs[di].mix_note.clone().expect("a note");
        let (what, value) = note.split_once('\n').expect("two lines");
        assert!(what.ends_with(" · VOLUME"), "{what}");
        assert!(value.starts_with("50%"), "{value}");
    }

    /// A surround node's parts are frames of their own on the rack: they wrap onto units side by
    /// side, not one a unit (a Pro Audio sink of eight AUX channels, MASTER beside them).
    #[test]
    fn a_surround_nodes_frames_share_units() {
        let chans = ["AUX0", "AUX1", "AUX2", "AUX3", "AUX4", "AUX5", "AUX6", "AUX7"];
        let mut ev = sink_events("alsa_output.pro-output-0", "Pro Audio", &chans, vec![1.0; 8]);
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        let d = s.devs.iter().find(|d| d.dev.groups.iter().any(|g| g.node == 30)).expect("the sink");
        let frames = (0..d.dev.groups.len()).filter(|g| face::host(&d.dev, *g).is_none()).count();
        assert_eq!(frames, 9, "MASTER and eight AUX");
        let units = face::rack_units(&d.dev, &d.defs, &d.counts, 1200.0);
        assert!(units <= 5, "{units} units for {frames} frames");
        // three units or more: the first unit takes what fits beside the name and screen
        // (docs/design/rack-top, B), so the name stays the screen's width
        let geo = face::geometry(&d.dev, &d.defs, &d.counts, Some(1200.0), true, face::Side::Whole);
        let master = d.dev.groups.iter().position(|g| g.part.as_deref() == Some(crate::graph::MASTER)).expect("MASTER");
        assert_eq!(geo.groups[master].3, -face::LIFT, "MASTER beside the name");
        assert!(geo.title.is_none());
    }

    /// A face whose first unit has no frames (a 2U face, its frames all in the second unit):
    /// its name runs on over it, past the screen's width, and no vent is under it
    /// (docs/design/rack-top, C and D).
    #[test]
    fn a_long_name_runs_on_over_an_empty_first_unit() {
        let chans = ["FL", "FR", "RL", "RR", "FC", "LFE"];
        let mut ev = sink_events("alsa_output.long", "Radeon High Definition Audio Controller", &chans, vec![1.0; 6]);
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        let d = s.devs.iter().find(|d| d.dev.groups.iter().any(|g| g.node == 30)).expect("the sink");
        let geo = face::geometry(&d.dev, &d.defs, &d.counts, Some(1200.0), true, face::Side::Whole);
        assert!(geo.groups.iter().all(|g| g.3 > 0.0 || g.1 == 0.0), "no frame in the first unit");
        let [_, _, tw, _] = geo.title.expect("the name runs on");
        assert!(tw > 190.0 && tw < geo.title_w, "{tw}");
        let (svg, _, _) = face::face(&d.dev, &d.defs, &d.counts, Some(1200.0), true, face::Side::Whole);
        assert!(svg.contains("RADEON HIGH DEFINITION AUDIO CONTROLLER"), "the name in full");
    }

    /// A node of more than two channels with a volume each is framed by its channels' positions
    /// (ADR 0025): MASTER, FRONT, REAR, CENTER, LFE, its monitors inside their parts; a part's
    /// volume writes all the node's channels, its own changed and the others as they were.
    #[test]
    fn a_surround_node_is_framed_by_position() {
        let mut s = Scene::new();
        let mut ev = surround_events();
        ev.push(Event::Synced);
        s.apply(ev);
        let di = s.devs.iter().position(|d| d.dev.groups.iter().any(|g| g.node == 30)).expect("the sink");
        let d = &s.devs[di];
        let frames: Vec<String> = (0..d.dev.groups.len()).filter(|g| face::host(&d.dev, *g).is_none()).map(|g| face::name(&d.dev, g)).collect();
        assert_eq!(frames.iter().map(|f| f.rsplit(" · ").next().unwrap_or("")).collect::<Vec<_>>(), ["MASTER", "FRONT", "REAR", "CENTER", "LFE"], "{frames:?}");
        let rear = d.dev.groups.iter().position(|g| g.part.as_deref() == Some("REAR") && g.mix.is_some()).expect("REAR");
        assert!(d.dev.groups[rear].stereo);
        assert!(d.dev.groups.iter().any(|g| g.role == "MONITOR" && g.part.as_deref() == Some("REAR")), "its monitors by part too");
        s.set_volume((di, rear), 1.0);
        let sent = s.outbox.iter().rev().find_map(|c| match c {
            Cmd::SetMix { node: 30, volumes, master: None, .. } => Some(volumes.clone()),
            _ => None,
        });
        assert_eq!(sent, Some(vec![1.0, 1.0, 1.0, 1.0, 1.0, 0.343]));
    }

    /// Split headphones: the L and R of one app stand in one column of the mult, whatever order
    /// PipeWire made the links in (here A's L, B's L, B's R, A's R).
    #[test]
    fn split_rows_keep_a_sources_l_and_r_in_one_column() {
        use crate::pw::{Kind, Props};
        let props = |kv: &[(&str, &str)]| kv.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Props>();
        let mut ev = Vec::new();
        for (id, name, class, dir, pname) in [(10u32, "Phones", "Audio/Sink", "in", "playback"), (20, "A", "Stream/Output/Audio", "out", "output"), (30, "B", "Stream/Output/Audio", "out", "output")] {
            let p = props(&[("node.name", name), ("media.class", class), ("application.name", if class.starts_with("Stream") { name } else { "" }), ("application.process.id", &id.to_string())]);
            ev.push(Event::Added { id, kind: Kind::Node, props: p.clone() });
            ev.push(Event::Info { id, props: p, state: Some("running") });
            for (k, ch) in ["FL", "FR"].iter().enumerate() {
                ev.push(Event::Added { id: id + 1 + k as u32, kind: Kind::Port, props: props(&[("node.id", &id.to_string()), ("port.direction", dir), ("port.name", &format!("{pname}_{ch}")), ("audio.channel", ch), ("format.dsp", "32 bit float mono audio")]) });
            }
        }
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        // split first, then the links come, one by one
        let phones = s.devs.iter().position(|d| d.dev.name == "Phones").expect("the headphones");
        s.toggle_split(phones, 0);
        for (lid, o, i) in [(100u32, 21, 11), (101, 31, 11), (102, 32, 12), (103, 22, 12)] {
            let p = props(&[("link.output.port", &o.to_string()), ("link.input.port", &i.to_string())]);
            s.apply(vec![Event::Added { id: lid, kind: Kind::Link, props: p.clone() }, Event::Info { id: lid, props: p, state: Some("active") }]);
        }
        let rank = |s: &Scene, src: &str, ch: &str| {
            s.cords.iter().find_map(|c| {
                let (a, b) = (c.a.jack.as_deref()?, c.b.jack.as_deref()?);
                (a.contains(&format!("node:{src}|")) && b.ends_with(&format!("playback_{ch}"))).then_some(c.b.rank)
            })
        };
        assert_eq!((rank(&s, "A", "FL"), rank(&s, "A", "FR")), (Some(0), Some(0)), "A's L over its R");
        assert_eq!((rank(&s, "B", "FL"), rank(&s, "B", "FR")), (Some(1), Some(1)), "B's L over its R");
    }

    /// Every device its own cord colour while there are colours to go round.
    #[test]
    fn devices_get_colours_of_their_own() {
        let mut s = Scene::new();
        s.apply(demo_events());
        let colours: HashSet<[u8; 3]> = s.devs.iter().map(|d| d.dev.color).collect();
        assert_eq!(colours.len(), s.devs.len(), "{} devices", s.devs.len());
    }

    /// A picture of the rack, for looking at without PipeWire: a few devices from a made-up graph,
    /// the rails, at 100% in a window `PATCHCORD_PIC_SIZE` (WxH, 1200x900 by default),
    /// scrolled `PATCHCORD_PIC_DOWN` units down. Writes PATCHCORD_PIC. Run with --ignored.
    #[test]
    #[ignore]
    fn rack_picture() {
        let Ok(out) = std::env::var("PATCHCORD_PIC") else { return };
        let (ww, wh) = std::env::var("PATCHCORD_PIC_SIZE").ok().and_then(|v| v.split_once('x').and_then(|(a, b)| Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?)))).unwrap_or((1200, 900));
        let down: f64 = std::env::var("PATCHCORD_PIC_DOWN").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
        let mut ev = demo_events();
        // PATCHCORD_PIC_SURROUND: an HDMI sink in 5.1 too (ADR 0025)
        if std::env::var_os("PATCHCORD_PIC_SURROUND").is_some() {
            ev.extend(surround_events());
        }
        // PATCHCORD_PIC_WAVE: a WAVEMAKER too (ADR 0032), at 50%
        if std::env::var_os("PATCHCORD_PIC_WAVE").is_some() {
            ev.extend(wave_events());
            ev.push(Event::Synced);
        }
        // PATCHCORD_PIC_AMBIENCE: an AMBIENCE too (ADR 0034), at 50%
        if std::env::var_os("PATCHCORD_PIC_AMBIENCE").is_some() {
            ev.extend(ambience_events());
            ev.push(Event::Synced);
        }
        // PATCHCORD_PIC_ONAIR: an ON AIR too (ADR 0036)
        if std::env::var_os("PATCHCORD_PIC_ONAIR").is_some() {
            ev.extend(onair_events());
            ev.push(Event::Synced);
        }
        // PATCHCORD_PIC_DENOISE: a DENOISE too (ADR 0030), its scope 8 s into a made-up mic
        if std::env::var_os("PATCHCORD_PIC_DENOISE").is_some() {
            ev.extend(denoise_events(200));
            ev.push(Event::Synced);
        }
        // PATCHCORD_PIC_MIMIC: a MIMIC too, at LINE · RADIO, BYPASS on
        let mimic = std::env::var_os("PATCHCORD_PIC_MIMIC").is_some();
        if mimic {
            ev.extend(mimic_events());
            ev.push(Event::Synced);
        }
        // PATCHCORD_PIC_GATE: Easy Effects' gate too, two stereo pairs in, split
        let gate = std::env::var_os("PATCHCORD_PIC_GATE").is_some();
        if gate {
            ev.extend(gate_events());
            ev.push(Event::Synced);
        }
        let mut s = Scene::new();
        s.apply(ev);
        if mimic && let Some(sh) = s.mimics.get(&85) {
            sh.set_bypass(true);
        }
        if gate && let Some(di) = s.devs.iter().position(|d| d.dev.groups.iter().any(|g| g.node == 70)) {
            let probe = s.devs[di].dev.groups.iter().position(|g| g.client.as_deref() == Some("PROBE")).expect("PROBE");
            s.toggle_split(di, probe);
        }
        s.set_rack(true);
        // PATCHCORD_PIC_REAR: the rack from behind, its jacks and cords (ADR 0041)
        s.set_rear(std::env::var_os("PATCHCORD_PIC_REAR").is_some());
        s.set_rack_room(ww as f64, wh as f64 - 60.0 - 22.0);
        let (l, r, _) = s.rack_extent().expect("in the rack");
        let sc = ww as f64 / (r - l);
        let top = 60.0;
        let v = View { s: sc, x: -l * sc, y: top - down * RACK_U * sc };
        for _ in 0..400 {
            s.tick(1.0 / 60.0, None, None, false);
        }
        s.prepare(sc, 0);
        s.finish();
        s.rail_numbers((wh as f64 - v.y) / sc);
        let mut pm = Pixmap::new(ww, wh).unwrap();
        pm.fill(resvg::tiny_skia::Color::from_rgba8(0x17, 0x18, 0x1a, 255));
        let draw = |pm: &mut Pixmap, l: &Layer, (x, y, w, h): (f64, f64, f64, f64)| {
            let Some(p) = &l.pm else { return };
            let (px, py) = ((x * sc + v.x) as f32, (y * sc + v.y) as f32);
            let (sx, sy) = ((w * sc) as f32 / p.width() as f32, (h * sc) as f32 / p.height() as f32);
            let paint = resvg::tiny_skia::PixmapPaint { quality: resvg::tiny_skia::FilterQuality::Bilinear, ..Default::default() };
            pm.draw_pixmap(0, 0, p.as_ref(), &paint, Transform::from_row(sx, 0.0, 0.0, sy, px, py), None);
        };
        for (l, [x, y, w, h]) in s.rails((0.0 - v.y) / sc, (wh as f64 - v.y) / sc) {
            draw(&mut pm, l, (x, y, w, h));
        }
        // (in the rack every shadow under every face, as on screen)
        for d in s.devs.iter().filter(|_| s.rack) {
            if let Some((_, l)) = &d.shade {
                draw(&mut pm, l, (d.x + l.x, d.y + l.y, l.w, l.h));
            }
        }
        // the rack's free unit (ADR 0033)
        if let Some((l, [x, y, w, h])) = s.slot_layer() {
            draw(&mut pm, l, (x, y, w, h));
        }
        for (di, d) in s.devs.iter().enumerate() {
            for l in d.layers().skip(usize::from(s.rack && d.shade.is_some())) {
                draw(&mut pm, l, (d.x + l.x, d.y + l.y, l.w, l.h));
            }
            // its jacks (on the rear: on the front it has none, ADR 0041)
            for (pic, x, y, _) in s.jack_sprites(di, None) {
                if let Some(l) = &s.jack_pics[pic] {
                    draw(&mut pm, l, (x + l.x, y + l.y, l.w, l.h));
                }
            }
        }
        // (the one light, on each device, as in the window)
        s.draw_light(&mut pm, |x, y| ((x * sc + v.x) as f32, (y * sc + v.y) as f32), sc);
        // the cords (none on the front)
        if let Some((cp, x, y)) = s.cord_layer(v, (ww, wh)) {
            pm.draw_pixmap(x, y, cp.as_ref(), &resvg::tiny_skia::PixmapPaint::default(), Transform::identity(), None);
        }
        // the top panel's place
        if let Some(rect) = Rect::from_xywh(0.0, 0.0, ww as f32, top as f32) {
            let mut p = Paint::default();
            p.set_color_rgba8(0x8a, 0x8d, 0x91, 255);
            pm.fill_rect(rect, &p, Transform::identity(), None);
        }
        pm.save_png(&out).unwrap();
        println!("{} devices, scale {sc:.3}, {} racks, {:.0} wide, {:.0} down", s.devs.len(), s.racks, r - l, s.rack_h);
    }

    /// How long a rack face takes to draw, and what in it costs: the whole, then without each of
    /// its textures and filters. Run with --ignored --nocapture.
    #[test]
    #[ignore]
    fn face_time() {
        let mut s = Scene::new();
        s.apply(demo_events());
        s.set_rack(true);
        s.set_rack_room(1450.0, 900.0);
        let opt = text::svg_options();
        for d in s.devs.iter().take(3) {
            let (svg, geo, skin) = face::face(&d.dev, &d.defs, &d.counts, s.rack_w, s.accents, s.side());
            let time = |doc: &str| {
                let t = Instant::now();
                for _ in 0..5 {
                    face::raster(&opt, doc, &skin, 1.7);
                }
                t.elapsed() / 5
            };
            println!("{} {:.0}x{:.0}: {:?}", d.dev.name, geo.w, geo.h, time(&svg));
        }
    }

    /// A face's picture leaves room round it: nothing of the face (its outline's edge reaches a
    /// pixel past it) touches the picture's edge, on the desk or in the rack.
    #[test]
    fn faces_keep_inside_their_pictures() {
        let opt = text::svg_options();
        for rack in [false, true] {
            let mut s = Scene::new();
            s.apply(demo_events());
            s.set_rack(rack);
            s.set_rack_room(1000.0, 900.0);
            for d in &s.devs {
                let (svg, _, skin) = face::face(&d.dev, &d.defs, &d.counts, s.rack_w, s.accents, s.side());
                let pm = face::raster(&opt, &svg, &skin, 1.0).expect("drawn");
                let (w, h) = (pm.width() as usize, pm.height() as usize);
                let alpha = |x: usize, y: usize| pm.data()[(y * w + x) * 4 + 3];
                let edge = (0..w).any(|x| alpha(x, 0) > 0 || alpha(x, h - 1) > 0) || (0..h).any(|y| alpha(0, y) > 0 || alpha(w - 1, y) > 0);
                assert!(!edge, "rack {rack}, {}: drawn up to its picture's edge", d.dev.name);
            }
        }
    }

    /// The demo graph with volumes, as MIXER shows it.
    fn mixer_scene() -> Scene {
        let mut ev = demo_events();
        for id in [10u32, 11, 12, 13, 14] {
            ev.insert(ev.len() - 1, Event::Mix { id, volumes: vec![0.8, 0.8], mute: false });
        }
        // the speakers are the default output
        ev.insert(ev.len() - 1, Event::Setting { key: "default.audio.sink".into(), value: r#"{"name":"Speakers"}"#.into() });
        // PATCHCORD_PIC_SURROUND: an HDMI sink in 5.1 too (ADR 0025)
        if std::env::var_os("PATCHCORD_PIC_SURROUND").is_some() {
            ev.extend(surround_events());
        }
        let mut s = Scene::new();
        s.apply(ev);
        s
    }

    /// A WAVEMAKER, node 90 (ADR 0032): a playing stream of Patchcord's, stereo, at 50%.
    fn wave_events() -> Vec<Event> {
        let mut ev = node_events(90, &[("node.name", "patchcord.wavemaker.1"), ("node.description", "Wavemaker"), ("media.class", "Stream/Output/Audio"), (crate::graph::MADE, crate::graph::WAVEMAKER)], &[("out", "output", "false")], &["FL", "FR"], vec![0.125, 0.125]);
        ev.push(Event::Wave { id: 90, shared: Arc::new(crate::wave::Shared::default()) });
        ev
    }

    /// A program's virtual sink and virtual source (as Easy Effects makes them) are default
    /// output and input to choose, each by its node's own name.
    #[test]
    fn a_programs_virtual_source_is_a_default_input() {
        use crate::pw::{Kind, Props};
        let mut ev = vec![Event::Added { id: 500, kind: Kind::Client, props: [("application.name", "easyeffects")].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Props>() }];
        ev.extend(node_events(501, &[("node.name", "easyeffects_sink"), ("node.description", "Easy Effects Sink"), ("media.class", "Audio/Sink"), ("client.id", "500"), ("node.virtual", "true")], &[("in", "playback", "false"), ("out", "monitor", "true")], &["FL", "FR"], vec![1.0, 1.0]));
        ev.extend(node_events(502, &[("node.name", "easyeffects_source"), ("node.description", "Easy Effects Source"), ("media.class", "Audio/Source/Virtual"), ("client.id", "500"), ("node.virtual", "true")], &[("in", "input", "false"), ("out", "capture", "true")], &["FL", "FR"], vec![1.0, 1.0]));
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        let shown = |output: bool| s.ends(output).into_iter().filter(|e| e.2.starts_with("easyeffects")).map(|e| (e.2, e.3)).collect::<Vec<_>>();
        assert_eq!(shown(false), [("easyeffects_source".to_owned(), "Easy Effects Source".to_owned())]);
        assert_eq!(shown(true), [("easyeffects_sink".to_owned(), "Easy Effects Sink".to_owned())]);
    }

    /// In any rack wide enough for its widest piece, nothing goes past a face's edge: a frame whose
    /// first piece doesn't fit beside the name starts on the next unit (a WAVEMAKER's block went
    /// beside the name anyway, past the edge, in a narrow window).
    #[test]
    fn no_frame_past_its_face_in_a_narrow_rack() {
        let mut ev = demo_events();
        ev.extend(wave_events());
        ev.extend(onair_events());
        ev.extend(ambience_events());
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        for w in (480..=1100).step_by(4) {
            for d in &s.devs {
                let geo = face::geometry(&d.dev, &d.defs, &d.counts, Some(w as f64), true, face::Side::Whole);
                let mut ends: Vec<f64> = geo.groups.iter().filter(|g| g.1 > 0.0).map(|g| g.0 + g.1).collect();
                ends.extend(geo.gens.iter().map(|(_, g)| g.x + face::GEN_W));
                ends.extend(geo.ambs.iter().map(|(_, a)| a.x + face::AMB_W));
                ends.extend(geo.airs.iter().map(|(_, a)| a.x + face::AIR_W));
                for e in ends {
                    assert!(e <= geo.w - 20.0, "{} at {w}: a frame ends at {e:.1}, its face {:.1}", d.dev.name, geo.w);
                }
            }
        }
    }

    /// A frame's name for other programs: as words are written, short names of things kept.
    #[test]
    fn frames_are_named_as_words_are_written() {
        assert_eq!(spoken("BUILT-IN MIC"), "Built-in Mic");
        assert_eq!(spoken("OUTPUT 2"), "Output 2");
        assert_eq!(spoken("HDMI 1 · AUX0"), "HDMI 1 · AUX0");
        assert_eq!(spoken("MONITOR"), "Monitor");
    }

    /// A mono stream WirePlumber spread over two jacks (FL, FR) with one volume: VOLUME, no BAL (it
    /// would do nothing); with a volume a side, BAL.
    #[test]
    fn bal_only_with_a_volume_a_side() {
        for (volumes, bal) in [(vec![0.5], false), (vec![0.5, 0.5], true)] {
            let mut ev = node_events(95, &[("node.name", "mono-app"), ("node.description", "Mono"), ("media.class", "Stream/Output/Audio")], &[("out", "output", "false")], &["FL", "FR"], volumes.clone());
            ev.push(Event::Synced);
            let mut s = Scene::new();
            s.apply(ev);
            let d = s.devs.iter().find(|d| d.dev.groups.iter().any(|g| g.node == 95)).expect("the stream");
            let geo = face::geometry(&d.dev, &d.defs, &d.counts, Some(1600.0), true, face::Side::Whole);
            assert_eq!(geo.mix.first().map(|(_, m)| m.bal.is_some()), Some(bal), "{volumes:?}");
        }
    }

    /// An ON AIR, its input node 92, its input side 94 and its NOTICE node 93 (ADR 0036), one unit.
    fn onair_events() -> Vec<Event> {
        let mut ev = node_events(92, &[("node.name", "patchcord.onair.1"), ("node.description", "Patchcord On Air"), ("media.class", "Audio/Source/Virtual"), ("node.virtual", "true"), ("node.link-group", "patchcord.onair.1"), (crate::graph::MADE, crate::graph::ONAIR), (crate::graph::UNIT, "onair.1")], &[("in", "input", "false"), ("out", "capture", "true")], &["FL", "FR"], vec![1.0, 1.0]);
        ev.extend(node_events(94, &[("node.name", "patchcord.onair.1.in"), ("node.description", "Patchcord On Air Input"), ("media.class", "Stream/Input/Audio"), ("node.link-group", "patchcord.onair.1"), (crate::graph::MADE, crate::graph::ONAIR_IN), (crate::graph::UNIT, "onair.1")], &[("in", "input", "false"), ("out", "monitor", "true")], &["FL", "FR"], vec![1.0, 1.0]));
        ev.extend(node_events(93, &[("node.name", "patchcord.onair.1.notice"), ("node.description", "On Air — Notice"), ("media.class", "Stream/Output/Audio"), (crate::graph::MADE, crate::graph::ONAIR_CLICK), (crate::graph::UNIT, "onair.1")], &[("out", "output", "false")], &["FL", "FR"], vec![0.125, 0.125]));
        ev.push(Event::OnAir { id: 92, n: 1 });
        ev
    }

    /// An ON AIR's inner links (ADR 0036): its input side's monitor into its virtual source, a
    /// channel each, asked for once both have their ports, not again while PipeWire makes them.
    /// The rack's two sides (ADR 0041): the front has the controls and no jacks, no cords to see or
    /// take; the rear the jacks and cords and none of the controls; each device where it was, as
    /// many units high, seen from either.
    #[test]
    fn the_racks_front_has_the_controls_and_its_rear_the_jacks() {
        let mut s = Scene::new();
        s.apply(demo_events());
        s.set_rack(true);
        s.set_rack_room(1200.0, 900.0);
        assert_eq!(s.side(), face::Side::Front);
        assert!(s.cords.iter().any(|c| c.live()), "the demo has cords");
        for _ in 0..60 {
            s.tick(1.0 / 60.0, None, None, false);
        }
        let front: Vec<(f64, f64)> = s.devs.iter().map(|d| (d.y, d.geo.h)).collect();
        assert!(s.devs.iter().all(|d| d.geo.jacks.is_empty()), "no jacks on the front");
        assert!(s.devs.iter().any(|d| !d.geo.meters.is_empty()), "its meters on the front");
        assert!(!s.cords_shown());
        let (x, y) = (s.cords[0].a.x as f64, s.cords[0].a.y as f64);
        assert_eq!(s.plug_at(x, y), None, "no plug to take on the front");

        s.set_rear(true);
        assert_eq!(s.side(), face::Side::Rear);
        assert!(s.cords_shown());
        for d in &s.devs {
            assert_eq!(d.geo.jacks.len(), d.defs.len(), "{}: its jacks on the rear", d.dev.name);
            assert!(d.geo.mix.is_empty() && d.geo.meters.is_empty() && d.geo.profile.is_none() && d.geo.remove.is_none(), "{}: no controls on the rear", d.dev.name);
        }
        let rear: Vec<(f64, f64)> = s.devs.iter().map(|d| (d.y, d.geo.h)).collect();
        assert_eq!(front, rear, "each device where it was, as high");
        // and back: the cords are still there, at rest
        s.set_rear(false);
        assert!(s.cords.iter().any(|c| c.live()));
    }

    /// Each side shows only what it has (docs/design/naming, N4): on the rear every frame has its
    /// jacks (a surround node's MASTER, which has no ports, isn't there), and the frames are named
    /// by their ports as on the front (the rear keeps a group's volume to name it, unlaid).
    #[test]
    fn the_rear_has_only_frames_with_jacks() {
        let mut ev = surround_events();
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        s.set_rack(true);
        s.set_rear(true);
        s.set_rack_room(1200.0, 900.0);
        let d = &s.devs[0];
        for (gi, g) in d.dev.groups.iter().enumerate() {
            let placed = d.geo.groups[gi].1 > 0.0;
            let jacks = d.defs.iter().any(|j| j.group == gi);
            assert_eq!(placed, jacks, "{}: on the rear only with its jacks", g.label);
        }
        assert!(d.geo.mix.is_empty() && d.geo.meters.is_empty(), "no controls on the rear");
    }

    /// An ON AIR is named by its own node, whatever ids PipeWire gave its three: its NOTICE and its
    /// input side numbered before it (as live) once named it "On Air — Notice".
    #[test]
    fn a_unit_is_named_by_its_own_node() {
        let mut ev = node_events(100, &[("node.name", "patchcord.onair.1.notice"), ("node.description", "On Air — Notice"), ("media.class", "Stream/Output/Audio"), (crate::graph::MADE, crate::graph::ONAIR_CLICK), (crate::graph::UNIT, "onair.1")], &[("out", "output", "false")], &["FL", "FR"], vec![1.0, 1.0]);
        ev.extend(node_events(110, &[("node.name", "patchcord.onair.1.in"), ("node.description", "Patchcord On Air Input"), ("media.class", "Stream/Input/Audio"), ("node.link-group", "patchcord.onair.1"), (crate::graph::MADE, crate::graph::ONAIR_IN), (crate::graph::UNIT, "onair.1")], &[("in", "input", "false"), ("out", "monitor", "true")], &["FL", "FR"], vec![1.0, 1.0]));
        ev.extend(node_events(157, &[("node.name", "patchcord.onair.1"), ("node.description", "Patchcord On Air"), ("media.class", "Audio/Source/Virtual"), ("node.link-group", "patchcord.onair.1"), (crate::graph::MADE, crate::graph::ONAIR), (crate::graph::UNIT, "onair.1")], &[("in", "input", "false"), ("out", "capture", "true")], &["FL", "FR"], vec![1.0, 1.0]));
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        let names: Vec<&str> = s.devs.iter().map(|d| d.dev.name.as_str()).collect();
        assert_eq!(names, ["On Air"]);
    }

    #[test]
    fn an_on_airs_input_side_is_linked_into_it() {
        use crate::pw::{Kind, Props};
        let props = |kv: &[(&str, &str)]| kv.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Props>();
        let node = |id: u32, kv: &[(&str, &str)]| vec![Event::Added { id, kind: Kind::Node, props: props(kv) }, Event::Info { id, props: props(kv), state: Some("idle") }];
        let port = |id: u32, node: u32, dir: &str, name: &str, ch: &str, mon: &str| Event::Added { id, kind: Kind::Port, props: props(&[("node.id", &node.to_string()), ("port.direction", dir), ("port.name", name), ("audio.channel", ch), ("port.monitor", mon), ("format.dsp", "32 bit float mono audio")]) };
        let mut ev = node(92, &[("node.name", "patchcord.onair.1"), ("media.class", "Audio/Source/Virtual"), (crate::graph::MADE, crate::graph::ONAIR), (crate::graph::UNIT, "onair.1")]);
        ev.extend(node(94, &[("node.name", "patchcord.onair.1.in"), ("media.class", "Stream/Input/Audio"), (crate::graph::MADE, crate::graph::ONAIR_IN), (crate::graph::UNIT, "onair.1")]));
        ev.extend([port(9201, 92, "in", "input_FL", "FL", "false"), port(9202, 92, "in", "input_FR", "FR", "false"), port(9401, 94, "out", "monitor_FL", "FL", "true"), port(9402, 94, "out", "monitor_FR", "FR", "true"), Event::Synced]);
        let mut s = Scene::new();
        s.apply(ev);
        let asked = |s: &Scene| s.outbox.iter().filter_map(|c| if let Cmd::Link { out_port, in_port, .. } = c { Some((*out_port, *in_port)) } else { None }).collect::<Vec<_>>();
        assert_eq!(asked(&s), [(9401, 9201), (9402, 9202)], "its monitor into its virtual source, channel by channel");
        s.outbox.clear();
        s.apply([Event::Synced]);
        assert!(asked(&s).is_empty(), "not asked again while PipeWire makes them");
    }

    /// An ON AIR (ADR 0036): its input and its NOTICE one device (VIRTUAL INPUT, black), its frames
    /// TX and NOTICE, its block after TX's IN, its key and REMOVE under its screen; TALK puts it on air
    /// and TAIL keeps it a moment after; OPEN keeps it on; REMOVE takes it away by its input.
    #[test]
    fn an_on_air_is_a_unit_of_two_nodes() {
        let mut ev = onair_events();
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        let di = s.devs.iter().position(|d| d.dev.groups.iter().any(|g| g.node == 92)).expect("the ON AIR");
        let d = &s.devs[di];
        assert_eq!((d.dev.kind, d.dev.finish, d.dev.name.as_str()), ("VIRTUAL INPUT", crate::graph::Finish::OnAir, "On Air"), "Patchcord On Air to other programs");
        let labels: Vec<(&str, u32)> = d.dev.groups.iter().map(|g| (g.label.as_str(), g.node)).collect();
        assert_eq!(labels, [("TX", 92), ("TX", 92), ("NOTICE", 93)], "one device: its input's two sides, then its NOTICE");
        // (its input side on no frame of its own: TX's inputs are its, where a microphone goes)
        let ins: Vec<u32> = d.dev.groups[0].ports.iter().map(|p| p.node).collect();
        assert_eq!(ins, [94, 94], "TX's IN is the input side's inputs (one filter to WirePlumber)");
        assert!(d.dev.groups[0].onair && d.dev.groups[1].mix.as_ref().is_some_and(|m| m.gain), "GAIN on what apps record");
        let geo = face::geometry(&d.dev, &d.defs, &d.counts, Some(1600.0), true, face::Side::Whole);
        let (gi, a) = geo.airs[0];
        assert_eq!(gi, 0);
        assert!(a.x > geo.groups[0].0 && a.x < geo.groups[1].0, "its block between IN and OUT");
        assert!(geo.hotkey.is_some() && geo.remove.is_some());
        let (ni, note) = geo.notes[0];
        assert!(ni == 2 && note.x < geo.groups[2].0, "NOTICE's switch before its OUT");
        let (x, y) = (s.devs[di].x, s.devs[di].y);
        s.devs[di].geo = geo.clone();
        // SQUELCH on NOTICE's switch: chosen, and tried
        assert_eq!(s.note_at(x + note.sound.x + 30.0, y + note.y + note.sound.ys[1]), Some((92, 1)));
        s.set_air_sound(92, 1);
        assert!(matches!(s.outbox.last(), Some(Cmd::OnAirSound { node: 92, sound: 1 })));
        let [tx, ty, tw, th] = a.talk;
        let (node, _, hit) = s.air_at(x + tx + tw / 2.0, y + a.y + ty + th / 2.0).expect("TALK");
        assert_eq!((node, hit), (92, face::AirHit::Talk));
        // (it starts in OPEN, on air: PTT for TALK)
        assert!(s.onair[&92].gate.open, "OPEN to start: on air");
        s.set_air_mode(92, 1);
        s.outbox.clear();
        s.air_talk(92, true);
        assert!(matches!(s.outbox.last(), Some(Cmd::OnAirGate { node: 92, open: true, click: true })));
        s.air_talk(92, false);
        assert!(s.onair[&92].gate.open && s.air_due().is_some(), "TAIL keeps it on air a moment");
        s.set_air_mode(92, 0);
        assert!(s.onair[&92].gate.open && s.air_due().is_none(), "OPEN: on air");
        s.outbox.clear();
        s.remove_unit(di);
        let gone: Vec<u32> = s.outbox.iter().filter_map(|c| if let Cmd::Destroy(n) = c { Some(*n) } else { None }).collect();
        assert_eq!(gone, [92], "by its input: its NOTICE goes with it");
    }

    /// An AMBIENCE, node 91 (ADR 0034): a playing stream of Patchcord's, stereo, at 50%.
    fn ambience_events() -> Vec<Event> {
        let mut ev = node_events(91, &[("node.name", "patchcord.ambience.1"), ("node.description", "Ambience"), ("media.class", "Stream/Output/Audio"), (crate::graph::MADE, crate::graph::AMBIENCE)], &[("out", "output", "false")], &["FL", "FR"], vec![0.125, 0.125]);
        ev.push(Event::Ambience { id: 91, shared: Arc::new(crate::ambience::Shared::default()) });
        ev
    }

    /// An AMBIENCE (ADR 0034): known by its mark, a unit of its own (black, GENERATOR), its frame
    /// NATURE, stereo with VOLUME and BAL, its block before its OUT; its lever and knobs do what
    /// they say, its VOLUME is PipeWire's, REMOVE takes it away.
    #[test]
    fn an_ambience_is_a_unit_of_its_own() {
        let mut ev = ambience_events();
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        let di = s.devs.iter().position(|d| d.dev.groups.iter().any(|g| g.node == 91)).expect("the AMBIENCE");
        let d = &s.devs[di];
        assert_eq!((d.dev.kind, d.dev.finish), ("GENERATOR", crate::graph::Finish::Ambience));
        let g = &d.dev.groups[0];
        assert_eq!(g.label, "NATURE");
        assert!(g.ambience && g.stereo && g.mix.as_ref().is_some_and(|m| !m.gain), "stereo, VOLUME (not GAIN)");
        let geo = face::geometry(&d.dev, &d.defs, &d.counts, Some(1600.0), true, face::Side::Whole);
        let (_, a) = geo.ambs[0];
        assert!(a.x < geo.groups[0].0, "its block before its OUT");
        assert!(geo.remove.is_some());
        let (x, y) = (s.devs[di].x, s.devs[di].y);
        s.devs[di].geo = geo.clone();
        // RAIN's position on the switch, then INTENSITY's knob
        let (node, _, hit) = s.amb_at(x + a.scene.x + 30.0, y + a.y + a.scene.ys[2]).expect("a position");
        assert_eq!(hit, face::AmbHit::Scene(2));
        s.set_amb_scene(node, 2);
        assert_eq!(s.ambiences[&91].scene(), 2);
        let (_, _, hit) = s.amb_at(x + a.knobs[0].0, y + a.y + a.knobs[0].1).expect("a knob");
        assert_eq!(hit, face::AmbHit::Knob(0));
        s.set_amb_knob(node, 0, 0.8);
        assert_eq!(s.ambiences[&91].knob_text(0), "80%");
        // its VOLUME is PipeWire's, as any stream's: both sides
        s.set_volume((di, 0), 0.5);
        assert!(s.outbox.iter().any(|c| matches!(c, Cmd::SetMix { node: 91, volumes, .. } if volumes.len() == 2)));
        s.remove_unit(di);
        assert!(s.outbox.iter().any(|c| matches!(c, Cmd::Destroy(91))));
    }

    /// A WAVEMAKER (ADR 0032): known by its mark, a unit of its own (black, GENERATOR), its frame
    /// TONE with VOLUME (not GAIN), its block before its OUT; a value round FREQ, RANGE, WAVE and
    /// REMOVE do what they say.
    #[test]
    fn a_wavemaker_is_a_unit_of_its_own() {
        let mut ev = wave_events();
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        let di = s.devs.iter().position(|d| d.dev.groups.iter().any(|g| g.node == 90)).expect("the WAVEMAKER");
        let d = &s.devs[di];
        assert_eq!((d.dev.kind, d.dev.finish), ("GENERATOR", crate::graph::Finish::Wavemaker));
        let g = &d.dev.groups[0];
        assert_eq!(g.label, "TONE");
        assert!(g.wave && g.mix.as_ref().is_some_and(|m| !m.gain), "VOLUME, not GAIN");
        let geo = face::geometry(&d.dev, &d.defs, &d.counts, Some(1600.0), true, face::Side::Whole);
        let (_, gg) = geo.gens[0];
        assert!(gg.x < geo.groups[0].0, "its block before its OUT");
        assert!(geo.remove.is_some());
        let (x, y) = (s.devs[di].x, s.devs[di].y);
        s.devs[di].geo = geo.clone();
        // the 1.4k round the knob (200 Hz–2 kHz)
        let (hz, a) = crate::wave::stops(1)[3];
        let (sx, sy) = (gg.knob.0 + 26.0 * a.to_radians().sin() + 6.0, gg.knob.1 - 26.0 * a.to_radians().cos() + gg.y);
        let (node, _, hit) = s.gen_at(x + sx, y + sy).expect("a value");
        assert_eq!(hit, face::GenHit::Stop(3));
        s.set_wave_freq(node, hz);
        assert_eq!(s.waves[&90].freq(), 1400.0);
        s.set_wave_range(node, 2);
        assert_eq!(s.waves[&90].freq(), 200.0, "the decade below: its top");
        s.set_wave_wave(node, 4);
        assert!(!s.waves[&90].pitched());
        // its VOLUME and BAL are PipeWire's, as any stream's: a volume a side
        assert!(s.devs[di].dev.groups[0].balanced(), "stereo with a volume a side: BAL");
        s.set_volume((di, 0), 0.5);
        assert!(s.outbox.iter().any(|c| matches!(c, Cmd::SetMix { node: 90, volumes, .. } if volumes == &[0.125, 0.125])));
        s.remove_unit(di);
        assert!(s.outbox.iter().any(|c| matches!(c, Cmd::Destroy(90))));
    }

    /// A card in Pro Audio with two HDMI sinks of eight AUX channels: on the rack HDMI 0's frames
    /// before HDMI 1's whatever their node ids, and in MIXER a module for each.
    #[test]
    fn a_pro_audio_card_with_two_sinks() {
        use crate::pw::{Kind, Props};
        let props = |kv: &[(&str, &str)]| kv.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Props>();
        let aux = ["AUX0", "AUX1", "AUX2", "AUX3", "AUX4", "AUX5", "AUX6", "AUX7"];
        let dp = props(&[("device.name", "alsa_card.pci-0000_63_00.1"), ("device.description", "Radeon High Definition Audio Controller"), ("media.class", "Audio/Device"), ("device.api", "alsa")]);
        let mut ev = vec![Event::Added { id: 46, kind: Kind::Device, props: dp.clone() }, Event::Info { id: 46, props: dp, state: None }];
        // (HDMI 1 has the lower id, as PipeWire gave it)
        for (id, nick, dev) in [(37u32, "HDMI 1", "1"), (463, "HDMI 0", "0")] {
            let name = format!("alsa_output.pci-0000_63_00.1.pro-output-{dev}");
            ev.extend(node_events(id, &[("node.name", &name), ("node.description", "Radeon Pro"), ("node.nick", nick), ("media.class", "Audio/Sink"), ("device.id", "46"), ("card.profile.device", dev)], &[("in", "playback", "false"), ("out", "monitor", "true")], &aux, vec![1.0; 8]));
        }
        ev.push(Event::Synced);
        let mut s = Scene::new();
        s.apply(ev);
        let d = s.devs.iter().find(|d| d.dev.groups.iter().any(|g| g.node == 37)).expect("the card");
        let masters: Vec<u32> = d.dev.groups.iter().filter(|g| g.part.as_deref() == Some(crate::graph::MASTER)).map(|g| g.node).collect();
        assert_eq!(masters, [463, 37], "HDMI 0 first");
        let mut m = super::super::mixer::Mixer::new(true);
        let mods: Vec<u32> = m.modules(&s).iter().filter_map(|md| md.strips.first()).filter(|st| st.surround).map(|st| st.node).collect();
        assert_eq!(mods, [463, 37], "a module for each sink, HDMI 0 first");
    }

    /// MIXER and a surround node (ADR 0026): one strip, its MASTER, VOLUME with SPLIT; SPLIT
    /// opens its parts beside it in the same module, its block then MASTER, a part's its name,
    /// no MUTE on a part, a pair's own SPLIT.
    #[test]
    fn a_surround_node_in_mixer_opens_its_parts() {
        use super::super::mixer::Mixer;
        let mut ev = demo_events();
        ev.splice(ev.len() - 1..ev.len() - 1, surround_events());
        let mut s = Scene::new();
        s.apply(ev);
        let mut m = Mixer::new(true);
        let find = |mods: &[super::super::mixer::Module]| mods.iter().find(|md| md.strips.first().is_some_and(|st| st.node == 30)).cloned().expect("the sink's module");
        let closed = find(m.modules(&s));
        assert_eq!(closed.strips.len(), 1);
        assert!(closed.strips[0].surround && !closed.strips[0].open);
        assert_eq!(Mixer::block(&closed.strips[0]), ("VOLUME".to_owned(), vec!["CUE", "MUTE", "SPLIT"]));
        m.split(&mut s, closed.strips[0].at);
        let open = find(m.modules(&s));
        let blocks: Vec<(String, Vec<&str>)> = open.strips.iter().map(Mixer::block).collect();
        let names: Vec<&str> = blocks.iter().map(|b| b.0.as_str()).collect();
        assert_eq!(names, ["MASTER", "FRONT", "REAR", "CENTER", "LFE"]);
        assert_eq!(blocks[1].1, ["CUE", "SPLIT"], "a pair: no MUTE, its own SPLIT");
        assert_eq!(blocks[3].1, ["CUE"], "a mono part");
        assert!(open.w > closed.w * 4.0, "as wide as its strips");
        // a part's fader sets its channels only
        let front = open.strips[1].at;
        s.set_volume(front, 0.5);
        let sent = s.outbox.iter().rev().find_map(|c| match c {
            Cmd::SetMix { node: 30, volumes, master: None, .. } => Some(volumes.clone()),
            _ => None,
        });
        // (PipeWire's volumes are cubic: 50% is 0.125)
        assert_eq!(sent, Some(vec![0.125, 0.125, 0.512, 0.512, 1.0, 0.343]));
    }

    /// MIXER: the groups in a console's order (inputs, apps, outputs), a module a strip;
    /// an app's PLAY ON keys are its links.
    #[test]
    fn the_mixer_is_a_console_of_strips_and_its_keys_are_the_links() {
        use super::super::mixer::{Role, Section};
        let s = mixer_scene();
        let mut m = super::super::mixer::Mixer::new(true);
        let mods = m.modules(&s);
        let names: Vec<(Section, &str)> = mods.iter().map(|m| (m.section, m.name.as_str())).collect();
        assert!(mods.windows(2).all(|w| w[0].section <= w[1].section), "{names:?}");
        assert!(names.contains(&(Section::Inputs, "MICROPHONE")) && names.contains(&(Section::Outputs, "SPEAKERS")) && names.contains(&(Section::Apps, "MUSIC PLAYER")), "{names:?}");
        // the default output among the outputs, MAIN lit on it
        assert!(mods.iter().find(|m| m.section == Section::Outputs && m.name == "SPEAKERS").is_some_and(|m| m.strips[0].main));
        assert!(mods.iter().all(|m| m.strips.len() <= 1));
        let strip = |dev: &str| mods.iter().find(|m| m.name == dev).and_then(|m| m.strips.first()).expect(dev);
        // the music player plays into the speakers: its key to them is lit; the browser's isn't
        let music = strip("MUSIC PLAYER");
        assert_eq!(music.targets.iter().map(|t| (t.label.as_str(), t.lit)).collect::<Vec<_>>(), vec![("SPEAKERS", true)]);
        assert!(strip("BROWSER").targets.iter().all(|t| !t.lit));
        // one place to play on: the one output
        assert_eq!(strip("BROWSER").targets.len(), 1);
        // a recorder's keys are the sources
        assert_eq!(strip("RECORDER").targets.iter().map(|t| t.label.as_str()).collect::<Vec<_>>(), vec!["MICROPHONE"]);
        // one app on several streams: a module each, side by side, what records first
        let meeting: Vec<Role> = mods.iter().filter(|m| m.name == "MEETING").map(|m| m.strips[0].role).collect();
        assert_eq!(meeting, vec![Role::Rec, Role::Play, Role::Play, Role::Play]);
    }

    /// A split fader moves its own channel only: the other stays where it is.
    #[test]
    fn one_channel_of_a_split_fader_leaves_the_other_where_it_is() {
        let mut s = mixer_scene();
        let at = (s.devs.iter().position(|d| d.dev.name == "Speakers").expect("speakers"), 0);
        // (the made-up graph's ports say no channel: a stereo pair here)
        s.devs[at.0].dev.groups[at.1].stereo = true;
        let lr = |s: &Scene| {
            let (v, b, _) = s.devs[at.0].mix(at.1).expect("a volume");
            [if b > 0.0 { v * (1.0 - b) } else { v }, if b < 0.0 { v * (1.0 + b) } else { v }]
        };
        s.set_channels(at, 0.8, 0.53);
        for l in [0.81, 0.97, 1.13, 0.6, 0.4, 0.77] {
            let r = lr(&s)[1];
            s.set_channels(at, l, r);
            let now = lr(&s);
            assert!((now[0] - l).abs() < 1e-9 && (now[1] - 0.53).abs() < 1e-9, "{l}: {now:?}");
        }
    }

    /// PLAY ON's links: L to L and R to R, and only there takes the old ones away, as one step.
    #[test]
    fn a_play_on_key_links_l_to_l_and_takes_the_old_links_away() {
        let mut s = mixer_scene();
        let at = |s: &Scene, name: &str| (s.devs.iter().position(|d| d.dev.name == name).expect(name), 0);
        let (browser, music, speakers) = (at(&s, "Browser"), at(&s, "Music player"), at(&s, "Speakers"));
        s.outbox.clear();
        s.reroute(&[(browser, speakers)], &[(music, speakers)]);
        let links: Vec<(u32, u32)> = s.outbox.iter().filter_map(|c| if let Cmd::Link { out_port, in_port, .. } = c { Some((*out_port, *in_port)) } else { None }).collect();
        let unlinks: Vec<u32> = s.outbox.iter().filter_map(|c| if let Cmd::Unlink(id) = c { Some(*id) } else { None }).collect();
        assert_eq!(links, vec![(1007, 1001), (1008, 1002)]);
        assert_eq!(unlinks, vec![500, 501]);
        assert!(s.undo());
    }

    /// MIXER without PipeWire: PATCHCORD_PIC=out.png [PATCHCORD_PIC_SIZE=WxH]. Run with --ignored.
    #[test]
    #[ignore]
    fn mixer_picture() {
        let Ok(out) = std::env::var("PATCHCORD_PIC") else { return };
        let (w, h) = std::env::var("PATCHCORD_PIC_SIZE").ok().and_then(|v| v.split_once('x').and_then(|(a, b)| Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?)))).unwrap_or((1700, 640));
        let mut s = mixer_scene();
        let mut m = super::super::mixer::Mixer::new(true);
        // PATCHCORD_PIC_SURROUND_OPEN: its parts open (SPLIT on its MASTER, ADR 0026)
        if std::env::var_os("PATCHCORD_PIC_SURROUND_OPEN").is_some() {
            let masters: Vec<(usize, usize)> = s.devs.iter().enumerate().flat_map(|(di, d)| d.dev.groups.iter().enumerate().filter(|(_, g)| g.part.as_deref() == Some(crate::graph::MASTER)).map(move |(gi, _)| (di, gi))).collect();
            for at in masters {
                m.split(&mut s, at);
            }
        }
        let mut panel = super::super::panel::Panel::new(super::super::panel::State { rack: false, engine: false, mixer: true, locked: false, align: true, cables: 0, lcd: ["NO PRESET".into(), String::new()], defaults: ["Speakers".into(), "Microphone".into()], cue_led: false, cue_level: 70, hidden: 0, flow: true, rear: false, pressed: None, more: false });
        let pm = crate::shot::compose_mixer(&mut m, &s, (w, h), 2.0, &mut panel);
        pm.save_png(out).expect("written");
    }
}
