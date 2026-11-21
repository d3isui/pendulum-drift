//! Small, allocation-free DSP building blocks.

use std::f32::consts::PI;
use std::sync::OnceLock;

// ---------------------------------------------------------------- sine table

const TABLE_BITS: usize = 12;
const TABLE_SIZE: usize = 1 << TABLE_BITS;

static SINE: OnceLock<Vec<f32>> = OnceLock::new();

pub fn sine_table() -> &'static [f32] {
    SINE.get_or_init(|| {
        (0..=TABLE_SIZE)
            .map(|i| (i as f32 / TABLE_SIZE as f32 * 2.0 * PI).sin())
            .collect()
    })
}

/// Sine of a phase given in cycles (any real value; wrapped).
#[inline(always)]
pub fn sin_cyc(t: &[f32], phase: f32) -> f32 {
    let p = phase - phase.floor();
    let x = p * TABLE_SIZE as f32;
    let i = x as usize;
    let f = x - i as f32;
    // i in 0..TABLE_SIZE, table has TABLE_SIZE+1 entries
    let a = unsafe { *t.get_unchecked(i & (TABLE_SIZE - 1)) };
    let b = unsafe { *t.get_unchecked((i & (TABLE_SIZE - 1)) + 1) };
    a + (b - a) * f
}

// ---------------------------------------------------------------- rng

#[derive(Clone)]
pub struct Rng(u32);
impl Rng {
    pub fn new(seed: u32) -> Self {
        Rng(seed.max(1))
    }
    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    /// Uniform in [-1, 1)
    #[inline]
    pub fn bipolar(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    }
    /// Uniform in [0, 1)
    #[inline]
    pub fn unit(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / (1u32 << 24) as f32
    }
}

// ---------------------------------------------------------------- envelope

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Idle,
    Attack,
    Decay,
    Release,
}

/// ADSR: linear attack, exponential decay to sustain, exponential release.
#[derive(Clone, Copy, Debug)]
pub struct Adsr {
    pub stage: Stage,
    pub level: f32,
    attack_inc: f32,
    decay_coef: f32,
    sustain: f32,
    release_coef: f32,
}

/// Coefficient so that an exponential reaches -60 dB in `secs`.
#[inline]
pub fn t60_coef(secs: f32, sr: f32) -> f32 {
    (-6.907_755 / (secs.max(0.0005) * sr)).exp()
}

impl Adsr {
    pub fn new() -> Self {
        Adsr {
            stage: Stage::Idle,
            level: 0.0,
            attack_inc: 1.0,
            decay_coef: 0.999,
            sustain: 0.0,
            release_coef: 0.999,
        }
    }
    pub fn trigger(&mut self, a: f32, d: f32, s: f32, r: f32, sr: f32) {
        self.attack_inc = 1.0 / (a.max(0.0005) * sr);
        self.decay_coef = t60_coef(d, sr);
        self.sustain = s.clamp(0.0, 1.0);
        self.release_coef = t60_coef(r, sr);
        self.level = 0.0;
        self.stage = Stage::Attack;
    }
    pub fn release(&mut self) {
        if self.stage != Stage::Idle {
            self.stage = Stage::Release;
        }
    }
    /// Very fast fade used when a voice is stolen.
    pub fn kill(&mut self, sr: f32) {
        self.release_coef = t60_coef(0.012, sr);
        self.stage = Stage::Release;
    }
    #[inline]
    pub fn next(&mut self) -> f32 {
        match self.stage {
            Stage::Idle => 0.0,
            Stage::Attack => {
                self.level += self.attack_inc;
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = Stage::Decay;
                }
                self.level
            }
            Stage::Decay => {
                self.level = self.sustain + (self.level - self.sustain) * self.decay_coef;
                if self.sustain <= 0.0 && self.level < 1.0e-4 {
                    self.stage = Stage::Idle;
                    self.level = 0.0;
                }
                self.level
            }
            Stage::Release => {
                self.level *= self.release_coef;
                if self.level < 1.0e-4 {
                    self.stage = Stage::Idle;
                    self.level = 0.0;
                }
                self.level
            }
        }
    }
    pub fn active(&self) -> bool {
        self.stage != Stage::Idle
    }
}

// ---------------------------------------------------------------- filters

/// Topology-preserving-transform state variable filter (Simper).
#[derive(Clone, Copy, Default, Debug)]
pub struct Svf {
    ic1: f32,
    ic2: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    k: f32,
}

impl Svf {
    pub fn set(&mut self, cutoff: f32, q: f32, sr: f32) {
        let fc = cutoff.clamp(10.0, sr * 0.45);
        let g = (PI * fc / sr).tan();
        let k = 1.0 / q.max(0.05);
        self.a1 = 1.0 / (1.0 + g * (g + k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
        self.k = k;
    }
    /// Returns (low, band normalised to unity peak, high).
    #[inline]
    pub fn process3(&mut self, x: f32) -> (f32, f32, f32) {
        let v3 = x - self.ic2;
        let v1 = self.a1 * self.ic1 + self.a2 * v3;
        let v2 = self.ic2 + self.a2 * self.ic1 + self.a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        let high = x - self.k * v1 - v2;
        (v2, self.k * v1, high)
    }
    #[inline]
    pub fn lowpass(&mut self, x: f32) -> f32 {
        let v3 = x - self.ic2;
        let v1 = self.a1 * self.ic1 + self.a2 * v3;
        let v2 = self.ic2 + self.a2 * self.ic1 + self.a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        v2
    }
    pub fn reset(&mut self) {
        self.ic1 = 0.0;
        self.ic2 = 0.0;
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct OnePole {
    pub a: f32,
    pub z: f32,
}
impl OnePole {
    pub fn set(&mut self, cutoff: f32, sr: f32) {
        self.a = 1.0 - (-2.0 * PI * cutoff.min(sr * 0.49) / sr).exp();
    }
    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        self.z += self.a * (x - self.z);
        self.z
    }
}

// ---------------------------------------------------------------- oscillators

/// PolyBLEP residual for band-limited saw/pulse.
#[inline]
pub fn poly_blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let t = t / dt;
        t + t - t * t - 1.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

#[inline]
pub fn saw_blep(phase: f32, dt: f32) -> f32 {
    2.0 * phase - 1.0 - poly_blep(phase, dt)
}

#[inline]
pub fn pulse_blep(phase: f32, dt: f32, width: f32) -> f32 {
    let mut v = if phase < width { 1.0 } else { -1.0 };
    v += poly_blep(phase, dt);
    let mut p2 = phase - width;
    if p2 < 0.0 {
        p2 += 1.0;
    }
    v -= poly_blep(p2, dt);
    v
}

// ---------------------------------------------------------------- reverb (Freeverb)

struct Comb {
    buf: Vec<f32>,
    idx: usize,
    store: f32,
}
impl Comb {
    fn new(len: usize) -> Self {
        Comb {
            buf: vec![0.0; len.max(1)],
            idx: 0,
            store: 0.0,
        }
    }
    #[inline]
    fn process(&mut self, x: f32, fb: f32, damp1: f32, damp2: f32) -> f32 {
        let out = self.buf[self.idx];
        self.store = out * damp2 + self.store * damp1;
        self.buf[self.idx] = x + self.store * fb;
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }
}

struct Allpass {
    buf: Vec<f32>,
    idx: usize,
}
impl Allpass {
    fn new(len: usize) -> Self {
        Allpass {
            buf: vec![0.0; len.max(1)],
            idx: 0,
        }
    }
    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let b = self.buf[self.idx];
        self.buf[self.idx] = x + b * 0.5;
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        b - x
    }
}

pub struct Reverb {
    combs_l: Vec<Comb>,
    combs_r: Vec<Comb>,
    aps_l: Vec<Allpass>,
    aps_r: Vec<Allpass>,
    pre: Vec<f32>,
    pre_idx: usize,
    pub fb: f32,
    pub damp: f32,
    pub width: f32,
    pub predelay: usize,
    input_hp: f32,
}

impl Reverb {
    pub fn new(sr: f32) -> Self {
        let s = sr / 44100.0;
        let combs = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
        let aps = [556, 441, 341, 225];
        let spread = 23;
        let sc = |n: usize| ((n as f32) * s) as usize;
        Reverb {
            combs_l: combs.iter().map(|&n| Comb::new(sc(n))).collect(),
            combs_r: combs.iter().map(|&n| Comb::new(sc(n + spread))).collect(),
            aps_l: aps.iter().map(|&n| Allpass::new(sc(n))).collect(),
            aps_r: aps.iter().map(|&n| Allpass::new(sc(n + spread))).collect(),
            pre: vec![0.0; (sr * 0.25) as usize + 1],
            pre_idx: 0,
            fb: 0.84,
            damp: 0.2,
            width: 1.0,
            predelay: 0,
            input_hp: 0.0,
        }
    }
    pub fn set(&mut self, size: f32, damp: f32, width: f32, predelay_ms: f32, sr: f32) {
        self.fb = 0.70 + 0.295 * size.clamp(0.0, 1.0);
        self.damp = damp.clamp(0.0, 1.0) * 0.4;
        self.width = width.clamp(0.0, 1.0);
        self.predelay = ((predelay_ms.max(0.0) / 1000.0) * sr) as usize;
        self.predelay = self.predelay.min(self.pre.len() - 1);
    }
    /// Returns the wet stereo signal for a mono-summed input.
    #[inline]
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        // gentle high-pass on the input (keeps the drone's lows from mudding the tail)
        let m = (l + r) * 0.5;
        self.input_hp += 0.004 * (m - self.input_hp);
        let x_in = m - self.input_hp;

        let n = self.pre.len();
        self.pre[self.pre_idx] = x_in;
        let read = (self.pre_idx + n - self.predelay) % n;
        let x = self.pre[read] * 0.03;
        self.pre_idx = (self.pre_idx + 1) % n;

        let d1 = self.damp;
        let d2 = 1.0 - d1;
        let mut ol = 0.0;
        let mut or = 0.0;
        for c in self.combs_l.iter_mut() {
            ol += c.process(x, self.fb, d1, d2);
        }
        for c in self.combs_r.iter_mut() {
            or += c.process(x, self.fb, d1, d2);
        }
        for a in self.aps_l.iter_mut() {
            ol = a.process(ol);
        }
        for a in self.aps_r.iter_mut() {
            or = a.process(or);
        }
        let w1 = self.width * 0.5 + 0.5;
        let w2 = (1.0 - self.width) * 0.5;
        (ol * w1 + or * w2, or * w1 + ol * w2)
    }
}

// ---------------------------------------------------------------- ping-pong delay

pub struct PingPong {
    l: Vec<f32>,
    r: Vec<f32>,
    w: usize,
    cur: f32,
    pub target: f32,
    pub fb: f32,
    lp_l: OnePole,
    lp_r: OnePole,
}

impl PingPong {
    pub fn new(sr: f32) -> Self {
        let n = (sr * 2.1) as usize;
        PingPong {
            l: vec![0.0; n],
            r: vec![0.0; n],
            w: 0,
            cur: sr * 0.4,
            target: sr * 0.4,
            fb: 0.4,
            lp_l: OnePole::default(),
            lp_r: OnePole::default(),
        }
    }
    pub fn set(&mut self, ms: f32, fb: f32, tone: f32, sr: f32) {
        self.target = (ms / 1000.0 * sr).clamp(10.0, self.l.len() as f32 - 4.0);
        self.fb = fb.clamp(0.0, 0.95);
        let cut = 800.0 * 2f32.powf(tone.clamp(0.0, 1.0) * 4.5);
        self.lp_l.set(cut, sr);
        self.lp_r.set(cut, sr);
    }
    #[inline]
    fn read(buf: &[f32], w: usize, d: f32) -> f32 {
        let n = buf.len();
        let pos = w as f32 + n as f32 - d;
        let i = pos as usize;
        let f = pos - i as f32;
        let a = buf[i % n];
        let b = buf[(i + 1) % n];
        a + (b - a) * f
    }
    #[inline]
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        self.cur += (self.target - self.cur) * 0.0002;
        let dl = Self::read(&self.l, self.w, self.cur);
        let dr = Self::read(&self.r, self.w, self.cur);
        let input = (l + r) * 0.5;
        self.l[self.w] = input + self.lp_r.process(dr) * self.fb;
        self.r[self.w] = self.lp_l.process(dl) * self.fb;
        self.w = (self.w + 1) % self.l.len();
        (dl, dr)
    }
}

// ---------------------------------------------------------------- limiter

pub struct Limiter {
    gain: f32,
    release: f32,
}
impl Limiter {
    pub fn new(sr: f32) -> Self {
        Limiter {
            gain: 1.0,
            release: 1.0 - (-1.0 / (0.25 * sr)).exp(),
        }
    }
    #[inline]
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        const CEIL: f32 = 0.92;
        let peak = l.abs().max(r.abs());
        let needed = if peak * self.gain > CEIL { CEIL / peak } else { 1.0 };
        if needed < self.gain {
            self.gain = needed;
        } else {
            self.gain += (1.0 - self.gain) * self.release;
        }
        let soft = |x: f32| {
            let y = x * self.gain;
            // gentle safety saturation above the ceiling
            if y.abs() <= CEIL {
                y
            } else {
                y.signum() * (CEIL + (1.0 - CEIL) * ((y.abs() - CEIL) / (1.0 - CEIL)).tanh())
            }
        };
        (soft(l), soft(r))
    }
}

/// Equal-power pan; `pan` in -1..1.
#[inline]
pub fn pan_gains(pan: f32) -> (f32, f32) {
    let a = (pan.clamp(-1.0, 1.0) + 1.0) * 0.25 * PI;
    (a.cos(), a.sin())
}
