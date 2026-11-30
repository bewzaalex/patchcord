//! ON AIR, a virtual input Patchcord makes, push-to-talk built in (ADR 0036): when it is heard, and
//! its NOTICE, apart from PipeWire so `cargo test` can play them.
//!
//! Its node is a virtual source (`pw.rs`): anything patched into its IN is summed by PipeWire, and
//! apps record from its OUT. What it lets through is its gate, PipeWire's `monitorMute` on that
//! node (a virtual source's output is its monitor); its MUTE and GAIN are PipeWire's own `mute` and
//! volume, which come first: muted, nothing is heard whatever the gate. This file says when the gate
//! is open, from its mode, its key and TAIL.
//!
//! Its CLICK, a radio's click in your own ears as it opens and shuts, plays in a stream of its own
//! (`Click`): a short burst and ring, up as it opens, down as it shuts.

use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// Its modes, as its switch names them (top to bottom): heard always; heard while its key is held
/// (push to talk); heard but while it is held (push to mute).
pub const MODES: [&str; 3] = ["OPEN", "PTT", "PTM"];
/// The mode it starts in: push to talk, so it is shut until the key is held.
pub const START_MODE: usize = 1;
/// TAIL: how long it stays open after the key is let go (push to talk), so the last word isn't cut:
/// 0 … 1 s, 250 ms to start.
pub const TAIL_MAX: f32 = 1.0;
pub const START_TAIL: f32 = 0.25;

/// One ON AIR's state, as its face and its key set it.
#[derive(Clone, Debug, PartialEq)]
pub struct Gate {
    pub mode: usize,
    /// TAIL, 0…1 of its knob's way (× `TAIL_MAX` s)
    pub tail: f32,
    /// its key held, TALK held with the mouse
    key: bool,
    mouse: bool,
    /// whether it lets the sound through now
    pub open: bool,
    /// when a let-go key shuts it (push to talk, after TAIL)
    shut_at: Option<Instant>,
}

impl Default for Gate {
    fn default() -> Self {
        Gate { mode: START_MODE, tail: START_TAIL / TAIL_MAX, key: false, mouse: false, open: false, shut_at: None }
    }
}

impl Gate {
    /// Its key, or TALK, held or let go.
    pub fn set_key(&mut self, held: bool, now: Instant) -> Option<bool> {
        self.key = held;
        self.settle(now, true)
    }
    pub fn set_mouse(&mut self, held: bool, now: Instant) -> Option<bool> {
        self.mouse = held;
        self.settle(now, true)
    }
    pub fn set_mode(&mut self, mode: usize, now: Instant) -> Option<bool> {
        self.mode = mode.min(MODES.len() - 1);
        self.settle(now, false)
    }
    /// Whether its key or TALK is held.
    pub fn held(&self) -> bool {
        self.key || self.mouse
    }
    /// TAIL as it says it: 250 ms.
    pub fn tail_text(&self) -> String {
        format!("{:.0} ms", self.tail * TAIL_MAX * 1000.0)
    }
    fn wants_open(&self) -> bool {
        match self.mode {
            0 => true,
            1 => self.held(),
            _ => !self.held(),
        }
    }
    /// Where it goes now: open at once when it should be, shut at once but after a key let go in
    /// push to talk (TAIL). Some(open) when it changed.
    fn settle(&mut self, now: Instant, by_key: bool) -> Option<bool> {
        if self.wants_open() {
            self.shut_at = None;
            if !self.open {
                self.open = true;
                return Some(true);
            }
            return None;
        }
        if !self.open {
            self.shut_at = None;
            return None;
        }
        if by_key && self.mode == 1 && self.tail > 0.0 {
            self.shut_at.get_or_insert(now + Duration::from_secs_f32(self.tail * TAIL_MAX));
            return self.tick(now);
        }
        self.shut_at = None;
        self.open = false;
        Some(false)
    }
    /// Time going on: a TAIL that has run out shuts it. Some(false) when it did.
    pub fn tick(&mut self, now: Instant) -> Option<bool> {
        match self.shut_at {
            Some(at) if now >= at => {
                self.shut_at = None;
                self.open = false;
                Some(false)
            }
            _ => None,
        }
    }
    /// When it next has to be looked at (a TAIL running out).
    pub fn due(&self) -> Option<Instant> {
        self.shut_at
    }
}

/// The rate its NOTICE plays at.
pub const RATE: u32 = 48_000;
const FS: f32 = RATE as f32;

/// NOTICE's sounds, as its switch names them (top to bottom), each going on air and off it:
/// CLICK, a radio's key, up on and down off; SQUELCH, a radio's harsh rush of noise, short on and
/// longer off (its squelch's tail); ROGER, a beep on and a two-tone beep at the end; QUINDAR,
/// Apollo's tones, 2525 Hz on and 2475 Hz off; BLIP, two soft notes.
pub const SOUNDS: [&str; 5] = ["CLICK", "SQUELCH", "ROGER", "QUINDAR", "BLIP"];
/// The sound it starts with.
pub const START_SOUND: usize = 0;
/// A sound tried as it is chosen: on air, then off it this long after (samples).
const TRY_GAP: u32 = RATE * 35 / 100;

/// What the face asks of NOTICE (its sound, how many ons, offs and tries so far), shared with its
/// sound.
pub struct ClickShared {
    sound: AtomicU32,
    opens: AtomicU32,
    shuts: AtomicU32,
    tries: AtomicU32,
}

impl Default for ClickShared {
    fn default() -> Self {
        ClickShared { sound: AtomicU32::new(START_SOUND as u32), opens: AtomicU32::new(0), shuts: AtomicU32::new(0), tries: AtomicU32::new(0) }
    }
}

impl ClickShared {
    /// Its sound going on air (`open`) or off it.
    pub fn click(&self, open: bool) {
        if open { &self.opens } else { &self.shuts }.fetch_add(1, Relaxed);
    }
    /// Its sound chosen, and tried once: on air, then off.
    pub fn choose(&self, sound: usize) {
        self.sound.store(sound.min(SOUNDS.len() - 1) as u32, Relaxed);
        self.tries.fetch_add(1, Relaxed);
    }
}

/// NOTICE's sound.
pub struct Click {
    opens: u32,
    shuts: u32,
    tries: u32,
    /// samples into the sound playing, and which way (true: going on air)
    at: Option<(u32, bool)>,
    /// a try's off, this many samples on
    then_shut: Option<u32>,
    phase: f32,
    rng: u32,
    /// SQUELCH's filters (a radio's band: two poles down from 3 kHz, one up from 300 Hz) and its
    /// flutter (a level held a few ms, then another)
    lp: [f32; 2],
    hp: f32,
    flutter: f32,
}

impl Default for Click {
    fn default() -> Self {
        Click { opens: 0, shuts: 0, tries: 0, at: None, then_shut: None, phase: 0.0, rng: 0x1234_5678, lp: [0.0; 2], hp: 0.0, flutter: 1.0 }
    }
}

/// How long a sound lasts (samples), by sound and way.
fn length(sound: usize, open: bool) -> u32 {
    let ms = match (sound, open) {
        (0, _) => 40,
        (1, true) => 70,
        (1, false) => 200,
        (2, true) => 60,
        (2, false) => 170,
        (3, _) => 250,
        _ => 90,
    };
    RATE * ms / 1000
}

impl Click {
    /// One cycle's worth into `out`, its two sides interleaved (L R L R …), the same in both (a
    /// stereo stream: PipeWire keeps a volume a side, so BAL works), at `RATE`. Real-time safe.
    pub fn run_stereo(&mut self, s: &ClickShared, out: &mut [f32]) {
        self.ask(s);
        let sound = (s.sound.load(Relaxed) as usize).min(SOUNDS.len() - 1);
        for f in out.chunks_exact_mut(2) {
            if let Some(n) = &mut self.then_shut {
                if *n == 0 {
                    self.then_shut = None;
                    self.start(false);
                } else {
                    *n -= 1;
                }
            }
            let v = self.sample(sound);
            f[0] = v;
            f[1] = v;
        }
    }

    fn start(&mut self, open: bool) {
        self.at = Some((0, open));
        self.phase = 0.0;
    }

    /// What was asked since: a try (on, then off), else the newest of an on or an off.
    fn ask(&mut self, s: &ClickShared) {
        let (o, c, t) = (s.opens.load(Relaxed), s.shuts.load(Relaxed), s.tries.load(Relaxed));
        if t != self.tries {
            self.tries = t;
            self.start(true);
            self.then_shut = Some(TRY_GAP);
        }
        if o != self.opens || c != self.shuts {
            let open = o != self.opens;
            (self.opens, self.shuts) = (o, c);
            self.then_shut = None;
            self.start(open);
        }
    }

    fn noise(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    }

    /// A sine at `hz`, its phase going on.
    fn sine(&mut self, hz: f32) -> f32 {
        self.phase = (self.phase + hz / FS).fract();
        (self.phase * std::f32::consts::TAU).sin()
    }

    /// The next sample of `sound`.
    fn sample(&mut self, sound: usize) -> f32 {
        let Some((t, open)) = self.at else { return 0.0 };
        let len = length(sound, open);
        if t >= len {
            self.at = None;
            return 0.0;
        }
        self.at = Some((t + 1, open));
        let x = t as f32 / FS;
        let p = t as f32 / len.max(1) as f32;
        // a soft edge at either end of a tone (5 ms), so it doesn't click
        let edge = (x / 0.005).min((len - t) as f32 / FS / 0.005).min(1.0);
        let v = match sound {
            // CLICK: a burst and a short ring, its pitch up on air, down off it
            0 => {
                let hz = if open { 1400.0 + 500.0 * p } else { 1200.0 - 400.0 * p };
                let ring = self.sine(hz) * (-x * 90.0).exp();
                let burst = self.noise() * (-x * 900.0).exp();
                ring * 0.25 + burst * 0.15
            }
            // SQUELCH: a radio's rush of noise, in a radio's band (300 Hz … 3 kHz), its level
            // fluttering, a little overdriven, held and then cut (a squelch's tail): short on air,
            // longer off it
            1 => {
                let n = self.noise();
                // (3 kHz: 1 − e^(−2π·3000/48000) ≈ 0.32; 300 Hz: ≈ 0.039)
                self.lp[0] += 0.32 * (n - self.lp[0]);
                self.lp[1] += 0.32 * (self.lp[0] - self.lp[1]);
                self.hp += 0.039 * (self.lp[1] - self.hp);
                let band = (self.lp[1] - self.hp) * 3.0;
                if t % (RATE / 400) == 0 {
                    self.flutter = 0.6 + 0.4 * (self.noise() * 0.5 + 0.5);
                }
                let driven = (band * 2.2).tanh();
                let hold = (x / 0.004).min(1.0) * ((len - t) as f32 / FS / 0.004).min(1.0);
                driven * self.flutter * hold * 0.42
            }
            // ROGER: a short beep on air; at the end, two tones
            2 if open => self.sine(1200.0) * edge * 0.16,
            2 => self.sine(if p < 0.5 { 1500.0 } else { 2000.0 }) * edge * 0.18,
            // QUINDAR: Apollo's tones, 2525 Hz on, 2475 Hz off
            3 => self.sine(if open { 2525.0 } else { 2475.0 }) * edge * 0.14,
            // BLIP: a soft note, up on, down off
            _ => self.sine(if open { 880.0 } else { 660.0 }) * (-x * 45.0).exp() * edge * 0.22,
        };
        v * 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Push to talk: shut, open while held, shut TAIL after it is let go; push to mute the other
    /// way round; OPEN always open.
    #[test]
    fn the_gate_follows_its_mode_its_key_and_tail() {
        let t0 = Instant::now();
        let ms = |n: u64| t0 + Duration::from_millis(n);
        let mut g = Gate::default();
        assert_eq!((g.mode, g.open, g.tail_text()), (1, false, "250 ms".to_owned()));
        assert_eq!(g.set_key(true, ms(0)), Some(true));
        assert_eq!(g.set_key(false, ms(100)), None, "TAIL keeps it open");
        assert_eq!(g.due(), Some(ms(350)));
        assert_eq!(g.tick(ms(300)), None);
        assert_eq!(g.tick(ms(350)), Some(false));
        // held again within TAIL: it stays open
        g.set_key(true, ms(400));
        g.set_key(false, ms(500));
        assert_eq!(g.set_mouse(true, ms(600)), None);
        assert!(g.open && g.due().is_none());
        g.set_mouse(false, ms(700));
        // push to mute: open, shut at once while held
        assert_eq!(g.set_mode(2, ms(800)), None, "(still open from before)");
        assert!(g.open);
        assert_eq!(g.set_key(true, ms(900)), Some(false));
        assert_eq!(g.set_key(false, ms(1000)), Some(true));
        // OPEN: the key does nothing
        g.set_mode(0, ms(1100));
        assert_eq!(g.set_key(true, ms(1200)), None);
        assert!(g.open);
        // back to push to talk, nothing held: shut at once
        g.set_key(false, ms(1300));
        assert_eq!(g.set_mode(1, ms(1400)), Some(false));
    }

    /// Every sound plays its way on and off air, each under full scale, and a sound chosen is
    /// tried: on, then off.
    #[test]
    fn every_notice_sounds() {
        for (k, name) in SOUNDS.iter().enumerate() {
            for open in [true, false] {
                let s = ClickShared::default();
                s.sound.store(k as u32, Relaxed);
                let mut c = Click::default();
                let mut out = vec![0.0; 2 * RATE as usize / 2];
                s.click(open);
                c.run_stereo(&s, &mut out);
                let peak = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
                assert!(peak > 0.01 && peak < 0.5, "{name} {open}: {peak}");
            }
        }
        let s = ClickShared::default();
        let mut c = Click::default();
        s.choose(2);
        let mut out = vec![0.0; 2 * RATE as usize];
        c.run_stereo(&s, &mut out);
        // (its on at once; its off after the gap)
        assert!(out[..2 * length(2, true) as usize].iter().any(|v| v.abs() > 0.0), "ROGER's on");
        assert!(out[2 * TRY_GAP as usize..].iter().any(|v| v.abs() > 0.0), "ROGER's off");
    }

    /// A click plays once a click is asked for, and is silence otherwise.
    #[test]
    fn a_click_plays_when_asked() {
        let s = ClickShared::default();
        let mut c = Click::default();
        let mut out = vec![1.0; 9600];
        c.run_stereo(&s, &mut out);
        assert!(out.iter().all(|v| *v == 0.0));
        s.click(true);
        c.run_stereo(&s, &mut out);
        let peak = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(peak > 0.02 && peak < 0.5, "{peak}");
        assert!(out.chunks_exact(2).all(|f| f[0] == f[1]), "the same in both sides");
        assert!(out[2 * length(0, true) as usize..].iter().all(|v| *v == 0.0), "40 ms, then silence");
    }
}
