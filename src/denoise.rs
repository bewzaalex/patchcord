//! DENOISE, a noise remover Patchcord makes itself (ADR 0030): rnnoise (the `nnnoiseless` crate,
//! a Rust port of Xiph's RNNoise) on one channel, in a node of Patchcord's own (`pw_filter`,
//! `pw.rs`). This is its sound and what it shows of it, apart from PipeWire, so `cargo test` can
//! play sound through it.
//!
//! rnnoise takes 10 ms at 48 kHz at a time (480 samples) and gives them back with the noise taken
//! out, a frame later, and how sure it is that they held a voice (0…1). On that:
//! - THRESHOLD: below it the gate shuts (quiet between words, not what is left of the noise),
//!   opening again at it;
//! - HOLD: how long it stays open after the voice, so the ends of words aren't cut;
//! - RANGE: how far the shut gate turns the sound down (−∞: silence; −20 dB: the room, quieter);
//! - MIX: how much of the cleaned sound against the raw one, DRY … WET (1: all cleaned);
//! - BYPASS: the sound as it came in, nothing done to it (as late, so nothing jumps).
//!
//! What the face shows comes from here too: the last 8 s as points of 40 ms (the input's level,
//! the voice certainty, whether the output was open), the lamps' verdict on them, and LEARN.
//!
//! The real-time side (`Dsp::run`) never allocates, locks or waits: the knobs come in as atomics,
//! the points go out into a ring of atomics.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::Relaxed};

use nnnoiseless::DenoiseState;

/// rnnoise's frame: 10 ms at 48 kHz.
pub const FRAME: usize = DenoiseState::FRAME_SIZE;
/// The only rate rnnoise works at; at any other the sound goes through as it is.
pub const RATE: u32 = 48_000;
/// A point of the scope: four frames, 40 ms.
const PER_POINT: usize = 4;
/// The scope's points: 8 s.
pub const POINTS: usize = 200;
/// Points kept (a power of two, more than the scope shows and than LEARN takes).
const RING: usize = 1024;
/// LEARN: so many points quiet (3 s), then so many of speech (5 s).
pub const LEARN_QUIET: usize = 75;
pub const LEARN_SPEECH: usize = 125;

/// One point of the scope.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    /// the input's loudest frame in it, 0…1 over −60…0 dBFS (as the meters)
    pub level: f32,
    /// rnnoise's surest frame in it that this was a voice, 0…1
    pub vad: f32,
    /// the output was open in any of its frames
    pub open: bool,
}

impl Point {
    fn pack(self) -> u32 {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 32767.0).round() as u32;
        (1 << 31) | (u32::from(self.open) << 30) | (q(self.vad) << 15) | q(self.level)
    }

    fn unpack(v: u32) -> Option<Point> {
        (v >> 31 == 1).then(|| Point { level: (v & 0x7fff) as f32 / 32767.0, vad: ((v >> 15) & 0x7fff) as f32 / 32767.0, open: (v >> 30) & 1 == 1 })
    }
}

/// What the face and the real-time side share: the knobs (in), the points and the rate (out).
pub struct Shared {
    threshold: AtomicU32,
    /// HOLD (s), RANGE (0…1 of its knob: 0 is −∞), MIX (0…1)
    hold: AtomicU32,
    range: AtomicU32,
    mix: AtomicU32,
    bypass: AtomicBool,
    ring: [AtomicU32; RING],
    /// points written so far
    head: AtomicUsize,
    /// the graph's rate at its last cycle (0: none yet)
    rate: AtomicU32,
}

impl Default for Shared {
    fn default() -> Self {
        Shared {
            threshold: AtomicU32::new(DEFAULT_THRESHOLD.to_bits()),
            hold: AtomicU32::new(KNOB_DEFAULTS[0].to_bits()),
            range: AtomicU32::new(KNOB_DEFAULTS[1].to_bits()),
            mix: AtomicU32::new(KNOB_DEFAULTS[2].to_bits()),
            bypass: AtomicBool::new(false),
            ring: std::array::from_fn(|_| AtomicU32::new(0)),
            head: AtomicUsize::new(0),
            rate: AtomicU32::new(0),
        }
    }
}

/// THRESHOLD as it starts: half sure it is a voice.
pub const DEFAULT_THRESHOLD: f32 = 0.5;
/// HOLD at most (s).
pub const HOLD_MAX: f32 = 1.0;
/// RANGE's knob from just above −∞ to 0 dB: so many dB.
const RANGE_DB: f32 = 60.0;

/// The knobs, by number: their names (on the band over them), their ends (round them), and where
/// they start (0…1 of their way: HOLD 200 ms, RANGE −∞, MIX all wet).
pub const KNOBS: [&str; 3] = ["HOLD", "RANGE", "MIX"];
pub const KNOB_ENDS: [(&str, &str); 3] = [("0", "1 s"), ("−∞", "0"), ("DRY", "WET")];
pub const KNOB_DEFAULTS: [f32; 3] = [0.2, 0.0, 1.0];

impl Shared {
    pub fn threshold(&self) -> f32 {
        f32::from_bits(self.threshold.load(Relaxed))
    }
    pub fn set_threshold(&self, v: f32) {
        self.threshold.store(v.clamp(0.0, 1.0).to_bits(), Relaxed);
    }
    /// Knob `k` (`KNOBS`), 0…1 of its way.
    pub fn knob(&self, k: usize) -> f32 {
        let a = match k {
            0 => return f32::from_bits(self.hold.load(Relaxed)) / HOLD_MAX,
            1 => &self.range,
            _ => &self.mix,
        };
        f32::from_bits(a.load(Relaxed))
    }
    pub fn set_knob(&self, k: usize, v: f32) {
        let v = v.clamp(0.0, 1.0);
        match k {
            0 => self.hold.store((v * HOLD_MAX).to_bits(), Relaxed),
            1 => self.range.store(v.to_bits(), Relaxed),
            _ => self.mix.store(v.to_bits(), Relaxed),
        }
    }
    /// What knob `k` is at, as its value under it says it: 200 ms, −∞ dB, −20 dB, 100%.
    pub fn knob_text(&self, k: usize) -> String {
        let v = self.knob(k);
        match k {
            0 => format!("{:.0} ms", v * HOLD_MAX * 1000.0),
            1 if v <= 0.0 => "−∞ dB".to_owned(),
            1 if v >= 1.0 => "0 dB".to_owned(),
            1 => format!("−{:.0} dB", RANGE_DB * (1.0 - v)),
            _ => format!("{:.0}%", v * 100.0),
        }
    }
    /// HOLD in seconds.
    pub fn hold(&self) -> f32 {
        f32::from_bits(self.hold.load(Relaxed))
    }
    pub fn mix(&self) -> f32 {
        f32::from_bits(self.mix.load(Relaxed))
    }
    /// What the shut gate leaves of the sound (RANGE: 0 at −∞).
    pub fn floor(&self) -> f32 {
        let v = self.knob(1);
        if v <= 0.0 { 0.0 } else { 10f32.powf(-RANGE_DB * (1.0 - v) / 20.0) }
    }
    pub fn bypass(&self) -> bool {
        self.bypass.load(Relaxed)
    }
    pub fn set_bypass(&self, on: bool) {
        self.bypass.store(on, Relaxed);
    }
    /// The graph's rate at the last cycle (0: it hasn't run yet).
    pub fn rate(&self) -> u32 {
        self.rate.load(Relaxed)
    }
    /// How many points have been written: changes as it runs (what the scope is drawn for).
    pub fn head(&self) -> usize {
        self.head.load(Relaxed)
    }

    /// A point as if it had played (for the rack's picture and tests).
    #[cfg(test)]
    pub fn push_point(&self, p: Point) {
        self.push(p);
    }

    fn push(&self, p: Point) {
        let h = self.head.load(Relaxed);
        self.ring[h % RING].store(p.pack(), Relaxed);
        self.head.store(h + 1, Relaxed);
    }

    /// The points from the `from`th written on (at most what the ring still holds), oldest first.
    pub fn since(&self, from: usize) -> Vec<Point> {
        self.between(from, self.head())
    }

    /// The points from the `from`th to the `to`th written (`to` read once: the real-time side
    /// writes on meanwhile).
    fn between(&self, from: usize, to: usize) -> Vec<Point> {
        let from = from.max(to.saturating_sub(RING - 1));
        (from..to).filter_map(|i| Point::unpack(self.ring[i % RING].load(Relaxed))).collect()
    }

    /// The scope's points, oldest first: `POINTS` of them, the missing ones (before it ran) none.
    pub fn scope(&self) -> Vec<Option<Point>> {
        // (the head read once: read twice, a point written between made it `POINTS + 1`, and the
        // room for the missing ones overflowed, 2026-11-30)
        let h = self.head();
        let got = self.between(h.saturating_sub(POINTS), h);
        let mut out = vec![None; POINTS.saturating_sub(got.len())];
        out.extend(got.into_iter().map(Some));
        out
    }
}

/// The sound: rnnoise and the gate after it, one channel. Its latency is two frames (20 ms): one
/// gathering a frame, one rnnoise's own.
pub struct Dsp {
    st: Box<DenoiseState<'static>>,
    shared: Arc<Shared>,
    /// the frame being gathered (as rnnoise takes it: ±32768)
    inp: [f32; FRAME],
    /// the frame before it, raw (lined up with what rnnoise gives back, for MIX)
    raw: [f32; FRAME],
    den: [f32; FRAME],
    /// the frame being played
    out: [f32; FRAME],
    k: usize,
    /// frames it stays open for yet
    hold: usize,
    gain: f32,
    /// how far into BYPASS it is (0 processed … 1 as it came in), going over a frame
    byp: f32,
    frames: u64,
    acc: (Point, usize),
}

impl Dsp {
    pub fn new(shared: Arc<Shared>) -> Self {
        Dsp { st: DenoiseState::new(), shared, inp: [0.0; FRAME], raw: [0.0; FRAME], den: [0.0; FRAME], out: [0.0; FRAME], k: 0, hold: 0, gain: 0.0, byp: 0.0, frames: 0, acc: (Point::default(), 0) }
    }

    /// One cycle: `input` in, as much out (`output`), at the graph's `rate`. Real-time safe.
    pub fn run(&mut self, input: &[f32], output: &mut [f32], rate: u32) {
        if self.shared.rate.load(Relaxed) != rate {
            self.shared.rate.store(rate, Relaxed);
        }
        if rate != RATE {
            // rnnoise knows 48 kHz only: as it is (the face says why)
            let n = input.len().min(output.len());
            output[..n].copy_from_slice(&input[..n]);
            output[n..].fill(0.0);
            return;
        }
        for (i, o) in output.iter_mut().enumerate() {
            *o = self.out[self.k];
            self.inp[self.k] = input.get(i).copied().unwrap_or(0.0) * 32768.0;
            self.k += 1;
            if self.k == FRAME {
                self.frame();
                self.k = 0;
            }
        }
    }

    /// A frame gathered: through rnnoise, the gate, MIX; and its point.
    fn frame(&mut self) {
        let vad = self.st.process_frame(&mut self.den, &self.inp);
        // (rnnoise's first frame fades in: not played)
        if self.frames == 0 {
            self.den.fill(0.0);
        }
        self.frames += 1;
        let (thr, mix) = (self.shared.threshold(), self.shared.mix());
        let hold = (self.shared.hold() * 100.0).round() as usize;
        if vad >= thr {
            self.hold = hold.max(1);
        } else {
            self.hold = self.hold.saturating_sub(1);
        }
        let open = self.hold > 0;
        // the gate's gain (shut: what RANGE leaves) and BYPASS go over the frame, not at once (a
        // step clicks)
        let (from, to) = (self.gain, if open { 1.0 } else { self.shared.floor() });
        let (b0, b1) = (self.byp, if self.shared.bypass() { 1.0 } else { 0.0 });
        for j in 0..FRAME {
            let t = (j + 1) as f32 / FRAME as f32;
            let g = from + (to - from) * t;
            let b = b0 + (b1 - b0) * t;
            let done = g * (mix * self.den[j] + (1.0 - mix) * self.raw[j]);
            self.out[j] = ((1.0 - b) * done + b * self.raw[j]) / 32768.0;
        }
        (self.gain, self.byp) = (to, b1);
        // the input's level (of the frame just in), its point
        let rms = (self.inp.iter().map(|v| (v / 32768.0) * (v / 32768.0)).sum::<f32>() / FRAME as f32).sqrt();
        let level = ((20.0 * rms.max(1e-9).log10() + 60.0) / 60.0).clamp(0.0, 1.0);
        self.raw = self.inp;
        let (p, n) = &mut self.acc;
        p.level = p.level.max(level);
        p.vad = p.vad.max(vad);
        p.open |= open;
        *n += 1;
        if *n == PER_POINT {
            self.shared.push(*p);
            self.acc = (Point::default(), 0);
        }
    }
}

/// What the lamps say of the last 4 s, at threshold `thr`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// words shut out: the threshold too high
    CutsWords,
    Ok,
    /// noise let through: the threshold too low
    NoiseLeaks,
}

/// rnnoise's certainty from which a point is taken as a voice whatever the threshold (no lamp
/// says OK before it has heard one), and under which a point that opened the output is noise.
const SURE: f32 = 0.6;
const UNSURE: f32 = 0.3;

/// The lamps' verdict on the last 4 s (none: no voice heard in them, nothing to judge).
/// CUTS WORDS: the output shut on loud sound rnnoise thought was likely a voice (between
/// UNSURE and the threshold), more than a little; NOISE LEAKS: it opened on sound rnnoise was
/// unsure of (under UNSURE).
pub fn verdict(points: &[Point], thr: f32) -> Option<Verdict> {
    let last = &points[points.len().saturating_sub(100)..];
    if last.is_empty() {
        return None;
    }
    // the quiet: the level the softest fifth of it is under
    let mut lv: Vec<f32> = last.iter().map(|p| p.level).collect();
    lv.sort_by(f32::total_cmp);
    let floor = lv[lv.len() / 5];
    let cut = last.iter().filter(|p| !p.open && p.vad >= UNSURE && p.vad < thr && p.level > floor + 0.15).count();
    let leak = last.iter().filter(|p| p.vad >= thr && p.vad < UNSURE).count();
    if cut >= 3 {
        Some(Verdict::CutsWords)
    } else if leak >= 2 {
        Some(Verdict::NoiseLeaks)
    } else if last.iter().any(|p| p.vad >= SURE) {
        Some(Verdict::Ok)
    } else {
        None
    }
}

/// What LEARN found: the threshold, and how loud the quiet was (dBFS).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Learnt {
    pub threshold: f32,
    pub quiet_db: f32,
}

/// LEARN: from `quiet` (3 s of it) and `speech` (5 s of talking), a threshold between what
/// rnnoise is sure of in the quiet and in the words. None: no words heard in the speech (they
/// were no surer than the quiet).
pub fn learn(quiet: &[Point], speech: &[Point]) -> Option<Learnt> {
    if quiet.is_empty() || speech.is_empty() {
        return None;
    }
    let pct = |mut v: Vec<f32>, q: f32| -> f32 {
        v.sort_by(f32::total_cmp);
        v[((v.len() - 1) as f32 * q).round() as usize]
    };
    // the quiet: nearly the surest it got, and nearly its loudest
    let q = pct(quiet.iter().map(|p| p.vad).collect(), 0.95);
    let ql = pct(quiet.iter().map(|p| p.level).collect(), 0.95);
    // the words: what is louder than the quiet; a low part of how sure rnnoise was of them, so
    // the threshold lets most of them through
    let words: Vec<f32> = speech.iter().filter(|p| p.level > ql + 0.05).map(|p| p.vad).collect();
    if words.len() < 10 {
        return None;
    }
    let s = pct(words, 0.25);
    if s < q + 0.1 {
        return None;
    }
    Some(Learnt { threshold: ((q + s) / 2.0).clamp(0.05, 0.95), quiet_db: pct(quiet.iter().map(|p| p.level).collect(), 0.5) * 60.0 - 60.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A voice-like sound (a 150 Hz pitch's harmonics, rising and falling) at `rate`, `secs`
    /// long, with a little noise under it.
    fn voice(secs: f32, loud: f32) -> Vec<f32> {
        let mut seed = 1u32;
        (0..(secs * RATE as f32) as usize)
            .map(|i| {
                let t = i as f32 / RATE as f32;
                let env = (0.5 + 0.5 * (t * 3.0 * std::f32::consts::TAU).sin()).max(0.0);
                let s: f32 = (1..12).map(|h| (t * 150.0 * h as f32 * std::f32::consts::TAU).sin() / h as f32).sum();
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                env * s * loud + (seed >> 8) as f32 / (1 << 24) as f32 * 0.004 - 0.002
            })
            .collect()
    }

    fn play(dsp: &mut Dsp, x: &[f32], cycle: usize) -> Vec<f32> {
        let mut y = vec![0.0; x.len()];
        for (i, o) in x.chunks(cycle).zip(y.chunks_mut(cycle)) {
            dsp.run(i, o, RATE);
        }
        y
    }

    /// The scope has `POINTS` points however many have been written, also while they are.
    #[test]
    fn the_scope_has_its_points_while_they_are_written() {
        let shared = Arc::new(Shared::default());
        let w = {
            let shared = shared.clone();
            std::thread::spawn(move || {
                for _ in 0..200_000 {
                    shared.push(Point { level: 0.5, vad: 0.5, open: true });
                }
            })
        };
        while !w.is_finished() {
            assert_eq!(shared.scope().len(), POINTS);
        }
        w.join().expect("the writer");
        assert_eq!(shared.scope().len(), POINTS);
    }

    #[test]
    fn points_pack_and_unpack() {
        let p = Point { level: 0.25, vad: 0.875, open: true };
        let q = Point::unpack(p.pack()).expect("a point");
        assert!((q.level - p.level).abs() < 1e-4 && (q.vad - p.vad).abs() < 1e-4 && q.open);
        assert_eq!(Point::unpack(0), None, "an empty slot is no point");
    }

    /// Any cycle's size (PipeWire's quantum is not a frame's): the sound comes out two frames
    /// later, a point every 40 ms.
    #[test]
    fn it_plays_through_any_cycle_two_frames_late() {
        let x = voice(2.0, 0.3);
        let shared = Arc::new(Shared::default());
        shared.set_threshold(0.0);
        let mut a = Dsp::new(shared.clone());
        let ya = play(&mut a, &x, 1024);
        let mut b = Dsp::new(Arc::new(Shared::default()));
        b.shared.set_threshold(0.0);
        let yb = play(&mut b, &x, 256);
        assert_eq!(ya, yb, "the cycle's size changes nothing");
        assert!(ya[..2 * FRAME].iter().all(|v| *v == 0.0), "nothing before two frames");
        assert!(ya.iter().any(|v| v.abs() > 0.01), "the voice comes through");
        assert_eq!(shared.head(), x.len() / FRAME / PER_POINT);
    }

    /// The raw sound with MIX at 0 comes out as it went in, two frames late.
    #[test]
    fn mix_at_zero_is_the_raw_sound() {
        let x = voice(1.0, 0.3);
        let shared = Arc::new(Shared::default());
        shared.set_threshold(0.0);
        shared.set_knob(2, 0.0);
        let mut d = Dsp::new(shared);
        let y = play(&mut d, &x, 480);
        // (from the third frame on: the gate's first ramp is over)
        for i in 4 * FRAME..x.len() {
            assert!((y[i] - x[i - 2 * FRAME]).abs() < 1e-4, "sample {i}");
        }
    }

    /// Quiet noise shuts the output; the gate opens on a voice.
    #[test]
    fn the_gate_shuts_on_noise_and_opens_on_a_voice() {
        let shared = Arc::new(Shared::default());
        let mut d = Dsp::new(shared.clone());
        let mut x = voice(1.0, 0.0);
        x.extend(voice(2.0, 0.3));
        let y = play(&mut d, &x, 512);
        let quiet = &y[RATE as usize / 2..RATE as usize];
        assert!(quiet.iter().all(|v| v.abs() < 1e-6), "shut in the quiet");
        assert!(y[RATE as usize..].iter().any(|v| v.abs() > 0.01), "open on the voice");
        let pts = shared.since(0);
        assert!(pts.iter().take(20).all(|p| !p.open));
        assert!(pts.iter().skip(30).any(|p| p.open && p.vad >= SURE));
    }

    /// RANGE leaves the quiet turned down, not shut; BYPASS gives the sound as it came in (as late).
    #[test]
    fn range_and_bypass() {
        // the quiet, raw (MIX all dry), the gate shut on it: a tenth of it
        let x = voice(1.0, 0.0);
        let shared = Arc::new(Shared::default());
        shared.set_knob(1, 2.0 / 3.0);
        shared.set_knob(2, 0.0);
        assert_eq!(shared.knob_text(1), "−20 dB");
        let mut d = Dsp::new(shared.clone());
        let y = play(&mut d, &x, 480);
        for i in 4 * FRAME..x.len() {
            assert!((y[i] - 0.1 * x[i - 2 * FRAME]).abs() < 1e-5, "sample {i}");
        }
        let shared = Arc::new(Shared::default());
        shared.set_bypass(true);
        let mut d = Dsp::new(shared);
        let x = voice(1.0, 0.3);
        let y = play(&mut d, &x, 480);
        for i in 4 * FRAME..x.len() {
            assert!((y[i] - x[i - 2 * FRAME]).abs() < 1e-4, "sample {i}");
        }
    }

    /// At another rate than 48 kHz the sound goes through as it is.
    #[test]
    fn another_rate_goes_through() {
        let shared = Arc::new(Shared::default());
        let mut d = Dsp::new(shared.clone());
        let x = voice(0.1, 0.3);
        let mut y = vec![0.0; x.len()];
        d.run(&x, &mut y, 44_100);
        assert_eq!(x, y);
        assert_eq!(shared.rate(), 44_100);
    }

    fn pts(v: &[(f32, f32, bool)]) -> Vec<Point> {
        v.iter().map(|&(level, vad, open)| Point { level, vad, open }).collect()
    }

    #[test]
    fn the_lamps() {
        // quiet noise, then words rnnoise is sure of, between syllables less so
        let mut good = pts(&[(0.15, 0.05, false); 40]);
        for i in 0..60 {
            good.push(Point { level: 0.7, vad: if i % 4 == 0 { 0.55 } else { 0.95 }, open: true });
        }
        assert_eq!(verdict(&good, 0.5), Some(Verdict::Ok));
        // the threshold over the syllables' dips: they are shut
        let mut high = good.clone();
        for (i, p) in high.iter_mut().enumerate().skip(40) {
            p.open = (i - 40) % 4 != 0;
        }
        assert_eq!(verdict(&high, 0.9), Some(Verdict::CutsWords));
        // the threshold under the noise: it opens on it
        let mut low = good.clone();
        for p in low.iter_mut().take(40) {
            p.vad = 0.12;
            p.open = true;
        }
        assert_eq!(verdict(&low, 0.1), Some(Verdict::NoiseLeaks));
        assert_eq!(verdict(&pts(&[(0.15, 0.05, false); 100]), 0.5), None, "no voice heard: no lamp");
    }

    #[test]
    fn learn_sets_the_threshold_between_the_quiet_and_the_words() {
        let quiet = pts(&[(0.12, 0.08, false); LEARN_QUIET]);
        let mut speech = pts(&[(0.12, 0.08, false); 25]);
        speech.extend(pts(&[(0.7, 0.92, true); 100]));
        let l = learn(&quiet, &speech).expect("learnt");
        assert!(l.threshold > 0.08 && l.threshold < 0.92, "{l:?}");
        assert!((l.quiet_db - (0.12 * 60.0 - 60.0)).abs() < 0.01);
        assert_eq!(learn(&quiet, &quiet), None, "no words: nothing learnt");
    }
}
