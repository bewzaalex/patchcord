//! MIMIC, voice effects Patchcord makes itself: characters to choose, not effects to set up. A
//! node of Patchcord's own (`pw_filter`, `pw.rs`), stereo in and out, each side through the same
//! character. This is its sound and its settings, apart from PipeWire, so `cargo test` can play
//! sound through it.
//!
//! Twenty characters in five groups of four (`GROUPS`, `PRESETS`), each made of filters, drive,
//! delay and pitch:
//! - STUDIO: BROADCAST (warmth, a compressor, a de-esser), CLEAR (lows cut, 2–4 kHz up, a light
//!   compressor), WHISPER (the pitch taken away: noise through bands that follow the voice), ANON
//!   (the pitch down a little, muffled);
//! - LINE: PHONE (300 Hz … 3.4 kHz, a little line noise and drive), RADIO (narrower, driven hard,
//!   a hiss), MEGAPHONE (a horn's resonance, overdriven), INTERCOM (a tank's: overdriven, static,
//!   the engine under it);
//! - SPACE: ROOM, HALL, CAVE, STADIUM (a reverb of rising size; STADIUM a slap echo too);
//! - CREATURE: ROBOT (ring modulation), GIANT and CHIPMUNK (the pitch down, up), MONSTER (down,
//!   and a growl);
//! - RETRO: GRAMOPHONE (a narrow band, a horn's colour, crackle), VINYL (crackle, a mild band),
//!   CASSETTE (wow and flutter, the highs gone, a hiss), 8-BIT (fewer bits, a lower rate).
//!
//! Its knobs, the same for every character: AMOUNT (a hint … a caricature), CHARACTER (one knob of
//! the character's own, `CHARACTERS`: RADIO's NOISE, CAVE's DECAY…), MIX (DRY … WET).
//!
//! The pitch is moved by a delay line read faster or slower, two taps half a window apart, each
//! faded in and out (no crate). A character switched fades: the voice goes dry for a moment, then
//! into the new one; the end is rounded off under full scale. BYPASS gives the voice as it came
//! in, faded over 20 ms both ways.
//!
//! The real-time side (`Dsp::run`) never allocates, locks or waits: the settings come in as
//! atomics, its delay lines are made with it.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::Relaxed};

use crate::dsp::{Allpass, Comb, Delay, Rng, Svf, SvfK, soft};

/// The groups, as GROUP's switch names them (top to bottom).
pub const GROUPS: [&str; 5] = ["STUDIO", "LINE", "SPACE", "CREATURE", "RETRO"];
/// Each group's characters, as PRESET's window lists them.
pub const PRESETS: [[&str; 4]; 5] = [
    ["BROADCAST", "CLEAR", "WHISPER", "ANON"],
    ["PHONE", "RADIO", "MEGAPHONE", "INTERCOM"],
    ["ROOM", "HALL", "CAVE", "STADIUM"],
    ["ROBOT", "GIANT", "CHIPMUNK", "MONSTER"],
    ["GRAMOPHONE", "VINYL", "CASSETTE", "8-BIT"],
];
/// Its knobs (`Shared::knob`'s index), what their ends mean (CHARACTER's are the character's
/// own), and where they start.
pub const KNOBS: [&str; 3] = ["AMOUNT", "CHARACTER", "MIX"];
pub const KNOB_ENDS: [(&str, &str); 3] = [("HINT", "MAX"), ("", ""), ("DRY", "WET")];
pub const KNOB_DEFAULTS: [f32; 3] = [0.6, 0.5, 1.0];

/// How CHARACTER's value is said: not at all (the character has no use for it), in %, or in its
/// own unit from one end to the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Says {
    Nothing,
    Pct,
    /// dB up
    Db(f32, f32),
    /// semitones, whole
    St(f32, f32),
    /// a frequency, evenly on a log scale
    Hz(f32, f32),
    Secs(f32, f32),
    Ms(f32, f32),
    /// bits, whole
    Bits(f32, f32),
}

/// What CHARACTER does in a character: its name (under the knob), its ends, how its value is said.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Character {
    pub name: &'static str,
    pub ends: (&'static str, &'static str),
    pub says: Says,
}

const fn ch(name: &'static str, lo: &'static str, hi: &'static str, says: Says) -> Character {
    Character { name, ends: (lo, hi), says }
}

/// CHARACTER in each character (`PRESETS` row by row).
pub const CHARACTERS: [Character; 20] = [
    ch("WARMTH", "THIN", "WARM", Says::Pct),
    ch("PRESENCE", "SOFT", "CRISP", Says::Db(0.0, 12.0)),
    ch("BREATH", "DARK", "AIRY", Says::Pct),
    ch("PITCH", "LOW", "HIGH", Says::St(-6.0, -2.0)),
    ch("LINE", "GOOD", "BAD", Says::Pct),
    ch("NOISE", "CLEAN", "HISS", Says::Pct),
    ch("HORN", "LOW", "HIGH", Says::Hz(800.0, 2200.0)),
    ch("ENGINE", "QUIET", "LOUD", Says::Pct),
    ch("SIZE", "SMALL", "BIG", Says::Pct),
    ch("SIZE", "SMALL", "BIG", Says::Pct),
    ch("DECAY", "SHORT", "LONG", Says::Secs(1.5, 6.0)),
    ch("ECHO", "NEAR", "FAR", Says::Ms(150.0, 450.0)),
    ch("PITCH", "LOW", "HIGH", Says::Hz(30.0, 300.0)),
    ch("PITCH", "LOW", "HIGH", Says::St(-12.0, -3.0)),
    ch("PITCH", "LOW", "HIGH", Says::St(3.0, 12.0)),
    ch("PITCH", "LOW", "HIGH", Says::St(-12.0, -4.0)),
    ch("WEAR", "NEW", "WORN", Says::Pct),
    ch("CRACKLE", "CLEAN", "DUSTY", Says::Pct),
    ch("WOW", "LIGHT", "HEAVY", Says::Pct),
    ch("BITS", "3", "12", Says::Bits(3.0, 12.0)),
];

impl Says {
    /// CHARACTER's value at `v` (0…1 of its way), in its unit.
    pub fn value(self, v: f32) -> f32 {
        let v = v.clamp(0.0, 1.0);
        match self {
            Says::Nothing => 0.0,
            Says::Pct => v * 100.0,
            Says::Hz(lo, hi) => lo * (hi / lo).powf(v),
            Says::St(lo, hi) | Says::Bits(lo, hi) => (lo + (hi - lo) * v).round(),
            Says::Db(lo, hi) | Says::Secs(lo, hi) | Says::Ms(lo, hi) => lo + (hi - lo) * v,
        }
    }

    /// As under the knob and on the screen: 40%, +6 dB, −5 st, 1.5 kHz, 3.8 s, 8 (bits); a dash
    /// where it does nothing.
    pub fn text(self, v: f32) -> String {
        let x = self.value(v);
        let signed = |x: f32| if x < 0.0 { format!("−{:.0}", -x) } else { format!("+{x:.0}") };
        match self {
            Says::Nothing => "—".to_owned(),
            Says::Pct => format!("{x:.0}%"),
            Says::Db(..) => format!("{} dB", signed(x)),
            Says::St(..) => format!("{} st", signed(x)),
            Says::Hz(..) if x >= 1000.0 => format!("{:.1} kHz", x / 1000.0),
            Says::Hz(..) => format!("{x:.0} Hz"),
            Says::Secs(..) => format!("{x:.1} s"),
            Says::Ms(..) => format!("{x:.0} ms"),
            Says::Bits(..) => format!("{x:.0}"),
        }
    }
}

/// What the face and the real-time side share.
pub struct Shared {
    group: AtomicU8,
    preset: AtomicU8,
    knobs: [AtomicU32; 3],
    bypass: AtomicBool,
}

impl Default for Shared {
    /// LINE · RADIO (heard at once for what it is), its knobs as they start.
    fn default() -> Self {
        Shared { group: AtomicU8::new(1), preset: AtomicU8::new(1), knobs: KNOB_DEFAULTS.map(|v| AtomicU32::new(v.to_bits())), bypass: AtomicBool::new(false) }
    }
}

impl Shared {
    /// GROUP (`GROUPS`' index).
    pub fn group(&self) -> usize {
        (self.group.load(Relaxed) as usize).min(GROUPS.len() - 1)
    }
    pub fn set_group(&self, k: usize) {
        self.group.store(k.min(GROUPS.len() - 1) as u8, Relaxed);
    }
    /// BYPASS: the voice as it came in (off as it starts).
    pub fn bypass(&self) -> bool {
        self.bypass.load(Relaxed)
    }
    pub fn set_bypass(&self, on: bool) {
        self.bypass.store(on, Relaxed);
    }
    /// PRESET within its group (0…3): it stays where it is when GROUP moves.
    pub fn preset(&self) -> usize {
        (self.preset.load(Relaxed) as usize).min(3)
    }
    pub fn set_preset(&self, k: usize) {
        self.preset.store(k.min(3) as u8, Relaxed);
    }
    /// The character (0…19: `PRESETS` row by row).
    pub fn voice(&self) -> usize {
        self.group() * 4 + self.preset()
    }
    /// Its name: RADIO.
    pub fn voice_name(&self) -> &'static str {
        PRESETS[self.group()][self.preset()]
    }
    /// What CHARACTER does in it.
    pub fn character(&self) -> Character {
        CHARACTERS[self.voice()]
    }
    /// A knob, 0…1 of its way.
    pub fn knob(&self, k: usize) -> f32 {
        f32::from_bits(self.knobs[k.min(2)].load(Relaxed))
    }
    pub fn set_knob(&self, k: usize, v: f32) {
        self.knobs[k.min(2)].store(v.clamp(0.0, 1.0).to_bits(), Relaxed);
    }
    /// What a knob is at, as its value on the screen: 60%; CHARACTER in its own unit (40%, −5 st),
    /// a dash where it does nothing.
    pub fn knob_text(&self, k: usize) -> String {
        match k {
            1 => self.character().says.text(self.knob(1)),
            _ => format!("{:.0}%", self.knob(k) * 100.0),
        }
    }
    /// What a knob says under it: its value (40%), CHARACTER's a dash where it does nothing (its
    /// name, NOISE, is over it on the band: `heading`).
    pub fn knob_label(&self, k: usize) -> String {
        match k {
            1 if self.character().says == Says::Nothing => "—".to_owned(),
            _ => self.knob_text(k),
        }
    }
    /// CHARACTER's name on the band: what it does in this character (NOISE), CHARACTER where it
    /// does nothing.
    pub fn heading(&self) -> &'static str {
        let c = self.character();
        if c.says == Says::Nothing { KNOBS[1] } else { c.name }
    }
}

/// The reverb's echoes (Freeverb's lengths at 44.1 kHz), its diffusers, and how much longer the
/// right side's are: the two sides' space a little apart.
const COMBS: [usize; 6] = [1116, 1188, 1277, 1356, 1422, 1491];
const APS: [usize; 2] = [556, 441];
const SPREAD: usize = 23;
/// The longest a space grows to (STADIUM's), times Freeverb's lengths.
const SIZE_MAX: f32 = 2.4;
/// The vocoder's bands (WHISPER), from 300 Hz to 6.4 kHz.
const BANDS: usize = 8;
/// INTERCOM's tracks' clank against the engine's growl: under it, a clatter in it (at 0.2, ringing
/// high and long, it jingled over the engine).
const CLANK: f32 = 0.4;
/// The pitch shifter's window: how far its taps go back (40 ms at 48 kHz).
const WINDOW_S: f32 = 0.04;
/// The longest delay a side keeps for its pitch and wow (samples), and for STADIUM's echo.
const LINE: usize = 4096;
const ECHO: usize = 32_768;
/// Parameters are worked out again every so many samples.
const CHUNK: usize = 64;

/// What a character does, worked out for a few samples from AMOUNT (`a`) and CHARACTER (`c`).
#[derive(Clone, Copy, Default)]
struct P {
    /// its filters, in the order the character uses them, and their gains
    k: [SvfK; 6],
    g: [f32; 4],
    /// the pitch's ratio (1: as it is) and the shifter's window (samples)
    ratio: f32,
    win: f32,
    drive: f32,
    /// a hiss under it
    noise: f32,
    /// the level out, so the characters are about as loud
    trim: f32,
    /// the compressor: from where, how hard, how fast it follows (attack, release)
    thr: f32,
    ratio_c: f32,
    att: f32,
    rel: f32,
    /// the space: its echoes' lengths, feedback, damping, how much of it; STADIUM's slap
    lens: [usize; 6],
    fb: f32,
    damp: f32,
    send: f32,
    echo: f32,
    /// quantising (levels a side of 0) and holding a sample for so many
    levels: f32,
    hold: u32,
    /// a ring's or a wow's speed (a phase a sample), a wow's depth (samples)
    rate: f32,
    depth: f32,
    /// crackles a second, how loud
    crackle: f32,
    crack_amp: f32,
    /// INTERCOM's tracks: clanks a second; the rate (its engine's knock and whines need it)
    clank: f32,
    fs: f32,
    /// the vocoder's bands, each band's noise's gain, its envelope's speed
    bands: [SvfK; BANDS],
    tilt: [f32; BANDS],
    env: f32,
}

/// dB as a gain.
fn db(x: f32) -> f32 {
    10f32.powf(x / 20.0)
}

/// A one-pole's coefficient for `secs` at `fs`.
fn follow(secs: f32, fs: f32) -> f32 {
    1.0 - (-1.0 / (secs * fs).max(1.0)).exp()
}

impl P {
    /// Character `v` at AMOUNT `a` and CHARACTER `c` (0…1), at the rate `fs`.
    fn of(v: usize, a: f32, c: f32, fs: f32) -> P {
        let says = CHARACTERS[v.min(19)].says;
        let cv = says.value(c);
        let k = |hz: f32, q: f32| SvfK::new(hz, q, fs);
        let bw = std::f32::consts::FRAC_1_SQRT_2;
        // (AMOUNT from a hint, never nothing, to a caricature)
        let am = 0.2 + 0.8 * a;
        let mut p = P { ratio: 1.0, win: (WINDOW_S * fs).min(LINE as f32 - 8.0), trim: 1.0, att: follow(0.004, fs), rel: follow(0.12, fs), env: follow(0.012, fs), ratio_c: 1.0, thr: 1.0, ..P::default() };
        match v {
            // BROADCAST: the rumble cut, warmth (a low shelf), compressed, de-essed, louder
            0 => {
                p.k = [k(70.0, bw), k(180.0, bw), k(6500.0, 1.5), k(6500.0, bw), k(1.0, bw), k(1.0, bw)];
                p.g = [db(10.0 * c * am), 0.0, 0.0, 0.0];
                (p.thr, p.ratio_c) = (0.08, 1.5 + 5.0 * am);
                p.trim = 1.0 + 1.5 * am;
            }
            // CLEAR: the lows cut (higher as it is more), PRESENCE at 3 kHz, a light compressor
            1 => {
                p.k = [k(90.0 + 160.0 * am, bw), k(3000.0, 0.8), k(1.0, bw), k(1.0, bw), k(1.0, bw), k(1.0, bw)];
                p.g = [db(cv), 0.0, 0.0, 0.0];
                (p.thr, p.ratio_c) = (0.12, 1.0 + 2.0 * am);
                p.trim = 1.0 + 0.5 * am;
            }
            // WHISPER: noise in eight bands, each as loud as the voice is there; BREATH tilts it
            2 => {
                let q = 3.5;
                for b in 0..BANDS {
                    let hz = 300.0 * (6400.0f32 / 300.0).powf(b as f32 / (BANDS - 1) as f32);
                    p.bands[b] = k(hz, q);
                    // (band-limited noise as loud as white: the band's share of the whole)
                    let share = (PI / 2.0 * hz / q) / (fs / 2.0);
                    let tilt = 2f32.powf((c - 0.5) * 4.0 * (b as f32 / (BANDS - 1) as f32 - 0.5));
                    p.tilt[b] = 1.6 * tilt / (share / 3.0).sqrt();
                }
                p.g = [am, 0.0, 0.0, 0.0];
                p.k[0] = k(1800.0, bw);
                p.trim = 1.2;
            }
            // ANON: the news' witness, behind a screen: the pitch down a little (PITCH), a narrow,
            // boxy band (no lows, no highs, a honk round 900 Hz), narrower as it is more; apart
            // from GIANT and MONSTER by its band, not its depth
            3 => {
                p.ratio = 2f32.powf(cv / 12.0);
                let hi = 3200.0 - 1600.0 * am;
                p.k = [k(280.0, bw), k(280.0, bw), k(900.0, 1.2), k(hi, bw), k(hi, bw), k(1.0, bw)];
                p.g[0] = db(4.0 + 4.0 * am);
                p.trim = 1.3;
            }
            // PHONE: 300 Hz … 3.4 kHz (narrower as LINE is worse), a line's hiss, a little drive
            4 => {
                let (lo, hi) = (300.0 + 250.0 * c, 3400.0 - 1200.0 * c);
                p.k = [k(lo, bw), k(lo, bw), k(hi, bw), k(hi, bw), k(1.0, bw), k(1.0, bw)];
                p.noise = 0.004 + 0.05 * c * c;
                p.drive = 1.0 + 3.0 * am + 3.0 * c;
                p.trim = 0.9;
            }
            // RADIO: 500 Hz … 2.6 kHz, driven hard, NOISE a hiss
            5 => {
                p.k = [k(500.0, bw), k(500.0, bw), k(2600.0, bw), k(2600.0, bw), k(1.0, bw), k(1.0, bw)];
                p.noise = 0.12 * c * c;
                p.drive = 2.0 + 14.0 * am;
                p.trim = 0.45;
            }
            // MEGAPHONE: a horn's band and its resonance (HORN), overdriven
            6 => {
                p.k = [k(450.0, bw), k(450.0, bw), k(4500.0, bw), k(cv, 3.0), k(4500.0, bw), k(1.0, bw)];
                p.g = [db(8.0 + 10.0 * am), 0.0, 0.0, 0.0];
                p.drive = 2.0 + 8.0 * am;
                p.trim = 0.38;
            }
            // INTERCOM: inside a tank in a fight: a carbon mic driven to breaking, the lows gone and
            // the middle pushed (a throat mic's honk), static and its cracks; ENGINE how loud the
            // diesel roars (`Engine`), itself overdriven, beside the shouting
            7 => {
                let hi = 3000.0 - 600.0 * am;
                p.k = [k(450.0, bw), k(450.0, bw), k(1400.0, 0.9), k(hi, bw), k(700.0, bw), k(3000.0, bw)];
                p.g = [0.9 * c, db(9.0 + 5.0 * am), 0.0, 0.0];
                p.drive = 25.0 + 60.0 * am;
                // the tracks' steel: heavy, ringing low and short (a clank, not a bell)
                for (b, (hz, q)) in [(520.0, 18.0), (930.0, 22.0), (1600.0, 26.0), (2500.0, 30.0)].into_iter().enumerate() {
                    p.bands[b] = k(hz, q);
                }
                // (the engine's lows kept down to 90 Hz: the voice's band would take its growl)
                p.bands[4] = k(90.0, bw);
                p.clank = 10.0;
                p.fs = fs;
                p.noise = 0.006 + 0.02 * am;
                p.crackle = 3.0 + 12.0 * am;
                p.crack_amp = 0.1;
                p.trim = 0.3;
            }
            // the spaces: echoes as long as the space is big, fed back as long as it rings
            8..=11 => {
                let (size, fb, damp, send) = match v {
                    // ROOM, HALL: SIZE
                    8 => (0.3 + 0.4 * c, 0.68 + 0.08 * c, 0.35, 0.5),
                    9 => (0.9 + 0.6 * c, 0.82 + 0.06 * c, 0.4, 0.45),
                    // CAVE: DECAY, the echoes fed back so it dies away in that long
                    10 => (1.8, 0.0, 0.15, 0.4),
                    // STADIUM: far and long, its slap at ECHO
                    _ => (SIZE_MAX, 0.86, 0.5, 0.35),
                };
                let scale = size * fs / 44_100.0;
                p.lens = std::array::from_fn(|i| (COMBS[i] as f32 * scale) as usize);
                let mean = p.lens.iter().sum::<usize>() as f32 / 6.0;
                p.fb = if v == 10 { 10f32.powf(-3.0 * mean / (cv * fs)) } else { fb };
                p.damp = damp;
                p.send = send * (0.25 + 1.5 * a);
                p.echo = if v == 11 { cv / 1000.0 * fs } else { 0.0 };
                p.trim = 0.85;
            }
            // ROBOT: the voice times a tone at PITCH, and a tinny edge
            12 => {
                p.rate = cv / fs;
                p.g = [0.35 + 0.65 * a, db(6.0 * am), 0.0, 0.0];
                p.k[0] = k(1600.0, 1.2);
                p.k[1] = k(120.0, bw);
                p.trim = 1.0;
            }
            // GIANT: the pitch down, a huge chest (the lows up), darker as it is more: apart from
            // ANON and MONSTER by its size, clean (no space round it: a space is SPACE's)
            13 => {
                p.ratio = 2f32.powf(cv / 12.0);
                p.k[0] = k(220.0, bw);
                p.k[1] = k(6000.0 - 2500.0 * am, bw);
                p.g[0] = db(4.0 + 6.0 * am);
                p.trim = 0.6;
            }
            // CHIPMUNK: the pitch up, thinner and brighter as it is more
            14 => {
                p.ratio = 2f32.powf(cv / 12.0);
                p.k[0] = k(120.0 + 300.0 * am, bw);
                p.k[1] = k(3000.0, bw);
                p.g[0] = db(6.0 * am);
                p.trim = 0.9;
            }
            // MONSTER: the pitch down, a growl rattling in it, driven; the voice itself kept over it
            // (its middle, 1 … 4 kHz), so the words are heard: apart from GIANT by its growl
            15 => {
                p.ratio = 2f32.powf(cv / 12.0);
                p.k = [k(200.0, bw), k(60.0, bw), k(5000.0, bw), k(1000.0, bw), k(4000.0, bw), k(1.0, bw)];
                p.g = [db(5.0 + 5.0 * am), 0.4 * am, 0.3 + 0.15 * am, 0.0];
                p.drive = 2.0 + 6.0 * am;
                p.trim = 0.4;
            }
            // GRAMOPHONE: a narrow band, the horn's colour, WEAR its crackle and hiss
            16 => {
                p.k = [k(350.0, bw), k(350.0, bw), k(3200.0, bw), k(3200.0, bw), k(1100.0, 2.0), k(2000.0, bw)];
                p.g = [db(4.0 + 8.0 * am), 0.0, 0.0, 0.0];
                p.crackle = 4.0 + 40.0 * c;
                p.crack_amp = 0.05 + 0.15 * c;
                p.noise = 0.003 + 0.012 * c;
                p.drive = 1.0 + 2.0 * am;
                p.trim = 0.8;
            }
            // VINYL: a mild band, CRACKLE
            17 => {
                let hi = 14_000.0 - 8000.0 * am;
                p.k = [k(50.0 + 100.0 * am, bw), k(hi, bw), k(hi, bw), k(3000.0, bw), k(1.0, bw), k(1.0, bw)];
                p.crackle = 2.0 + 60.0 * c;
                p.crack_amp = 0.04 + 0.3 * c;
                p.noise = 0.002 + 0.004 * c;
                p.trim = 1.0;
            }
            // CASSETTE: WOW (and a flutter on it), the highs gone as it is more, a hiss, a little
            // saturation
            18 => {
                // (a worn tape: the pitch wobbling 1 … 4%, the highs going early, a hiss heard;
                // 0.5% and 9 kHz was no tape at all)
                let hi = 6500.0 * (0.4f32).powf(am);
                p.k = [k(hi, bw), k(hi, bw), k(120.0, bw), k(1.0, bw), k(1.0, bw), k(1.0, bw)];
                p.rate = 0.8 / fs;
                p.depth = (120.0 + 900.0 * c) * fs / 48_000.0;
                p.noise = 0.006 + 0.02 * am;
                p.drive = 2.0 + 4.0 * am;
                p.trim = 0.6;
            }
            // 8-BIT: BITS, and a rate as low as it is more (48 kHz … 4 kHz)
            _ => {
                p.levels = 2f32.powf(cv - 1.0);
                p.hold = (1.0 + 11.0 * a).round() as u32;
                p.trim = 0.9;
            }
        }
        p
    }
}

/// `x` driven into a soft clip by `g` (1: as it is).
fn drive(x: f32, g: f32) -> f32 {
    if g <= 1.0 { x } else { (x * g).tanh() / g.tanh() }
}

/// One side: its filters, its delays, its space, its noise.
struct Side {
    f: [Svf; 6],
    bands: [Svf; BANDS],
    noises: [Svf; BANDS],
    envs: [f32; BANDS],
    /// the voice's level (the compressor's) and its sibilance's (the de-esser's)
    env: f32,
    ess: f32,
    line: Delay,
    phase: f32,
    combs: [Comb; 6],
    aps: [Allpass; 2],
    echo: Delay,
    rng: Rng,
    /// INTERCOM's engine (each side its own)
    engine: Engine,
    /// a sample held (a lower rate), and samples it is held for yet
    held: f32,
    left: u32,
    /// the crackle sounding, samples to the next one
    crack: f32,
    next: f32,
}

impl Side {
    fn new(seed: u32, spread: usize) -> Side {
        let room = |n: usize| (((n + spread) as f32) * SIZE_MAX * 96_000.0 / 44_100.0) as usize + 2;
        Side {
            f: [Svf::default(); 6],
            bands: [Svf::default(); BANDS],
            noises: [Svf::default(); BANDS],
            envs: [0.0; BANDS],
            env: 0.0,
            ess: 0.0,
            line: Delay::new(LINE),
            phase: 0.0,
            combs: COMBS.map(|n| Comb::new(room(n))),
            aps: APS.map(|n| Allpass::new(n + spread)),
            echo: Delay::new(ECHO),
            rng: Rng(seed),
            engine: Engine::new(seed ^ 0x2545_f491),
            held: 0.0,
            left: 0,
            crack: 0.0,
            next: 0.0,
        }
    }

    /// Everything it holds let go, for a new character (no tail of the last one).
    fn reset(&mut self) {
        self.f = [Svf::default(); 6];
        self.bands = [Svf::default(); BANDS];
        self.noises = [Svf::default(); BANDS];
        self.envs = [0.0; BANDS];
        (self.env, self.ess, self.phase, self.held, self.left, self.crack) = (0.0, 0.0, 0.0, 0.0, 0, 0.0);
        self.line.clear();
        self.echo.clear();
        self.combs.iter_mut().for_each(Comb::clear);
        self.aps.iter_mut().for_each(Allpass::clear);
    }

    /// The pitch moved by `ratio`: two taps going through the window, half of it apart, each
    /// faded in and out (their fades add up to 1).
    fn shift(&mut self, x: f32, ratio: f32, win: f32) -> f32 {
        self.line.push(x);
        self.phase = (self.phase + (1.0 - ratio) / win).rem_euclid(1.0);
        let mut y = 0.0;
        for t in [self.phase, (self.phase + 0.5).fract()] {
            let w = (PI * t).sin();
            y += self.line.read(t * win) * w * w;
        }
        y
    }

    /// A compressor: over `thr`, the level grows `ratio` times slower.
    fn compress(&mut self, x: f32, p: &P) -> f32 {
        let a = x.abs();
        self.env += (a - self.env) * if a > self.env { p.att } else { p.rel };
        if self.env > p.thr { x * (self.env / p.thr).powf(1.0 / p.ratio_c - 1.0) } else { x }
    }

    /// Fewer levels, and a sample held for a few (a lower rate).
    fn crush(&mut self, x: f32, levels: f32, hold: u32) -> f32 {
        if self.left == 0 {
            self.held = if levels > 0.0 { (x * levels).round() / levels } else { x };
            self.left = hold.max(1);
        }
        self.left -= 1;
        self.held
    }

    /// A record's crackle: clicks at random, `per_s` a second, about `amp` loud.
    fn crackle(&mut self, per_s: f32, amp: f32) -> f32 {
        self.next -= 1.0;
        if self.next <= 0.0 {
            self.next = self.rng.wait(per_s);
            let u = self.rng.uni();
            self.crack += amp * (0.15 + 0.85 * u * u * u) * if self.rng.next() & 1 == 0 { 1.0 } else { -1.0 };
        }
        let c = self.crack;
        self.crack *= 0.6;
        c
    }

    /// A sample through character `v`; `osc` its tone (ROBOT, MONSTER's growl), `wow` its delay
    /// (CASSETTE).
    fn tick(&mut self, x: f32, v: usize, p: &P, osc: f32, wow: f32) -> f32 {
        let hiss = if p.noise > 0.0 { self.rng.white() * p.noise } else { 0.0 };
        let y = match v {
            0 => {
                let y = self.f[0].hp(x, &p.k[0]);
                let y = self.f[1].low_shelf(y, &p.k[1], p.g[0]);
                let y = self.compress(y, p);
                // the de-esser: the sibilance turned down while it is loud against the voice
                let (_, s, _) = self.f[2].run(y, &p.k[2]);
                let s = s * p.k[2].k;
                self.ess += (s.abs() - self.ess) * p.env;
                let over = (self.ess / (0.5 * self.env + 1e-4)).max(1.0);
                y - s * (1.0 - 1.0 / over)
            }
            1 => {
                let y = self.f[0].hp(x, &p.k[0]);
                let y = self.f[1].bell(y, &p.k[1], p.g[0]);
                self.compress(y, p)
            }
            2 => {
                let mut w = 0.0;
                for b in 0..BANDS {
                    let e = self.bands[b].run(x, &p.bands[b]).1 * p.bands[b].k;
                    self.envs[b] += (e.abs() - self.envs[b]) * p.env;
                    let n = self.noises[b].run(self.rng.white(), &p.bands[b]).1 * p.bands[b].k;
                    w += n * self.envs[b] * p.tilt[b];
                }
                // (a hint keeps some of the voice, muffled)
                let voice = self.f[0].lp(x, &p.k[0]);
                voice * (1.0 - p.g[0]) + w * p.g[0]
            }
            3 => {
                let y = self.shift(x, p.ratio, p.win);
                let y = self.f[0].hp(y, &p.k[0]);
                let y = self.f[1].hp(y, &p.k[1]);
                let y = self.f[2].bell(y, &p.k[2], p.g[0]);
                let y = self.f[3].lp(y, &p.k[3]);
                self.f[4].lp(y, &p.k[4])
            }
            4 | 5 => {
                let y = x + hiss;
                let y = self.f[0].hp(y, &p.k[0]);
                let y = self.f[1].hp(y, &p.k[1]);
                let y = drive(y, p.drive);
                let y = self.f[2].lp(y, &p.k[2]);
                self.f[3].lp(y, &p.k[3])
            }
            6 => {
                let y = self.f[0].hp(x, &p.k[0]);
                let y = self.f[1].hp(y, &p.k[1]);
                let y = self.f[3].bell(y, &p.k[3], p.g[0]);
                let y = drive(y, p.drive);
                self.f[2].lp(y, &p.k[2])
            }
            7 => {
                // the engine (`osc` its firing's knock, 0…1): each firing a blow and a burst of
                // roar, so many a second they are one roar, darkened, then overdriven by its loudness
                let engine = if p.g[0] > 0.0 {
                    let (knock, blow, blower, gears) = self.engine.tick(p.fs, p.clank);
                    // the firings and their roar, darkened; the air's hiss over it
                    let roar = self.rng.white() * (0.35 + 0.65 * knock);
                    let low = self.f[4].lp(0.9 * knock + 0.7 * roar, &p.k[4]);
                    let air = self.f[5].hp(self.rng.white(), &p.k[5]) * 0.08;
                    // the tracks: each blow rings the steel
                    let mut clank = 0.0;
                    for (b, g) in [1.0, 0.8, 0.6, 0.45].into_iter().enumerate() {
                        let (_, ring, _) = self.bands[b].run(blow, &p.bands[b]);
                        clank += ring * g;
                    }
                    let e = low + air + 0.015 * blower + 0.025 * gears + CLANK * clank;
                    p.g[0] * drive(2.5 * e, 6.0)
                } else {
                    0.0
                };
                // the voice through the mic, driven to breaking; the engine, overdriven on its own,
                // beside it (into the mic's drive it came out as loud whatever ENGINE said), both
                // through the intercom's band
                let y = self.f[0].hp(x, &p.k[0]);
                let y = self.f[1].hp(y, &p.k[1]);
                let y = self.f[2].bell(y, &p.k[2], p.g[1]);
                let y = drive(y, p.drive) + self.bands[4].hp(engine, &p.bands[4]);
                let y = y + hiss + self.crackle(p.crackle, p.crack_amp);
                self.f[3].lp(y, &p.k[3])
            }
            8..=11 => {
                let input = x * 0.12;
                let mut r = 0.0;
                for (c, &len) in self.combs.iter_mut().zip(&p.lens) {
                    r += c.tick(input, len, p.fb, p.damp);
                }
                for a in &mut self.aps {
                    r = a.tick(r);
                }
                if p.echo > 0.0 {
                    // STADIUM: the announcement's slap off the far stand, and again
                    let e = self.echo.read(p.echo);
                    self.echo.push(x + e * 0.35);
                    r += e * 0.5;
                }
                x + r * p.send
            }
            12 => {
                let ring = x * osc * 1.4;
                let y = x + (ring - x) * p.g[0];
                let y = self.f[0].bell(y, &p.k[0], p.g[1]);
                self.f[1].hp(y, &p.k[1])
            }
            13 => {
                let y = self.shift(x, p.ratio, p.win);
                let y = self.f[0].low_shelf(y, &p.k[0], p.g[0]);
                self.f[1].lp(y, &p.k[1])
            }
            14 => {
                let y = self.shift(x, p.ratio, p.win);
                let y = self.f[0].hp(y, &p.k[0]);
                self.f[1].high_shelf(y, &p.k[1], p.g[0])
            }
            15 => {
                let y = self.shift(x, p.ratio, p.win);
                let y = self.f[0].low_shelf(y, &p.k[0], p.g[0]);
                // the growl: its level rattled by a low rumble of noise and a 40 Hz shake
                let n = self.rng.white();
                let rough = self.f[1].lp(n, &p.k[1]) * 8.0;
                let y = y * (1.0 + p.g[1] * (rough + 0.6 * osc));
                let y = drive(y, p.drive);
                let y = self.f[2].lp(y, &p.k[2]);
                // the words: the voice's own middle over it
                let words = self.f[3].hp(x, &p.k[3]);
                let words = self.f[4].lp(words, &p.k[4]);
                y + words * p.g[2]
            }
            16 => {
                let y = self.f[0].hp(x, &p.k[0]);
                let y = self.f[1].hp(y, &p.k[1]);
                let y = self.f[4].bell(y, &p.k[4], p.g[0]);
                let y = drive(y, p.drive);
                let y = self.f[2].lp(y, &p.k[2]);
                let y = self.f[3].lp(y, &p.k[3]);
                let c = self.crackle(p.crackle, p.crack_amp);
                y + self.f[5].hp(c, &p.k[5]) + hiss
            }
            17 => {
                let y = self.f[0].hp(x, &p.k[0]);
                let y = self.f[1].lp(y, &p.k[1]);
                let y = self.f[2].lp(y, &p.k[2]);
                let c = self.crackle(p.crackle, p.crack_amp);
                y + self.f[3].hp(c, &p.k[3]) + hiss
            }
            18 => {
                self.line.push(x);
                let y = self.line.read(wow);
                let y = drive(y, p.drive);
                let y = self.f[0].lp(y, &p.k[0]);
                let y = self.f[1].lp(y, &p.k[1]) + hiss;
                self.f[2].hp(y, &p.k[2])
            }
            _ => self.crush(x, p.levels, p.hold),
        };
        y * p.trim
    }
}

/// The sound: a character on both sides of a pair, MIX against the dry voice, a switch faded,
/// BYPASS faded.
pub struct Dsp {
    shared: Arc<Shared>,
    sides: [Side; 2],
    /// the character it plays, and how far faded into it (a switch fades to the dry voice, then
    /// into the new one: no click)
    voice: usize,
    fade: f32,
    /// how far into BYPASS it is (0 the character … 1 as it came in)
    byp: f32,
    /// the knobs as they move (a turn goes over some ms, not at once)
    k: [f32; 3],
    /// the rate it was last given
    fs: f32,
    /// ROBOT's tone, MONSTER's growl and CASSETTE's wow and flutter: their phases
    osc: f32,
    wow: [f32; 2],
}

/// A tank's engine in a fight, as heard inside: a big diesel's growl, low (75 knocks a second,
/// every other weaker: a growl an octave under it; each knock as hard and as long as it comes, so
/// it is rough, not a tone; 200 firings a second was a sports bike's whine), its blower's whine and
/// its gearbox's far under it, and the tracks clanking: knocks on steel ringing at a few pitches
/// of their own, about ten a second, never quite even. One a side, so the two are apart.
struct Engine {
    /// the knocks' phase, which bank knocked last, this knock's length and strength (uneven), the
    /// revs' slow drift (a phase), the whines'
    phase: f32,
    bank: bool,
    uneven: f32,
    hard: f32,
    drift: f32,
    whine: [f32; 2],
    /// samples to the next clank, and the one ringing: samples of its blow left, how hard
    wait: f32,
    blow: u32,
    hit: f32,
    rng: Rng,
}

impl Engine {
    fn new(seed: u32) -> Engine {
        Engine { phase: 0.0, bank: false, uneven: 1.0, hard: 1.0, drift: 0.0, whine: [0.0; 2], wait: 0.0, blow: 0, hit: 0.0, rng: Rng(seed) }
    }

    /// The next sample: the firing's knock (1 as a cylinder fires, dying away; the stronger bank's
    /// louder), a clank's blow (noise while it lasts, 0 else), the two whines; `fs` the rate,
    /// `clanks` a second.
    fn tick(&mut self, fs: f32, clanks: f32) -> (f32, f32, f32, f32) {
        // (held, drifting ±2% over a few seconds: not revved)
        self.drift = (self.drift + 0.3 / fs).fract();
        let firing = 75.0 * (1.0 + 0.02 * (self.drift * TAU).sin());
        self.phase += firing * self.uneven / fs;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            self.bank = !self.bank;
            self.uneven = 0.92 + 0.16 * self.rng.uni();
            self.hard = 0.75 + 0.5 * self.rng.uni();
        }
        let knock = (1.0 - self.phase).powi(3) * self.hard * if self.bank { 1.0 } else { 0.6 };
        // the blower at 16 times the firing, the gearbox at 4.3
        for (w, n) in self.whine.iter_mut().zip([16.0, 4.3]) {
            *w = (*w + firing * n / fs).fract();
        }
        self.wait -= 1.0;
        if self.wait <= 0.0 {
            self.wait = (0.6 + 0.8 * self.rng.uni()) * fs / clanks.max(0.1);
            self.blow = (0.002 * fs) as u32;
            self.hit = 0.4 + 0.6 * self.rng.uni();
        }
        let blow = if self.blow > 0 {
            self.blow -= 1;
            self.hit * self.rng.white()
        } else {
            0.0
        };
        (knock, blow, (self.whine[0] * TAU).sin(), (self.whine[1] * TAU).sin())
    }
}

impl Dsp {
    /// Its delay lines and spaces made here, not on the real-time thread.
    pub fn new(shared: Arc<Shared>) -> Self {
        let (voice, k) = (shared.voice(), [shared.knob(0), shared.knob(1), shared.knob(2)]);
        Dsp { shared, sides: [Side::new(0x9e37_79b9, 0), Side::new(0x85eb_ca6b, SPREAD)], voice, fade: 1.0, byp: 0.0, k, fs: crate::dsp::FS, osc: 0.0, wow: [0.0; 2] }
    }

    /// One cycle: each side's input in, as much out, at the graph's `rate`. Real-time safe.
    pub fn run(&mut self, inp: [&[f32]; 2], out: [&mut [f32]; 2], rate: u32) {
        if rate > 0 {
            self.fs = rate as f32;
        }
        let [ol, or] = out;
        let n = ol.len().min(or.len());
        let fs = self.fs;
        let want = self.shared.voice();
        let byp_to = if self.shared.bypass() { 1.0 } else { 0.0 };
        // (BYPASS over 20 ms, both ways)
        let byp_step = 1.0 / (0.02 * fs);
        let to = [self.shared.knob(0), self.shared.knob(1), self.shared.knob(2)];
        // (about 15 ms to follow a turn)
        let glide = follow(0.015, fs);
        let mut i = 0;
        while i < n {
            let end = (i + CHUNK).min(n);
            for (k, t) in self.k.iter_mut().zip(to) {
                *k += (t - *k) * (1.0 - (1.0 - glide).powi((end - i) as i32));
            }
            let [a, c, mix] = self.k;
            let mut p = P::of(self.voice, a, c, fs);
            for j in i..end {
                // a character switched: faded to the dry voice over 20 ms, then into the new one
                if want != self.voice {
                    self.fade -= 1.0 / (0.02 * fs);
                    if self.fade <= 0.0 {
                        self.fade = 0.0;
                        self.voice = want;
                        self.sides.iter_mut().for_each(Side::reset);
                        p = P::of(self.voice, a, c, fs);
                    }
                } else if self.fade < 1.0 {
                    self.fade = (self.fade + 1.0 / (0.05 * fs)).min(1.0);
                }
                if self.byp != byp_to {
                    self.byp = if byp_to > self.byp { (self.byp + byp_step).min(1.0) } else { (self.byp - byp_step).max(0.0) };
                }
                // (ROBOT's tone at its PITCH; MONSTER's growl shaken at 40 Hz)
                let osc = (self.osc * TAU).sin();
                self.osc = (self.osc + if self.voice == 12 { p.rate } else { 40.0 / fs }).fract();
                let wow = if self.voice == 18 {
                    self.wow[0] = (self.wow[0] + p.rate).fract();
                    self.wow[1] = (self.wow[1] + 6.5 / fs).fract();
                    8.0 + p.depth * (1.0 + (self.wow[0] * TAU).sin()) * 0.5 + 0.03 * p.depth * (1.0 + (self.wow[1] * TAU).sin()) * 0.5
                } else {
                    0.0
                };
                for (s, side) in self.sides.iter_mut().enumerate() {
                    let x = inp[s].get(j).copied().unwrap_or(0.0);
                    let wet = side.tick(x, self.voice, &p, osc, wow);
                    let wet = if wet.is_finite() { wet } else { 0.0 };
                    let wet = x + (wet - x) * self.fade;
                    let y = soft(x + (wet - x) * mix);
                    // (bypassed: the voice itself, not rounded off)
                    let y = if self.byp >= 1.0 { x } else { y + (x - y) * self.byp };
                    if s == 0 { ol[j] = y } else { or[j] = y }
                }
            }
            i = end;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::FS;

    /// A voice-like sound: a 150 Hz pitch's harmonics, rising and falling, with a breath of noise.
    fn voice(secs: f32, loud: f32) -> Vec<f32> {
        let mut rng = Rng(7);
        (0..(secs * FS) as usize)
            .map(|i| {
                let t = i as f32 / FS;
                let env = (0.5 + 0.5 * (t * 3.0 * TAU).sin()).max(0.0);
                let s: f32 = (1..14).map(|h| (t * 150.0 * h as f32 * TAU).sin() / h as f32).sum();
                (env * s * 0.5 + rng.white() * 0.02) * loud
            })
            .collect()
    }

    /// Both sides through `d`, a cycle at a time.
    fn play(d: &mut Dsp, x: &[f32], cycle: usize) -> (Vec<f32>, Vec<f32>) {
        let (mut l, mut r) = (vec![0.0; x.len()], vec![0.0; x.len()]);
        for ((i, ol), or) in x.chunks(cycle).zip(l.chunks_mut(cycle)).zip(r.chunks_mut(cycle)) {
            d.run([i, i], [ol, or], 48_000);
        }
        (l, r)
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
    }

    /// Every character plays something, finite, under full scale, not much louder or quieter than
    /// the voice that went in, at a hint and at a caricature.
    #[test]
    fn every_character_is_finite_and_under_full_scale() {
        let x = voice(2.0, 0.6);
        let level = rms(&x);
        for v in 0..20 {
            for (a, c) in [(0.0, 0.0), (0.6, 0.5), (1.0, 1.0)] {
                let s = Arc::new(Shared::default());
                s.set_group(v / 4);
                s.set_preset(v % 4);
                s.set_knob(0, a);
                s.set_knob(1, c);
                let mut d = Dsp::new(s);
                let (l, r) = play(&mut d, &x, 512);
                let name = PRESETS[v / 4][v % 4];
                assert!(l.iter().chain(&r).all(|v| v.is_finite() && v.abs() <= 1.0), "{name} {a} {c}");
                let out = rms(&l[12_000..]);
                assert!(out > level * 0.25 && out < level * 4.0, "{name} {a} {c}: {out} against {level}");
            }
        }
    }

    /// MIX at DRY: the voice as it came in.
    #[test]
    fn mix_at_dry_is_the_dry_voice() {
        let x = voice(0.5, 0.5);
        for v in [5, 10, 13, 19] {
            let s = Arc::new(Shared::default());
            s.set_group(v / 4);
            s.set_preset(v % 4);
            s.set_knob(2, 0.0);
            let mut d = Dsp::new(s);
            let (l, r) = play(&mut d, &x, 333);
            assert_eq!(l, x);
            assert_eq!(r, x);
        }
    }

    /// A character switched fades through the dry voice: no jump bigger than the sound has, and
    /// the new one plays after.
    #[test]
    fn a_switch_fades() {
        let x: Vec<f32> = (0..48_000).map(|i| 0.3 * (i as f32 / FS * 220.0 * TAU).sin()).collect();
        let s = Arc::new(Shared::default());
        s.set_knob(1, 0.0);
        let mut d = Dsp::new(s.clone());
        let (a, _) = play(&mut d, &x[..24_000], 256);
        s.set_group(3);
        s.set_preset(0);
        let (b, _) = play(&mut d, &x[24_000..], 256);
        assert_eq!(d.voice, 12, "ROBOT after the fade");
        let mut y = a;
        y.extend(b);
        let step = |w: &[f32]| w.windows(2).map(|p| (p[1] - p[0]).abs()).fold(0.0f32, f32::max);
        let usual = step(&y[20_000..24_000]).max(step(&y[30_000..34_000]));
        let switch = step(&y[23_900..26_000]);
        assert!(switch <= usual * 1.5, "{switch} against {usual}");
        assert_eq!((s.heading(), s.knob_label(1)), ("PITCH", "30 Hz".to_owned()));
    }

    /// BYPASS gives the voice as it came in once faded (20 ms), and the character again after;
    /// both ways without a jump.
    #[test]
    fn bypass_gives_the_voice_as_it_came() {
        let x = voice(1.0, 0.5);
        let s = Arc::new(Shared::default());
        let mut d = Dsp::new(s.clone());
        let (a, _) = play(&mut d, &x[..12_000], 256);
        s.set_bypass(true);
        let (b, rb) = play(&mut d, &x[12_000..36_000], 256);
        assert_eq!(&b[2_000..], &x[14_000..36_000], "the voice itself after the fade");
        assert_eq!(&rb[2_000..], &x[14_000..36_000]);
        assert_ne!(&a[6_000..], &x[6_000..12_000], "RADIO before it");
        s.set_bypass(false);
        let (c, _) = play(&mut d, &x[36_000..], 256);
        assert_ne!(&c[2_000..], &x[38_000..], "the character again");
        let mut y = a;
        y.extend(b);
        y.extend(c);
        let step = |w: &[f32]| w.windows(2).map(|p| (p[1] - p[0]).abs()).fold(0.0f32, f32::max);
        let usual = step(&y[6_000..12_000]).max(step(&y[20_000..36_000]));
        for at in [12_000, 36_000] {
            let fade = step(&y[at - 10..at + 1_500]);
            assert!(fade <= usual * 1.5, "{fade} against {usual} at {at}");
        }
    }

    /// The energy of `x` at `hz` (Goertzel), in frames of 1024 samples (the shifter's fades
    /// smear a tone a little: a long window would split it).
    fn at(x: &[f32], hz: f32) -> f32 {
        let w = TAU * hz / FS;
        x.chunks_exact(1024)
            .map(|f| {
                let (mut a, mut b) = (0.0f32, 0.0f32);
                for &v in f {
                    let c = v + 2.0 * w.cos() * a - b;
                    b = a;
                    a = c;
                }
                a * a + b * b - 2.0 * w.cos() * a * b
            })
            .sum()
    }

    /// A sine's pitch moves the right way: an octave up, a fifth down.
    #[test]
    fn the_pitch_moves_the_right_way() {
        let x: Vec<f32> = (0..48_000).map(|i| 0.3 * (i as f32 / FS * 440.0 * TAU).sin()).collect();
        let mut side = Side::new(1, 0);
        let y: Vec<f32> = x.iter().map(|&v| side.shift(v, 2.0, WINDOW_S * FS)).collect();
        let y = &y[4800..];
        assert!(at(y, 880.0) > 10.0 * at(y, 440.0), "up an octave");
        let mut side = Side::new(1, 0);
        let ratio = 2f32.powf(-7.0 / 12.0);
        let y: Vec<f32> = x.iter().map(|&v| side.shift(v, ratio, WINDOW_S * FS)).collect();
        let y = &y[4800..];
        assert!(at(y, 440.0 * ratio) > 10.0 * at(y, 440.0), "down a fifth");
    }

    /// CHARACTER said in each character's own way.
    #[test]
    fn character_is_said_its_way() {
        let s = Shared::default();
        assert_eq!((s.voice_name(), s.heading(), s.knob_label(1)), ("RADIO", "NOISE", "50%".to_owned()));
        s.set_group(3);
        s.set_preset(1);
        assert_eq!(s.knob_text(1), "−8 st");
        s.set_group(2);
        s.set_preset(2);
        s.set_knob(1, 0.6);
        assert_eq!(s.knob_text(1), "4.2 s");
        s.set_group(4);
        s.set_preset(3);
        s.set_knob(1, 0.5);
        assert_eq!((s.heading(), s.knob_label(1)), ("BITS", "8".to_owned()));
        assert_eq!(Says::Nothing.text(0.3), "—");
        assert_eq!(Says::Hz(800.0, 2200.0).text(1.0), "2.2 kHz");
    }
}
