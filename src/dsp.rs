//! What the sounds Patchcord makes itself have in common (WAVEMAKER, AMBIENCE, ON AIR's NOTICE):
//! the rate they play at, a noise, and two small filters. Real-time safe: nothing here allocates.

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
