//! The audio engine: master pendulum clock, sample-accurate collision triggers,
//! polyphonic voices, drone and effects. It is independent of the audio backend so it
//! can also render offline (WAV export).

use std::f64::consts::TAU;
use std::sync::Arc;

use crate::dsp::*;
use crate::drone::Drone;
use crate::instruments::{recipe, NoteOn, Voice};
use crate::params::*;
use crate::sample::SampleData;

pub const VOICE_CAP: usize = 256;

pub enum Command {
    SetParams(Box<Params>),
    SetSample(Option<Arc<SampleData>>),
    SetDroneSample(Option<Arc<SampleData>>),
    Restart,
    Play(bool),
    AllNotesOff,
    /// Play one note of the current instrument right now (used to audition samples).
    Audition(i32),
}

struct Event {
    frame: usize,
    pendulum: usize,
    k: i64,
    side: f32,
}

// ---------------------------------------------------------------- engine

pub struct Engine {
    pub sr: f32,
    pub p: Params,
    /// Master clock in sync cycles. All pendulums are aligned at every integer value.
    pub u: f64,
    pub playing: bool,
    pub sync: f32,
    pub active_voices: usize,
    pub peak: (f32, f32),
    pub hits_total: u64,
    freqs: Vec<f32>,
    note_pos: Vec<f32>,
    sample_root_freq: f32,
    voices: Vec<Voice>,
    sample: Option<Arc<SampleData>>,
    events: Vec<Event>,
    drone: Drone,
    drone_l: Vec<f32>,
    drone_r: Vec<f32>,
    reverb: Reverb,
    delay: PingPong,
    limiter: Limiter,
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    fx_dirty: bool,
}

impl Engine {
    pub fn new(sr: f32, params: Params) -> Self {
        let _ = sine_table();
        let mut e = Engine {
            sr,
            p: params.clone(),
            u: 0.0,
            playing: true,
            sync: 1.0,
            active_voices: 0,
            peak: (0.0, 0.0),
            hits_total: 0,
            freqs: Vec::new(),
            note_pos: Vec::new(),
            sample_root_freq: 261.6,
            voices: (0..VOICE_CAP)
                .map(|i| Voice::new(sr, 0x1234_5677 + i as u32 * 7919))
                .collect(),
            sample: None,
            events: Vec::with_capacity(1024),
            drone: Drone::new(sr),
            drone_l: vec![0.0; 4096],
            drone_r: vec![0.0; 4096],
            reverb: Reverb::new(sr),
            delay: PingPong::new(sr),
            limiter: Limiter::new(sr),
            buf_l: vec![0.0; 4096],
            buf_r: vec![0.0; 4096],
            fx_dirty: true,
        };
        e.apply_params(params);
        e
    }

    pub fn handle(&mut self, cmd: Command) {
        match cmd {
            Command::SetParams(p) => self.apply_params(*p),
            Command::SetSample(s) => self.sample = s,
            Command::SetDroneSample(s) => self.drone.set_sample(s),
            Command::Restart => {
                self.u = 0.0;
                for v in self.voices.iter_mut() {
                    if v.active() {
                        v.steal(self.sr);
                    }
                }
            }
            Command::Play(on) => self.playing = on,
            Command::Audition(midi) => self.audition(midi),
            Command::AllNotesOff => {
                for v in self.voices.iter_mut() {
                    if v.active() {
                        v.steal(self.sr);
                    }
                }
            }
        }
    }

    pub fn set_sample(&mut self, s: Option<Arc<SampleData>>) {
        self.sample = s;
    }

    pub fn set_drone_sample(&mut self, s: Option<Arc<SampleData>>) {
        self.drone.set_sample(s);
    }

    pub fn apply_params(&mut self, mut p: Params) {
        p.sanitize();
        let n = p.pendulums;
        self.freqs.clear();
        self.freqs.extend((0..n).map(|i| p.note_freq(i)));
        self.note_pos = p.note_positions();
        self.sample_root_freq = midi_to_freq(p.sample_root as f32, p.a4);
        self.p = p;
        self.fx_dirty = true;
    }

    pub fn cycle_rate(&self) -> f64 {
        self.p.cycle_rate()
    }

    fn update_fx(&mut self) {
        let p = &self.p;
        self.reverb.set(
            p.reverb_size,
            p.reverb_damp,
            p.reverb_width,
            p.reverb_predelay,
            self.sr,
        );
        self.delay
            .set(p.delay_time, p.delay_feedback, p.delay_tone, self.sr);
        self.fx_dirty = false;
    }

    fn collect_events(&mut self, frames: usize) {
        self.events.clear();
        if !self.playing {
            return;
        }
        let rate = self.p.cycle_rate();
        let du = rate * frames as f64 / self.sr as f64;
        let u0 = self.u;
        let u1 = u0 + du;
        let (per, off) = self.p.trigger.spec();
        for i in 0..self.p.pendulums {
            let w = self.p.swings(i);
            let q0 = (w * u0 - off) * per;
            let q1 = (w * u1 - off) * per;
            let mut k = q0.ceil();
            while k < q1 {
                let frac = ((k - q0) / (q1 - q0)).clamp(0.0, 1.0);
                let frame = ((frac * frames as f64) as usize).min(frames.saturating_sub(1));
                let phase = k / per + off; // oscillations
                let c = (phase * TAU).cos();
                let side = if c > 0.5 {
                    1.0
                } else if c < -0.5 {
                    -1.0
                } else {
                    0.0
                };
                self.events.push(Event {
                    frame,
                    pendulum: i,
                    k: k as i64,
                    side,
                });
                k += 1.0;
            }
        }
        self.events.sort_by_key(|e| e.frame);
    }

    fn compute_sync(&self) -> f32 {
        let n = self.p.pendulums;
        if n <= 1 {
            return 1.0;
        }
        let (mut c, mut s) = (0.0f64, 0.0f64);
        for i in 0..n {
            let ph = self.p.swings(i) * self.u * TAU;
            c += ph.cos();
            s += ph.sin();
        }
        ((c * c + s * s).sqrt() / n as f64) as f32
    }

    fn start_note(&mut self, ev_idx: usize) {
        let (pendulum, k, frame, side) = {
            let e = &self.events[ev_idx];
            (e.pendulum, e.k, e.frame, e.side)
        };
        let pos = self.note_pos.get(pendulum).copied().unwrap_or(0.5);
        let vel = match hit_velocity(&self.p, pendulum, k, pos) {
            Some(v) => v,
            None => return,
        };
        if self.p.instrument == InstrumentKind::Sample && self.sample.is_none() {
            return;
        }
        self.hits_total += 1;
        self.drone.duck(vel);
        let n = self.p.pendulums.max(2);
        let pan = match self.p.pan_mode {
            PanMode::Spread => (pendulum as f32 / (n - 1) as f32 * 2.0 - 1.0) * self.p.stereo_width,
            PanMode::CollisionSide => {
                if side != 0.0 {
                    side * self.p.stereo_width
                } else {
                    (pendulum as f32 / (n - 1) as f32 * 2.0 - 1.0) * self.p.stereo_width * 0.5
                }
            }
            PanMode::Mono => 0.0,
        };
        let note = NoteOn {
            freq: self.freqs[pendulum],
            velocity: vel,
            pan,
            pendulum,
            delay: frame,
            attack: self.p.attack,
            decay: self.p.decay,
            sustain: self.p.sustain,
            release: self.p.release,
            length: self.p.note_length,
            brightness: (self.p.brightness * (0.75 + 0.25 * vel)).clamp(0.0, 1.0),
            sample_root_freq: self.sample_root_freq,
            sample_edit: self.p.sample_edit,
        };
        self.spawn(note);
    }

    fn audition(&mut self, midi: i32) {
        if self.p.instrument == InstrumentKind::Sample && self.sample.is_none() {
            return;
        }
        let note = NoteOn {
            freq: midi_to_freq(midi as f32, self.p.a4),
            velocity: 0.85,
            pan: 0.0,
            pendulum: usize::MAX,
            delay: 0,
            attack: self.p.attack,
            decay: self.p.decay,
            sustain: self.p.sustain,
            release: self.p.release,
            length: self.p.note_length,
            brightness: self.p.brightness,
            sample_root_freq: self.sample_root_freq,
            sample_edit: self.p.sample_edit,
        };
        self.spawn(note);
    }

    fn spawn(&mut self, note: NoteOn) {

        // polyphony limit: fade out the quietest voice if we're at the limit
        let active = self.voices.iter().filter(|v| v.active()).count();
        if active >= self.p.max_voices {
            if let Some(v) = self
                .voices
                .iter_mut()
                .filter(|v| v.active() && v.env.stage != Stage::Release)
                .min_by(|a, b| a.loudness().partial_cmp(&b.loudness()).unwrap())
            {
                v.steal(self.sr);
            }
        }
        let slot = match self.voices.iter().position(|v| !v.active()) {
            Some(s) => s,
            None => {
                // emergency: overwrite the quietest voice
                self.voices
                    .iter()
                    .enumerate()
                    .min_by(|a, b| a.1.loudness().partial_cmp(&b.1.loudness()).unwrap())
                    .map(|(i, _)| i)
                    .unwrap_or(0)
            }
        };
        let kind = self.p.instrument;
        let sample = self.sample.clone();
        self.voices[slot].start(kind, &note, sample.as_ref(), self.sr);
    }

    /// Renders `out_l.len()` frames.
    pub fn process(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let frames = out_l.len();
        if self.fx_dirty {
            self.update_fx();
        }
        let table = sine_table();
        self.collect_events(frames);
        for i in 0..self.events.len() {
            self.start_note(i);
        }
        if self.playing {
            self.u += self.p.cycle_rate() * frames as f64 / self.sr as f64;
        }
        self.sync = self.compute_sync();

        out_l.iter_mut().for_each(|x| *x = 0.0);
        out_r.iter_mut().for_each(|x| *x = 0.0);
        let mut active = 0;
        for v in self.voices.iter_mut() {
            if v.active() {
                v.render(out_l, out_r, self.sr, table);
                active += 1;
            }
        }
        self.active_voices = active;
        let vv = self.p.voice_volume * self.p.voice_volume * 0.8;
        for i in 0..frames {
            out_l[i] *= vv;
            out_r[i] *= vv;
        }
        let sync = self.sync;
        if self.drone_l.len() < frames {
            self.drone_l.resize(frames, 0.0);
            self.drone_r.resize(frames, 0.0);
        }
        let p = &self.p;
        self.drone.process(&mut self.drone_l[..frames], &mut self.drone_r[..frames], p, sync, self.u, self.sr, table);

        let rv = p.reverb_mix;
        let dv = p.delay_mix;
        let dry = 1.0 - 0.35 * rv;
        let drone_send = p.drone_reverb.clamp(0.0, 1.0) * 2.0;
        let drone_dry = 1.0 - 0.35 * rv * p.drone_reverb.clamp(0.0, 1.0) * 2.0;
        let master = p.master_volume * p.master_volume;
        let mut pk = (0.0f32, 0.0f32);
        for i in 0..frames {
            let (l, r) = (out_l[i], out_r[i]);
            let (gl, gr) = (self.drone_l[i], self.drone_r[i]);
            let (dl, dr) = if dv > 0.0 || self.delay.fb > 0.0 {
                self.delay.process(l, r)
            } else {
                (0.0, 0.0)
            };
            let send_l = l + dl * dv + gl * drone_send;
            let send_r = r + dr * dv + gr * drone_send;
            let (wl, wr) = self.reverb.process(send_l, send_r);
            let ml = (l * dry + gl * drone_dry.max(0.3) + dl * dv + wl * rv * 3.0) * master;
            let mr = (r * dry + gr * drone_dry.max(0.3) + dr * dv + wr * rv * 3.0) * master;
            let (ol, or) = self.limiter.process(ml, mr);
            out_l[i] = ol;
            out_r[i] = or;
            pk.0 = pk.0.max(ol.abs());
            pk.1 = pk.1.max(or.abs());
        }
        self.peak = (pk.0.max(self.peak.0 * 0.97), pk.1.max(self.peak.1 * 0.97));
    }

    /// Renders into an interleaved buffer with `channels` channels.
    pub fn process_interleaved(&mut self, out: &mut [f32], channels: usize) {
        let frames = out.len() / channels.max(1);
        if self.buf_l.len() < frames {
            self.buf_l.resize(frames, 0.0);
            self.buf_r.resize(frames, 0.0);
        }
        let mut l = std::mem::take(&mut self.buf_l);
        let mut r = std::mem::take(&mut self.buf_r);
        // render in chunks of at most 512 frames for tight modulation / trigger timing
        let mut done = 0;
        while done < frames {
            let n = (frames - done).min(512);
            self.process(&mut l[done..done + n], &mut r[done..done + n]);
            done += n;
        }
        for f in 0..frames {
            let base = f * channels;
            match channels {
                0 => {}
                1 => out[base] = (l[f] + r[f]) * 0.5,
                _ => {
                    out[base] = l[f];
                    out[base + 1] = r[f];
                    for c in 2..channels {
                        out[base + c] = 0.0;
                    }
                }
            }
        }
        self.buf_l = l;
        self.buf_r = r;
    }

    pub fn default_envelope(kind: InstrumentKind) -> [f32; 5] {
        recipe(kind).env
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_pendulums_hit_together_at_sync_points() {
        let mut p = Params::default();
        p.probability = 1.0;
        let sr = 48_000.0;
        let mut e = Engine::new(sr, p.clone());
        let cycle = p.cycle_seconds();
        // advance to just before the first re-sync, block by block
        let block = 256usize;
        let mut l = vec![0.0; block];
        let mut r = vec![0.0; block];
        let mut sync_hits = 0usize;
        let total_blocks = ((cycle * 1.02) * sr as f64 / block as f64) as usize;
        let mut block_of_sync = None;
        for b in 0..total_blocks {
            e.collect_events(block);
            let n = e.events.len();
            if n >= p.pendulums && b > 0 {
                sync_hits = n;
                block_of_sync = Some(b);
            }
            e.u += e.cycle_rate() * block as f64 / sr as f64;
            let _ = (&mut l, &mut r);
        }
        let b = block_of_sync.expect("no re-sync found");
        let t = b as f64 * block as f64 / sr as f64;
        assert!((t - cycle).abs() < 0.02, "re-sync at {t}s, expected {cycle}s");
        assert!(sync_hits >= p.pendulums);
    }

    #[test]
    fn every_instrument_makes_a_clean_note() {
        for kind in InstrumentKind::ALL {
            if kind == InstrumentKind::Sample {
                continue;
            }
            for midi in [36, 60, 84] {
                let p = crate::audio_out::single_note_params(kind, midi);
                let mut e = Engine::new(48_000.0, p);
                let mut buf = vec![0.0f32; 1024 * 2];
                let mut peak = 0.0f32;
                let mut tail = 0.0f32;
                for b in 0..470 {
                    e.process_interleaved(&mut buf, 2);
                    for s in &buf {
                        assert!(s.is_finite(), "{kind:?} produced NaN");
                        peak = peak.max(s.abs());
                        if b >= 460 {
                            tail = tail.max(s.abs());
                        }
                    }
                }
                assert!(peak > 0.01, "{kind:?} at {midi} is silent (peak {peak})");
                assert!(peak <= 1.0, "{kind:?} clipped");
                assert!(tail < peak, "{kind:?} at {midi} never decays");
            }
        }
    }

    #[test]
    fn first_block_fires_every_pendulum() {
        let p = Params::default();
        let mut e = Engine::new(48_000.0, p.clone());
        e.collect_events(64);
        assert_eq!(e.events.len(), p.pendulums);
        assert!(e.events.iter().all(|ev| ev.frame == 0));
    }
}

#[cfg(test)]
mod drone_tests {
    use super::*;

    fn test_sample() -> Arc<SampleData> {
        // a 2-second harmonic tone at A3 with a little noise, like a sung note
        let sr = 44_100u32;
        let mut rng = Rng::new(5);
        let data: Vec<f32> = (0..sr as usize * 2)
            .flat_map(|i| {
                let t = i as f32 / sr as f32;
                let v = (0..5).map(|h| (std::f32::consts::TAU * 220.0 * (h + 1) as f32 * t).sin() / (h + 1) as f32).sum::<f32>() * 0.3
                    + rng.bipolar() * 0.02;
                [v, v * 0.9]
            })
            .collect();
        Arc::new(SampleData::from_interleaved("test", sr, data))
    }

    pub fn drone_only(timbre: DroneTimbre) -> Params {
        let mut p = Params::default();
        p.pendulums = 1;
        p.tempo = 0.25;
        p.voice_volume = 0.0;
        p.drone_on = true;
        p.drone_fade = 0.1;
        p.drone_timbre = timbre;
        p.reverb_mix = 0.0;
        p.delay_mix = 0.0;
        p.master_volume = 0.6;
        p
    }

    fn render(p: Params, secs: f32, sample: bool) -> (f32, f32) {
        let mut e = Engine::new(48_000.0, p);
        if sample {
            e.set_drone_sample(Some(test_sample()));
        }
        let mut buf = vec![0.0f32; 1024 * 2];
        let (mut peak, mut sum, mut n) = (0.0f32, 0.0f64, 0usize);
        let blocks = (secs * 48_000.0 / 1024.0) as usize;
        for b in 0..blocks {
            e.process_interleaved(&mut buf, 2);
            for s in &buf {
                assert!(s.is_finite(), "NaN");
                if b > blocks / 3 {
                    peak = peak.max(s.abs());
                    sum += (*s as f64).powi(2);
                    n += 1;
                }
            }
        }
        (peak, (sum / n.max(1) as f64).sqrt() as f32)
    }

    #[test]
    fn every_drone_source_sounds_clean() {
        for &t in DroneTimbre::ALL {
            for chord in [DroneChord::Root, DroneChord::Maj7, DroneChord::Quartal] {
                let mut p = drone_only(t);
                p.drone_chord = chord;
                p.drone_unison = 3;
                let (peak, rms) = render(p, 3.0, t == DroneTimbre::Sample);
                assert!(rms > 0.003, "{t:?}/{chord:?} too quiet: rms {rms}");
                assert!(peak <= 1.0, "{t:?} clipped");
            }
        }
    }

    #[test]
    fn sample_drone_loop_mode_and_unpitched() {
        let mut p = drone_only(DroneTimbre::Sample);
        p.drone_sample_mode = SampleDroneMode::Loop;
        p.drone_sample_root = 57;
        let (_, rms) = render(p.clone(), 3.0, true);
        assert!(rms > 0.003, "loop mode silent");
        p.drone_sample_pitched = false;
        p.drone_sample_mode = SampleDroneMode::Granular;
        let (_, rms) = render(p, 3.0, true);
        assert!(rms > 0.003, "unpitched granular silent");
    }

    #[test]
    fn progression_follows_the_cycle() {
        let p = Params::default();
        let a = DroneProgression::Classic.degree(0);
        let b = DroneProgression::Classic.degree(1);
        assert_ne!(a, b);
        assert_eq!(DroneProgression::Classic.degree(4), a);
        let st = DroneChord::ScaleTriad.semitones(p.scale, 3);
        assert_eq!(st.len(), 3);
    }

    #[test]
    #[ignore]
    fn print_drone_levels() {
        for &t in DroneTimbre::ALL {
            let mut p = drone_only(t);
            p.drone_chord = DroneChord::Open;
            let (peak, rms) = render(p, 4.0, t == DroneTimbre::Sample);
            println!("{:24} pk {:.3} rms {:.4}", t.label(), peak, rms);
        }
    }
}

#[cfg(test)]
mod levels {
    use super::*;
    #[test]
    #[ignore]
    fn print_levels() {
        for kind in InstrumentKind::ALL {
            if kind == InstrumentKind::Sample {
                continue;
            }
            let mut out = String::new();
            for midi in [48, 60, 72] {
                let mut p = crate::audio_out::single_note_params(kind, midi);
                p.master_volume = 0.6; // keep the limiter out of the measurement
                let mut e = Engine::new(48_000.0, p);
                let mut buf = vec![0.0f32; 1024 * 2];
                let (mut peak, mut sum, mut n) = (0.0f32, 0.0f64, 0usize);
                for _ in 0..94 {
                    e.process_interleaved(&mut buf, 2);
                    for s in &buf {
                        peak = peak.max(s.abs());
                        sum += (*s as f64) * (*s as f64);
                        n += 1;
                    }
                }
                out += &format!("  {midi}: pk {:.2} rms {:.3}", peak, (sum / n as f64).sqrt());
            }
            println!("{:28}{}", kind.label(), out);
        }
    }
}

#[cfg(test)]
mod sample_edit_tests {
    use super::*;

    /// 0.5 s of a 440 Hz tone followed by 0.5 s of silence.
    fn half_tone() -> Arc<SampleData> {
        let sr = 48_000usize;
        let data: Vec<f32> = (0..sr)
            .flat_map(|i| {
                let v = if i < sr / 2 { (std::f32::consts::TAU * 440.0 * i as f32 / sr as f32).sin() * 0.5 } else { 0.0 };
                [v, v]
            })
            .collect();
        Arc::new(SampleData::from_interleaved("half", sr as u32, data))
    }

    /// Auditions one note and returns RMS per 50 ms window.
    fn audition(edit: SampleEdit, sustain: f32, secs: f32) -> Vec<f32> {
        let mut p = Params::default();
        p.instrument = InstrumentKind::Sample;
        p.drone_on = false;
        p.reverb_mix = 0.0;
        p.delay_mix = 0.0;
        p.attack = 0.001;
        p.decay = 5.0;
        p.sustain = sustain;
        p.note_length = secs;
        p.release = 0.05;
        p.sample_edit = edit;
        let mut e = Engine::new(48_000.0, p.clone());
        e.handle(Command::SetSample(Some(half_tone())));
        e.handle(Command::Play(false));
        e.handle(Command::Audition(p.sample_root));
        let mut buf = vec![0.0f32; 2400 * 2];
        let mut out = vec![];
        for _ in 0..(secs / 0.05) as usize {
            e.process_interleaved(&mut buf, 2);
            assert!(buf.iter().all(|s| s.is_finite()));
            out.push((buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt());
        }
        out
    }

    #[test]
    fn trimming_to_the_silent_half_is_silent() {
        let silent = audition(SampleEdit { start: 0.55, end: 1.0, ..Default::default() }, 0.0, 0.4);
        assert!(silent.iter().all(|v| *v < 1e-4), "{silent:?}");
        let loud = audition(SampleEdit { start: 0.0, end: 0.45, ..Default::default() }, 0.0, 0.4);
        assert!(loud[1] > 0.02, "{loud:?}");
    }

    #[test]
    fn reverse_and_loop_keep_sounding() {
        // region is the tone only (0.25 s); looping keeps it going for the whole held note
        let edit = SampleEdit { start: 0.25, end: 0.5, looped: true, reverse: true, fade_out: 40.0, ..Default::default() };
        let held = audition(edit, 1.0, 1.2);
        assert!(held[18] > 0.02, "loop stopped early: {held:?}");
        let once = audition(SampleEdit { looped: false, ..edit }, 1.0, 1.2);
        assert!(once[18] < 1e-3, "one-shot should have ended: {once:?}");
    }

    #[test]
    fn filter_and_gain_change_level() {
        let base = audition(SampleEdit::default(), 0.0, 0.3)[2];
        let quiet = audition(SampleEdit { gain_db: -12.0, ..Default::default() }, 0.0, 0.3)[2];
        assert!((quiet / base - 0.25).abs() < 0.05, "gain: {base} vs {quiet}");
        let hp = audition(SampleEdit { filter: SampleFilter::HighPass, cutoff: 5000.0, ..Default::default() }, 0.0, 0.3)[2];
        assert!(hp < base * 0.2, "high-pass should remove a 440 Hz tone: {base} vs {hp}");
    }
}
