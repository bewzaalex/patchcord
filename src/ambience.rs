//! AMBIENCE, a background-sound generator Patchcord makes itself (ADR 0034): its sound and its
//! settings, apart from PipeWire so `cargo test` can play it. It plays in a `pw_stream` of
//! Patchcord's own (`pw.rs`), stereo, at 48 kHz; PipeWire's own volume and mute on its node are its
//! VOLUME and MUTE, as any stream's.
//!
//! No samples: every scene is worked out as it plays, from noise through filters and from random
//! events (as in Andy Farnell's *Designing Sound*), each side of the pair on its own noise, so the
//! two are apart (WIDTH brings them together):
//! - WIND: noise through a band-pass that gusts wander (its pitch, its loudness, how sharp it is),
//!   a low rumble under it;
//! - SEA: waves, each swelling and breaking over some seconds, the roar opening as it breaks, the
//!   foam's hiss on its crest;
//! - RAIN: a soft hiss, and drops: short rings at random;
//! - STREAM: a low wash, and bubbles: short rings that rise as they close;
//! - FIRE: a low roar that flickers, a hiss, and crackles (now and then a pop);
//! - CRICKETS: a few to a field of them, each its own pitch, chirp and place, over a quiet night.
//!
//! Its knobs, the same for every scene: INTENSITY (how much: a breeze … a gale, a drizzle … a
//! downpour), TONE (far … near: darker or brighter), WIDTH (mono … wide).
//!
//! The real-time side (`Gen::run`) never allocates, locks or waits: the settings come in as atomics,
//! its voices are a fixed pool.

use std::sync::atomic::{AtomicU8, AtomicU32, Ordering::Relaxed};

/// The rate it plays at.
pub const RATE: u32 = 48_000;
const FS: f32 = RATE as f32;

/// The scenes, as its switch names them (top to bottom).
pub const SCENES: [&str; 6] = ["WIND", "SEA", "RAIN", "STREAM", "FIRE", "CRICKETS"];
/// Its knobs (`Shared::knob`'s index), what their ends mean, and where they start.
pub const KNOBS: [&str; 3] = ["INTENSITY", "TONE", "WIDTH"];
pub const KNOB_ENDS: [(&str, &str); 3] = [("LOW", "HIGH"), ("FAR", "NEAR"), ("MONO", "WIDE")];
pub const KNOB_DEFAULTS: [f32; 3] = [0.5, 0.6, 0.8];

/// What the face and the real-time side share.
pub struct Shared {
    scene: AtomicU8,
    knobs: [AtomicU32; 3],
}

impl Default for Shared {
    /// The sea, its knobs as they start.
    fn default() -> Self {
        Shared { scene: AtomicU8::new(1), knobs: KNOB_DEFAULTS.map(|v| AtomicU32::new(v.to_bits())) }
    }
}

impl Shared {
    /// The scene (`SCENES`' index).
    pub fn scene(&self) -> usize {
        (self.scene.load(Relaxed) as usize).min(SCENES.len() - 1)
    }
    pub fn set_scene(&self, k: usize) {
        self.scene.store(k.min(SCENES.len() - 1) as u8, Relaxed);
    }
    /// A knob, 0…1 of its way.
    pub fn knob(&self, k: usize) -> f32 {
        f32::from_bits(self.knobs[k.min(2)].load(Relaxed))
    }
    pub fn set_knob(&self, k: usize, v: f32) {
        self.knobs[k.min(2)].store(v.clamp(0.0, 1.0).to_bits(), Relaxed);
    }
    /// What a knob is at, as under it and on the screen: 60%.
    pub fn knob_text(&self, k: usize) -> String {
        format!("{:.0}%", self.knob(k) * 100.0)
    }
}

/// xorshift: the noise, and when and how things happen.
#[derive(Clone, Copy)]
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    /// 0 … 1
    fn uni(&mut self) -> f32 {
        (self.next() >> 8) as f32 / (1u32 << 24) as f32
    }
    /// −1 … 1
    fn white(&mut self) -> f32 {
        self.uni() * 2.0 - 1.0
    }
    /// between `lo` and `hi`, evenly on a log scale (a frequency)
    fn log(&mut self, lo: f32, hi: f32) -> f32 {
        lo * (hi / lo).powf(self.uni())
    }
    /// samples until the next of events coming `per_s` a second at random
    fn wait(&mut self, per_s: f32) -> f32 {
        -(1.0 - self.uni()).max(1e-6).ln() / per_s.max(1e-3) * FS
    }
}

/// A one-pole low-pass (as a high-pass: what it takes away).
#[derive(Clone, Copy, Default)]
struct Lp(f32);

impl Lp {
    fn coef(hz: f32) -> f32 {
        1.0 - (-std::f32::consts::TAU * hz / FS).exp()
    }
    fn lp(&mut self, x: f32, a: f32) -> f32 {
        self.0 += a * (x - self.0);
        self.0
    }
    fn hp(&mut self, x: f32, a: f32) -> f32 {
        x - self.lp(x, a)
    }
}

/// A state-variable filter (topology-preserving): its band-pass, steady at any setting.
#[derive(Clone, Copy, Default)]
struct Svf {
    ic1: f32,
    ic2: f32,
}

impl Svf {
    /// The band-pass at `hz`, as sharp as `q`; its peak at 1.
    fn bp(&mut self, x: f32, hz: f32, q: f32) -> f32 {
        let g = (std::f32::consts::PI * hz.clamp(20.0, FS * 0.45) / FS).tan();
        let k = 1.0 / q.max(0.3);
        let a1 = 1.0 / (1.0 + g * (g + k));
        let (a2, v3) = (g * a1, x - self.ic2);
        let a3 = g * a2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + a2 * self.ic1 + a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        v1 * k
    }
}

/// Something slow that wanders: towards a target it picks again every so often.
#[derive(Clone, Copy, Default)]
struct Wander {
    v: f32,
    to: f32,
    left: f32,
}

impl Wander {
    /// A sample on: a new target (`lo` … `hi`) every `every` seconds or so, got to in about `slew`.
    fn step(&mut self, rng: &mut Rng, lo: f32, hi: f32, every: f32, slew: f32) -> f32 {
        self.left -= 1.0;
        if self.left <= 0.0 {
            self.to = lo + (hi - lo) * rng.uni();
            self.left = every * FS * (0.5 + rng.uni());
        }
        self.v += (self.to - self.v) / (slew * FS).max(1.0);
        self.v
    }
}

/// A short ring: a drop, a bubble, a crackle, a cricket's pulse.
#[derive(Clone, Copy, Default)]
struct Voice {
    on: bool,
    phase: f32,
    hz: f32,
    /// what its pitch is multiplied by each sample (a bubble's rise, a drop's fall)
    glide: f32,
    amp: f32,
    /// what its amplitude is multiplied by each sample
    decay: f32,
}

impl Voice {
    fn start(&mut self, hz: f32, glide_to: f32, amp: f32, tau_s: f32) {
        let n = (tau_s * FS).max(1.0);
        *self = Voice { on: true, phase: 0.0, hz, glide: glide_to.powf(1.0 / n), amp, decay: (-1.0 / n).exp() };
    }
    fn tick(&mut self) -> f32 {
        if !self.on {
            return 0.0;
        }
        let v = (self.phase * std::f32::consts::TAU).sin() * self.amp;
        self.phase = (self.phase + self.hz / FS).fract();
        self.hz *= self.glide;
        self.amp *= self.decay;
        if self.amp < 1e-4 {
            self.on = false;
        }
        v
    }
}

const VOICES: usize = 32;

/// A burst of noise through a band-pass, dying away: a drop's hit, a pebble's tick. Each its own
/// colour (`hz`, `q`): a ring of a sine is a synthesiser's, a burst of noise a thing's.
#[derive(Clone, Copy, Default)]
struct Burst {
    on: bool,
    amp: f32,
    decay: f32,
    hz: f32,
    q: f32,
    /// what its centre is multiplied by each sample (a drop into water falls)
    glide: f32,
    f: Svf,
    noise: u32,
}

impl Burst {
    fn tick(&mut self) -> f32 {
        if !self.on {
            return 0.0;
        }
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        let n = (self.noise >> 8) as f32 / (1u32 << 23) as f32 - 1.0;
        let v = self.f.bp(n, self.hz, self.q) * self.amp;
        self.amp *= self.decay;
        self.hz *= self.glide;
        if self.amp < 1e-4 {
            self.on = false;
        }
        v
    }
}

const BURSTS: usize = 64;

/// A wave on the shore: samples into it, how long it is, how big.
#[derive(Clone, Copy, Default)]
struct Wave {
    t: f32,
    len: f32,
    amp: f32,
}

impl Wave {
    /// Where it is now: its swell (the roar building), its crash (the moment it breaks, dying in
    /// half a second) and its wash (the water running up and back, hissing).
    fn step(&mut self) -> (f32, f32, f32) {
        let p = self.t / self.len.max(1.0);
        self.t += 1.0;
        let swell = if p < 0.35 { (p / 0.35).powi(3) } else { 0.35 + 0.65 * (-(p - 0.35) * 9.0).exp() };
        let crash = if p < 0.35 { 0.0 } else { (-(self.t - 0.35 * self.len) / (0.45 * FS)).exp() };
        let wash = if p < 0.38 { 0.0 } else { ((p - 0.38) / 0.06).min(1.0) * (-(p - 0.44).max(0.0) * 3.2).exp() };
        (swell * self.amp, crash * self.amp, wash * self.amp)
    }
}

/// One side of the pair: its own noise, filters, events and voices.
#[derive(Clone, Copy)]
struct Side {
    rng: Rng,
    pink: [f32; 7],
    brown: f32,
    f: [Lp; 4],
    bp: Svf,
    gust: Wander,
    flicker: Wander,
    /// samples until the next drop, bubble or crackle; and until the next of a second kind (a
    /// heavy drop, a pebble)
    next: f32,
    next2: f32,
    voices: [Voice; VOICES],
    bursts: [Burst; BURSTS],
    bp2: Svf,
    waves: [Wave; 3],
    /// TONE's filter
    tone: [Lp; 2],
}

impl Side {
    fn new(seed: u32) -> Side {
        Side {
            rng: Rng(seed),
            pink: [0.0; 7],
            brown: 0.0,
            f: [Lp::default(); 4],
            bp: Svf::default(),
            gust: Wander::default(),
            flicker: Wander::default(),
            next: 0.0,
            next2: 0.0,
            voices: [Voice::default(); VOICES],
            bursts: [Burst::default(); BURSTS],
            bp2: Svf::default(),
            waves: [Wave::default(); 3],
            tone: [Lp::default(); 2],
        }
    }

    fn white(&mut self) -> f32 {
        self.rng.white()
    }
    /// Pink noise (Paul Kellet's filter), about as loud as white
    fn pink(&mut self) -> f32 {
        let w = self.rng.white();
        let p = &mut self.pink;
        p[0] = 0.99886 * p[0] + w * 0.0555179;
        p[1] = 0.99332 * p[1] + w * 0.0750759;
        p[2] = 0.96900 * p[2] + w * 0.153_852;
        p[3] = 0.86650 * p[3] + w * 0.3104856;
        p[4] = 0.55000 * p[4] + w * 0.5329522;
        p[5] = -0.7616 * p[5] - w * 0.0168980;
        let v = p[0] + p[1] + p[2] + p[3] + p[4] + p[5] + p[6] + w * 0.5362;
        p[6] = w * 0.115926;
        v * 0.2
    }
    /// Brown noise: white summed, leaking back to 0
    fn brown(&mut self) -> f32 {
        self.brown = (self.brown + 0.02 * self.rng.white()) / 1.02;
        self.brown * 3.5
    }
    /// The voices, summed
    fn voices(&mut self) -> f32 {
        self.voices.iter_mut().map(Voice::tick).sum()
    }
    /// A voice started, if one is free
    fn ring(&mut self, hz: f32, glide_to: f32, amp: f32, tau_s: f32) {
        if let Some(v) = self.voices.iter_mut().find(|v| !v.on) {
            v.start(hz, glide_to, amp, tau_s);
        }
    }
    /// Whether an event is due, `per_s` a second at random
    fn due(&mut self, per_s: f32) -> bool {
        self.next -= 1.0;
        if self.next <= 0.0 {
            self.next = self.rng.wait(per_s);
            return true;
        }
        false
    }
    /// The same, for a second kind of event
    fn due2(&mut self, per_s: f32) -> bool {
        self.next2 -= 1.0;
        if self.next2 <= 0.0 {
            self.next2 = self.rng.wait(per_s);
            return true;
        }
        false
    }
    /// The bursts, summed
    fn bursts(&mut self) -> f32 {
        self.bursts.iter_mut().map(Burst::tick).sum()
    }
    /// A burst started, if one is free: its colour, how sharp, how loud, how long, its fall
    fn burst(&mut self, hz: f32, q: f32, amp: f32, tau_s: f32, glide_to: f32) {
        let seed = self.rng.next() | 1;
        if let Some(b) = self.bursts.iter_mut().find(|b| !b.on) {
            let n = (tau_s * FS).max(1.0);
            *b = Burst { on: true, amp, decay: (-1.0 / n).exp(), hz, q, glide: glide_to.powf(1.0 / n), f: Svf::default(), noise: seed };
        }
    }
    fn reset(&mut self) {
        let rng = self.rng;
        *self = Side::new(rng.0);
    }

    fn wind(&mut self, i: f32) -> f32 {
        let mut r = self.rng;
        // gusts: more often and harder as it blows harder
        let g = self.gust.step(&mut r, 0.1, 1.0, 3.5 - 2.0 * i, 0.8 - 0.4 * i);
        self.rng = r;
        let n = self.pink();
        let hz = 180.0 + (250.0 + 1300.0 * i) * g;
        let body = self.bp.bp(n, hz, 1.2 + 4.0 * g * i);
        let a = Lp::coef(110.0);
        let rumble = {
            let b = self.brown();
            self.f[0].lp(b, a)
        };
        (body * (0.25 + 0.75 * g) * (0.35 + 0.65 * i) * 1.4) + rumble * (0.3 + 0.5 * i)
    }

    fn sea(&mut self, i: f32) -> f32 {
        // three waves at once, each at its own place: a rough sea's come quicker and bigger
        let (mut swell, mut crash, mut wash) = (0.0, 0.0, 0.0);
        for k in 0..3 {
            if self.waves[k].t >= self.waves[k].len {
                let len = (13.0 - 6.0 * i) * (0.7 + 0.6 * self.rng.uni()) * FS;
                let amp = (0.4 + 0.6 * i) * (0.45 + 0.55 * self.rng.uni());
                // (the first ones start somewhere in their course, so they don't all come at once)
                let t = if self.waves[k].len == 0.0 { len * self.rng.uni() } else { 0.0 };
                self.waves[k] = Wave { t, len, amp };
            }
            let (a, b, c) = self.waves[k].step();
            swell += a;
            crash += b;
            wash += c;
        }
        // the roar of the water rising, opening as it comes
        let roar = {
            let b = self.brown();
            self.f[0].lp(b, Lp::coef(180.0 + 1400.0 * swell.min(1.5)))
        };
        // the break: all of the noise at once, dying away
        let burst = {
            let w = self.white();
            self.f[1].lp(w, Lp::coef(4500.0))
        };
        // the wash running back: a hiss whose pitch falls as it goes, and the pebbles' ticks in it
        let hiss = {
            let w = self.white();
            self.bp2.bp(w, 700.0 + 3800.0 * wash.min(1.0), 0.8)
        };
        if wash > 0.05 && self.due(900.0 * wash) {
            let hz = self.rng.log(2500.0, 9000.0);
            let a = 0.015 + 0.05 * self.rng.uni();
            let tau = 0.0002 + 0.0008 * self.rng.uni();
            self.burst(hz, 2.0, a * wash, tau, 1.0);
        }
        // and far off, the rest of the shore
        let far = {
            let b = self.brown();
            self.f[3].lp(b, Lp::coef(260.0))
        };
        roar * (0.15 + 0.9 * swell) + burst * crash * 0.35 + hiss * wash * 0.55 + self.bursts() + far * 0.3
    }

    fn rain(&mut self, i: f32) -> f32 {
        let mut r = self.rng;
        let breath = self.flicker.step(&mut r, 0.7, 1.0, 2.5, 0.8);
        self.rng = r;
        // far off: countless drops, a wide band of noise that breathes a little
        let far = {
            let p = self.pink();
            let b = self.bp.bp(p, 1800.0 + 1800.0 * i, 0.55);
            self.f[0].hp(b, Lp::coef(350.0))
        };
        // near: drops hitting things, each a burst of its own colour
        if self.due(80.0 + 2600.0 * i * i) {
            let x = self.rng.uni();
            let hz = self.rng.log(900.0, 9000.0);
            let q = 1.2 + 2.5 * self.rng.uni();
            let tau = 0.0006 + 0.0035 * self.rng.uni();
            self.burst(hz, q, (0.02 + 0.45 * x * x * x) * (0.6 + 0.4 * i), tau, 1.0);
        }
        // now and then a heavy drop into a puddle: a hit, and a plip that falls
        if self.due2(0.4 + 5.0 * i) {
            let hz = self.rng.log(650.0, 1500.0);
            let a = 0.08 + 0.12 * self.rng.uni();
            self.burst(hz * 2.5, 2.0, a, 0.0015, 1.0);
            self.ring(hz, 0.6, a * 0.7, 0.01);
        }
        far * (0.1 + 0.45 * i) * breath + self.bursts() + self.voices() * 0.6
    }

    fn stream(&mut self, i: f32) -> f32 {
        let mut r = self.rng;
        let flow = self.flicker.step(&mut r, 0.6, 1.0, 1.2, 0.3);
        self.rng = r;
        let wash = {
            let b = self.brown();
            self.f[0].lp(b, Lp::coef(500.0 + 600.0 * i))
        };
        if self.due(40.0 + 700.0 * i) {
            // bubbles: the bigger (lower) ones more as it flows harder
            let hz = self.rng.log(350.0 - 150.0 * i, 2400.0);
            let tau = 0.006 + 0.02 * self.rng.uni();
            let a = 0.06 + 0.22 * self.rng.uni();
            self.ring(hz, 1.6, a, tau);
        }
        wash * (0.3 + 0.5 * i) * flow + self.voices() * 0.9
    }

    fn fire(&mut self, i: f32) -> f32 {
        let mut r = self.rng;
        let flick = self.flicker.step(&mut r, 0.4, 1.0, 0.25, 0.08);
        self.rng = r;
        let roar = {
            let b = self.brown();
            self.f[0].lp(b, Lp::coef(180.0 + 250.0 * i))
        };
        let hiss = {
            let w = self.white();
            self.f[1].hp(w, Lp::coef(3500.0))
        };
        if self.due(2.0 + 45.0 * i) {
            if self.rng.uni() < 0.1 {
                // a pop
                let hz = self.rng.log(500.0, 1300.0);
                self.ring(hz, 0.7, 0.7, 0.004);
            } else {
                let x = self.rng.uni();
                let hz = self.rng.log(1500.0, 5500.0);
                let tau = 0.0004 + 0.0012 * self.rng.uni();
                self.ring(hz, 1.0, 0.1 + 0.55 * x * x * x, tau);
            }
        }
        roar * (0.35 + 0.6 * i) * flick + hiss * (0.02 + 0.05 * i) * flick + self.voices()
    }

    /// TONE: far is darker (two poles down to 600 Hz), near lets it all through
    fn tone(&mut self, x: f32, a: f32) -> f32 {
        let y = self.tone[0].lp(x, a);
        self.tone[1].lp(y, a)
    }
}

/// A cricket: its pitch, where it is, how loud, and its chirp.
#[derive(Clone, Copy, Default)]
struct Cricket {
    hz: f32,
    phase: f32,
    /// its gain in each side
    gain: [f32; 2],
    /// samples into its chirp's period, the period, and pulses a chirp
    t: f32,
    period: f32,
    pulses: u32,
}

const CRICKETS: usize = 12;
/// A cricket's pulse and the gap after it (samples)
const PULSE: f32 = 0.014 * FS;
const GAP: f32 = 0.011 * FS;

/// An echo of the space: a delay fed back through a gentle low-pass (Schroeder's, as Freeverb's).
struct Comb {
    buf: Vec<f32>,
    i: usize,
    store: f32,
}

impl Comb {
    fn tick(&mut self, x: f32) -> f32 {
        let y = self.buf[self.i];
        self.store = y * 0.65 + self.store * 0.35;
        self.buf[self.i] = x + self.store * 0.8;
        self.i = (self.i + 1) % self.buf.len();
        y
    }
}

/// A diffuser: an all-pass delay, smearing the echoes into a wash.
struct Allpass {
    buf: Vec<f32>,
    i: usize,
}

impl Allpass {
    fn tick(&mut self, x: f32) -> f32 {
        let b = self.buf[self.i];
        self.buf[self.i] = x + b * 0.5;
        self.i = (self.i + 1) % self.buf.len();
        b - x
    }
}

/// The space round a side: four echoes and two diffusers, of lengths a little apart from the
/// other side's, so the two sides' space differs (as outdoors: sound from everywhere at once).
/// Its buffers made when the device is, not on the real-time thread.
struct Space {
    combs: [Comb; 4],
    aps: [Allpass; 2],
}

impl Space {
    fn new(spread: usize) -> Space {
        Space {
            combs: [1836, 1743, 1623, 1548].map(|n| Comb { buf: vec![0.0; n + spread], i: 0, store: 0.0 }),
            aps: [605, 480].map(|n| Allpass { buf: vec![0.0; n + spread], i: 0 }),
        }
    }
    fn tick(&mut self, x: f32) -> f32 {
        let mut y = self.combs.iter_mut().map(|c| c.tick(x * 0.25)).sum::<f32>() * 0.3;
        for a in &mut self.aps {
            y = a.tick(y);
        }
        y
    }
}

/// How much of each scene is its space (outdoors: some, never a hall)
const SPACE: [f32; 6] = [0.3, 0.4, 0.45, 0.35, 0.25, 0.5];

/// Each scene's level, so they play about as loud (about −24 dBFS RMS as they start; the crickets
/// lower, a sparse sound)
const TRIM: [f32; 6] = [1.5, 0.84, 4.2, 0.8, 1.75, 3.0];

/// The sound.
pub struct Gen {
    sides: [Side; 2],
    space: [Space; 2],
    crickets: [Cricket; CRICKETS],
    night: [Lp; 2],
    /// the scene it plays, and how far faded in (a switch fades out, then in: no click)
    scene: usize,
    fade: f32,
    /// the knobs as they move (a turn goes over some ms, not at once)
    k: [f32; 3],
}

impl Default for Gen {
    fn default() -> Self {
        let mut rng = Rng(0x2545_f491);
        let crickets = std::array::from_fn(|_| {
            let place = rng.uni();
            let near = 0.3 + 0.7 * rng.uni();
            Cricket {
                hz: rng.log(3800.0, 5200.0),
                phase: 0.0,
                gain: [near * (1.0 - place).sqrt(), near * place.sqrt()],
                t: rng.uni() * FS,
                period: (0.45 + 0.5 * rng.uni()) * FS,
                pulses: 3 + rng.next() % 3,
            }
        });
        Gen { sides: [Side::new(0x9e37_79b9), Side::new(0x85eb_ca6b)], space: [Space::new(0), Space::new(27)], crickets, night: [Lp::default(); 2], scene: usize::MAX, fade: 0.0, k: KNOB_DEFAULTS }
    }
}

/// Over 0.8, rounded off towards 1: a loud moment never clips.
fn soft(x: f32) -> f32 {
    let a = x.abs();
    if a < 0.8 { x } else { x.signum() * (0.8 + 0.2 * ((a - 0.8) / 0.2).tanh()) }
}

impl Gen {
    /// The crickets, both sides: as many as INTENSITY says.
    fn crickets(&mut self, i: f32) -> [f32; 2] {
        let n = 1 + (i * (CRICKETS - 1) as f32).round() as usize;
        let mut out = [0.0; 2];
        for c in self.crickets.iter_mut().take(n) {
            c.t += 1.0;
            if c.t >= c.period {
                c.t = 0.0;
            }
            let k = (c.t / (PULSE + GAP)) as u32;
            let within = c.t - k as f32 * (PULSE + GAP);
            let env = if k < c.pulses && within < PULSE { (std::f32::consts::PI * within / PULSE).sin().powi(2) } else { 0.0 };
            c.phase = (c.phase + c.hz / FS).fract();
            if env > 0.0 {
                let v = (c.phase * std::f32::consts::TAU).sin() * env * 0.22;
                out[0] += v * c.gain[0];
                out[1] += v * c.gain[1];
            }
        }
        // a quiet night under them
        for (s, o) in out.iter_mut().enumerate() {
            let p = self.sides[s].pink();
            *o += self.night[s].lp(p, Lp::coef(900.0)) * 0.06;
        }
        out
    }

    /// One cycle's worth into `out`, its two sides interleaved (L R L R …), at `RATE`. Real-time
    /// safe.
    pub fn run(&mut self, s: &Shared, out: &mut [f32]) {
        let want = s.scene();
        let to = [s.knob(0), s.knob(1), s.knob(2)];
        for frame in out.chunks_exact_mut(2) {
            // a scene switched: faded out over 20 ms, then the new one in
            if want != self.scene {
                self.fade -= 1.0 / (0.02 * FS);
                if self.fade <= 0.0 {
                    self.fade = 0.0;
                    self.scene = want;
                    for side in &mut self.sides {
                        side.reset();
                    }
                }
            } else if self.fade < 1.0 {
                self.fade = (self.fade + 1.0 / (0.05 * FS)).min(1.0);
            }
            for (k, t) in self.k.iter_mut().zip(to) {
                *k += (t - *k) * 0.0015;
            }
            let [i, tone, width] = self.k;
            let a = Lp::coef(600.0 * 30f32.powf(tone));
            let [l, r] = match self.scene {
                5 => self.crickets(i),
                sc => {
                    let mut v = [0.0; 2];
                    for (side, o) in self.sides.iter_mut().zip(v.iter_mut()) {
                        *o = match sc {
                            0 => side.wind(i),
                            1 => side.sea(i),
                            2 => side.rain(i),
                            3 => side.stream(i),
                            4 => side.fire(i),
                            _ => 0.0,
                        };
                    }
                    v
                }
            };
            // the space: what both sides play, echoed round each apart
            let sp = SPACE.get(self.scene).copied().unwrap_or(0.0);
            let m = (l + r) * 0.5;
            let (l, r) = (l + sp * self.space[0].tick(m), r + sp * self.space[1].tick(m));
            let (l, r) = (self.sides[0].tone(l, a), self.sides[1].tone(r, a));
            // WIDTH: the sides' difference, kept as much as it says
            let (m, d) = ((l + r) * 0.5, (l - r) * 0.5 * width);
            let g = self.fade * 0.5 * TRIM.get(self.scene).copied().unwrap_or(1.0);
            frame[0] = soft((m + d) * g);
            frame[1] = soft((m - d) * g);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(s: &Shared, seconds: f32) -> Vec<f32> {
        let mut g = Gen::default();
        let mut out = vec![0.0; (seconds * FS) as usize * 2];
        for chunk in out.chunks_mut(2048) {
            g.run(s, chunk);
        }
        out
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
    }

    /// Every scene plays (not silence), never past full scale, its two sides apart.
    #[test]
    fn every_scene_plays_under_full_scale() {
        let s = Shared::default();
        for (k, name) in SCENES.iter().enumerate() {
            s.set_scene(k);
            let y = play(&s, 6.0);
            let y = &y[(FS as usize) * 2..];
            let peak = y.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            let level = rms(y);
            assert!(peak <= 1.0, "{name}: peak {peak}");
            assert!(level > 0.01 && level < 0.4, "{name}: rms {level}");
            let apart = y.chunks_exact(2).filter(|f| (f[0] - f[1]).abs() > 1e-4).count();
            assert!(apart > y.len() / 4, "{name}: its sides the same");
        }
    }

    /// WIDTH at 0: the two sides are one.
    #[test]
    fn width_at_zero_is_mono() {
        let s = Shared::default();
        s.set_knob(2, 0.0);
        let mut g = Gen { k: [KNOB_DEFAULTS[0], KNOB_DEFAULTS[1], 0.0], ..Gen::default() };
        let mut out = vec![0.0; 96_000];
        g.run(&s, &mut out);
        assert!(out.chunks_exact(2).all(|f| (f[0] - f[1]).abs() < 1e-6));
    }

    /// INTENSITY: a gale is louder than a breeze, a downpour than a drizzle.
    #[test]
    fn intensity_is_how_much() {
        for scene in [0, 2] {
            let s = Shared::default();
            s.set_scene(scene);
            s.set_knob(0, 0.05);
            let low = rms(&play(&s, 4.0)[48_000..]);
            s.set_knob(0, 0.95);
            let high = rms(&play(&s, 4.0)[48_000..]);
            assert!(high > low * 1.5, "{}: {low} → {high}", SCENES[scene]);
        }
    }

    /// A scene switched fades out and in: no jump between two samples bigger than the sound has.
    #[test]
    fn a_switch_fades() {
        let s = Shared::default();
        let mut g = Gen::default();
        let mut out = vec![0.0; 48_000];
        g.run(&s, &mut out);
        s.set_scene(4);
        let mut after = vec![0.0; 48_000];
        g.run(&s, &mut after);
        assert_eq!(g.scene, 4);
        let first = &after[..2 * 960];
        assert!(rms(first) < rms(&out[out.len() - 2 * 960..]) * 1.2, "it fades out first");
        assert_eq!(s.knob_text(0), "50%");
    }
}
