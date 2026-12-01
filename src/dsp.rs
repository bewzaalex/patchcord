//! What the sounds Patchcord makes itself have in common (WAVEMAKER, AMBIENCE, ON AIR's NOTICE,
//! MIMIC): the rate they play at, a noise, filters, a space's echoes and diffusers, a delay line,
//! a soft clip. Real-time safe: nothing here allocates but what is made with a device (`new`).

/// The rate Patchcord's own sounds play at (PipeWire resamples them to the graph's).
pub const RATE: u32 = 48_000;
pub const FS: f32 = RATE as f32;

/// xorshift: noise, and when and how things happen.
#[derive(Clone, Copy, Default)]
pub struct Rng(pub u32);

impl Rng {
    pub fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    /// 0 … 1
    pub fn uni(&mut self) -> f32 {
        (self.next() >> 8) as f32 / (1u32 << 24) as f32
    }
    /// −1 … 1
    pub fn white(&mut self) -> f32 {
        self.uni() * 2.0 - 1.0
    }
    /// between `lo` and `hi`, evenly on a log scale (a frequency)
    pub fn log(&mut self, lo: f32, hi: f32) -> f32 {
        lo * (hi / lo).powf(self.uni())
    }
    /// samples until the next of events coming `per_s` a second at random
    pub fn wait(&mut self, per_s: f32) -> f32 {
        -(1.0 - self.uni()).max(1e-6).ln() / per_s.max(1e-3) * FS
    }
}

/// Pink noise from white: Paul Kellet's filter, seven poles. Its sum as it comes (about 5× white's
/// level): callers scale it.
#[derive(Clone, Copy, Default)]
pub struct Pink([f32; 7]);

impl Pink {
    pub fn next(&mut self, w: f32) -> f32 {
        let p = &mut self.0;
        p[0] = 0.99886 * p[0] + w * 0.0555179;
        p[1] = 0.99332 * p[1] + w * 0.0750759;
        p[2] = 0.96900 * p[2] + w * 0.153_852;
        p[3] = 0.86650 * p[3] + w * 0.3104856;
        p[4] = 0.55000 * p[4] + w * 0.5329522;
        p[5] = -0.7616 * p[5] - w * 0.0168980;
        let v = p[0] + p[1] + p[2] + p[3] + p[4] + p[5] + p[6] + w * 0.5362;
        p[6] = w * 0.115926;
        v
    }
}

/// A one-pole low-pass (as a high-pass: what it takes away).
#[derive(Clone, Copy, Default)]
pub struct Lp(f32);

impl Lp {
    /// Its coefficient for a corner at `hz`.
    pub fn coef(hz: f32) -> f32 {
        1.0 - (-std::f32::consts::TAU * hz / FS).exp()
    }
    pub fn lp(&mut self, x: f32, a: f32) -> f32 {
        self.0 += a * (x - self.0);
        self.0
    }
    pub fn hp(&mut self, x: f32, a: f32) -> f32 {
        x - self.lp(x, a)
    }
}

/// A state-variable filter (topology-preserving): steady at any setting, its low-, band- and
/// high-pass at once.
#[derive(Clone, Copy, Default)]
pub struct Svf {
    ic1: f32,
    ic2: f32,
}

/// A state-variable filter's setting: worked out once (a `tan`), used for many samples.
#[derive(Clone, Copy, Default)]
pub struct SvfK {
    /// 1/q: what makes its band-pass's peak 1
    pub k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
}

impl SvfK {
    /// At `hz`, as sharp as `q`, at the rate `fs`.
    pub fn new(hz: f32, q: f32, fs: f32) -> SvfK {
        let g = (std::f32::consts::PI * hz.clamp(20.0, fs * 0.45) / fs).tan();
        let k = 1.0 / q.max(0.3);
        let a1 = 1.0 / (1.0 + g * (g + k));
        SvfK { k, a1, a2: g * a1, a3: g * g * a1 }
    }
}

impl Svf {
    /// The band-pass at `hz`, as sharp as `q`; its peak at 1.
    pub fn bp(&mut self, x: f32, hz: f32, q: f32) -> f32 {
        let k = SvfK::new(hz, q, FS);
        self.run(x, &k).1 * k.k
    }

    /// (low-pass, band-pass, high-pass) of `x`; the band-pass's peak at 1/q (times `k`'s 1/q: 1).
    pub fn run(&mut self, x: f32, c: &SvfK) -> (f32, f32, f32) {
        let v3 = x - self.ic2;
        let v1 = c.a1 * self.ic1 + c.a2 * v3;
        let v2 = self.ic2 + c.a2 * self.ic1 + c.a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        (v2, v1, x - c.k * v1 - v2)
    }

    /// Its low-pass alone.
    pub fn lp(&mut self, x: f32, c: &SvfK) -> f32 {
        self.run(x, c).0
    }
    /// Its high-pass alone.
    pub fn hp(&mut self, x: f32, c: &SvfK) -> f32 {
        self.run(x, c).2
    }
    /// A bell: `gain` (linear) at its frequency, the rest as it is.
    pub fn bell(&mut self, x: f32, c: &SvfK, gain: f32) -> f32 {
        x + (gain - 1.0) * c.k * self.run(x, c).1
    }
    /// A low shelf: `gain` (linear) under its frequency.
    pub fn low_shelf(&mut self, x: f32, c: &SvfK, gain: f32) -> f32 {
        x + (gain - 1.0) * self.run(x, c).0
    }
    /// A high shelf: `gain` (linear) over its frequency.
    pub fn high_shelf(&mut self, x: f32, c: &SvfK, gain: f32) -> f32 {
        x + (gain - 1.0) * self.run(x, c).2
    }
}

/// An echo of a space: a delay fed back through a gentle low-pass (Schroeder's, as Freeverb's).
/// Its buffer made with it, never on the real-time thread; it runs as long as `len` says (up to
/// its buffer's), so a space can grow and shrink.
pub struct Comb {
    buf: Vec<f32>,
    i: usize,
    store: f32,
}

impl Comb {
    pub fn new(n: usize) -> Comb {
        Comb { buf: vec![0.0; n.max(1)], i: 0, store: 0.0 }
    }
    /// Its buffer's length: as long as it can run.
    pub fn cap(&self) -> usize {
        self.buf.len()
    }
    /// A sample in, `len` samples long, fed back by `fb`, damped by `damp` (0 bright … 1 dark).
    pub fn tick(&mut self, x: f32, len: usize, fb: f32, damp: f32) -> f32 {
        if self.i >= len.min(self.buf.len()) {
            self.i = 0;
        }
        let y = self.buf[self.i];
        self.store = y * (1.0 - damp) + self.store * damp;
        self.buf[self.i] = x + self.store * fb;
        self.i += 1;
        if self.i >= len.min(self.buf.len()) {
            self.i = 0;
        }
        y
    }
    pub fn clear(&mut self) {
        self.buf.fill(0.0);
        self.store = 0.0;
    }
}

/// A diffuser: an all-pass delay, smearing echoes into a wash. Its buffer made with it.
pub struct Allpass {
    buf: Vec<f32>,
    i: usize,
}

impl Allpass {
    pub fn new(n: usize) -> Allpass {
        Allpass { buf: vec![0.0; n.max(1)], i: 0 }
    }
    pub fn tick(&mut self, x: f32) -> f32 {
        let b = self.buf[self.i];
        self.buf[self.i] = x + b * 0.5;
        self.i = (self.i + 1) % self.buf.len();
        b - x
    }
    pub fn clear(&mut self) {
        self.buf.fill(0.0);
    }
}

/// A delay line read anywhere behind what was last written (between samples too). Its buffer, a
/// power of two long, made with it.
pub struct Delay {
    buf: Vec<f32>,
    w: usize,
}

impl Delay {
    /// Room for at least `n` samples.
    pub fn new(n: usize) -> Delay {
        Delay { buf: vec![0.0; n.max(2).next_power_of_two()], w: 0 }
    }
    pub fn push(&mut self, x: f32) {
        self.w = (self.w + 1) & (self.buf.len() - 1);
        self.buf[self.w] = x;
    }
    /// What was pushed `d` samples ago (0: the last), linearly between two.
    pub fn read(&self, d: f32) -> f32 {
        let mask = self.buf.len() - 1;
        let d = d.clamp(0.0, (self.buf.len() - 2) as f32);
        let (n, f) = (d as usize, d.fract());
        let a = self.buf[(self.w + self.buf.len() - n) & mask];
        let b = self.buf[(self.w + self.buf.len() - n - 1) & mask];
        a + (b - a) * f
    }
    pub fn clear(&mut self) {
        self.buf.fill(0.0);
    }
}

/// Over 0.8, rounded off towards 1: a loud moment never clips.
pub fn soft(x: f32) -> f32 {
    let a = x.abs();
    if a < 0.8 { x } else { x.signum() * (0.8 + 0.2 * ((a - 0.8) / 0.2).tanh()) }
}
