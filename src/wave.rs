//! WAVEMAKER, a signal generator Patchcord makes itself (ADR 0032): its sound and its settings,
//! apart from PipeWire so `cargo test` can play it. It plays in a `pw_stream` of Patchcord's own
//! (`pw.rs`), mono, at 48 kHz (PipeWire resamples it to the graph's rate). Its VOLUME and MUTE are
//! its own, applied here: PipeWire's volume on the stream's node didn't take (2026-11-30: its
//! Props stayed at 1.0, even set from pw-cli).
//!
//! Its settings, set on its face (docs/design/testtone, freq-3.png):
//! - RANGE: a decade, 20–200 Hz, 200 Hz–2 kHz or 2–20 kHz;
//! - FREQ: across that decade, on an even scale (as a function generator's dial);
//! - WAVE: SINE, SQUARE, SAW (band-limited: no aliasing up high), WHITE or PINK noise (no pitch).
//!
//! The real-time side (`Gen::run`) never allocates, locks or waits: the settings come in as
//! atomics.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::Relaxed};

/// The rate it plays at.
pub const RATE: u32 = 48_000;
/// How loud a wave is before PipeWire's VOLUME: −6 dBFS peak, so a square at 100% doesn't clip.
const LEVEL: f32 = 0.5;

/// The waves, as the switch names them (top to bottom).
pub const WAVES: [&str; 5] = ["SINE", "SQUARE", "SAW", "WHITE", "PINK"];
/// The decades RANGE switches between (Hz), as the switch names them (top to bottom: the highest
/// first, as on gear).
pub const RANGES: [(f32, f32, &str); 3] = [(2000.0, 20_000.0, "2k–20k"), (200.0, 2000.0, "200–2k"), (20.0, 200.0, "20–200")];

/// What the face and the real-time side share.
pub struct Shared {
    freq: AtomicU32,
    wave: AtomicU8,
    range: AtomicU8,
    /// VOLUME as PipeWire keeps a volume (linear: the knob's 30% is 0.3³), and MUTE
    volume: AtomicU32,
    mute: AtomicBool,
}

/// VOLUME as it starts: 30% of the knob's way.
pub const START_VOLUME: f32 = 0.3 * 0.3 * 0.3;

impl Default for Shared {
    /// 440 Hz, a sine, the decade 200 Hz–2 kHz, at 30%.
    fn default() -> Self {
        Shared { freq: AtomicU32::new(440f32.to_bits()), wave: AtomicU8::new(0), range: AtomicU8::new(1), volume: AtomicU32::new(START_VOLUME.to_bits()), mute: AtomicBool::new(false) }
    }
}

impl Shared {
    /// VOLUME (linear, as PipeWire keeps a volume) and MUTE.
    pub fn volume(&self) -> f32 {
        f32::from_bits(self.volume.load(Relaxed))
    }
    pub fn mute(&self) -> bool {
        self.mute.load(Relaxed)
    }
    pub fn set_mix(&self, volume: f32, mute: bool) {
        self.volume.store(volume.clamp(0.0, 4.0).to_bits(), Relaxed);
        self.mute.store(mute, Relaxed);
    }
    pub fn freq(&self) -> f32 {
        f32::from_bits(self.freq.load(Relaxed))
    }
    /// Sets the frequency, within its decade.
    pub fn set_freq(&self, hz: f32) {
        let (lo, hi, _) = RANGES[self.range()];
        self.freq.store(hz.clamp(lo, hi).to_bits(), Relaxed);
    }
    /// The wave (`WAVES`' index).
    pub fn wave(&self) -> usize {
        (self.wave.load(Relaxed) as usize).min(WAVES.len() - 1)
    }
    pub fn set_wave(&self, w: usize) {
        self.wave.store(w.min(WAVES.len() - 1) as u8, Relaxed);
    }
    /// The decade (`RANGES`' index).
    pub fn range(&self) -> usize {
        (self.range.load(Relaxed) as usize).min(RANGES.len() - 1)
    }
    /// Switches the decade; the frequency kept where it is if it is in it, else to its nearer end.
    pub fn set_range(&self, r: usize) {
        self.range.store(r.min(RANGES.len() - 1) as u8, Relaxed);
        self.set_freq(self.freq());
    }
    /// Whether the wave has a pitch (the noises don't: FREQ is dimmed for them).
    pub fn pitched(&self) -> bool {
        self.wave() < 3
    }
    /// FREQ's knob, 0…1 of its way across the decade.
    pub fn knob(&self) -> f32 {
        let (lo, hi, _) = RANGES[self.range()];
        (self.freq() - lo) / (hi - lo)
    }
    pub fn set_knob(&self, v: f32) {
        let (lo, hi, _) = RANGES[self.range()];
        self.set_freq(lo + (hi - lo) * v.clamp(0.0, 1.0));
    }
}

/// The values round FREQ's knob a click goes to, in its decade: 0, 1/6, 1/3, 2/3, 5/6 and all of
/// its way, at its scale's long ticks (−135°, −90°, −45°, 45°, 90°, 135°).
pub fn stops(range: usize) -> [(f32, f64); 6] {
    let (lo, hi, _) = RANGES[range.min(RANGES.len() - 1)];
    [0.0, 1.0 / 6.0, 1.0 / 3.0, 2.0 / 3.0, 5.0 / 6.0, 1.0].map(|f| (lo + (hi - lo) * f as f32, -135.0 + 270.0 * f))
}

/// A frequency as the face and the screen say it: 440 Hz, 1.25 kHz, 63.5 Hz.
pub fn hz_text(hz: f32) -> String {
    if hz >= 1000.0 {
        let k = format!("{:.2}", hz / 1000.0);
        format!("{} kHz", k.trim_end_matches('0').trim_end_matches('.'))
    } else if hz < 100.0 {
        let t = format!("{hz:.1}");
        format!("{} Hz", t.trim_end_matches('0').trim_end_matches('.'))
    } else {
        format!("{hz:.0} Hz")
    }
}

/// A stop's value as round the knob: 200, 1.4k, 20k.
pub fn stop_text(hz: f32) -> String {
    if hz >= 1000.0 {
        let k = format!("{:.1}", hz / 1000.0);
        format!("{}k", k.trim_end_matches('0').trim_end_matches('.'))
    } else {
        format!("{hz:.0}")
    }
}

/// The sound.
pub struct Gen {
    phase: f32,
    /// the gain it played at last: a change goes over a cycle, not at once (a step clicks)
    gain: f32,
    rng: u32,
    /// pink noise's filter (Paul Kellet's): white through seven poles
    pink: [f32; 7],
}

impl Default for Gen {
    fn default() -> Self {
        Gen { phase: 0.0, gain: 0.0, rng: 0x9e37_79b9, pink: [0.0; 7] }
    }
}

/// PolyBLEP: the step a square's or saw's edge makes, smoothed over a sample either side (`t` the
/// phase, `dt` a sample's step), so the edges don't alias.
fn blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let t = t / dt;
        2.0 * t - t * t - 1.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt;
        t * t + 2.0 * t + 1.0
    } else {
        0.0
    }
}

impl Gen {
    fn white(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// One cycle's worth into `out`, at `RATE`. Real-time safe.
    pub fn run(&mut self, s: &Shared, out: &mut [f32]) {
        let (wave, hz) = (s.wave(), s.freq());
        let dt = hz / RATE as f32;
        let (from, to) = (self.gain, if s.mute() { 0.0 } else { s.volume() });
        let n = out.len().max(1) as f32;
        for (i, o) in out.iter_mut().enumerate() {
            let g = from + (to - from) * (i + 1) as f32 / n;
            let t = self.phase;
            let v = match wave {
                0 => (t * std::f32::consts::TAU).sin(),
                1 => {
                    let sq = if t < 0.5 { 1.0 } else { -1.0 };
                    sq + blep(t, dt) - blep((t + 0.5) % 1.0, dt)
                }
                2 => 2.0 * t - 1.0 - blep(t, dt),
                3 => self.white(),
                _ => {
                    let w = self.white();
                    let p = &mut self.pink;
                    p[0] = 0.99886 * p[0] + w * 0.0555179;
                    p[1] = 0.99332 * p[1] + w * 0.0750759;
                    p[2] = 0.96900 * p[2] + w * 0.153_852;
                    p[3] = 0.86650 * p[3] + w * 0.3104856;
                    p[4] = 0.55000 * p[4] + w * 0.5329522;
                    p[5] = -0.7616 * p[5] - w * 0.0168980;
                    let v = p[0] + p[1] + p[2] + p[3] + p[4] + p[5] + p[6] + w * 0.5362;
                    p[6] = w * 0.115926;
                    v * 0.11
                }
            };
            *o = v * LEVEL * g;
            self.phase = (t + dt) % 1.0;
        }
        self.gain = to;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(s: &Shared, n: usize) -> Vec<f32> {
        // (at 100%: the wave as it is)
        s.set_mix(1.0, false);
        let mut g = Gen { gain: 1.0, ..Gen::default() };
        let mut out = vec![0.0; n];
        g.run(s, &mut out);
        out
    }

    /// A sine at 1 kHz goes round 1000 times a second, at −6 dBFS.
    #[test]
    fn a_sine_at_its_frequency() {
        let s = Shared::default();
        s.set_freq(1000.0);
        let y = play(&s, RATE as usize);
        let ups = y.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        assert!((999..=1001).contains(&ups), "{ups} crossings");
        let peak = y.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!((peak - LEVEL).abs() < 0.01, "{peak}");
    }

    /// Every wave stays under full scale, and the noises are noise (no two samples alike in a row).
    #[test]
    fn every_wave_stays_under_full_scale() {
        let s = Shared::default();
        for (w, name) in WAVES.iter().enumerate() {
            s.set_wave(w);
            let y = play(&s, RATE as usize);
            let peak = y.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(peak <= 0.9 && peak > 0.05, "{name}: {peak}");
        }
        s.set_wave(4);
        assert!(!s.pitched(), "noise has no pitch");
        s.set_wave(0);
        assert!(s.pitched());
    }

    /// VOLUME and MUTE are its own: 30% to start, MUTE silent.
    #[test]
    fn volume_and_mute() {
        let s = Shared::default();
        assert!((s.volume() - 0.027).abs() < 1e-6);
        s.set_mix(0.125, true);
        let mut g = Gen::default();
        let mut out = vec![1.0; 4800];
        g.run(&s, &mut out);
        g.run(&s, &mut out);
        assert!(out.iter().all(|v| *v == 0.0), "muted");
    }

    /// The decade bounds the frequency: switched to another, it goes to its nearer end; the knob
    /// goes evenly across it; the values round it are its sixths.
    #[test]
    fn the_range_bounds_the_frequency() {
        let s = Shared::default();
        assert_eq!((s.freq(), s.range()), (440.0, 1));
        s.set_range(2);
        assert_eq!(s.freq(), 200.0);
        s.set_range(0);
        assert_eq!(s.freq(), 2000.0);
        s.set_knob(0.5);
        assert_eq!(s.freq(), 11_000.0);
        assert_eq!(stops(1).map(|(hz, _)| stop_text(hz)), ["200", "500", "800", "1.4k", "1.7k", "2k"].map(String::from));
        assert_eq!((hz_text(440.0), hz_text(1250.0), hz_text(63.5)), ("440 Hz".into(), "1.25 kHz".into(), "63.5 Hz".into()));
    }
}
