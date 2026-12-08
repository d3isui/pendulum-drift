//! Application state and logic: audio, jobs (dialogs, loading, export), presets, the drawing
//! clock and keyboard handling. The interface itself lives in `shell.rs` and `tabs.rs`.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicU32;
use std::sync::Arc;

use crossbeam_channel::{unbounded, Receiver, Sender};
use egui::{Key, ViewportCommand};

use crate::audio_out::{render_wav, start_audio, AudioOut, Shared};
use crate::engine::{Command, Engine};
use crate::params::*;
use crate::sample::{detect_pitch, load_sample, load_sample_max, SampleData, DRONE_MAX_SECONDS};
use crate::scenes;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Scenes,
    Motion,
    Sound,
    Drone,
    Visuals,
    Settings,
}

impl Tab {
    pub const MAIN: [Tab; 5] = [Tab::Scenes, Tab::Motion, Tab::Sound, Tab::Drone, Tab::Visuals];
    pub fn label(self) -> &'static str {
        match self {
            Tab::Scenes => "Scenes",
            Tab::Motion => "Motion",
            Tab::Sound => "Sound",
            Tab::Drone => "Drone",
            Tab::Visuals => "Visuals",
            Tab::Settings => "Settings",
        }
    }
    pub fn subtitle(self) -> &'static str {
        match self {
            Tab::Scenes => "Start from a finished scene, your presets, or chance",
            Tab::Motion => "How the pendulums swing, and which notes they play",
            Tab::Sound => "The instrument each collision plays, and the space around it",
            Tab::Drone => "A sustained harmonic bed under the pendulums",
            Tab::Visuals => "Everything you see, from preset to camera",
            Tab::Settings => "Display, accessibility, audio and shortcuts",
        }
    }
    pub fn icon(self) -> crate::icons::Icon {
        use crate::icons::Icon;
        match self {
            Tab::Scenes => Icon::Scenes,
            Tab::Motion => Icon::Pendulum,
            Tab::Sound => Icon::Wave,
            Tab::Drone => Icon::Drone,
            Tab::Visuals => Icon::Visuals,
            Tab::Settings => Icon::Gear,
        }
    }
    pub fn index(self) -> usize {
        match self {
            Tab::Scenes => 0,
            Tab::Motion => 1,
            Tab::Sound => 2,
            Tab::Drone => 3,
            Tab::Visuals => 4,
            Tab::Settings => 5,
        }
    }
}

pub(crate) enum Job {
    SampleLoaded(PathBuf, Result<Arc<SampleData>, String>),
    DroneSampleLoaded(PathBuf, Result<Arc<SampleData>, String>),
    PresetSavePath(PathBuf),
    PresetLoadPath(PathBuf),
    ExportPath(PathBuf),
    ExportDone(Result<PathBuf, String>),
    Cancelled,
}

pub struct PendulumApp {
    pub(crate) params: Params,
    pub(crate) sent: Params,
    pub(crate) tx: Sender<Command>,
    pub(crate) shared: Arc<Shared>,
    pub(crate) audio: Option<AudioOut>,
    pub(crate) audio_error: Option<String>,
    pub(crate) sample: Option<Arc<SampleData>>,
    pub(crate) detected: Option<(i32, f32)>,
    pub(crate) sample_status: String,
    /// Waveform overviews, keyed by the sample they were computed from.
    pub(crate) sample_peaks: Option<(usize, Vec<(f32, f32)>)>,
    pub(crate) drone_peaks: Option<(usize, Vec<(f32, f32)>)>,
    /// When the last audition note started (for the playhead).
    pub(crate) audition_at: Option<f64>,
    pub(crate) sample_path_input: String,
    pub(crate) jobs_tx: Sender<Job>,
    pub(crate) jobs_rx: Receiver<Job>,
    pub(crate) busy_dialog: bool,
    pub(crate) export_progress: Option<Arc<AtomicU32>>,
    pub(crate) export_seconds: f32,
    pub(crate) u_vis: f64,
    pub(crate) last_frame: f64,
    pub(crate) playing: bool,
    pub(crate) show_panel: bool,
    pub(crate) fullscreen: bool,
    pub(crate) toast: Option<(String, f64)>,
    pub(crate) preset_name: String,
    pub(crate) user_presets: Vec<(String, PathBuf)>,
    pub(crate) note_pos: Vec<f32>,
    pub(crate) note_key: (usize, NoteOrder, u32),
    pub(crate) lock_envelope: bool,
    pub(crate) dirty_since: Option<f64>,
    pub(crate) spin: f32,
    pub(crate) last_cycle: Option<i64>,
    pub(crate) drone_sample: Option<Arc<SampleData>>,
    pub(crate) drone_sample_status: String,
    pub(crate) drone_detected: Option<(i32, f32)>,
    pub(crate) drone_path_input: String,
    pub(crate) drop_to_drone: bool,
    pub(crate) about_open: bool,
    pub(crate) started_at: f64,
    pub(crate) tab: Tab,
    pub(crate) scenes: Vec<(&'static str, Params)>,
    pub(crate) current_scene: Option<usize>,
    pub(crate) instr_cat: &'static str,
    pub(crate) last_pointer_move: f64,
    pub(crate) last_pointer: Option<egui::Pos2>,
    pub(crate) applied_scale: f32,
    pub(crate) fps: f32,
    pub(crate) gallery: Option<Gallery>,
    pub(crate) streamer: StreamerState,
}

/// Streamer mode's running state (the settings live in `Params`).
#[derive(Default)]
pub(crate) struct StreamerState {
    /// Seconds of playback since the last look change.
    pub elapsed: f64,
    /// The timer has run out and we're waiting for the next unison.
    pub pending: bool,
    /// The look we're fading away from, and when the fade began.
    pub fade: Option<(Params, f64)>,
    /// Play order for the shuffled source, and where we are in it.
    pub order: Vec<usize>,
    pub pos: usize,
    /// Index of the look shown last, within its source list.
    pub last: Option<usize>,
    /// Name of the current look, for the status line.
    pub name: String,
}

/// Developer tool: steps through visuals or scenes at fixed points in the cycle and saves a
/// screenshot of each (PENDULUM_DRIFT_GALLERY=dir). Used to review and document the visuals.
pub(crate) struct Gallery {
    pub dir: PathBuf,
    pub items: Vec<(String, Params, f64)>,
    pub idx: usize,
    pub frame: u32,
    pub pending: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

pub(crate) fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("pendulum-drift")
}

pub(crate) fn presets_dir() -> PathBuf {
    config_dir().join("presets")
}

fn read_params(path: &Path) -> Result<Params, String> {
    let s = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut p: Params = serde_json::from_str(&s).map_err(|e| e.to_string())?;
    p.sanitize();
    Ok(p)
}

fn write_params(path: &Path, p: &Params) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let s = serde_json::to_string_pretty(p).map_err(|e| e.to_string())?;
    std::fs::write(path, s).map_err(|e| e.to_string())
}

pub(crate) fn list_presets() -> Vec<(String, PathBuf)> {
    let mut v: Vec<(String, PathBuf)> = std::fs::read_dir(presets_dir())
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().map(|x| x == "json").unwrap_or(false))
                .map(|p| {
                    (
                        p.file_stem().unwrap_or_default().to_string_lossy().to_string(),
                        p,
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    v
}

pub(crate) fn fmt_time(secs: f64) -> String {
    let s = secs.max(0.0).round() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

impl PendulumApp {
    pub fn new(cc: &eframe::CreationContext<'_>, initial: Option<Params>) -> Self {
        crate::theme::install(&cc.egui_ctx);
        let params = initial
            .or_else(|| read_params(&config_dir().join("session_v2.json")).ok())
            .unwrap_or_default();
        let (tx, rx) = unbounded();
        let shared = Shared::new();
        // Developer switches for screenshots and demos (undocumented on purpose).
        let silent = std::env::var_os("PENDULUM_DRIFT_SILENT").is_some();
        let (audio, audio_error) = if silent {
            (None, None)
        } else {
            match start_audio(params.clone(), rx, shared.clone()) {
                Ok(a) => (Some(a), None),
                Err(e) => (None, Some(e)),
            }
        };
        let (jobs_tx, jobs_rx) = unbounded();
        let mut app = PendulumApp {
            sent: params.clone(),
            params,
            tx,
            shared,
            audio,
            audio_error,
            sample: None,
            detected: None,
            sample_status: "No sample loaded".into(),
            sample_peaks: None,
            drone_peaks: None,
            audition_at: None,
            sample_path_input: String::new(),
            jobs_tx,
            jobs_rx,
            busy_dialog: false,
            export_progress: None,
            export_seconds: 0.0,
            u_vis: std::env::var("PENDULUM_DRIFT_START_U")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0),
            last_frame: 0.0,
            playing: true,
            show_panel: true,
            fullscreen: false,
            toast: None,
            preset_name: "My preset".into(),
            user_presets: list_presets(),
            note_pos: Vec::new(),
            note_key: (0, NoteOrder::SlowIsLow, 0),
            lock_envelope: false,
            dirty_since: None,
            spin: 0.0,
            last_cycle: None,
            drone_sample: None,
            drone_sample_status: "No drone sample loaded".into(),
            drone_detected: None,
            drone_path_input: String::new(),
            drop_to_drone: false,
            about_open: false,
            started_at: 0.0,
            tab: Tab::Scenes,
            scenes: scenes::scenes(),
            current_scene: None,
            instr_cat: "",
            last_pointer_move: 0.0,
            last_pointer: None,
            applied_scale: 0.0,
            fps: 60.0,
            gallery: None,
            streamer: StreamerState::default(),
        };
        if let Some(i) = std::env::var("PENDULUM_DRIFT_VISUAL").ok().and_then(|v| v.parse::<usize>().ok()) {
            app.params.visual = VisualPreset::ALL[i % VisualPreset::ALL.len()];
        }
        if std::env::var_os("PENDULUM_DRIFT_CLEAN").is_some() {
            app.show_panel = false;
            app.params.show_intro = false;
            app.params.show_watermark = false;
        }
        if let Some(dir) = std::env::var_os("PENDULUM_DRIFT_GALLERY") {
            let us: Vec<f64> = std::env::var("PENDULUM_DRIFT_GALLERY_U")
                .unwrap_or_else(|_| "0.31".into())
                .split(',')
                .filter_map(|v| v.trim().parse().ok())
                .collect();
            let only: Option<Vec<usize>> = std::env::var("PENDULUM_DRIFT_GALLERY_ONLY")
                .ok()
                .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect());
            let mut items = Vec::new();
            if std::env::var_os("PENDULUM_DRIFT_GALLERY_SCENES").is_some() {
                for (k, (name, p)) in app.scenes.iter().enumerate() {
                    if only.as_ref().is_some_and(|o| !o.contains(&k)) {
                        continue;
                    }
                    for (j, u) in us.iter().enumerate() {
                        items.push((format!("{k:02}_{j}_{}", name.replace(' ', "_")), p.clone(), *u));
                    }
                }
            } else {
                for (k, v) in VisualPreset::ALL.iter().enumerate() {
                    if only.as_ref().is_some_and(|o| !o.contains(&k)) {
                        continue;
                    }
                    for (j, u) in us.iter().enumerate() {
                        let mut p = app.params.clone();
                        p.visual = *v;
                        items.push((format!("{k:02}_{j}"), p, *u));
                    }
                }
            }
            for it in items.iter_mut() {
                it.1.show_intro = false;
                it.1.show_watermark = false;
            }
            let dir = PathBuf::from(dir);
            let _ = std::fs::create_dir_all(&dir);
            app.show_panel = false;
            app.last_pointer_move = -100.0;
            app.gallery = Some(Gallery { dir, items, idx: 0, frame: 0, pending: Default::default() });
        }
        app.instr_cat = app.params.instrument.category();
        app.started_at = app.shared.now();
        app.export_seconds = app.params.cycle_seconds().min(600.0) as f32;
        if let Some(path) = app.params.sample_path.clone() {
            app.load_sample_async(PathBuf::from(path));
        }
        if let Some(path) = app.params.drone_sample_path.clone() {
            app.load_drone_sample_async(PathBuf::from(path));
        }
        app
    }

    pub(crate) fn notify(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), self.shared.now()));
    }

    pub(crate) fn send(&self, c: Command) {
        let _ = self.tx.send(c);
    }

    pub(crate) fn restart(&mut self) {
        self.send(Command::Restart);
        if self.audio.is_none() {
            self.u_vis = 0.0;
        }
    }

    pub(crate) fn set_playing(&mut self, on: bool) {
        self.playing = on;
        self.send(Command::Play(on));
    }

    pub(crate) fn apply_scene(&mut self, mut p: Params) {
        self.instr_cat = p.instrument.category();
        // keep things that belong to the user's setup rather than to the scene
        p.master_volume = self.params.master_volume;
        p.av_offset_ms = self.params.av_offset_ms;
        p.show_hud = self.params.show_hud;
        p.calm = self.params.calm;
        p.ui_scale = self.params.ui_scale;
        p.show_intro = self.params.show_intro;
        p.show_watermark = self.params.show_watermark;
        p.copy_streamer_settings(&self.params);
        if p.instrument != InstrumentKind::Sample {
            p.sample_path = self.params.sample_path.clone();
            p.sample_root = self.params.sample_root;
        }
        p.sanitize();
        self.params = p;
        self.restart();
    }

    pub(crate) fn load_sample_async(&mut self, path: PathBuf) {
        self.sample_status = format!("Loading {}…", path.display());
        let tx = self.jobs_tx.clone();
        std::thread::spawn(move || {
            let r = load_sample(&path).map(Arc::new);
            let _ = tx.send(Job::SampleLoaded(path, r));
        });
    }

    pub(crate) fn load_drone_sample_async(&mut self, path: PathBuf) {
        self.drone_sample_status = format!("Loading {}…", path.display());
        let tx = self.jobs_tx.clone();
        std::thread::spawn(move || {
            let r = load_sample_max(&path, DRONE_MAX_SECONDS).map(Arc::new);
            let _ = tx.send(Job::DroneSampleLoaded(path, r));
        });
    }

    pub(crate) fn open_dialog(&mut self, kind: &'static str) {
        if self.busy_dialog {
            return;
        }
        self.busy_dialog = true;
        let tx = self.jobs_tx.clone();
        let pdir = presets_dir();
        let _ = std::fs::create_dir_all(&pdir);
        let name = self.preset_name.clone();
        std::thread::spawn(move || {
            let job = match kind {
                "sample" => rfd::FileDialog::new()
                    .set_title("Choose a sample")
                    .add_filter("Audio", &["wav", "flac", "mp3", "ogg", "oga", "aif", "aiff"])
                    .add_filter("All files", &["*"])
                    .pick_file()
                    .map(|p| {
                        let r = load_sample(&p).map(Arc::new);
                        Job::SampleLoaded(p, r)
                    }),
                "drone_sample" => rfd::FileDialog::new()
                    .set_title("Choose a sound for the drone")
                    .add_filter("Audio", &["wav", "flac", "mp3", "ogg", "oga", "aif", "aiff"])
                    .add_filter("All files", &["*"])
                    .pick_file()
                    .map(|p| {
                        let r = load_sample_max(&p, DRONE_MAX_SECONDS).map(Arc::new);
                        Job::DroneSampleLoaded(p, r)
                    }),
                "save_preset" => rfd::FileDialog::new()
                    .set_title("Save preset")
                    .set_directory(&pdir)
                    .set_file_name(format!("{name}.json"))
                    .add_filter("Preset", &["json"])
                    .save_file()
                    .map(Job::PresetSavePath),
                "load_preset" => rfd::FileDialog::new()
                    .set_title("Load preset")
                    .set_directory(&pdir)
                    .add_filter("Preset", &["json"])
                    .pick_file()
                    .map(Job::PresetLoadPath),
                _ => rfd::FileDialog::new()
                    .set_title("Export audio")
                    .set_file_name("pendulum-drift.wav")
                    .add_filter("WAV audio", &["wav"])
                    .save_file()
                    .map(Job::ExportPath),
            };
            let _ = tx.send(job.unwrap_or(Job::Cancelled));
        });
    }

    pub(crate) fn poll_jobs(&mut self) {
        while let Ok(job) = self.jobs_rx.try_recv() {
            match job {
                Job::Cancelled => self.busy_dialog = false,
                Job::SampleLoaded(path, r) => {
                    self.busy_dialog = false;
                    match r {
                        Ok(s) => {
                            self.detected = detect_pitch(&s);
                            self.sample_status = format!(
                                "{} · {:.1} s · {} Hz",
                                s.name,
                                s.duration(),
                                s.sample_rate
                            );
                            let same = self.params.sample_path.as_deref() == Some(path.to_string_lossy().as_ref());
                            if !same {
                                if let Some((m, _)) = self.detected {
                                    self.params.sample_root = m;
                                }
                                // a new file starts untrimmed
                                self.params.sample_edit = SampleEdit::default();
                            }
                            self.params.sample_path = Some(path.to_string_lossy().to_string());
                            self.sample_path_input = path.to_string_lossy().to_string();
                            if self.params.instrument != InstrumentKind::Sample {
                                self.params.instrument = InstrumentKind::Sample;
                                if !self.lock_envelope {
                                    self.apply_envelope_defaults();
                                }
                            }
                            self.send(Command::SetSample(Some(s.clone())));
                            self.notify(format!("Loaded sample {}", s.name));
                            self.sample = Some(s);
                        }
                        Err(e) => {
                            self.sample_status = format!("Couldn't load: {e}");
                            self.notify(format!("Sample error: {e}"));
                        }
                    }
                }
                Job::DroneSampleLoaded(path, r) => {
                    self.busy_dialog = false;
                    match r {
                        Ok(s) => {
                            self.drone_detected = detect_pitch(&s);
                            self.drone_sample_status = format!("{} · {:.1} s · {} Hz", s.name, s.duration(), s.sample_rate);
                            let same = self.params.drone_sample_path.as_deref() == Some(path.to_string_lossy().as_ref());
                            if !same {
                                self.params.drone_trim_start = 0.0;
                                self.params.drone_trim_end = 1.0;
                                if let Some((m, _)) = self.drone_detected {
                                    self.params.drone_sample_root = m;
                                    self.params.drone_sample_pitched = true;
                                } else {
                                    // unpitched material (rain, ocean…): keep it at its own pitch
                                    self.params.drone_sample_pitched = false;
                                }
                                if self.params.drone_timbre != DroneTimbre::Sample && self.params.drone_sample_layer <= 0.0 {
                                    self.params.drone_timbre = DroneTimbre::Sample;
                                }
                            }
                            self.params.drone_sample_path = Some(path.to_string_lossy().to_string());
                            self.drone_path_input = path.to_string_lossy().to_string();
                            self.send(Command::SetDroneSample(Some(s.clone())));
                            self.notify(format!("Drone sample: {}", s.name));
                            self.drone_sample = Some(s);
                        }
                        Err(e) => {
                            self.drone_sample_status = format!("Couldn't load: {e}");
                            self.notify(format!("Drone sample error: {e}"));
                        }
                    }
                }
                Job::PresetSavePath(path) => {
                    self.busy_dialog = false;
                    match write_params(&path, &self.params) {
                        Ok(()) => self.notify(format!("Saved {}", path.display())),
                        Err(e) => self.notify(format!("Couldn't save: {e}")),
                    }
                    self.user_presets = list_presets();
                }
                Job::PresetLoadPath(path) => {
                    self.busy_dialog = false;
                    self.load_preset_file(&path);
                }
                Job::ExportPath(path) => {
                    self.busy_dialog = false;
                    let progress = Arc::new(AtomicU32::new(0));
                    self.export_progress = Some(progress.clone());
                    let p = self.params.clone();
                    let sample = self.sample.clone();
                    let drone_sample = self.drone_sample.clone();
                    let secs = self.export_seconds;
                    let tx = self.jobs_tx.clone();
                    std::thread::spawn(move || {
                        let r = render_wav(&path, p, sample, drone_sample, secs, Some(progress)).map(|_| path);
                        let _ = tx.send(Job::ExportDone(r));
                    });
                }
                Job::ExportDone(r) => {
                    self.export_progress = None;
                    match r {
                        Ok(p) => self.notify(format!("Exported {}", p.display())),
                        Err(e) => self.notify(format!("Export failed: {e}")),
                    }
                }
            }
        }
    }

    pub(crate) fn load_preset_file(&mut self, path: &Path) {
        match read_params(path) {
            Ok(p) => {
                let sample_path = p.sample_path.clone();
                self.apply_scene(p);
                if let Some(sp) = sample_path {
                    self.params.sample_path = Some(sp.clone());
                    self.load_sample_async(PathBuf::from(sp));
                }
                if let Some(dp) = self.params.drone_sample_path.clone() {
                    self.load_drone_sample_async(PathBuf::from(dp));
                }
                self.notify(format!("Loaded preset {}", path.display()));
            }
            Err(e) => self.notify(format!("Couldn't read preset: {e}")),
        }
    }

    pub(crate) fn shuffle_look(&mut self) {
        let seed = (self.shared.now() * 1e6) as u64 ^ 0x51F7_C0DE;
        let mut p = scenes::shuffle_look(&self.params, seed);
        p.sanitize();
        self.params = p;
    }

    /// Counts down while playing and swaps the look when the time is up.
    pub(crate) fn streamer_tick(&mut self, dt: f64) {
        let fade_len = self.params.streamer_fade as f64;
        if let Some((_, start)) = &self.streamer.fade {
            if self.shared.now() - start > fade_len {
                self.streamer.fade = None;
            }
        }
        if !self.params.streamer {
            self.streamer.elapsed = 0.0;
            self.streamer.pending = false;
            return;
        }
        if self.playing {
            self.streamer.elapsed += dt;
        }
        if !self.streamer.pending && self.streamer.elapsed >= self.params.streamer_minutes as f64 * 60.0 {
            if self.params.streamer_on_unison {
                self.streamer.pending = true;
            } else {
                self.next_look();
            }
        }
    }

    /// Seconds until streamer mode changes the look (None while it waits for unison).
    pub(crate) fn streamer_remaining(&self) -> Option<f64> {
        if self.streamer.pending {
            None
        } else {
            Some((self.params.streamer_minutes as f64 * 60.0 - self.streamer.elapsed).max(0.0))
        }
    }

    /// Crossfades to the next look from the streamer source. Only visual settings change.
    pub(crate) fn next_look(&mut self) {
        let seed = (self.shared.now() * 1e6) as u64 ^ 0x5EED_1001;
        let mut src = self.params.streamer_source;
        let presets: Vec<Params> = if src == StreamerSource::Presets {
            self.user_presets.iter().filter_map(|(_, path)| read_params(path).ok()).collect()
        } else {
            Vec::new()
        };
        if src == StreamerSource::Presets && presets.is_empty() {
            src = StreamerSource::Scenes;
        }
        let old = self.params.clone();
        let mut look = self.params.clone();
        let names: Vec<String>;
        let pick_in_order = |last: Option<usize>, current: Option<usize>, n: usize| -> usize {
            match last.or(current) {
                Some(i) => (i + 1) % n,
                None => 0,
            }
        };
        match src {
            StreamerSource::Scenes | StreamerSource::Presets => {
                let (list, list_names): (Vec<&Params>, Vec<String>) = if src == StreamerSource::Scenes {
                    (self.scenes.iter().map(|s| &s.1).collect(), self.scenes.iter().map(|s| s.0.to_string()).collect())
                } else {
                    (presets.iter().collect(), self.user_presets.iter().map(|s| s.0.clone()).collect())
                };
                names = list_names;
                let current = if src == StreamerSource::Scenes { self.current_scene } else { None };
                let mut i = pick_in_order(self.streamer.last.filter(|i| *i < list.len()), current, list.len());
                // skip a look that would show the same visual again
                for _ in 0..list.len() {
                    if list[i].visual != self.params.visual || list.len() == 1 {
                        break;
                    }
                    i = (i + 1) % list.len();
                }
                look.copy_look(list[i]);
                self.streamer.last = Some(i);
                self.streamer.name = names.get(i).cloned().unwrap_or_default();
            }
            StreamerSource::ScenesShuffled => {
                let n = self.scenes.len();
                if self.streamer.order.len() != n || self.streamer.pos >= n {
                    // a fresh shuffle each round, never starting on what's showing now
                    let mut order: Vec<usize> = (0..n).collect();
                    let mut r = seed | 1;
                    for k in (1..n).rev() {
                        r ^= r << 13;
                        r ^= r >> 7;
                        r ^= r << 17;
                        order.swap(k, (r % (k as u64 + 1)) as usize);
                    }
                    if order.first().is_some_and(|i| self.scenes[*i].1.visual == self.params.visual) && n > 1 {
                        order.swap(0, n - 1);
                    }
                    self.streamer.order = order;
                    self.streamer.pos = 0;
                }
                let i = self.streamer.order[self.streamer.pos];
                self.streamer.pos += 1;
                look.copy_look(&self.scenes[i].1);
                self.streamer.last = Some(i);
                self.streamer.name = self.scenes[i].0.to_string();
            }
            StreamerSource::Visuals => {
                let all = VisualPreset::ALL;
                let i = all.iter().position(|v| *v == self.params.visual).unwrap_or(0);
                look.visual = all[(i + 1) % all.len()];
                self.streamer.name = look.visual.label().to_string();
            }
            StreamerSource::Random => {
                let p = scenes::shuffle_look(&self.params, seed);
                look.copy_look(&p);
                self.streamer.name = format!("{} · {}", look.visual.label(), look.palette.label());
            }
        }
        look.sanitize();
        // the fade starts from whatever is on screen right now, even mid-fade
        let from = match &self.streamer.fade {
            Some((prev, start)) if self.shared.now() - start < self.params.streamer_fade as f64 * 0.5 => prev.clone(),
            _ => old,
        };
        self.params = look;
        self.streamer.fade = Some((from, self.shared.now()));
        self.streamer.elapsed = 0.0;
        self.streamer.pending = false;
    }

    pub(crate) fn on_unison(&mut self) {
        if self.params.streamer && self.streamer.pending {
            self.next_look();
        }
        let seed = (self.shared.now() * 1e6) as u64;
        match self.params.auto_change {
            AutoChange::Off => {}
            AutoChange::NextVisual => {
                let all = VisualPreset::ALL;
                let i = all.iter().position(|v| *v == self.params.visual).unwrap_or(0);
                self.params.visual = all[(i + 1) % all.len()];
            }
            AutoChange::RandomVisual => {
                let all = VisualPreset::ALL;
                let mut j = (seed % all.len() as u64) as usize;
                if all[j] == self.params.visual {
                    j = (j + 1) % all.len();
                }
                self.params.visual = all[j];
            }
            AutoChange::ShuffleLook => {
                let keep = self.params.auto_change;
                self.shuffle_look();
                self.params.auto_change = keep;
            }
            AutoChange::NextPalette => {
                let all = Palette::ALL;
                let i = all.iter().position(|v| *v == self.params.palette).unwrap_or(0);
                self.params.palette = all[(i + 1) % all.len()];
            }
        }
    }

    pub(crate) fn apply_envelope_defaults(&mut self) {
        let e = Engine::default_envelope(self.params.instrument);
        self.params.attack = e[0];
        self.params.decay = e[1];
        self.params.sustain = e[2];
        self.params.release = e[3];
        self.params.note_length = e[4];
    }

    pub(crate) fn sync_params(&mut self) {
        if self.params != self.sent {
            self.params.sanitize();
            self.send(Command::SetParams(Box::new(self.params.clone())));
            self.sent = self.params.clone();
            self.dirty_since = Some(self.shared.now());
        }
        if let Some(t) = self.dirty_since {
            if self.shared.now() - t > 2.0 {
                let _ = write_params(&config_dir().join("session_v2.json"), &self.params);
                self.dirty_since = None;
            }
        }
    }

    pub(crate) fn handle_keys(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() || ctx.memory(|m| m.focused().is_some()) {
            return;
        }
        let tab_key = ctx.input(|i| {
            [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6]
                .iter()
                .position(|k| i.key_pressed(*k))
        });
        if let Some(t) = tab_key {
            self.tab = if t < 5 { Tab::MAIN[t] } else { Tab::Settings };
            self.show_panel = true;
        }
        let (space, h, f, f11, r, esc, right, left, pk, lk, bk) = ctx.input(|i| {
            (
                i.key_pressed(Key::Space),
                i.key_pressed(Key::H),
                i.key_pressed(Key::F),
                i.key_pressed(Key::F11),
                i.key_pressed(Key::R),
                i.key_pressed(Key::Escape),
                i.key_pressed(Key::ArrowRight),
                i.key_pressed(Key::ArrowLeft),
                i.key_pressed(Key::P),
                i.key_pressed(Key::L),
                i.key_pressed(Key::B),
            )
        });
        if ctx.input(|i| i.key_pressed(Key::N)) {
            self.next_look();
        }
        if space {
            let on = !self.playing;
            self.set_playing(on);
        }
        if h || (esc && !self.show_panel) {
            self.show_panel = !self.show_panel;
        }
        if f || f11 || (esc && self.fullscreen) {
            self.fullscreen = if esc { false } else { !self.fullscreen };
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.fullscreen));
        }
        if r {
            self.restart();
        }
        let all = VisualPreset::ALL;
        let idx = all.iter().position(|v| *v == self.params.visual).unwrap_or(0);
        if right {
            self.params.visual = all[(idx + 1) % all.len()];
        }
        if left {
            self.params.visual = all[(idx + all.len() - 1) % all.len()];
        }
        if lk {
            self.shuffle_look();
        }
        if bk {
            let all = Background::ALL;
            let i = all.iter().position(|v| *v == self.params.background).unwrap_or(0);
            self.params.background = all[(i + 1) % all.len()];
        }
        if pk {
            let pal = Palette::ALL;
            let i = pal.iter().position(|v| *v == self.params.palette).unwrap_or(0);
            self.params.palette = pal[(i + 1) % pal.len()];
        }
    }

    pub(crate) fn handle_drops(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        for p in dropped {
            if p.extension().map(|e| e == "json").unwrap_or(false) {
                self.load_preset_file(&p);
            } else if self.drop_to_drone {
                self.load_drone_sample_async(p);
            } else {
                self.load_sample_async(p);
            }
        }
    }

    pub(crate) fn update_clock(&mut self) {
        let now = self.shared.now();
        let dt = (now - self.last_frame).clamp(0.0, 0.25);
        self.last_frame = now;
        if !self.params.calm {
            self.spin = (self.spin + self.params.auto_rotate.to_radians() * dt as f32) % std::f32::consts::TAU;
        }
        if dt > 0.0 {
            self.fps += ((1.0 / dt as f32).min(240.0) - self.fps) * 0.05;
        }
        self.streamer_tick(dt);
        let rate_param = self.params.cycle_rate();
        if self.audio.is_none() {
            if self.playing {
                self.u_vis += dt * rate_param;
            }
            return;
        }
        let snap = *self.shared.clock.lock().unwrap();
        let offset = self.params.av_offset_ms as f64 / 1000.0;
        let target = snap.u + (now - snap.heard_at - offset) * snap.rate;
        let pred = self.u_vis + dt * snap.rate;
        let err = target - pred;
        if (err / rate_param.max(1e-9)).abs() > 0.12 {
            self.u_vis = target;
        } else {
            self.u_vis = pred + err * 0.1;
        }
    }
}
