//! The drone: a sustained harmonic bed under the pendulums.
//!
//! Sources: oscillator banks (saws, sines, organ drawbars, PWM pulse, FM, formant choir…),
//! noise-driven resonators (whistling wind, bowed strings), plucked Karplus-Strong strings
//! (tanpura with jawari buzz), and the user's own sample as a granular cloud or crossfaded loop.
//! Everything then runs through a shared chain: layers (sub, shimmer, air) → drive → multimode
//! filter with LFO → tremolo → ducking → pan drift → chorus.
//! The harmony can move through a chord progression, changing exactly at the pendulums' unisons.

use std::f32::consts::TAU;
use std::sync::Arc;

use crate::dsp::*;
use crate::params::*;
use crate::sample::SampleData;

pub const MAX_TONES: usize = 6;
const MAX_GRAINS: usize = 160;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Wave {
    Sine,
    Saw,
    Pulse,
    Fm,
}

#[derive(Clone, Copy)]
struct Osc {
    tone: usize,
    ratio: f32,
    detune: f32,
    phase: f32,
    phase2: f32,
    amp: f32,
    pan_l: f32,
    pan_r: f32,
    wave: Wave,
    drift_rate: f32,
    drift_phase: f32,
    trem_rate: f32,
    trem_phase: f32,
    trem_depth: f32,
    vib: f32,
    vib_rate: f32,
}

#[derive(Clone, Copy)]
struct Reson {
    tone: usize,
    ratio: f32,
    y1: f32,
    y2: f32,
    a1: f32,
    a2: f32,
    g: f32,
    r: f32,
    amp: f32,
    pan_l: f32,
    pan_r: f32,
}

struct KsString {
    buf: Vec<f32>,
    w: usize,
    prev: f32,
    tone: usize,
    pan_l: f32,
    pan_r: f32,
}

#[derive(Clone, Copy, Default)]
struct Grain {
    active: bool,
    pos: f64,
    step: f64,
    age: u32,
    len: u32,
    amp: f32,
    pan_l: f32,
    pan_r: f32,
}

struct Lfo {
    phase: f32,
    a: f32,
    b: f32,
}

impl Lfo {
    fn new(phase: f32) -> Self {
        Lfo { phase, a: 0.0, b: 0.0 }
    }
    /// Advance by `inc` cycles and return a value in -1..1.
    fn tick(&mut self, inc: f32, shape: LfoShape, rng: &mut Rng, table: &[f32]) -> f32 {
        self.phase += inc;
        if self.phase >= 1.0 {
            self.phase -= self.phase.floor();
            self.a = self.b;
            self.b = rng.bipolar();
        }
        let p = self.phase;
        match shape {
            LfoShape::Sine => sin_cyc(table, p),
            LfoShape::Triangle => 1.0 - 4.0 * (p - 0.5).abs(),
            LfoShape::Drift => {
                let s = p * p * (3.0 - 2.0 * p);
                self.a + (self.b - self.a) * s
            }
            LfoShape::Steps => self.b,
        }
    }
}

// vowel formants (F1, F2, F3) for A E I O U
const VOWELS: [[f32; 3]; 5] = [
    [800.0, 1150.0, 2800.0],
    [400.0, 2000.0, 2700.0],
    [300.0, 2250.0, 3000.0],
    [450.0, 800.0, 2830.0],
    [325.0, 700.0, 2530.0],
];
const FORMANT_GAIN: [f32; 3] = [1.0, 0.55, 0.3];

type StructKey = (DroneTimbre, u32, usize);
type FineKey = (u32, u32, u32);

pub struct Drone {
    sr: f32,
    level: f32,
    tones: [f32; MAX_TONES],
    targets: [f32; MAX_TONES],
    n_tones: usize,
    oscs: Vec<Osc>,
    resons: Vec<Reson>,
    strings: Vec<KsString>,
    grains: Vec<Grain>,
    grain_timer: [f32; MAX_TONES],
    scan: f32,
    loops: [f64; MAX_TONES],
    sample: Option<Arc<SampleData>>,
    sample_lp_l: OnePole,
    sample_lp_r: OnePole,
    sample_hp: [Svf; 2],
    sample_hc: [Svf; 2],
    struct_key: Option<StructKey>,
    fine_key: FineKey,
    pending: bool,
    switch_gain: f32,
    svf_l: Svf,
    svf_r: Svf,
    formants: [[Svf; 3]; 2],
    air_l: Svf,
    air_r: Svf,
    motion: Lfo,
    trem: Lfo,
    pan: Lfo,
    drift: Lfo,
    sub_phase: f32,
    shim_phase: [[f32; 4]; MAX_TONES],
    chorus_l: Vec<f32>,
    chorus_r: Vec<f32>,
    chorus_w: usize,
    chorus_phase: f32,
    pluck_timer: f32,
    pluck_next: usize,
    duck_env: f32,
    duck_rel: f32,
    rng: Rng,
    counter: u32,
    breath_lp: f32,
    // cached per-block values
    cut: f32,
    filt_q: f32,
}

impl Drone {
    pub fn new(sr: f32) -> Self {
        let chorus_len = (sr * 0.05) as usize + 4;
        Drone {
            sr,
            level: 0.0,
            tones: [110.0; MAX_TONES],
            targets: [110.0; MAX_TONES],
            n_tones: 0,
            oscs: Vec::with_capacity(512),
            resons: Vec::with_capacity(64),
            strings: Vec::new(),
            grains: vec![Grain::default(); MAX_GRAINS],
            grain_timer: [0.0; MAX_TONES],
            scan: 0.0,
            loops: [0.0; MAX_TONES],
            sample: None,
            sample_lp_l: OnePole::default(),
            sample_lp_r: OnePole::default(),
            sample_hp: [Svf::default(), Svf::default()],
            sample_hc: [Svf::default(), Svf::default()],
            struct_key: None,
            fine_key: (0, 0, 0),
            pending: false,
            switch_gain: 1.0,
            svf_l: Svf::default(),
            svf_r: Svf::default(),
            formants: [[Svf::default(); 3]; 2],
            air_l: Svf::default(),
            air_r: Svf::default(),
            motion: Lfo::new(0.0),
            trem: Lfo::new(0.25),
            pan: Lfo::new(0.5),
            drift: Lfo::new(0.1),
            sub_phase: 0.0,
            shim_phase: [[0.0; 4]; MAX_TONES],
            chorus_l: vec![0.0; chorus_len],
            chorus_r: vec![0.0; chorus_len],
            chorus_w: 0,
            chorus_phase: 0.0,
            pluck_timer: 0.0,
            pluck_next: 0,
            duck_env: 0.0,
            duck_rel: t60_coef(0.9, sr),
            rng: Rng::new(0xD20_7E5),
            counter: 0,
            breath_lp: 0.0,
            cut: 1000.0,
            filt_q: 0.7,
        }
    }

    pub fn set_sample(&mut self, s: Option<Arc<SampleData>>) {
        self.sample = s;
        for g in self.grains.iter_mut() {
            g.active = false;
        }
        self.loops = [-1.0; MAX_TONES];
    }

    /// A pendulum note just played: duck the drone a little.
    pub fn duck(&mut self, vel: f32) {
        self.duck_env = self.duck_env.max(vel);
    }

    /// Frequencies of the current chord (for the harmony step `step`).
    fn chord(p: &Params, step: i64) -> Vec<f32> {
        let degree = p.drone_progression.degree(step);
        let mut st = p.drone_chord.semitones(p.scale, degree);
        st.truncate(MAX_TONES);
        p.drone_voicing.apply(&mut st);
        let tonic = 12 * (p.drone_octave + 1) + p.root;
        st.iter()
            .map(|s| midi_to_freq_tuned(tonic + s, tonic, p.a4, p.tuning))
            .collect()
    }

    fn rebuild(&mut self, p: &Params) {
        let keep_osc: Vec<Osc> = std::mem::take(&mut self.oscs);
        let keep_res: Vec<Reson> = std::mem::take(&mut self.resons);
        let u = p.drone_unison.clamp(1, 7) as usize;
        let c = p.drone_character.clamp(0.0, 1.0);
        let width = p.drone_width.clamp(0.0, 1.0);
        let mut det = p.drone_detune.max(0.0);
        let timbre = p.drone_timbre;
        if timbre == DroneTimbre::Supersaw {
            det *= 2.0 + 3.0 * c;
        }
        if timbre == DroneTimbre::Pure {
            det += 3.0 * c;
        }
        let n = self.n_tones;
        let mut rng = Rng::new(0xA11CE);
        let norm = 1.0 / (u as f32).sqrt();

        let mut push = |oscs: &mut Vec<Osc>, tone: usize, ratio: f32, amp: f32, wave: Wave, trem: (f32, f32), vib: f32| {
            for k in 0..u {
                let spread = if u > 1 { k as f32 / (u - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
                let tone_pan = if u == 1 && n > 1 { if tone % 2 == 0 { -0.35 } else { 0.35 } } else { 0.0 };
                let (pl, pr) = pan_gains((spread + tone_pan).clamp(-1.0, 1.0) * width);
                oscs.push(Osc {
                    tone,
                    ratio,
                    detune: 2f32.powf(spread * det / 1200.0),
                    phase: rng.unit(),
                    phase2: rng.unit(),
                    amp: amp * norm,
                    pan_l: pl,
                    pan_r: pr,
                    wave,
                    drift_rate: 0.03 + 0.1 * rng.unit(),
                    drift_phase: rng.unit(),
                    trem_rate: trem.0 * (0.7 + 0.6 * rng.unit()),
                    trem_phase: rng.unit(),
                    trem_depth: trem.1,
                    vib,
                    vib_rate: 4.6 + 1.4 * rng.unit(),
                });
            }
        };

        let mut oscs: Vec<Osc> = Vec::with_capacity(256);
        let mut resons: Vec<Reson> = Vec::new();
        let rebuild_strings = timbre == DroneTimbre::Tanpura && self.strings.len() != n;
        if timbre != DroneTimbre::Tanpura {
            self.strings.clear();
        }
        for t in 0..n {
            let a = 1.0 / (1.0 + 0.35 * t as f32);
            match timbre {
                DroneTimbre::Warm => push(&mut oscs, t, 1.0, a * (0.45 + 0.25 * c), Wave::Saw, (0.07, 0.12), 0.0),
                DroneTimbre::Pure => push(&mut oscs, t, 1.0, a, Wave::Sine, (0.05, 0.2 * c), 0.0),
                DroneTimbre::Organ => {
                    let soft = [1.0, 0.35, 0.12, 0.06, 0.02, 0.01];
                    let full = [1.0, 0.8, 0.6, 0.5, 0.4, 0.35];
                    for (h, ratio) in [1.0, 2.0, 3.0, 4.0, 6.0, 8.0].iter().enumerate() {
                        let amp = soft[h] + (full[h] - soft[h]) * c;
                        push(&mut oscs, t, *ratio, a * amp * 0.55, Wave::Sine, (0.0, 0.0), 0.0);
                    }
                }
                DroneTimbre::Shimmer => {
                    push(&mut oscs, t, 1.0, a * 0.8, Wave::Sine, (0.04, 0.2), 0.0);
                    push(&mut oscs, t, 2.0, a * 0.5 * c * 1.6, Wave::Sine, (0.11, 0.8), 0.0);
                    push(&mut oscs, t, 4.003, a * 0.25 * c * 1.6, Wave::Sine, (0.17, 0.9), 0.0);
                }
                DroneTimbre::Supersaw => push(&mut oscs, t, 1.0, a * 0.5, Wave::Saw, (0.0, 0.0), 0.0),
                DroneTimbre::Hollow => push(&mut oscs, t, 1.0, a * 0.45, Wave::Pulse, (0.0, 0.0), 0.0),
                DroneTimbre::Choir => push(&mut oscs, t, 1.0, a * 0.9, Wave::Saw, (0.0, 0.0), 0.004),
                DroneTimbre::Strings => push(&mut oscs, t, 1.0, a * 0.5, Wave::Saw, (0.0, 0.0), 0.002 + 0.008 * c),
                DroneTimbre::Glass => {
                    for (ratio, amp, tr) in [(1.0, 1.0, 0.05), (2.756, 0.5, 0.09), (5.404, 0.3, 0.13), (8.933, 0.15, 0.19)] {
                        let level = if ratio > 1.5 { amp * c * 1.4 } else { amp };
                        push(&mut oscs, t, ratio, a * level * 0.7, Wave::Sine, (tr, 0.5), 0.0);
                    }
                }
                DroneTimbre::FmBell => push(&mut oscs, t, 1.0, a * 0.7, Wave::Fm, (0.06, 0.15), 0.0),
                DroneTimbre::Wind => {
                    let t60 = 0.008 + 0.4 * c * c;
                    for (ratio, amp) in [(1.0, 1.0), (2.0, 0.45), (3.0, 0.15)] {
                        let r = 0.001f32.powf(1.0 / (t60 * self.sr));
                        let (pl, pr) = pan_gains(((t as f32 * 0.37 + ratio * 0.21).sin()) * width);
                        resons.push(Reson { tone: t, ratio, y1: 0.0, y2: 0.0, a1: 0.0, a2: r * r, g: 0.0, r, amp: amp * a * 1.6, pan_l: pl, pan_r: pr });
                    }
                }
                DroneTimbre::Bowed => {
                    for h in 1..=6 {
                        let r = 0.001f32.powf(1.0 / (0.7 * self.sr));
                        let (pl, pr) = pan_gains(((t + h) as f32 * 0.7).sin() * width * 0.7);
                        resons.push(Reson { tone: t, ratio: h as f32, y1: 0.0, y2: 0.0, a1: 0.0, a2: r * r, g: 0.0, r, amp: a * 1.2 / h as f32, pan_l: pl, pan_r: pr });
                    }
                }
                DroneTimbre::Tanpura => {
                    if rebuild_strings {
                        let len = (self.sr / 25.0) as usize + 4;
                        let (pl, pr) = pan_gains(if t % 2 == 0 { -0.4 * width } else { 0.4 * width });
                        self.strings.push(KsString { buf: vec![0.0; len], w: 0, prev: 0.0, tone: t, pan_l: pl, pan_r: pr });
                    }
                }
                DroneTimbre::Sample => {}
            }
        }
        // keep phases / resonator states when only fine settings changed → no clicks
        if oscs.len() == keep_osc.len() {
            for (o, k) in oscs.iter_mut().zip(keep_osc.iter()) {
                o.phase = k.phase;
                o.phase2 = k.phase2;
                o.drift_phase = k.drift_phase;
                o.trem_phase = k.trem_phase;
            }
        }
        if resons.len() == keep_res.len() {
            for (o, k) in resons.iter_mut().zip(keep_res.iter()) {
                o.y1 = k.y1;
                o.y2 = k.y2;
            }
        }
        self.oscs = oscs;
        self.resons = resons;
    }

    fn update_resonators(&mut self, drift_mul: f32) {
        let sr = self.sr;
        for r in self.resons.iter_mut() {
            let f = (self.tones[r.tone] * r.ratio * drift_mul).min(sr * 0.45);
            let w = TAU * f / sr;
            r.a1 = 2.0 * r.r * w.cos();
            r.g = (2.0 * (1.0 - r.r)).sqrt() * w.sin() * std::f32::consts::SQRT_2;
        }
    }

    fn pluck(&mut self, idx: usize, p: &Params) {
        let n = self.strings.len();
        if n == 0 {
            return;
        }
        let si = idx % n;
        let f = self.tones[self.strings[si].tone].max(25.0);
        let period = (self.sr / f) as usize;
        let s = &mut self.strings[si];
        let len = s.buf.len();
        let mut lp = 0.0;
        let amp = 0.5 + 0.2 * self.rng.unit();
        let bright = 0.35 + 0.5 * p.drone_tone;
        for i in 0..period.min(len - 2) {
            lp += bright * (self.rng.bipolar() - lp);
            let pos = (s.w + len * 2 - period + i) % len;
            s.buf[pos] += lp * amp;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn process(&mut self, out_l: &mut [f32], out_r: &mut [f32], p: &Params, sync: f32, u: f64, sr: f32, table: &[f32]) {
        out_l.iter_mut().for_each(|x| *x = 0.0);
        out_r.iter_mut().for_each(|x| *x = 0.0);
        let target_level = if p.drone_on { p.drone_volume } else { 0.0 };
        if target_level <= 0.0 && self.level < 1e-5 {
            self.level = 0.0;
            return;
        }

        // ---- harmony (changes exactly at unisons / half cycles)
        let step = if p.drone_progression == DroneProgression::Static {
            0
        } else {
            (u.max(0.0) * p.drone_change.steps_per_cycle()).floor() as i64
        };
        let chord = Self::chord(p, step);
        let first = self.struct_key.is_none();
        let skey: StructKey = (p.drone_timbre, p.drone_unison, chord.len());
        let fkey: FineKey = (
            p.drone_detune.to_bits(),
            p.drone_character.to_bits(),
            p.drone_width.to_bits(),
        );
        for (k, f) in chord.iter().enumerate() {
            self.targets[k] = *f;
            if first {
                self.tones[k] = *f;
            }
        }
        if self.struct_key != Some(skey) {
            if first || self.level < 1e-4 {
                self.n_tones = chord.len();
                for k in 0..self.n_tones {
                    self.tones[k] = self.targets[k];
                }
                self.rebuild(p);
                self.struct_key = Some(skey);
                self.fine_key = fkey;
                self.switch_gain = if first { 1.0 } else { 0.0 };
            } else {
                self.pending = true;
            }
        } else if self.fine_key != fkey {
            self.rebuild(p);
            self.fine_key = fkey;
        }

        let fade = (1.0 - t60_coef(p.drone_fade.max(0.05), sr)).max(1e-7);
        let glide = 1.0 - (-1.0 / (p.drone_glide.max(0.01) * sr)).exp();
        let switch_rate = 1.0 / (0.06 * sr);
        let motion_inc = p.drone_motion_rate.max(0.001) / sr;
        let trem_inc = p.drone_tremolo_rate.max(0.001) / sr;
        let pan_inc = p.drone_pan_rate.max(0.001) / sr;
        let swell = p.drone_sync_swell * sync * sync;
        let c = p.drone_character.clamp(0.0, 1.0);
        let sample_gain = if p.drone_timbre == DroneTimbre::Sample { 1.0 } else { p.drone_sample_layer };
        // per-source loudness matching so switching sources doesn't jump in level
        let source_gain = match p.drone_timbre {
            DroneTimbre::Warm => 1.4,
            DroneTimbre::Pure => 0.65,
            DroneTimbre::Organ => 0.9,
            DroneTimbre::Shimmer => 0.85,
            DroneTimbre::Supersaw => 1.5,
            DroneTimbre::Hollow => 0.8,
            DroneTimbre::Choir => 1.6,
            DroneTimbre::Strings => 1.5,
            DroneTimbre::Glass => 1.1,
            DroneTimbre::FmBell => 0.9,
            DroneTimbre::Wind => 0.33,
            DroneTimbre::Tanpura => 13.0,
            DroneTimbre::Bowed => 0.28,
            DroneTimbre::Sample => 0.0,
        };
        let synth_gain = source_gain;
        let drive_k = 1.0 + 5.0 * p.drone_drive;
        let drive_norm = 1.0 / drive_k.sqrt();
        let pw_base = 0.5 - 0.38 * c;
        let pwm_depth = 0.3 * c;
        let fm_index_base = 0.4 + 3.0 * c;
        let chorus_mix = p.drone_chorus.clamp(0.0, 1.0);
        let n_ch = self.chorus_l.len();
        let duck_amt = p.drone_duck.clamp(0.0, 1.0);
        let breath_lp_a = {
            let cut = if p.drone_timbre == DroneTimbre::Bowed { 300.0 * 2f32.powf(c * 5.0) } else { 20000.0 };
            1.0 - (-TAU * cut.min(sr * 0.45) / sr).exp()
        };
        let root_f = midi_to_freq(p.drone_sample_root as f32, p.a4);

        for i in 0..out_l.len() {
            // ---- slow controls
            if self.pending && self.switch_gain <= 0.0005 {
                self.n_tones = chord.len();
                for k in 0..self.n_tones {
                    self.tones[k] = self.targets[k];
                }
                self.rebuild(p);
                self.struct_key = Some(skey);
                self.fine_key = fkey;
                self.pending = false;
            }
            let sw_target = if self.pending { 0.0 } else { 1.0 };
            self.switch_gain += (sw_target - self.switch_gain).clamp(-switch_rate, switch_rate);
            self.level += (target_level - self.level) * fade;
            for k in 0..self.n_tones {
                self.tones[k] += (self.targets[k] - self.tones[k]) * glide;
            }
            let mlfo = self.motion.tick(motion_inc, p.drone_lfo_shape, &mut self.rng, table);
            let tlfo = self.trem.tick(trem_inc, LfoShape::Sine, &mut self.rng, table);
            let plfo = self.pan.tick(pan_inc, LfoShape::Sine, &mut self.rng, table);
            let dlfo = self.drift.tick(0.07 / sr, LfoShape::Drift, &mut self.rng, table);
            let drift_mul = 1.0 + p.drone_pitch_drift / 1731.0 * dlfo;

            if self.counter % 32 == 0 {
                let base = 90.0 * 2f32.powf(p.drone_tone * 7.0);
                self.cut = (base * 2f32.powf(mlfo * p.drone_motion * 2.0 + swell * 2.2)).clamp(30.0, sr * 0.45);
                self.filt_q = 0.6 + p.drone_resonance * 9.0;
                self.svf_l.set(self.cut, self.filt_q, sr);
                self.svf_r.set(self.cut * 1.02, self.filt_q, sr);
                if !self.resons.is_empty() {
                    self.update_resonators(drift_mul);
                }
                if p.drone_timbre == DroneTimbre::Choir {
                    let v = c * 4.0;
                    let vi = (v as usize).min(3);
                    let vf = v - vi as f32;
                    for f in 0..3 {
                        let freq = VOWELS[vi][f] + (VOWELS[vi + 1][f] - VOWELS[vi][f]) * vf;
                        let q = 4.0 + 6.0 * (f as f32 / 2.0);
                        self.formants[0][f].set(freq, q, sr);
                        self.formants[1][f].set(freq * 1.01, q, sr);
                    }
                }
                let air_f = 300.0 * 2f32.powf(p.drone_air_tone * 5.5);
                self.air_l.set(air_f, 0.9, sr);
                self.air_r.set(air_f * 1.07, 0.9, sr);
            }
            self.counter = self.counter.wrapping_add(1);

            let mut sl = 0.0f32;
            let mut sr_ = 0.0f32;

            // ---- oscillator bank
            if synth_gain > 0.0 {
                for o in self.oscs.iter_mut() {
                    o.drift_phase += o.drift_rate / sr;
                    if o.drift_phase >= 1.0 {
                        o.drift_phase -= 1.0;
                    }
                    let mut fm = 1.0 + p.drone_pitch_drift / 1731.0 * sin_cyc(table, o.drift_phase);
                    if o.vib > 0.0 {
                        o.trem_phase += o.vib_rate / sr;
                        if o.trem_phase >= 1.0 {
                            o.trem_phase -= 1.0;
                        }
                        fm *= 1.0 + o.vib * sin_cyc(table, o.trem_phase);
                    }
                    let f = self.tones[o.tone] * o.ratio * o.detune * fm;
                    let dt = (f / sr).min(0.45);
                    o.phase += dt;
                    if o.phase >= 1.0 {
                        o.phase -= 1.0;
                    }
                    let mut v = match o.wave {
                        Wave::Sine => sin_cyc(table, o.phase),
                        Wave::Saw => saw_blep(o.phase, dt),
                        Wave::Pulse => {
                            o.phase2 += 0.25 / sr;
                            if o.phase2 >= 1.0 {
                                o.phase2 -= 1.0;
                            }
                            let w = (pw_base + pwm_depth * sin_cyc(table, o.phase2)).clamp(0.05, 0.95);
                            pulse_blep(o.phase, dt, w)
                        }
                        Wave::Fm => {
                            o.phase2 += dt * 3.5;
                            if o.phase2 >= 1.0 {
                                o.phase2 -= o.phase2.floor();
                            }
                            let idx = fm_index_base * (0.7 + 0.3 * sin_cyc(table, o.drift_phase * 0.5));
                            sin_cyc(table, o.phase + idx * sin_cyc(table, o.phase2) * 0.16)
                        }
                    };
                    if o.trem_depth > 0.0 && o.vib == 0.0 {
                        o.trem_phase += o.trem_rate / sr;
                        if o.trem_phase >= 1.0 {
                            o.trem_phase -= 1.0;
                        }
                        v *= 1.0 - o.trem_depth * 0.5 * (1.0 + sin_cyc(table, o.trem_phase));
                    }
                    v *= o.amp;
                    sl += v * o.pan_l;
                    sr_ += v * o.pan_r;
                }
                if p.drone_timbre == DroneTimbre::Choir {
                    let (mut fl, mut fr) = (0.0, 0.0);
                    for f in 0..3 {
                        fl += self.formants[0][f].process3(sl).1 * FORMANT_GAIN[f];
                        fr += self.formants[1][f].process3(sr_).1 * FORMANT_GAIN[f];
                    }
                    sl = fl * 1.8;
                    sr_ = fr * 1.8;
                }

                // ---- noise-driven resonators (wind, bowed)
                if !self.resons.is_empty() {
                    let nz = self.rng.bipolar();
                    self.breath_lp += breath_lp_a * (nz - self.breath_lp);
                    let breath_lp = self.breath_lp;
                    let drive = if p.drone_timbre == DroneTimbre::Bowed {
                        breath_lp * (1.0 / (breath_lp_a / (2.0 - breath_lp_a)).sqrt()).min(30.0) * 0.5
                    } else {
                        nz
                    };
                    for r in self.resons.iter_mut() {
                        let y = r.a1 * r.y1 - r.a2 * r.y2 + r.g * drive;
                        r.y2 = r.y1;
                        r.y1 = y;
                        sl += y * r.amp * r.pan_l;
                        sr_ += y * r.amp * r.pan_r;
                    }
                }

                // ---- tanpura strings
                if !self.strings.is_empty() {
                    self.pluck_timer -= 1.0;
                    if self.pluck_timer <= 0.0 {
                        let idx = self.pluck_next;
                        self.pluck(idx, p);
                        self.pluck_next = self.pluck_next.wrapping_add(1);
                        let jitter = 0.9 + 0.2 * self.rng.unit();
                        self.pluck_timer += sr / p.drone_pluck_rate.max(0.05) * jitter;
                    }
                    let buzz = 1.0 + 7.0 * c;
                    for s in self.strings.iter_mut() {
                        let f = (self.tones[s.tone] * drift_mul).max(25.0);
                        let len = s.buf.len();
                        let d = (sr / f - 0.05).clamp(2.0, len as f32 - 3.0);
                        let pos = s.w as f32 + len as f32 - d;
                        let ip = pos as usize;
                        let fr = pos - ip as f32;
                        let a = s.buf[ip % len];
                        let b = s.buf[(ip + 1) % len];
                        let x = a + (b - a) * fr;
                        let mut y = (0.95 * x + 0.05 * s.prev) * 0.9996;
                        // jawari: the bridge's curved surface keeps adding upper partials
                        y = (y * buzz).tanh() / buzz;
                        s.prev = x;
                        s.buf[s.w] = y;
                        s.w = (s.w + 1) % len;
                        sl += x * s.pan_l * 0.8;
                        sr_ += x * s.pan_r * 0.8;
                    }
                }
                sl *= synth_gain;
                sr_ *= synth_gain;
            }

            // ---- the user's sample
            if sample_gain > 0.0 {
                if let Some(smp) = &self.sample {
                    let (gl, gr) = render_sample(
                        smp,
                        p,
                        &mut self.grains,
                        &mut self.grain_timer,
                        &mut self.loops,
                        &mut self.scan,
                        &self.tones,
                        self.n_tones.max(1),
                        root_f,
                        drift_mul,
                        sr,
                        &mut self.rng,
                        table,
                    );
                    let mut l = self.sample_lp_l.process(gl);
                    let mut r = self.sample_lp_r.process(gr);
                    // the user's clean-up filters: low cut and high cut
                    if p.drone_low_cut > 21.0 {
                        l = self.sample_hp[0].process3(l).2;
                        r = self.sample_hp[1].process3(r).2;
                    }
                    if p.drone_high_cut < 19900.0 {
                        l = self.sample_hc[0].lowpass(l);
                        r = self.sample_hc[1].lowpass(r);
                    }
                    let trim_gain = 10f32.powf(p.drone_sample_gain / 20.0);
                    sl += l * sample_gain * 2.6 * trim_gain;
                    sr_ += r * sample_gain * 2.6 * trim_gain;
                    if self.counter % 64 == 1 {
                        for f in self.sample_hp.iter_mut() {
                            f.set(p.drone_low_cut, 0.707, sr);
                        }
                        for f in self.sample_hc.iter_mut() {
                            f.set(p.drone_high_cut, 0.707, sr);
                        }
                        let cut = if p.drone_sample_mode == SampleDroneMode::Loop { 1500.0 * 2f32.powf(c * 4.0) } else { 18000.0 };
                        self.sample_lp_l.set(cut, sr);
                        self.sample_lp_r.set(cut, sr);
                    }
                }
            }

            // ---- layers: sub, shimmer, air
            if p.drone_sub > 0.0 && self.n_tones > 0 {
                let f = self.tones[0] * 0.5 * drift_mul;
                self.sub_phase += f / sr;
                if self.sub_phase >= 1.0 {
                    self.sub_phase -= 1.0;
                }
                let v = sin_cyc(table, self.sub_phase) * p.drone_sub * 0.55;
                sl += v;
                sr_ += v;
            }
            // Shimmer and air sit above the filter: a dark drone can still have a bright halo.
            let (mut hl, mut hr) = (0.0f32, 0.0f32);
            if p.drone_shimmer > 0.0 {
                let amp = p.drone_shimmer * 0.9 / (self.n_tones.max(1) as f32).sqrt();
                for k in 0..self.n_tones {
                    for (j, mult) in [2.0f32, 4.0, 3.0, 8.0].iter().enumerate() {
                        let ph = &mut self.shim_phase[k][j];
                        *ph += self.tones[k] * mult * 1.0007 / sr;
                        if *ph >= 1.0 {
                            *ph -= 1.0;
                        }
                        let tr = 0.5 + 0.5 * sin_cyc(table, (self.counter as f32 / sr) * (0.07 + 0.05 * (k + j) as f32) + k as f32 * 0.3);
                        let v = sin_cyc(table, *ph) * amp * tr * [1.0, 0.5, 0.3, 0.22][j];
                        if (k + j) % 2 == 0 {
                            hl += v;
                            hr += v * 0.4;
                        } else {
                            hl += v * 0.4;
                            hr += v;
                        }
                    }
                }
            }
            if p.drone_air > 0.0 {
                let a = p.drone_air * 1.2;
                hl += self.air_l.process3(self.rng.bipolar()).1 * a;
                hr += self.air_r.process3(self.rng.bipolar()).1 * a;
            }

            // ---- drive
            if p.drone_drive > 0.001 {
                sl = (sl * drive_k).tanh() * drive_norm;
                sr_ = (sr_ * drive_k).tanh() * drive_norm;
            }

            // ---- multimode filter
            let (ll, lb, lh) = self.svf_l.process3(sl);
            let (rl, rb, rh) = self.svf_r.process3(sr_);
            let (mut l, mut r) = match p.drone_filter {
                FilterType::Lowpass => (ll, rl),
                FilterType::Bandpass => (lb * 1.6, rb * 1.6),
                FilterType::Highpass => (lh, rh),
                FilterType::Notch => (ll + lh, rl + rh),
            };
            // the halo follows the filter only loosely: it opens with the swell and the motion LFO
            let halo = (0.55 + 0.45 * swell + 0.25 * mlfo * p.drone_motion).clamp(0.15, 1.3);
            l += hl * halo;
            r += hr * halo;

            // ---- tremolo, ducking, swell, pan drift
            let mut g = 1.0 - p.drone_tremolo * 0.5 * (1.0 + tlfo);
            self.duck_env *= self.duck_rel;
            g *= 1.0 - duck_amt * 0.85 * self.duck_env.min(1.0);
            g *= 1.0 + 0.25 * swell;
            let pan = p.drone_pan_drift * plfo;
            let (pl, pr) = (1.0 - pan.max(0.0), 1.0 + pan.min(0.0));
            l *= g * pl;
            r *= g * pr;

            // ---- chorus
            if chorus_mix > 0.001 {
                self.chorus_phase += 0.31 / sr;
                if self.chorus_phase >= 1.0 {
                    self.chorus_phase -= 1.0;
                }
                self.chorus_l[self.chorus_w] = l;
                self.chorus_r[self.chorus_w] = r;
                let read = |buf: &[f32], w: usize, d: f32| {
                    let pos = w as f32 + n_ch as f32 - d;
                    let ip = pos as usize;
                    let f = pos - ip as f32;
                    let a = buf[ip % n_ch];
                    let b = buf[(ip + 1) % n_ch];
                    a + (b - a) * f
                };
                let dl = (0.012 + 0.005 * sin_cyc(table, self.chorus_phase)) * sr;
                let dr = (0.014 + 0.005 * sin_cyc(table, self.chorus_phase + 0.33)) * sr;
                let cl = read(&self.chorus_l, self.chorus_w, dl);
                let cr = read(&self.chorus_r, self.chorus_w, dr);
                self.chorus_w = (self.chorus_w + 1) % n_ch;
                l = l * (1.0 - 0.4 * chorus_mix) + cr * 0.75 * chorus_mix;
                r = r * (1.0 - 0.4 * chorus_mix) + cl * 0.75 * chorus_mix;
            }

            let out_g = self.level * self.switch_gain * 0.2;
            out_l[i] = l * out_g;
            out_r[i] = r * out_g;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_sample(
    smp: &SampleData,
    p: &Params,
    grains: &mut [Grain],
    timers: &mut [f32; MAX_TONES],
    loops: &mut [f64; MAX_TONES],
    scan: &mut f32,
    tones: &[f32; MAX_TONES],
    n_tones: usize,
    root_f: f32,
    drift_mul: f32,
    sr: f32,
    rng: &mut Rng,
    table: &[f32],
) -> (f32, f32) {
    let frames = smp.frames();
    if frames < 4 {
        return (0.0, 0.0);
    }
    let streams = if p.drone_sample_pitched { n_tones } else { 1 };
    let rate = smp.sample_rate as f64 / sr as f64;
    let ratio = |k: usize| -> f64 {
        if p.drone_sample_pitched {
            (tones[k] * drift_mul / root_f.max(1.0)) as f64
        } else {
            drift_mul as f64
        }
    };
    let read = |pos: f64| -> (f32, f32) {
        if pos < 0.0 || pos >= (frames - 1) as f64 {
            return (0.0, 0.0);
        }
        let i = pos as usize;
        let f = (pos - i as f64) as f32;
        let (l0, r0) = smp.frame(i);
        let (l1, r1) = smp.frame(i + 1);
        (l0 + (l1 - l0) * f, r0 + (r1 - r0) * f)
    };
    // the part of the file the user kept
    let ra = (p.drone_trim_start.clamp(0.0, 0.99) as f64 * frames as f64).floor();
    let rb = (p.drone_trim_end.clamp(0.0, 1.0) as f64 * frames as f64).floor().clamp(ra + 64.0, (frames - 2) as f64);
    let rlen = (rb - ra).max(64.0);
    let width = p.drone_width;
    let stream_norm = 1.0 / (streams as f32).sqrt();
    let (mut ol, mut or) = (0.0f32, 0.0f32);

    match p.drone_sample_mode {
        SampleDroneMode::Granular => {
            *scan = (*scan + p.drone_grain_scan / 60.0 / sr).rem_euclid(1.0);
            let size = (p.drone_grain_size / 1000.0 * sr).max(64.0);
            let density = p.drone_grain_density.max(0.5);
            let overlap = (density * size / sr).max(1.0);
            let amp = 1.0 / overlap.sqrt();
            for k in 0..streams {
                timers[k] -= 1.0;
                if timers[k] <= 0.0 {
                    timers[k] += sr / density * (0.5 + rng.unit());
                    if let Some(g) = grains.iter_mut().find(|g| !g.active) {
                        let center = (p.drone_grain_position + *scan + p.drone_grain_spray * 0.5 * rng.bipolar()).rem_euclid(1.0);
                        let jitter = 2f64.powf((p.drone_grain_jitter * rng.bipolar()) as f64 / 1200.0);
                        let mut step = ratio(k) * rate * jitter;
                        let len = size as u32;
                        let span = step * len as f64;
                        let mut start = ra + center as f64 * rlen;
                        if rng.unit() < p.drone_grain_reverse {
                            step = -step;
                            start = (start + span).min(rb);
                        } else if start + span >= rb {
                            start = (rb - span).max(ra);
                        }
                        let (pl, pr) = pan_gains(rng.bipolar() * width);
                        *g = Grain { active: true, pos: start, step, age: 0, len, amp: amp * stream_norm, pan_l: pl, pan_r: pr };
                    }
                }
            }
            let edge = 0.06 + 0.44 * p.drone_character.clamp(0.0, 1.0);
            for g in grains.iter_mut().filter(|g| g.active) {
                let t = g.age as f32 / g.len as f32;
                let w = if t < edge {
                    0.5 - 0.5 * sin_cyc(table, t / edge * 0.5 + 0.25)
                } else if t > 1.0 - edge {
                    0.5 - 0.5 * sin_cyc(table, (1.0 - t) / edge * 0.5 + 0.25)
                } else {
                    1.0
                };
                let (l, r) = read(g.pos);
                let m = (l + r) * 0.5;
                let side = (l - r) * 0.5;
                ol += (m * g.pan_l * std::f32::consts::SQRT_2 + side) * w * g.amp;
                or += (m * g.pan_r * std::f32::consts::SQRT_2 - side) * w * g.amp;
                g.pos += g.step;
                g.age += 1;
                if g.age >= g.len {
                    g.active = false;
                }
            }
        }
        SampleDroneMode::Loop => {
            let ls = ra + p.drone_loop_start.clamp(0.0, 0.98) as f64 * rlen;
            let max_len = (rb - ls).max(64.0);
            let len = (p.drone_loop_length.clamp(0.01, 1.0) as f64 * max_len).max(sr as f64 * 0.05).min(max_len);
            let xf = (p.drone_loop_xfade.clamp(0.0, 1.0) as f64 * len * 0.5).max(16.0);
            let le = ls + len;
            for k in 0..streams {
                if loops[k] < ls - 1.0 || loops[k] > le {
                    loops[k] = ls + (k as f64 * 0.37 * len) % len;
                }
                let pos = loops[k];
                let (mut l, mut r) = read(pos);
                if pos > le - xf {
                    let w = ((pos - (le - xf)) / xf) as f32;
                    let (l2, r2) = read(pos - len);
                    // equal-power crossfade
                    let a = (w * 0.25).min(0.25);
                    let ga = sin_cyc(table, a + 0.25);
                    let gb = sin_cyc(table, a);
                    l = l * ga + l2 * gb;
                    r = r * ga + r2 * gb;
                }
                loops[k] = pos + ratio(k) * rate;
                if loops[k] >= le {
                    loops[k] -= len;
                }
                let pan = if streams > 1 { (k as f32 / (streams - 1) as f32 * 2.0 - 1.0) * width * 0.6 } else { 0.0 };
                let (pl, pr) = pan_gains(pan);
                ol += l * pl * std::f32::consts::SQRT_2 * stream_norm;
                or += r * pr * std::f32::consts::SQRT_2 * stream_norm;
            }
        }
    }
    (ol * 0.7, or * 0.7)
}
