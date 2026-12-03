//! Loading user samples (WAV, FLAC, MP3, OGG/Vorbis, AIFF) and estimating their pitch.

use std::fs::File;
use std::path::Path;

use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

pub struct SampleData {
    pub name: String,
    pub sample_rate: u32,
    /// Interleaved stereo frames.
    data: Vec<f32>,
}

impl SampleData {
    /// Builds a sample from interleaved stereo frames (used by tests).
    #[allow(dead_code)]
    pub fn from_interleaved(name: &str, sample_rate: u32, data: Vec<f32>) -> Self {
        SampleData { name: name.to_string(), sample_rate, data }
    }

    #[inline]
    pub fn frames(&self) -> usize {
        self.data.len() / 2
    }
    #[inline]
    pub fn frame(&self, i: usize) -> (f32, f32) {
        (self.data[i * 2], self.data[i * 2 + 1])
    }
    pub fn duration(&self) -> f32 {
        self.frames() as f32 / self.sample_rate as f32
    }
    /// Min/max envelope in `n` buckets, for drawing the waveform.
    pub fn peaks(&self, n: usize) -> Vec<(f32, f32)> {
        let frames = self.frames();
        let n = n.max(1);
        (0..n)
            .map(|b| {
                let a = b * frames / n;
                let e = ((b + 1) * frames / n).max(a + 1).min(frames);
                let (mut lo, mut hi) = (0.0f32, 0.0f32);
                for i in a..e {
                    let v = (self.data[i * 2] + self.data[i * 2 + 1]) * 0.5;
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
                (lo, hi)
            })
            .collect()
    }
    pub fn mono(&self) -> Vec<f32> {
        self.data.chunks(2).map(|c| (c[0] + c[1]) * 0.5).collect()
    }
}

const MAX_SECONDS: f32 = 45.0;
/// Drone sources can be long field recordings.
pub const DRONE_MAX_SECONDS: f32 = 300.0;

pub fn load_sample(path: &Path) -> Result<SampleData, String> {
    load_sample_max(path, MAX_SECONDS)
}

pub fn load_sample_max(path: &Path, max_seconds: f32) -> Result<SampleData, String> {
    let file = File::open(path).map_err(|e| format!("Can't open file: {e}"))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| format!("Unsupported or corrupt audio file: {e}"))?;
    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or("No audio track found")?;
    let track_id = track.id;
    let sr = track.codec_params.sample_rate.unwrap_or(44100);
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| format!("No decoder for this format: {e}"))?;

    let max_frames = (max_seconds * sr as f32) as usize;
    let mut data: Vec<f32> = Vec::new();
    let mut buf: Option<SampleBuffer<f32>> = None;
    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(SymError::ResetRequired) => break,
            Err(e) => {
                if data.is_empty() {
                    return Err(format!("Read error: {e}"));
                }
                break;
            }
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(SymError::DecodeError(_)) => continue,
            Err(e) => return Err(format!("Decode error: {e}")),
        };
        let spec = *decoded.spec();
        let ch = spec.channels.count().max(1);
        if buf.as_ref().map(|b| b.capacity() < decoded.capacity() * ch).unwrap_or(true) {
            buf = Some(SampleBuffer::<f32>::new(decoded.capacity() as u64, spec));
        }
        let b = buf.as_mut().unwrap();
        b.copy_interleaved_ref(decoded);
        for frame in b.samples().chunks(ch) {
            let l = frame[0];
            let r = if ch > 1 { frame[1] } else { l };
            data.push(l);
            data.push(r);
        }
        if data.len() / 2 >= max_frames {
            data.truncate(max_frames * 2);
            break;
        }
    }
    if data.len() < 64 {
        return Err("The file contains no audio".into());
    }

    // trim leading silence so the attack lands exactly on the collision
    let peak = data.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    if peak <= 1e-6 {
        return Err("The file is silent".into());
    }
    let thr = peak * 0.02;
    let first = data.iter().position(|x| x.abs() > thr).unwrap_or(0) / 2;
    let first = first.saturating_sub((sr as usize) / 1000); // keep 1 ms pre-roll
    data.drain(..first * 2);
    // trim trailing silence
    let thr_end = peak * 0.0005;
    if let Some(last) = data.iter().rposition(|x| x.abs() > thr_end) {
        data.truncate(((last / 2) + 1) * 2);
    }
    // short fade-out to avoid an end click
    let frames = data.len() / 2;
    let fade = (sr as usize / 200).min(frames);
    for i in 0..fade {
        let g = i as f32 / fade as f32;
        let f = frames - 1 - i;
        data[f * 2] *= g;
        data[f * 2 + 1] *= g;
    }
    // normalise
    let g = 0.9 / peak;
    data.iter_mut().for_each(|x| *x *= g);

    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "sample".into());
    Ok(SampleData {
        name,
        sample_rate: sr,
        data,
    })
}

/// Rough monophonic pitch estimate (YIN difference function). Returns (midi note, cents off).
pub fn detect_pitch(s: &SampleData) -> Option<(i32, f32)> {
    let mono = s.mono();
    let sr = s.sample_rate as f32;
    // analyse a window a little after the attack
    let start = ((0.04 * sr) as usize).min(mono.len().saturating_sub(1));
    let win = 4096usize.min(mono.len().saturating_sub(start));
    if win < 1024 {
        return None;
    }
    let x = &mono[start..start + win];
    let min_lag = (sr / 1800.0) as usize;
    let max_lag = ((sr / 40.0) as usize).min(win / 2);
    let w = win - max_lag;
    let mut d = vec![0.0f32; max_lag + 1];
    for (lag, dv) in d.iter_mut().enumerate().take(max_lag + 1).skip(1) {
        let mut acc = 0.0;
        for i in 0..w {
            let diff = x[i] - x[i + lag];
            acc += diff * diff;
        }
        *dv = acc;
    }
    // cumulative mean normalised difference
    let mut cm = vec![1.0f32; max_lag + 1];
    let mut run = 0.0;
    for lag in 1..=max_lag {
        run += d[lag];
        cm[lag] = if run > 0.0 { d[lag] * lag as f32 / run } else { 1.0 };
    }
    let mut best = None;
    for lag in min_lag.max(2)..max_lag {
        if cm[lag] < 0.15 && cm[lag] <= cm[lag - 1] && cm[lag] <= cm[lag + 1] {
            best = Some(lag);
            break;
        }
    }
    let lag = match best {
        Some(l) => l,
        None => {
            let (l, v) = (min_lag.max(2)..max_lag)
                .map(|l| (l, cm[l]))
                .fold((0, f32::MAX), |a, b| if b.1 < a.1 { b } else { a });
            if v > 0.35 || l == 0 {
                return None;
            }
            l
        }
    };
    // parabolic interpolation
    let (a, b, c) = (cm[lag - 1], cm[lag], cm[lag + 1]);
    let denom = a - 2.0 * b + c;
    let shift = if denom.abs() > 1e-9 { 0.5 * (a - c) / denom } else { 0.0 };
    let period = lag as f32 + shift;
    let f0 = sr / period;
    let midi = 69.0 + 12.0 * (f0 / 440.0).log2();
    let m = midi.round();
    Some((m as i32, (midi - m) * 100.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_g3() {
        let sr = 44_100u32;
        let data: Vec<f32> = (0..sr as usize)
            .flat_map(|i| {
                let t = i as f32 / sr as f32;
                let f = 196.0;
                let v = (2.0 * std::f32::consts::PI * f * t).sin()
                    + 0.4 * (4.0 * std::f32::consts::PI * f * t).sin();
                [v * 0.5, v * 0.5]
            })
            .collect();
        let s = SampleData { name: "t".into(), sample_rate: sr, data };
        let (m, cents) = detect_pitch(&s).expect("pitch");
        assert_eq!(m, 55, "cents {cents}");
    }
}
