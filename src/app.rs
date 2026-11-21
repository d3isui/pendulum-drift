//! The desktop UI: controls, transport, presets, and the synchronized canvas.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use crossbeam_channel::{unbounded, Receiver, Sender};
use egui::{
    pos2, vec2, Align, Align2, CentralPanel, Color32, ComboBox, FontId, Key, Layout, Panel,
    RichText, ScrollArea, Sense, Slider, Stroke, Ui, ViewportCommand,
};

use crate::audio_out::{render_wav, start_audio, AudioOut, Shared};
use crate::brand;
use crate::gfx::Batch;
use crate::engine::{Command, Engine};
use crate::params::*;
use crate::sample::{detect_pitch, load_sample, load_sample_max, SampleData, DRONE_MAX_SECONDS};
use crate::scenes;
use crate::visuals::{self, with_alpha, VisFrame};
use crate::widgets::Knob;

enum Job {
    SampleLoaded(PathBuf, Result<Arc<SampleData>, String>),
    DroneSampleLoaded(PathBuf, Result<Arc<SampleData>, String>),
    PresetSavePath(PathBuf),
    PresetLoadPath(PathBuf),
    ExportPath(PathBuf),
    ExportDone(Result<PathBuf, String>),
    Cancelled,
}

pub struct PendulumApp {
    params: Params,
    sent: Params,
    tx: Sender<Command>,
    shared: Arc<Shared>,
    audio: Option<AudioOut>,
    audio_error: Option<String>,
    sample: Option<Arc<SampleData>>,
    detected: Option<(i32, f32)>,
    sample_status: String,
    sample_path_input: String,
    jobs_tx: Sender<Job>,
    jobs_rx: Receiver<Job>,
    busy_dialog: bool,
    export_progress: Option<Arc<AtomicU32>>,
    export_seconds: f32,
    u_vis: f64,
    last_frame: f64,
    playing: bool,
    show_panel: bool,
    fullscreen: bool,
    toast: Option<(String, f64)>,
    scene_names: Vec<&'static str>,
    preset_name: String,
    user_presets: Vec<(String, PathBuf)>,
    note_pos: Vec<f32>,
    note_key: (usize, NoteOrder, u32),
    lock_envelope: bool,
    dirty_since: Option<f64>,
    spin: f32,
    last_cycle: Option<i64>,
    drone_sample: Option<Arc<SampleData>>,
    drone_sample_status: String,
    drone_detected: Option<(i32, f32)>,
    drone_path_input: String,
    drop_to_drone: bool,
    about_open: bool,
    started_at: f64,
}

fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("pendulum-drift")
}

fn presets_dir() -> PathBuf {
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

fn list_presets() -> Vec<(String, PathBuf)> {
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

fn fmt_time(secs: f64) -> String {
    let s = secs.max(0.0).round() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

impl PendulumApp {
    pub fn new(cc: &eframe::CreationContext<'_>, initial: Option<Params>) -> Self {
        setup_style(&cc.egui_ctx);
        let params = initial
            .or_else(|| read_params(&config_dir().join("session_v2.json")).ok())
            .unwrap_or_default();
        let (tx, rx) = unbounded();
        let shared = Shared::new();
        let (audio, audio_error) = match start_audio(params.clone(), rx, shared.clone()) {
            Ok(a) => (Some(a), None),
            Err(e) => (None, Some(e)),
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
            scene_names: scenes::scenes().iter().map(|s| s.0).collect(),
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
        };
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

    fn notify(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), self.shared.now()));
    }

    fn send(&self, c: Command) {
        let _ = self.tx.send(c);
    }

    fn restart(&mut self) {
        self.send(Command::Restart);
        if self.audio.is_none() {
            self.u_vis = 0.0;
        }
    }

    fn set_playing(&mut self, on: bool) {
        self.playing = on;
        self.send(Command::Play(on));
    }

    fn apply_scene(&mut self, mut p: Params) {
        // keep things that belong to the user's setup rather than to the scene
        p.master_volume = self.params.master_volume;
        p.av_offset_ms = self.params.av_offset_ms;
        p.show_hud = self.params.show_hud;
        if p.instrument != InstrumentKind::Sample {
            p.sample_path = self.params.sample_path.clone();
            p.sample_root = self.params.sample_root;
        }
        p.sanitize();
        self.params = p;
        self.restart();
    }

    fn load_sample_async(&mut self, path: PathBuf) {
        self.sample_status = format!("Loading {}…", path.display());
        let tx = self.jobs_tx.clone();
        std::thread::spawn(move || {
            let r = load_sample(&path).map(Arc::new);
            let _ = tx.send(Job::SampleLoaded(path, r));
        });
    }

    fn load_drone_sample_async(&mut self, path: PathBuf) {
        self.drone_sample_status = format!("Loading {}…", path.display());
        let tx = self.jobs_tx.clone();
        std::thread::spawn(move || {
            let r = load_sample_max(&path, DRONE_MAX_SECONDS).map(Arc::new);
            let _ = tx.send(Job::DroneSampleLoaded(path, r));
        });
    }

    fn open_dialog(&mut self, kind: &'static str) {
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

    fn poll_jobs(&mut self) {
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

    fn load_preset_file(&mut self, path: &Path) {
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

    fn shuffle_look(&mut self) {
        let seed = (self.shared.now() * 1e6) as u64 ^ 0x51F7_C0DE;
        let mut p = scenes::shuffle_look(&self.params, seed);
        p.sanitize();
        self.params = p;
    }

    fn on_unison(&mut self) {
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

    fn apply_envelope_defaults(&mut self) {
        let e = Engine::default_envelope(self.params.instrument);
        self.params.attack = e[0];
        self.params.decay = e[1];
        self.params.sustain = e[2];
        self.params.release = e[3];
        self.params.note_length = e[4];
    }

    fn sync_params(&mut self) {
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

    fn handle_keys(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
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

    fn handle_drops(&mut self, ctx: &egui::Context) {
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

    fn update_clock(&mut self) {
        let now = self.shared.now();
        let dt = (now - self.last_frame).clamp(0.0, 0.25);
        self.last_frame = now;
        self.spin = (self.spin + self.params.auto_rotate.to_radians() * dt as f32) % std::f32::consts::TAU;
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

    // ------------------------------------------------------------------ UI pieces

    fn top_bar(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            // quiet brand chip: small mark + letter-spaced wordmark; click for About
            let (rect, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
            let mut b = Batch::new(1.0 / ui.ctx().pixels_per_point());
            let hover = resp.hovered();
            brand::draw_mark(&mut b, rect.min, 18.0, if hover { 1.0 } else { 0.75 }, 1.0, None);
            b.flush(ui.painter());
            let word = ui.add(
                egui::Label::new(
                    RichText::new(brand::wordmark())
                        .size(10.5)
                        .extra_letter_spacing(2.2)
                        .color(if hover { brand::MIST } else { Color32::from_rgb(0x7F, 0x8F, 0xAD) }),
                )
                .sense(Sense::click()),
            );
            if resp.clicked() || word.clicked() {
                self.about_open = !self.about_open;
            }
            resp.on_hover_text("About Pendulum Drift");
            ui.add_space(6.0);
            ui.separator();
            let play_label = if self.playing { "Pause" } else { "Play" };
            if ui.button(play_label).on_hover_text("Space").clicked() {
                let on = !self.playing;
                self.set_playing(on);
            }
            if ui
                .button("Restart")
                .on_hover_text("All pendulums back to the start (R)")
                .clicked()
            {
                self.restart();
            }
            ui.separator();

            ComboBox::from_id_salt("scene")
                .selected_text("Scenes & presets")
                .width(170.0)
                .show_ui(ui, |ui| {
                    ui.label(RichText::new("Factory scenes").weak());
                    let mut chosen = None;
                    for (i, name) in self.scene_names.iter().enumerate() {
                        if ui.selectable_label(false, *name).clicked() {
                            chosen = Some(i);
                        }
                    }
                    if !self.user_presets.is_empty() {
                        ui.separator();
                        ui.label(RichText::new("Your presets").weak());
                    }
                    let mut user = None;
                    for (name, path) in self.user_presets.iter() {
                        if ui.selectable_label(false, name).clicked() {
                            user = Some(path.clone());
                        }
                    }
                    if let Some(i) = chosen {
                        let p = scenes::scenes()[i].1.clone();
                        self.apply_scene(p);
                    }
                    if let Some(path) = user {
                        self.load_preset_file(&path);
                    }
                });
            ComboBox::from_id_salt("visual_top")
                .selected_text(self.params.visual.label())
                .width(150.0)
                .show_ui(ui, |ui| {
                    for v in VisualPreset::ALL {
                        ui.selectable_value(&mut self.params.visual, v, v.label());
                    }
                });
            ComboBox::from_id_salt("palette_top")
                .selected_text(self.params.palette.label())
                .width(110.0)
                .show_ui(ui, |ui| {
                    for v in Palette::ALL {
                        ui.selectable_value(&mut self.params.palette, v, v.label());
                    }
                });
            if ui
                .button("Surprise me")
                .on_hover_text("Random instrument, scale, visual and motion")
                .clicked()
            {
                let seed = (self.shared.now() * 1e6) as u64 ^ 0xA5A5_5A5A;
                let p = scenes::surprise(&self.params, seed);
                self.apply_scene(p);
            }
            if ui.button("Shuffle look").on_hover_text("Randomize only the visuals (L)").clicked() {
                self.shuffle_look();
            }
            ui.separator();
            if ui.button("Save").on_hover_text("Save everything as a preset file").clicked() {
                self.open_dialog("save_preset");
            }
            if ui.button("Load").on_hover_text("Load a preset file").clicked() {
                self.open_dialog("load_preset");
            }
            if let Some(p) = &self.export_progress {
                let v = f32::from_bits(p.load(Ordering::Relaxed));
                ui.add(egui::ProgressBar::new(v).desired_width(120.0).text(format!("Rendering {:.0}%", v * 100.0)));
            } else if ui
                .button("Export WAV")
                .on_hover_text("Render audio offline from the synchronized start")
                .clicked()
            {
                self.open_dialog("export");
            }
            ui.add(
                egui::DragValue::new(&mut self.export_seconds)
                    .range(1.0..=1800.0)
                    .speed(1.0)
                    .suffix(" s"),
            )
            .on_hover_text("Export length in seconds");
            if ui.small_button("1 cycle").clicked() {
                self.export_seconds = self.params.cycle_seconds().min(1800.0) as f32;
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Fullscreen").on_hover_text("Fullscreen (F)").clicked() {
                    self.fullscreen = !self.fullscreen;
                    ui.ctx()
                        .send_viewport_cmd(ViewportCommand::Fullscreen(self.fullscreen));
                }
                if ui.button("Hide UI").on_hover_text("H toggles the controls").clicked() {
                    self.show_panel = false;
                }
                let pk = Shared::load_f32(&self.shared.peak_l).max(Shared::load_f32(&self.shared.peak_r));
                level_meter(ui, pk);
            });
        });
    }

    fn controls(&mut self, ui: &mut Ui) {
        let p = &mut self.params;
        ui.add_space(4.0);
        if let Some(e) = &self.audio_error {
            ui.colored_label(Color32::from_rgb(255, 120, 100), format!("Audio problem: {e}\nVisuals still run; check your audio device and restart the app."));
        }

        egui::CollapsingHeader::new(RichText::new("Pendulums & motion").strong())
            .default_open(true)
            .show(ui, |ui| {
                ui.add(Slider::new(&mut p.pendulums, 1..=MAX_PENDULUMS).text("Pendulums"));
                ui.add(Slider::new(&mut p.base_swings, 1..=120).text("Swings per cycle"))
                    .on_hover_text("How many full swings the slowest pendulum makes before everything re-aligns. Each next pendulum makes `spread` more.");
                ui.add(Slider::new(&mut p.spread, 1..=6).text("Spread"))
                    .on_hover_text("Extra swings per cycle for each successive pendulum (1 = classic pendulum wave)");
                ComboBox::from_label("Collision / trigger")
                    .selected_text(p.trigger.label())
                    .show_ui(ui, |ui| {
                        for t in TriggerMode::ALL {
                            ui.selectable_value(&mut p.trigger, t, t.label());
                        }
                    });
                ui.horizontal_wrapped(|ui| {
                    Knob::new("Tempo", &mut p.tempo, 0.5, 120.0, 4.0)
                        .log()
                        .decimals(1)
                        .unit("spm")
                        .tip("Swings per minute of the slowest pendulum")
                        .show(ui);
                });
                let cyc = p.cycle_seconds();
                ui.label(
                    RichText::new(format!(
                        "Full re-sync every {} · fastest pendulum {:.0} swings/min",
                        fmt_time(cyc),
                        p.tempo as f64 * p.swings(p.pendulums - 1) / p.base_swings as f64
                    ))
                    .weak(),
                );
            });

        egui::CollapsingHeader::new(RichText::new("Notes & scale").strong())
            .default_open(true)
            .show(ui, |ui| {
                ComboBox::from_label("Scale")
                    .selected_text(p.scale.label())
                    .show_ui(ui, |ui| {
                        for s in ScaleKind::ALL {
                            ui.selectable_value(&mut p.scale, s, s.label());
                        }
                    });
                ui.horizontal(|ui| {
                    ComboBox::from_id_salt("root")
                        .selected_text(format!("Root {}", ROOT_NAMES[p.root as usize]))
                        .width(110.0)
                        .show_ui(ui, |ui| {
                            for (i, n) in ROOT_NAMES.iter().enumerate() {
                                ui.selectable_value(&mut p.root, i as i32, *n);
                            }
                        });
                    ui.add(Slider::new(&mut p.octave, 1..=6).text("Octave"));
                });
                ui.horizontal(|ui| {
                    ComboBox::from_id_salt("order")
                        .selected_text(p.note_order.label())
                        .width(140.0)
                        .show_ui(ui, |ui| {
                            for o in NoteOrder::ALL {
                                ui.selectable_value(&mut p.note_order, o, o.label());
                            }
                        });
                    if p.note_order == NoteOrder::Shuffled && ui.button("Reshuffle").clicked() {
                        p.shuffle_seed = p.shuffle_seed.wrapping_mul(747796405).wrapping_add(2891336453);
                    }
                    ui.selectable_value(&mut p.tuning, Tuning::Equal, "12-TET");
                    ui.selectable_value(&mut p.tuning, Tuning::Just, "Just");
                });
                ui.horizontal_wrapped(|ui| {
                    Knob::new("Chance", &mut p.probability, 0.0, 1.0, 1.0)
                        .percent()
                        .tip("Probability that a collision actually plays its note (visual flashes follow)")
                        .show(ui);
                    Knob::new("Humanize", &mut p.humanize, 0.0, 1.0, 0.25)
                        .percent()
                        .tip("Random velocity variation")
                        .show(ui);
                    Knob::new("Tilt", &mut p.velocity_tilt, -1.0, 1.0, 0.35)
                        .tip("Positive: high notes softer. Negative: low notes softer.")
                        .show(ui);
                    Knob::new("A4", &mut p.a4, 415.0, 466.0, 440.0)
                        .decimals(1)
                        .unit("Hz")
                        .tip("Reference pitch")
                        .show(ui);
                });
                let lo = note_name(p.midi_note(0).min(p.midi_note(p.pendulums - 1)));
                let hi = (0..p.pendulums).map(|i| p.midi_note(i)).max().unwrap_or(60);
                ui.label(RichText::new(format!("Range {} – {}", lo, note_name(hi))).weak());
            });

        let mut want_dialog = false;
        let mut want_path: Option<PathBuf> = None;
        egui::CollapsingHeader::new(RichText::new("Instrument").strong())
            .default_open(true)
            .show(ui, |ui| {
                let before = p.instrument;
                ComboBox::from_label("Instrument")
                    .selected_text(p.instrument.label())
                    .height(520.0)
                    .show_ui(ui, |ui| {
                        for cat in InstrumentKind::CATEGORIES {
                            ui.label(RichText::new(cat).weak().small());
                            for k in InstrumentKind::ALL.iter().copied().filter(|k| k.category() == cat) {
                                ui.selectable_value(&mut p.instrument, k, format!("   {}", k.label()));
                            }
                        }
                    });
                ui.horizontal(|ui| {
                    if ui.small_button("< Prev").clicked() {
                        let all = InstrumentKind::ALL;
                        let i = all.iter().position(|k| *k == p.instrument).unwrap_or(0);
                        p.instrument = all[(i + all.len() - 1) % all.len()];
                    }
                    if ui.small_button("Next >").clicked() {
                        let all = InstrumentKind::ALL;
                        let i = all.iter().position(|k| *k == p.instrument).unwrap_or(0);
                        p.instrument = all[(i + 1) % all.len()];
                    }
                    ui.label(RichText::new(p.instrument.category()).weak().small());
                });
                ui.checkbox(&mut self.lock_envelope, "Keep my envelope when switching instruments");
                let changed = before != p.instrument;

                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label("Sample:");
                        ui.label(RichText::new(&self.sample_status).weak());
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Load sample...").clicked() {
                            want_dialog = true;
                        }
                        ui.label(RichText::new("or drop an audio file on the window").weak().small());
                    });
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.sample_path_input).hint_text("/path/to/sound.wav").desired_width(200.0));
                        if ui.button("Load path").clicked() && !self.sample_path_input.trim().is_empty() {
                            want_path = Some(PathBuf::from(self.sample_path_input.trim()));
                        }
                    });
                    if self.sample.is_some() || p.sample_path.is_some() {
                        ui.horizontal(|ui| {
                            ui.add(Slider::new(&mut p.sample_root, 12..=108).text("Sample root"));
                            ui.label(note_name(p.sample_root));
                        });
                        if let Some((m, cents)) = self.detected {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("Detected pitch ≈ {} ({:+.0} ct)", note_name(m), cents)).weak());
                                if ui.small_button("Use").clicked() {
                                    p.sample_root = m;
                                }
                            });
                        }
                    }
                });

                ui.horizontal_wrapped(|ui| {
                    Knob::new("Bright", &mut p.brightness, 0.0, 1.0, 0.7).percent().tip("Tone / filter brightness").show(ui);
                    Knob::new("Volume", &mut p.voice_volume, 0.0, 1.0, 0.7).percent().tip("Level of the pendulum notes").show(ui);
                    Knob::new("Width", &mut p.stereo_width, 0.0, 1.0, 0.8).percent().tip("Stereo spread").show(ui);
                });
                ComboBox::from_label("Panning")
                    .selected_text(p.pan_mode.label())
                    .show_ui(ui, |ui| {
                        for m in PanMode::ALL {
                            ui.selectable_value(&mut p.pan_mode, m, m.label());
                        }
                    });
                ui.horizontal(|ui| {
                    ui.add(Slider::new(&mut p.max_voices, 8..=crate::engine::VOICE_CAP).text("Max voices"));
                    if ui.small_button("Silence").on_hover_text("Fade out every ringing note").clicked() {
                        let _ = self.tx.send(Command::AllNotesOff);
                    }
                });
                if changed && !self.lock_envelope {
                    let e = Engine::default_envelope(p.instrument);
                    p.attack = e[0];
                    p.decay = e[1];
                    p.sustain = e[2];
                    p.release = e[3];
                    p.note_length = e[4];
                }
            });

        if want_dialog {
            self.open_dialog("sample");
        }
        if let Some(path) = want_path {
            self.load_sample_async(path);
        }
        let p = &mut self.params;
        egui::CollapsingHeader::new(RichText::new("Envelope").strong())
            .default_open(true)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    Knob::new("Attack", &mut p.attack, 0.001, 4.0, 0.003).log().unit("s").tip("Fade-in time").show(ui);
                    Knob::new("Decay", &mut p.decay, 0.05, 20.0, 3.5).log().unit("s").decimals(1).tip("Time to fall to the sustain level (−60 dB)").show(ui);
                    Knob::new("Sustain", &mut p.sustain, 0.0, 1.0, 0.0).percent().tip("Level held while the note is on").show(ui);
                    Knob::new("Release", &mut p.release, 0.01, 12.0, 1.5).log().unit("s").decimals(1).tip("Fade-out after the note ends").show(ui);
                    Knob::new("Length", &mut p.note_length, 0.02, 8.0, 0.4).log().unit("s").tip("How long each note is held").show(ui);
                });
                if ui.small_button("Reset to instrument defaults").clicked() {
                    let e = Engine::default_envelope(p.instrument);
                    p.attack = e[0];
                    p.decay = e[1];
                    p.sustain = e[2];
                    p.release = e[3];
                    p.note_length = e[4];
                }
            });

        let mut drone_dialog = false;
        let mut drone_path: Option<PathBuf> = None;
        let mut drone_preset: Option<usize> = None;
        let drone_step = if p.drone_progression == DroneProgression::Static {
            0
        } else {
            (self.u_vis.max(0.0) * p.drone_change.steps_per_cycle()).floor() as i64
        };
        egui::CollapsingHeader::new(RichText::new("Drone: source").strong())
            .default_open(true)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut p.drone_on, "Drone on");
                    ComboBox::from_id_salt("drone_presets")
                        .selected_text("Drone presets")
                        .width(150.0)
                        .show_ui(ui, |ui| {
                            for (i, (name, _)) in scenes::drone_presets().iter().enumerate() {
                                if ui.selectable_label(false, *name).clicked() {
                                    drone_preset = Some(i);
                                }
                            }
                        });
                });
                enum_combo(ui, "Source", &mut p.drone_timbre, DroneTimbre::ALL, |v| v.label());
                ui.label(RichText::new(p.drone_timbre.character_help()).weak().small());
                ui.horizontal_wrapped(|ui| {
                    Knob::new("Level", &mut p.drone_volume, 0.0, 1.0, 0.35).percent().show(ui);
                    Knob::new("Character", &mut p.drone_character, 0.0, 1.0, 0.5).percent().tip(p.drone_timbre.character_help()).show(ui);
                    Knob::new("Detune", &mut p.drone_detune, 0.0, 50.0, 8.0).decimals(1).unit("ct").tip("Spread between unison voices").show(ui);
                    Knob::new("Width", &mut p.drone_width, 0.0, 1.0, 0.7).percent().tip("Stereo spread of voices and grains").show(ui);
                    Knob::new("Fade", &mut p.drone_fade, 0.1, 30.0, 6.0).log().unit("s").decimals(1).tip("Fade in/out time when toggled").show(ui);
                    if p.drone_timbre == DroneTimbre::Tanpura {
                        Knob::new("Pluck rate", &mut p.drone_pluck_rate, 0.1, 4.0, 0.8).log().decimals(2).unit("/s").tip("How often a tanpura string is plucked").show(ui);
                    }
                });
                ui.add(Slider::new(&mut p.drone_unison, 1..=7).text("Unison voices"));
            });

        egui::CollapsingHeader::new(RichText::new("Drone: harmony").strong())
            .default_open(true)
            .show(ui, |ui| {
                enum_combo(ui, "Chord", &mut p.drone_chord, DroneChord::ALL, |v| v.label());
                enum_combo(ui, "Voicing", &mut p.drone_voicing, DroneVoicing::ALL, |v| v.label());
                ui.add(Slider::new(&mut p.drone_octave, 0..=5).text("Drone octave"));
                enum_combo(ui, "Progression", &mut p.drone_progression, DroneProgression::ALL, |v| v.label())
                    .on_hover_text("Move the drone through chords in the current scale. Changes land exactly on the pendulums' unisons.");
                if p.drone_progression != DroneProgression::Static {
                    enum_combo(ui, "Change", &mut p.drone_change, DroneChange::ALL, |v| v.label());
                }
                ui.horizontal_wrapped(|ui| {
                    Knob::new("Glide", &mut p.drone_glide, 0.01, 20.0, 3.0).log().unit("s").decimals(2).tip("How slowly the drone slides into a new chord").show(ui);
                });
                let degree = p.drone_progression.degree(drone_step);
                let mut st = p.drone_chord.semitones(p.scale, degree);
                st.truncate(crate::drone::MAX_TONES);
                p.drone_voicing.apply(&mut st);
                let tonic = 12 * (p.drone_octave + 1) + p.root;
                let names: Vec<String> = st.iter().map(|s| note_name(tonic + s)).collect();
                ui.label(RichText::new(format!("Now sounding: {}", names.join("  "))).weak());
            });

        egui::CollapsingHeader::new(RichText::new("Drone: tone & motion").strong())
            .default_open(true)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    enum_combo(ui, "Filter", &mut p.drone_filter, FilterType::ALL, |v| v.label());
                    enum_combo(ui, "LFO", &mut p.drone_lfo_shape, LfoShape::ALL, |v| v.label());
                });
                ui.horizontal_wrapped(|ui| {
                    Knob::new("Cutoff", &mut p.drone_tone, 0.0, 1.0, 0.35).percent().tip("Filter cutoff").show(ui);
                    Knob::new("Resonance", &mut p.drone_resonance, 0.0, 1.0, 0.2).percent().show(ui);
                    Knob::new("LFO depth", &mut p.drone_motion, 0.0, 1.0, 0.3).percent().tip("How far the LFO sweeps the filter").show(ui);
                    Knob::new("LFO rate", &mut p.drone_motion_rate, 0.005, 4.0, 0.05).log().decimals(3).unit("Hz").show(ui);
                    Knob::new("Sync swell", &mut p.drone_sync_swell, 0.0, 1.0, 0.6).percent().tip("The drone opens up and swells as the pendulums re-align").show(ui);
                });
                ui.horizontal_wrapped(|ui| {
                    Knob::new("Tremolo", &mut p.drone_tremolo, 0.0, 1.0, 0.0).percent().show(ui);
                    Knob::new("Trem rate", &mut p.drone_tremolo_rate, 0.02, 12.0, 0.2).log().decimals(2).unit("Hz").show(ui);
                    Knob::new("Pan drift", &mut p.drone_pan_drift, 0.0, 1.0, 0.3).percent().tip("Slow auto-pan").show(ui);
                    Knob::new("Pan rate", &mut p.drone_pan_rate, 0.005, 2.0, 0.03).log().decimals(3).unit("Hz").show(ui);
                    Knob::new("Pitch drift", &mut p.drone_pitch_drift, 0.0, 40.0, 4.0).decimals(1).unit("ct").tip("Slow tape-like wandering of each voice's pitch").show(ui);
                });
            });

        egui::CollapsingHeader::new(RichText::new("Drone: layers & FX").strong())
            .default_open(true)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    Knob::new("Sub", &mut p.drone_sub, 0.0, 1.0, 0.3).percent().tip("Sine an octave below the root").show(ui);
                    Knob::new("Shimmer", &mut p.drone_shimmer, 0.0, 1.0, 0.0).percent().tip("Glistening octaves above every chord tone").show(ui);
                    Knob::new("Air", &mut p.drone_air, 0.0, 1.0, 0.0).percent().tip("Breathy filtered noise").show(ui);
                    Knob::new("Air tone", &mut p.drone_air_tone, 0.0, 1.0, 0.5).percent().show(ui);
                });
                ui.horizontal_wrapped(|ui| {
                    Knob::new("Drive", &mut p.drone_drive, 0.0, 1.0, 0.0).percent().tip("Warm saturation").show(ui);
                    Knob::new("Chorus", &mut p.drone_chorus, 0.0, 1.0, 0.3).percent().show(ui);
                    Knob::new("Duck", &mut p.drone_duck, 0.0, 1.0, 0.0).percent().tip("The drone dips briefly whenever a pendulum note plays").show(ui);
                    Knob::new("Reverb send", &mut p.drone_reverb, 0.0, 1.0, 0.5).percent().tip("How much of the drone goes to the main reverb (50% = same as the notes)").show(ui);
                });
            });

        egui::CollapsingHeader::new(RichText::new("Drone: your sample").strong())
            .default_open(p.drone_timbre == DroneTimbre::Sample)
            .show(ui, |ui| {
                ui.label(RichText::new(&self.drone_sample_status).weak());
                ui.horizontal(|ui| {
                    if ui.button("Load drone sample...").clicked() {
                        drone_dialog = true;
                    }
                    if p.drone_timbre != DroneTimbre::Sample && ui.small_button("Use as source").clicked() {
                        p.drone_timbre = DroneTimbre::Sample;
                    }
                });
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.drone_path_input).hint_text("/path/to/texture.wav").desired_width(200.0));
                    if ui.button("Load path").clicked() && !self.drone_path_input.trim().is_empty() {
                        drone_path = Some(PathBuf::from(self.drone_path_input.trim()));
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Dropped audio files go to:");
                    ui.selectable_value(&mut self.drop_to_drone, false, "Instrument");
                    ui.selectable_value(&mut self.drop_to_drone, true, "Drone");
                });
                ui.label(RichText::new("Anything works: a sung note, a field recording, a synth, rain. Up to 5 minutes.").weak().small());
                enum_combo(ui, "Mode", &mut p.drone_sample_mode, SampleDroneMode::ALL, |v| v.label());
                ui.checkbox(&mut p.drone_sample_pitched, "Follow the chord (one transposed stream per chord tone)")
                    .on_hover_text("Off: play the sound at its original pitch, for unpitched textures like rain or ocean");
                if p.drone_sample_pitched {
                    ui.horizontal(|ui| {
                        ui.add(Slider::new(&mut p.drone_sample_root, 12..=108).text("Sample root"));
                        ui.label(note_name(p.drone_sample_root));
                    });
                    if let Some((m, cents)) = self.drone_detected {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("Detected ≈ {} ({:+.0} ct)", note_name(m), cents)).weak());
                            if ui.small_button("Use").clicked() {
                                p.drone_sample_root = m;
                            }
                        });
                    }
                }
                ui.horizontal_wrapped(|ui| {
                    if p.drone_timbre != DroneTimbre::Sample {
                        Knob::new("Layer", &mut p.drone_sample_layer, 0.0, 1.0, 0.0).percent().tip("Blend the sample under the synth source").show(ui);
                    }
                    match p.drone_sample_mode {
                        SampleDroneMode::Granular => {
                            Knob::new("Grain size", &mut p.drone_grain_size, 10.0, 2000.0, 250.0).log().unit("ms").decimals(0).show(ui);
                            Knob::new("Density", &mut p.drone_grain_density, 0.5, 120.0, 12.0).log().unit("/s").decimals(1).tip("Grains per second per chord tone").show(ui);
                            Knob::new("Position", &mut p.drone_grain_position, 0.0, 1.0, 0.3).percent().tip("Where in the file grains are taken from").show(ui);
                            Knob::new("Scan", &mut p.drone_grain_scan, -1.0, 1.0, 0.05).decimals(2).tip("Drift through the file (file-lengths per minute; negative = backwards)").show(ui);
                            Knob::new("Spray", &mut p.drone_grain_spray, 0.0, 1.0, 0.15).percent().tip("Random spread of grain positions").show(ui);
                            Knob::new("Jitter", &mut p.drone_grain_jitter, 0.0, 100.0, 6.0).unit("ct").decimals(0).tip("Random pitch per grain").show(ui);
                            Knob::new("Reverse", &mut p.drone_grain_reverse, 0.0, 1.0, 0.2).percent().tip("Chance a grain plays backwards").show(ui);
                        }
                        SampleDroneMode::Loop => {
                            Knob::new("Start", &mut p.drone_loop_start, 0.0, 0.98, 0.1).percent().show(ui);
                            Knob::new("Length", &mut p.drone_loop_length, 0.01, 1.0, 0.5).percent().tip("Fraction of the rest of the file").show(ui);
                            Knob::new("Crossfade", &mut p.drone_loop_xfade, 0.0, 1.0, 0.3).percent().tip("Smooths the loop seam").show(ui);
                        }
                    }
                });
            });
        if drone_dialog {
            self.open_dialog("drone_sample");
        }
        if let Some(path) = drone_path {
            self.load_drone_sample_async(path);
        }
        if let Some(i) = drone_preset {
            let f = scenes::drone_presets()[i].1;
            f(&mut self.params);
            self.notify(format!("Drone preset: {}", scenes::drone_presets()[i].0));
        }
        let p = &mut self.params;

        egui::CollapsingHeader::new(RichText::new("Space & effects").strong())
            .default_open(true)
            .show(ui, |ui| {
                ui.label(RichText::new("Reverb").weak());
                ui.horizontal_wrapped(|ui| {
                    Knob::new("Mix", &mut p.reverb_mix, 0.0, 1.0, 0.45).percent().show(ui);
                    Knob::new("Size", &mut p.reverb_size, 0.0, 1.0, 0.85).percent().show(ui);
                    Knob::new("Damping", &mut p.reverb_damp, 0.0, 1.0, 0.45).percent().show(ui);
                    Knob::new("Width", &mut p.reverb_width, 0.0, 1.0, 1.0).percent().show(ui);
                    Knob::new("Pre-delay", &mut p.reverb_predelay, 0.0, 200.0, 30.0).unit("ms").decimals(0).show(ui);
                });
                ui.label(RichText::new("Ping-pong delay").weak());
                ui.horizontal_wrapped(|ui| {
                    Knob::new("Mix", &mut p.delay_mix, 0.0, 1.0, 0.18).percent().show(ui);
                    Knob::new("Time", &mut p.delay_time, 20.0, 2000.0, 420.0).log().unit("ms").decimals(0).show(ui);
                    Knob::new("Feedback", &mut p.delay_feedback, 0.0, 0.95, 0.45).percent().show(ui);
                    Knob::new("Tone", &mut p.delay_tone, 0.0, 1.0, 0.55).percent().show(ui);
                });
                ui.horizontal_wrapped(|ui| {
                    Knob::new("Master", &mut p.master_volume, 0.0, 1.0, 0.8).percent().tip("Master volume (a limiter protects the output)").show(ui);
                });
            });

        let mut shuffle = false;
        egui::CollapsingHeader::new(RichText::new("Visual: scene & color").strong())
            .default_open(true)
            .show(ui, |ui| {
                ComboBox::from_label("Preset")
                    .selected_text(p.visual.label())
                    .show_ui(ui, |ui| {
                        for v in VisualPreset::ALL {
                            ui.selectable_value(&mut p.visual, v, v.label());
                        }
                    });
                ComboBox::from_label("Palette")
                    .selected_text(p.palette.label())
                    .show_ui(ui, |ui| {
                        for v in Palette::ALL {
                            ui.selectable_value(&mut p.palette, v, v.label());
                        }
                    });
                enum_combo(ui, "Color mode", &mut p.color_mode, ColorMode::ALL, |v| v.label());
                enum_combo(ui, "Background", &mut p.background, Background::ALL, |v| v.label());
                enum_combo(ui, "At each unison", &mut p.auto_change, AutoChange::ALL, |v| v.label())
                    .on_hover_text("Automatically change the look every time the pendulums re-align");
                if matches!(p.visual, VisualPreset::PolygonPaths | VisualPreset::Mandala) {
                    ui.add(Slider::new(&mut p.polygon_sides, 3..=12).text("Sides / symmetry"));
                }
                if ui.button("Shuffle look").on_hover_text("Randomize only the visuals (L)").clicked() {
                    shuffle = true;
                }
            });

        egui::CollapsingHeader::new(RichText::new("Visual: balls & trails").strong())
            .default_open(true)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    enum_combo(ui, "Shape", &mut p.ball_shape, BallShape::ALL, |v| v.label());
                    enum_combo(ui, "Style", &mut p.ball_style, BallStyle::ALL, |v| v.label());
                });
                ui.horizontal_wrapped(|ui| {
                    Knob::new("Size", &mut p.ball_size, 0.3, 3.0, 1.0).decimals(2).unit("x").show(ui);
                    Knob::new("Glow", &mut p.glow, 0.0, 1.0, 0.6).percent().show(ui);
                    Knob::new("Flash", &mut p.flash, 0.0, 1.0, 0.6).percent().tip("How long a ball lights up after its collision").show(ui);
                    Knob::new("Spin", &mut p.shape_spin, -2.0, 2.0, 0.0).decimals(2).tip("Shapes rotate with the swing").show(ui);
                });
                enum_combo(ui, "Trail style", &mut p.trail_style, TrailStyle::ALL, |v| v.label());
                ui.horizontal_wrapped(|ui| {
                    Knob::new("Trail", &mut p.trail, 0.0, 1.0, 0.45).percent().tip("Trail length (1 = one full swing of the fastest pendulum)").show(ui);
                    Knob::new("Swing", &mut p.amplitude, 0.1, 1.0, 0.85).percent().tip("Visual swing amplitude").show(ui);
                });
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.show_guides, "Guides");
                    ui.checkbox(&mut p.show_labels, "Note labels");
                    ui.checkbox(&mut p.show_hud, "HUD");
                });
            });

        egui::CollapsingHeader::new(RichText::new("Visual: sparkles & effects").strong())
            .default_open(true)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    Knob::new("Sparkles", &mut p.sparkles, 0.0, 1.0, 0.4).percent().tip("Particle burst on every collision").show(ui);
                    Knob::new("Lifetime", &mut p.sparkle_life, 0.0, 1.0, 0.5).percent().tip("How long sparkles live").show(ui);
                    Knob::new("Gravity", &mut p.sparkle_gravity, -1.0, 1.0, 0.15).decimals(2).tip("Negative values make sparkles float up like embers").show(ui);
                    Knob::new("Shockwave", &mut p.shockwaves, 0.0, 1.0, 0.35).percent().tip("Expanding ring at each collision").show(ui);
                    Knob::new("Flares", &mut p.flares, 0.0, 1.0, 0.25).percent().tip("Star rays on each collision").show(ui);
                });
                ui.checkbox(&mut p.unison_burst, "Unison burst (shockwave + flash at every re-sync)");
                ui.horizontal(|ui| {
                    enum_combo(ui, "Connections", &mut p.connections, Connections::ALL, |v| v.label());
                });
                if p.connections != Connections::None {
                    ui.horizontal_wrapped(|ui| {
                        Knob::new("Strength", &mut p.connection_amount, 0.0, 1.0, 0.4).percent().show(ui);
                    });
                }
            });

        egui::CollapsingHeader::new(RichText::new("Visual: atmosphere & camera").strong())
            .default_open(true)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    Knob::new("BG motion", &mut p.bg_motion, 0.0, 1.0, 0.35).percent().tip("Background animation speed").show(ui);
                    Knob::new("Dust", &mut p.dust, 0.0, 1.0, 0.35).percent().tip("Floating motes").show(ui);
                    Knob::new("Vignette", &mut p.vignette, 0.0, 1.0, 0.5).percent().show(ui);
                    Knob::new("Audio react", &mut p.audio_react, 0.0, 1.0, 0.35).percent().tip("Glows pulse with the output level").show(ui);
                });
                ui.horizontal_wrapped(|ui| {
                    Knob::new("Zoom", &mut p.zoom, 0.3, 3.0, 1.0).log().decimals(2).unit("x").show(ui);
                    Knob::new("Breathe", &mut p.breathe, 0.0, 1.0, 0.3).percent().tip("Gently zooms in as the pendulums come together").show(ui);
                    Knob::new("Rotate", &mut p.rotation, -180.0, 180.0, 0.0).decimals(0).unit("deg").show(ui);
                    Knob::new("Auto-rotate", &mut p.auto_rotate, -30.0, 30.0, 0.0).decimals(1).unit("deg/s").show(ui);
                });
                ui.horizontal(|ui| {
                    ui.add(Slider::new(&mut p.kaleidoscope, 1..=12).text("Kaleidoscope"));
                    ui.checkbox(&mut p.mirror, "Mirror");
                });
                ui.add(Slider::new(&mut p.av_offset_ms, -200.0..=200.0).text("A/V offset ms"))
                    .on_hover_text("Fine-tune if visuals look early (+) or late (-) on your system. Output latency is already compensated automatically.");
            });
        if shuffle {
            self.shuffle_look();
        }
        let p = &mut self.params;

        egui::CollapsingHeader::new(RichText::new("Mute pendulums").strong())
            .default_open(false)
            .show(ui, |ui| {
                ui.label(RichText::new("Click a ball on the canvas, or toggle here.").weak());
                ui.horizontal_wrapped(|ui| {
                    for i in 0..p.pendulums {
                        let on = !p.muted[i];
                        let txt = format!("{}", note_name(p.midi_note(i)));
                        if ui.selectable_label(on, txt).clicked() {
                            p.muted[i] = !p.muted[i];
                        }
                    }
                });
                ui.horizontal(|ui| {
                    if ui.small_button("Unmute all").clicked() {
                        p.muted.iter_mut().for_each(|m| *m = false);
                    }
                    if ui.small_button("Invert").clicked() {
                        for i in 0..p.pendulums {
                            p.muted[i] = !p.muted[i];
                        }
                    }
                });
            });

        egui::CollapsingHeader::new(RichText::new("Keys & info").strong())
            .default_open(false)
            .show(ui, |ui| {
                ui.label("Space  play / pause\nR  restart in sync\nH  hide / show controls\nF or F11  fullscreen (Esc exits)\nLeft / Right arrows  previous / next visual\nP  next palette\nB  next background\nL  shuffle the look\nDrop an audio file to use it as the instrument\nDrop a .json preset to load it");
                if let Some(a) = &self.audio {
                    ui.label(RichText::new(format!(
                        "Audio: {} · {} Hz · latency ≈ {:.0} ms",
                        a.device_name,
                        a.sample_rate,
                        Shared::load_f32(&self.shared.latency_ms)
                    )).weak().small());
                }
                ui.label(RichText::new(format!("Presets folder: {}", presets_dir().display())).weak().small());
                if ui.small_button("About Pendulum Drift").clicked() {
                    self.about_open = true;
                }
            });
        ui.add_space(20.0);
    }

    fn canvas(&mut self, ui: &mut Ui) {
        let rect = ui.max_rect();
        let resp = ui.allocate_rect(rect, Sense::click());
        let painter = ui.painter_at(rect);
        let key = (self.params.pendulums, self.params.note_order, self.params.shuffle_seed);
        if key != self.note_key || self.note_pos.len() != self.params.pendulums {
            self.note_pos = self.params.note_positions();
            self.note_key = key;
        }
        let sync = if self.audio.is_some() {
            Shared::load_f32(&self.shared.sync)
        } else {
            let n = self.params.pendulums;
            let (mut c, mut s) = (0.0, 0.0);
            for i in 0..n {
                let ph = self.params.swings(i) * self.u_vis * std::f64::consts::TAU;
                c += ph.cos();
                s += ph.sin();
            }
            ((c * c + s * s).sqrt() / n as f64) as f32
        };
        let cyc = self.u_vis.floor() as i64;
        if let Some(last) = self.last_cycle {
            if cyc > last && self.u_vis > 0.0 {
                self.on_unison();
            }
        }
        self.last_cycle = Some(cyc);
        let level = Shared::load_f32(&self.shared.peak_l).max(Shared::load_f32(&self.shared.peak_r));
        let frame = VisFrame {
            p: &self.params,
            u: self.u_vis,
            rate: self.params.cycle_rate(),
            rect,
            note_pos: &self.note_pos,
            sync,
            time: self.shared.now(),
            level,
            spin: self.spin,
        };
        let hits = visuals::draw(&painter, &frame);

        if resp.clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                if let Some(h) = hits
                    .iter()
                    .filter(|h| (h.pos - pos).length() < h.radius * 2.2)
                    .min_by(|a, b| {
                        (a.pos - pos).length().partial_cmp(&(b.pos - pos).length()).unwrap()
                    })
                {
                    let i = h.pendulum;
                    self.params.muted[i] = !self.params.muted[i];
                    let state = if self.params.muted[i] { "muted" } else { "unmuted" };
                    self.notify(format!("{} {}", note_name(self.params.midi_note(i)), state));
                }
            }
        }
        if resp.double_clicked() {
            self.show_panel = !self.show_panel;
        }

        if self.params.show_hud {
            self.hud(&painter, rect, sync);
        }
        self.draw_brand_overlays(&painter, rect);
        if !self.show_panel {
            painter.text(
                rect.right_bottom() - vec2(12.0, 10.0),
                Align2::RIGHT_BOTTOM,
                "H: show controls",
                FontId::proportional(11.0),
                with_alpha(Color32::WHITE, 0.25),
            );
        }
        if let Some((msg, t)) = &self.toast {
            let age = self.shared.now() - t;
            if age < 3.5 {
                let a = (1.0 - (age as f32 - 2.5).max(0.0)).clamp(0.0, 1.0);
                let pos = pos2(rect.center().x, rect.bottom() - 30.0);
                let galley_rect = painter.text(
                    pos,
                    Align2::CENTER_CENTER,
                    msg,
                    FontId::proportional(14.0),
                    with_alpha(Color32::WHITE, a),
                );
                painter.rect_filled(
                    galley_rect.expand(8.0),
                    6.0,
                    with_alpha(Color32::BLACK, 0.55 * a),
                );
                painter.text(
                    pos,
                    Align2::CENTER_CENTER,
                    msg,
                    FontId::proportional(14.0),
                    with_alpha(Color32::WHITE, a),
                );
            } else {
                self.toast = None;
            }
        }
    }

    /// The launch intro (first ~2.6 s) and, with the controls hidden, a faint corner watermark.
    fn draw_brand_overlays(&self, painter: &egui::Painter, rect: egui::Rect) {
        let ppp = painter.ctx().pixels_per_point();
        let mut b = Batch::new(1.0 / ppp);
        let t = (self.shared.now() - self.started_at) as f32;
        let mut text: Option<(egui::Pos2, f32)> = None;
        if self.params.show_intro && t < 2.8 {
            let fade_in = (t / 0.5).clamp(0.0, 1.0);
            let fade_out = 1.0 - ((t - 1.9) / 0.9).clamp(0.0, 1.0);
            let a = fade_in * fade_out;
            let size = rect.width().min(rect.height()) * 0.2;
            let c = rect.center() - vec2(0.0, size * 0.25);
            // a soft dark veil so the mark reads over busy visuals
            b.radial_rings(c, &[(0.0, crate::gfx::alpha(Color32::BLACK, 0.45 * a)), (size * 1.6, crate::gfx::alpha(Color32::BLACK, 0.3 * a)), (size * 2.6, Color32::TRANSPARENT)]);
            brand::draw_mark(&mut b, brand::center_square(c, size), size, a, ((t - 0.15) / 1.4).clamp(0.0, 1.0), None);
            text = Some((c + vec2(0.0, size * 0.62), a));
        } else if !self.show_panel && self.params.show_watermark {
            let size = 20.0;
            let o = rect.left_bottom() + vec2(14.0, -14.0 - size);
            brand::draw_mark(&mut b, o, size, 0.28, 1.0, None);
            b.flush(painter);
            let galley = painter.layout_job(egui::text::LayoutJob::single_section(
                brand::wordmark(),
                egui::TextFormat {
                    font_id: FontId::proportional(10.0),
                    color: crate::gfx::alpha(brand::MIST, 0.22),
                    extra_letter_spacing: 2.5,
                    ..Default::default()
                },
            ));
            let h = galley.size().y;
            painter.galley(o + vec2(size + 8.0, size * 0.5 - h * 0.5), galley, Color32::WHITE);
            return;
        }
        b.flush(painter);
        if let Some((pos, a)) = text {
            let galley = painter.layout_job(egui::text::LayoutJob::single_section(
                brand::wordmark(),
                egui::TextFormat {
                    font_id: FontId::proportional(17.0),
                    color: crate::gfx::alpha(brand::MIST, a * 0.9),
                    extra_letter_spacing: 6.0,
                    ..Default::default()
                },
            ));
            let w = galley.size().x;
            painter.galley(pos - vec2(w * 0.5, 0.0), galley, Color32::WHITE);
        }
    }

    fn about_window(&mut self, ctx: &egui::Context) {
        let mut open = self.about_open;
        egui::Window::new(format!("About {}", brand::NAME))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.set_width(320.0);
                ui.vertical_centered(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(96.0, 96.0), Sense::hover());
                    let mut b = Batch::new(1.0 / ui.ctx().pixels_per_point());
                    let t = (self.shared.now() * 0.6).sin() as f32;
                    brand::draw_mark(&mut b, rect.min, 96.0, 1.0, 1.0 + 0.04 * t, None);
                    b.flush(ui.painter());
                    ui.add_space(6.0);
                    ui.label(RichText::new(brand::wordmark()).size(16.0).extra_letter_spacing(5.0).color(brand::MIST));
                    ui.label(RichText::new(format!("version {}", brand::VERSION)).weak().small());
                    ui.add_space(6.0);
                    ui.label(brand::TAGLINE);
                    ui.label(RichText::new("Pendulums drift apart, then find each other again.").weak());
                    ui.add_space(8.0);
                    ui.hyperlink_to("github.com/d3isui/pendulum-drift", brand::REPO_URL);
                    ui.add_space(4.0);
                    ui.label(RichText::new("Made with Rust · egui · cpal · symphonia\nMIT licensed").weak().small());
                    ui.add_space(6.0);
                    ui.checkbox(&mut self.params.show_intro, "Show the intro on launch");
                    ui.checkbox(&mut self.params.show_watermark, "Faint logo when the controls are hidden");
                });
            });
        self.about_open = open && self.about_open;
    }

    fn hud(&self, painter: &egui::Painter, rect: egui::Rect, sync: f32) {
        let u = self.u_vis.max(0.0);
        let frac = (u - u.floor()) as f32;
        let rate = self.params.cycle_rate();
        let c = rect.left_top() + vec2(34.0, 34.0);
        let r = 18.0;
        let col = visuals::palette(self.params.palette).at(0.6);
        painter.circle_stroke(c, r, Stroke::new(3.0, with_alpha(Color32::WHITE, 0.12)));
        let steps = 48;
        let pts: Vec<egui::Pos2> = (0..=steps)
            .map(|k| {
                let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * frac * k as f32 / steps as f32;
                c + vec2(a.cos(), a.sin()) * r
            })
            .collect();
        painter.line(pts, Stroke::new(3.0, with_alpha(col, 0.85)));
        painter.circle_filled(c, 3.0 + 7.0 * sync * sync, with_alpha(col, 0.3 + 0.6 * sync));
        let remaining = (1.0 - frac as f64) / rate.max(1e-9);
        let lines = [
            format!("cycle {}  ·  next unison in {}", u.floor() as u64 + 1, fmt_time(remaining)),
            format!(
                "sync {:>3.0}%  ·  voices {}  ·  {}",
                sync * 100.0,
                self.shared.voices.load(Ordering::Relaxed),
                if self.playing { "playing" } else { "paused" }
            ),
        ];
        for (k, l) in lines.iter().enumerate() {
            painter.text(
                pos2(c.x + r + 14.0, c.y - 9.0 + k as f32 * 16.0),
                Align2::LEFT_CENTER,
                l,
                FontId::monospace(11.0),
                with_alpha(Color32::WHITE, 0.55),
            );
        }
    }
}

fn enum_combo<T: Copy + PartialEq>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    all: &[T],
    name: impl Fn(T) -> &'static str,
) -> egui::Response {
    ComboBox::from_label(label)
        .selected_text(name(*value))
        .show_ui(ui, |ui| {
            for v in all {
                ui.selectable_value(value, *v, name(*v));
            }
        })
        .response
}

fn level_meter(ui: &mut Ui, peak: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(60.0, 10.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 3.0, Color32::from_gray(35));
    let db = 20.0 * peak.max(1e-5).log10();
    let t = ((db + 48.0) / 48.0).clamp(0.0, 1.0);
    let mut fill = rect;
    fill.set_width(rect.width() * t);
    let col = if peak > 0.9 {
        Color32::from_rgb(255, 120, 90)
    } else {
        Color32::from_rgb(90, 200, 170)
    };
    p.rect_filled(fill, 3.0, col);
}

fn setup_style(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = Color32::from_rgb(16, 18, 26);
    v.window_fill = Color32::from_rgb(20, 22, 32);
    v.extreme_bg_color = Color32::from_rgb(10, 11, 16);
    v.selection.bg_fill = Color32::from_rgb(70, 170, 200);
    v.widgets.inactive.bg_fill = Color32::from_rgb(32, 36, 50);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(32, 36, 50);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(44, 50, 70);
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = vec2(8.0, 6.0);
        s.spacing.slider_width = 150.0;
    });
}

impl eframe::App for PendulumApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll_jobs();
        self.handle_keys(&ctx);
        self.handle_drops(&ctx);
        if let Ok(mut e) = self.shared.error.lock() {
            if let Some(msg) = e.take() {
                self.toast = Some((msg, self.shared.now()));
            }
        }
        self.update_clock();

        if self.show_panel {
            Panel::top("top_bar").show(ui, |ui| {
                ui.add_space(3.0);
                self.top_bar(ui);
                ui.add_space(3.0);
            });
            Panel::left("controls")
                .resizable(true)
                .default_size(370.0)
                .show(ui, |ui| {
                    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                        self.controls(ui);
                    });
                });
        }
        CentralPanel::no_frame().show(ui, |ui| {
            self.canvas(ui);
        });
        if self.about_open {
            self.about_window(&ctx);
        }
        self.sync_params();
        ctx.request_repaint();
    }
}
