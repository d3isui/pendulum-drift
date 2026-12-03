//! Real-time audio output (cpal) plus the clock snapshot shared with the visuals,
//! and offline WAV rendering.

use std::path::Path;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SizedSample};
use crossbeam_channel::Receiver;

use crate::engine::{Command, Engine};
use crate::params::Params;
use crate::sample::SampleData;

#[derive(Clone, Copy, Debug)]
pub struct ClockSnapshot {
    /// Clock value (sync cycles) of the first frame of the last rendered buffer…
    pub u: f64,
    /// …and the moment (seconds since `Shared::epoch`) that frame reaches the speakers.
    pub heard_at: f64,
    /// Cycles per second while playing (0 when paused).
    pub rate: f64,
}

pub struct Shared {
    pub epoch: Instant,
    pub clock: Mutex<ClockSnapshot>,
    pub sync: AtomicU32,
    pub peak_l: AtomicU32,
    pub peak_r: AtomicU32,
    pub voices: AtomicU32,
    pub latency_ms: AtomicU32,
    pub hits: AtomicU64,
    pub error: Mutex<Option<String>>,
}

impl Shared {
    pub fn new() -> Arc<Self> {
        Arc::new(Shared {
            epoch: Instant::now(),
            clock: Mutex::new(ClockSnapshot {
                u: 0.0,
                heard_at: 0.0,
                rate: 0.0,
            }),
            sync: AtomicU32::new(0),
            peak_l: AtomicU32::new(0),
            peak_r: AtomicU32::new(0),
            voices: AtomicU32::new(0),
            latency_ms: AtomicU32::new(0),
            hits: AtomicU64::new(0),
            error: Mutex::new(None),
        })
    }
    pub fn now(&self) -> f64 {
        self.epoch.elapsed().as_secs_f64()
    }
    pub fn load_f32(a: &AtomicU32) -> f32 {
        f32::from_bits(a.load(Ordering::Relaxed))
    }
}

pub struct AudioOut {
    /// Kept alive for as long as the app runs (dropping it stops audio).
    #[allow(dead_code)]
    pub stream: cpal::Stream,
    pub sample_rate: u32,
    pub device_name: String,
}

pub fn start_audio(
    params: Params,
    rx: Receiver<Command>,
    shared: Arc<Shared>,
) -> Result<AudioOut, String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or("No audio output device found")?;
    let device_name = device
        .description()
        .map(|d| d.name().to_string())
        .unwrap_or_else(|_| "default output".into());
    let supported = device
        .default_output_config()
        .map_err(|e| format!("Audio device has no usable output config: {e}"))?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let sr = config.sample_rate;
    let engine = Engine::new(sr as f32, params);

    use cpal::SampleFormat as F;
    let stream = match format {
        F::F32 => build::<f32>(&device, config, engine, rx, shared),
        F::I16 => build::<i16>(&device, config, engine, rx, shared),
        F::U16 => build::<u16>(&device, config, engine, rx, shared),
        F::I32 => build::<i32>(&device, config, engine, rx, shared),
        F::U8 => build::<u8>(&device, config, engine, rx, shared),
        F::I8 => build::<i8>(&device, config, engine, rx, shared),
        F::F64 => build::<f64>(&device, config, engine, rx, shared),
        other => Err(format!("Unsupported sample format {other}")),
    }?;
    stream
        .play()
        .map_err(|e| format!("Couldn't start audio stream: {e}"))?;
    Ok(AudioOut {
        stream,
        sample_rate: sr,
        device_name,
    })
}

fn build<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    mut engine: Engine,
    rx: Receiver<Command>,
    shared: Arc<Shared>,
) -> Result<cpal::Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = config.channels as usize;
    let sr = config.sample_rate as f64;
    let mut scratch: Vec<f32> = vec![0.0; 8192 * channels.max(1)];
    let err_shared = shared.clone();
    device
        .build_output_stream::<T, _, _>(
            config,
            move |data: &mut [T], info: &cpal::OutputCallbackInfo| {
                while let Ok(cmd) = rx.try_recv() {
                    engine.handle(cmd);
                }
                let frames = data.len() / channels.max(1);
                if scratch.len() < data.len() {
                    scratch.resize(data.len(), 0.0);
                }
                let ts = info.timestamp();
                let mut lat = ts.playback.duration_since(ts.callback).as_secs_f64();
                if !(0.0005..0.75).contains(&lat) {
                    lat = frames as f64 / sr;
                }
                let now = shared.now();
                let u_before = engine.u;

                engine.process_interleaved(&mut scratch[..data.len()], channels);
                for (d, s) in data.iter_mut().zip(scratch.iter()) {
                    *d = T::from_sample(*s);
                }

                if let Ok(mut c) = shared.clock.try_lock() {
                    *c = ClockSnapshot {
                        u: u_before,
                        heard_at: now + lat,
                        rate: if engine.playing { engine.cycle_rate() } else { 0.0 },
                    };
                }
                shared.sync.store(engine.sync.to_bits(), Ordering::Relaxed);
                shared.peak_l.store(engine.peak.0.to_bits(), Ordering::Relaxed);
                shared.peak_r.store(engine.peak.1.to_bits(), Ordering::Relaxed);
                shared
                    .voices
                    .store(engine.active_voices as u32, Ordering::Relaxed);
                shared
                    .latency_ms
                    .store(((lat * 1000.0) as f32).to_bits(), Ordering::Relaxed);
                shared.hits.store(engine.hits_total, Ordering::Relaxed);
            },
            move |err| {
                if let Ok(mut e) = err_shared.error.lock() {
                    *e = Some(format!("Audio stream error: {err}"));
                }
            },
            None,
        )
        .map_err(|e| format!("Couldn't open audio stream: {e}"))
}

/// Offline render to a 24-bit stereo WAV. Starts from the synchronized position (u = 0).
/// `progress` receives 0..1 updates (as f32 bits).
pub fn render_wav(
    path: &Path,
    params: Params,
    sample: Option<Arc<SampleData>>,
    drone_sample: Option<Arc<SampleData>>,
    seconds: f32,
    progress: Option<Arc<AtomicU32>>,
) -> Result<(), String> {
    let sr = 48_000u32;
    let mut engine = Engine::new(sr as f32, params);
    engine.set_sample(sample);
    engine.set_drone_sample(drone_sample);
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: sr,
        bits_per_sample: 24,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::create(path, spec).map_err(|e| e.to_string())?;
    let total = (seconds.max(0.1) * sr as f32) as usize;
    let mut buf = vec![0.0f32; 1024 * 2];
    let mut done = 0;
    while done < total {
        let n = (total - done).min(1024);
        engine.process_interleaved(&mut buf[..n * 2], 2);
        for s in &buf[..n * 2] {
            let v = (s.clamp(-1.0, 1.0) * 8_388_607.0) as i32;
            w.write_sample(v).map_err(|e| e.to_string())?;
        }
        done += n;
        if let Some(p) = &progress {
            p.store((done as f32 / total as f32).to_bits(), Ordering::Relaxed);
        }
    }
    w.finalize().map_err(|e| e.to_string())?;
    Ok(())
}

fn slug(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

/// Settings for rendering one isolated note of `kind` at `midi`.
pub fn single_note_params(kind: crate::params::InstrumentKind, midi: i32) -> Params {
    let mut p = Params::default();
    p.pendulums = 1;
    p.tempo = 0.25; // next collision is minutes away
    p.instrument = kind;
    let e = crate::engine::Engine::default_envelope(kind);
    p.attack = e[0];
    p.decay = e[1];
    p.sustain = e[2];
    p.release = e[3];
    p.note_length = e[4];
    p.root = midi.rem_euclid(12);
    p.octave = midi.div_euclid(12) - 1;
    p.drone_on = false;
    p.reverb_mix = 0.0;
    p.delay_mix = 0.0;
    p.delay_feedback = 0.0;
    p.humanize = 0.0;
    p.velocity_tilt = 0.0;
    p.pan_mode = crate::params::PanMode::Mono;
    p.voice_volume = 0.8;
    p.master_volume = 0.9;
    p
}

/// Renders one dry one-shot WAV per built-in instrument into `dir`.
pub fn export_sample_pack(dir: &Path) -> Result<Vec<std::path::PathBuf>, String> {
    use crate::params::{note_name, InstrumentKind};
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let sr = 48_000u32;
    let mut written = Vec::new();
    let mut idx = 0;
    for cat in InstrumentKind::CATEGORIES {
        for kind in InstrumentKind::ALL.iter().copied().filter(|k| k.category() == cat) {
            if kind == InstrumentKind::Sample {
                continue;
            }
            idx += 1;
            let midi = kind.natural_midi();
            let p = single_note_params(kind, midi);
            let mut engine = Engine::new(sr as f32, p);
            let max_frames = sr as usize * 14;
            let mut buf = vec![0.0f32; max_frames * 2];
            for chunk in buf.chunks_mut(2048) {
                engine.process_interleaved(chunk, 2);
            }
            // trim trailing silence (−80 dB), keep a short tail, fade out, normalise to −1 dBFS
            let peak = buf.iter().fold(0.0f32, |m, x| m.max(x.abs())).max(1e-9);
            let last = buf.iter().rposition(|x| x.abs() > peak * 1e-4).unwrap_or(0) / 2;
            let frames = (last + (sr as usize / 20)).min(max_frames);
            buf.truncate(frames * 2);
            let fade = (sr as usize / 50).min(frames);
            for i in 0..fade {
                let g = i as f32 / fade as f32;
                let f = frames - 1 - i;
                buf[f * 2] *= g;
                buf[f * 2 + 1] *= g;
            }
            let g = 0.891 / peak;
            let name = format!(
                "{:02}_{}_{}.wav",
                idx,
                slug(kind.label()),
                note_name(midi).replace('#', "s")
            );
            let path = dir.join(&name);
            // one-shots are centred, so store them as mono
            let spec = hound::WavSpec {
                channels: 1,
                sample_rate: sr,
                bits_per_sample: 24,
                sample_format: hound::SampleFormat::Int,
            };
            let mut w = hound::WavWriter::create(&path, spec).map_err(|e| e.to_string())?;
            for fr in buf.chunks(2) {
                let m = (fr[0] + fr[1]) * 0.5;
                w.write_sample(((m * g).clamp(-1.0, 1.0) * 8_388_607.0) as i32)
                    .map_err(|e| e.to_string())?;
            }
            w.finalize().map_err(|e| e.to_string())?;
            written.push(path);
        }
    }
    Ok(written)
}
