//! The content of each sidebar tab, built from the widget kit.
//! Order inside a tab: the choice that matters most first, then shaping, then fine-tuning
//! (often behind a "More" disclosure), so newcomers see little and experts find everything.

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use egui::{pos2, vec2, Color32, CornerRadius, Painter, Rect, RichText, Sense, Stroke, StrokeKind, Ui};

use crate::app::{fmt_time, presets_dir, PendulumApp};
use crate::audio_out::Shared;
use crate::engine::Command;
use crate::gfx::{self, Batch};
use crate::icons::Icon;
use crate::params::*;
use crate::scenes;
use crate::theme::*;
use crate::ui_kit::*;
use crate::visuals;

const ACC_SCENES: Color32 = TEAL;
const ACC_MOTION: Color32 = Color32::from_rgb(0x5C, 0xE0, 0xE6);
const ACC_SOUND: Color32 = BLUE;
const ACC_DRONE: Color32 = Color32::from_rgb(0x84, 0x9B, 0xFF);
const ACC_VIS: Color32 = VIOLET;

/// A grid of preview tiles with a caption. Returns the clicked index.
fn thumb_grid(
    ui: &mut Ui,
    n: usize,
    cols: usize,
    h: f32,
    caption: f32,
    accent: Color32,
    mut item: impl FnMut(usize, &Painter, Rect) -> (String, bool),
) -> Option<usize> {
    let gap = 8.0;
    let w = ui.available_width();
    let cw = ((w - gap * (cols as f32 - 1.0)) / cols as f32).floor();
    let mut clicked = None;
    for row in 0..n.div_ceil(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for c in 0..cols {
                let i = row * cols + c;
                if i >= n {
                    break;
                }
                let (rect, resp) = ui.allocate_exact_size(vec2(cw, h + caption), Sense::click());
                if ui.is_rect_visible(rect) {
                    let thumb = Rect::from_min_size(rect.min, vec2(cw, h));
                    let painter = ui.painter_at(thumb);
                    let (label, selected) = item(i, &painter, thumb);
                    let p = ui.painter();
                    let stroke = if selected {
                        Stroke::new(2.0, accent)
                    } else if resp.hovered() {
                        Stroke::new(1.0, TEXT_3)
                    } else {
                        Stroke::new(1.0, CARD_BORDER)
                    };
                    p.rect_stroke(thumb, CornerRadius::same(R_SM), stroke, StrokeKind::Inside);
                    let text_col = if selected { TEXT } else if resp.hovered() { TEXT } else { TEXT_2 };
                    let galley = p.layout(label, if selected { strong(11.5) } else { body(11.5) }, text_col, cw);
                    p.galley(pos2(thumb.left() + 2.0, thumb.bottom() + 4.0), galley, text_col);
                }
                focus_ring(ui, &resp, R_SM);
                if resp.clicked() {
                    clicked = Some(i);
                }
            }
        });
        ui.add_space(4.0);
    }
    clicked
}

fn short_root(i: usize) -> &'static str {
    ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][i % 12]
}

/// Magnitude response of the sample filter, so cutoff and resonance are visible.
fn filter_curve(ui: &mut Ui, kind: SampleFilter, cutoff: f32, res: f32, accent: Color32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, 56.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(R_SM), WELL);
    let inner = rect.shrink2(vec2(8.0, 6.0));
    let q = 0.6 + res * res * 11.0;
    let n = 96;
    let (fmin, fmax) = (20f32, 20000f32);
    let pts: Vec<egui::Pos2> = (0..=n)
        .map(|k| {
            let s = k as f32 / n as f32;
            let f = fmin * (fmax / fmin).powf(s);
            let x = f / cutoff;
            let den = ((1.0 - x * x).powi(2) + (x / q).powi(2)).sqrt().max(1e-6);
            let mag = match kind {
                SampleFilter::LowPass => 1.0 / den,
                SampleFilter::HighPass => x * x / den,
                _ => (x / q) / den,
            };
            let db = (20.0 * mag.max(1e-6).log10()).clamp(-36.0, 24.0);
            let y = inner.top() + inner.height() * (1.0 - (db + 36.0) / 60.0);
            pos2(inner.left() + inner.width() * s, y)
        })
        .collect();
    let zero = inner.top() + inner.height() * (1.0 - 36.0 / 60.0);
    painter.line_segment([pos2(inner.left(), zero), pos2(inner.right(), zero)], Stroke::new(1.0, HAIRLINE));
    let mut b = Batch::new(1.0 / ui.ctx().pixels_per_point());
    for k in 0..n {
        let (p0, p1) = (pts[k], pts[k + 1]);
        b.quad_cols(
            [p0, p1, pos2(p1.x, inner.bottom()), pos2(p0.x, inner.bottom())],
            [gfx::alpha(accent, 0.25), gfx::alpha(accent, 0.25), gfx::alpha(accent, 0.02), gfx::alpha(accent, 0.02)],
        );
    }
    b.polyline(&pts, 1.8, accent, false);
    b.flush(&painter);
    let cx = inner.left() + inner.width() * ((cutoff / fmin).ln() / (fmax / fmin).ln());
    painter.line_segment([pos2(cx, inner.top()), pos2(cx, inner.bottom())], Stroke::new(1.0, gfx::alpha(TEXT_3, 0.6)));
    for (f, l) in [(100.0f32, "100"), (1000.0, "1k"), (10000.0, "10k")] {
        let x = inner.left() + inner.width() * ((f / fmin).ln() / (fmax / fmin).ln());
        painter.text(pos2(x, rect.bottom() - 2.0), egui::Align2::CENTER_BOTTOM, l, body(9.5), TEXT_3);
    }
}

/// The ADSR envelope as a small filled graph, so the four knobs read as one shape.
fn envelope_graph(ui: &mut Ui, p: &Params, accent: Color32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, 72.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(R_SM), WELL);
    let inner = rect.shrink2(vec2(10.0, 10.0));
    let (a, d, s, r, len) = (p.attack.max(0.001), p.decay.max(0.01), p.sustain, p.release.max(0.01), p.note_length.max(0.02));
    let total = len.max(a) + r * 0.7;
    let level = |t: f32| -> f32 {
        if t < a {
            t / a
        } else if t < len.max(a) {
            s + (1.0 - s) * (-6.9 * (t - a) / d).exp()
        } else {
            let at = if len > a { s + (1.0 - s) * (-6.9 * (len - a) / d).exp() } else { 1.0 };
            at * (-6.9 * (t - len.max(a)) / r).exp()
        }
    };
    // square-root time axis keeps short attacks visible next to long releases
    let x_of = |t: f32| inner.left() + inner.width() * (t / total).sqrt();
    let n = 90;
    let pts: Vec<egui::Pos2> = (0..=n)
        .map(|k| {
            let t = total * (k as f32 / n as f32).powi(2);
            pos2(x_of(t), inner.bottom() - inner.height() * level(t))
        })
        .collect();
    let mut b = Batch::new(1.0 / ui.ctx().pixels_per_point());
    for k in 0..n {
        let (p0, p1) = (pts[k], pts[k + 1]);
        b.quad_cols(
            [p0, p1, pos2(p1.x, inner.bottom()), pos2(p0.x, inner.bottom())],
            [gfx::alpha(accent, 0.28), gfx::alpha(accent, 0.28), gfx::alpha(accent, 0.02), gfx::alpha(accent, 0.02)],
        );
    }
    b.polyline(&pts, 2.0, accent, false);
    b.flush(&painter);
    let off = x_of(len.max(a));
    painter.line_segment([pos2(off, inner.top()), pos2(off, inner.bottom())], Stroke::new(1.0, gfx::alpha(TEXT_3, 0.5)));
    painter.text(pos2(off + 4.0, inner.top()), egui::Align2::LEFT_TOP, "note off", body(10.5), TEXT_3);
}

/// Cached waveform overview for a sample (recomputed only when the sample changes).
fn peaks_cached<'a>(cache: &'a mut Option<(usize, Vec<(f32, f32)>)>, s: &Option<std::sync::Arc<crate::sample::SampleData>>) -> &'a [(f32, f32)] {
    match s {
        Some(s) => {
            let key = std::sync::Arc::as_ptr(s) as usize;
            if cache.as_ref().map(|c| c.0) != Some(key) {
                *cache = Some((key, s.peaks(720)));
            }
            &cache.as_ref().unwrap().1
        }
        None => &[],
    }
}

/// A quiet sub-heading inside a card.
fn section(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(strong(12.5)).color(TEXT_2));
}

fn secs(v: f32) -> String {
    if v < 1.0 {
        format!("{:.0} ms", v * 1000.0)
    } else {
        format!("{v:.2} s")
    }
}

impl PendulumApp {
    /// The instrument-sample editor: load, trim, shape, filter, audition.
    fn sample_editor(&mut self, ui: &mut Ui, acc: Color32, want_dialog: &mut bool, want_path: &mut Option<PathBuf>) {
        let mut audition = false;
        let mut reset = false;
        let now = self.shared.now();
        let has = self.sample.is_some();
        card_with(
            ui,
            "Your sample",
            acc,
            |ui| {
                if has && chip(ui, "Reset edits", false, acc).on_hover_text("Whole file, no fades, filter off").clicked() {
                    reset = true;
                }
            },
            |ui| {
                ui.label(RichText::new(&self.sample_status).font(body(12.0)).color(TEXT_2));
                ui.horizontal_wrapped(|ui| {
                    if action_button(ui, Icon::Folder, if has { "Replace…" } else { "Load sample…" }, !has).clicked() {
                        *want_dialog = true;
                    }
                    if has && action_button(ui, Icon::Play, "Audition", true).on_hover_text("Play the edited sample at its root note").clicked() {
                        audition = true;
                    }
                    if !has {
                        help(ui, "or drop a file on the window");
                    }
                });
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.sample_path_input).hint_text("/path/to/sound.wav").desired_width(ui.available_width() - 64.0));
                    if ui.button("Load").clicked() && !self.sample_path_input.trim().is_empty() {
                        *want_path = Some(PathBuf::from(self.sample_path_input.trim()));
                    }
                });
                let Some(smp) = self.sample.clone() else { return };
                let dur = smp.duration().max(1e-3);
                let se = &mut self.params.sample_edit;

                // ---- trim
                ui.add_space(SP_1);
                section(ui, "Trim");
                let playhead = self.audition_at.and_then(|t0| {
                    let t = (now - t0) as f32 * 2f32.powf(se.fine / 1200.0);
                    let region = (se.end - se.start) * dur;
                    let held = self.params.note_length + self.params.release;
                    if se.looped {
                        if t > held.max(0.3) {
                            return None;
                        }
                        let xf = (se.fade_out / 1000.0).min(region * 0.45);
                        let loop_len = (region - xf).max(1e-3);
                        let x = if t < region { t } else { xf + (t - region) % loop_len };
                        Some(if se.reverse { se.end - x / dur } else { se.start + x / dur })
                    } else if t < region {
                        Some(if se.reverse { se.end - t / dur } else { se.start + t / dur })
                    } else {
                        None
                    }
                });
                if playhead.is_some() {
                    ui.ctx().request_repaint();
                }
                let marks = WaveMarks {
                    fade_in: se.fade_in / 1000.0 / dur,
                    fade_out: se.fade_out / 1000.0 / dur,
                    reverse: se.reverse,
                    looped: se.looped,
                    playhead,
                    window: None,
                    show_envelope: true,
                };
                let peaks = peaks_cached(&mut self.sample_peaks, &self.sample);
                wave_editor(ui, "sample_wave", peaks, &mut se.start, &mut se.end, marks, acc);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let mut s = se.start * dur;
                    let mut e = se.end * dur;
                    ui.label(RichText::new("Start").font(body(12.0)).color(TEXT_2));
                    if ui.add(egui::DragValue::new(&mut s).range(0.0..=dur).speed(dur as f64 / 800.0).max_decimals(3).suffix(" s")).changed() {
                        se.start = (s / dur).min(se.end - 0.004);
                    }
                    ui.label(RichText::new("End").font(body(12.0)).color(TEXT_2));
                    if ui.add(egui::DragValue::new(&mut e).range(0.0..=dur).speed(dur as f64 / 800.0).max_decimals(3).suffix(" s")).changed() {
                        se.end = (e / dur).max(se.start + 0.004);
                    }
                    ui.label(RichText::new(format!("· {} kept", secs((se.end - se.start) * dur))).font(body(12.0)).color(TEXT_3));
                });

                // ---- playback
                ui.add_space(SP_1);
                section(ui, "Playback");
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    if chip(ui, "Reverse", se.reverse, acc).on_hover_text("Play the region backwards").clicked() {
                        se.reverse = !se.reverse;
                    }
                    if chip(ui, "Loop", se.looped, acc).on_hover_text("Repeat the region while a note is held. Raise Sustain in the envelope to hear it.").clicked() {
                        se.looped = !se.looped;
                    }
                    if chip(ui, "Follow notes", se.keytrack, acc).on_hover_text("Off: every hit plays at the sample's own pitch, good for drums and textures").clicked() {
                        se.keytrack = !se.keytrack;
                    }
                });
                knob_row(ui, |ui| {
                    Knob::new("Fade in", &mut se.fade_in, 0.0, 2000.0, 2.0).log().unit("ms").decimals(0).accent(acc).tip("Smooths the start of the region").show(ui);
                    Knob::new(if se.looped { "Crossfade" } else { "Fade out" }, &mut se.fade_out, 0.0, 4000.0, 30.0)
                        .log()
                        .unit("ms")
                        .decimals(0)
                        .accent(acc)
                        .tip(if se.looped { "Blend between the loop's end and its start" } else { "Smooths the end of the region" })
                        .show(ui);
                    Knob::new("Gain", &mut se.gain_db, -36.0, 18.0, 0.0).decimals(1).unit("dB").accent(acc).show(ui);
                    Knob::new("Fine", &mut se.fine, -100.0, 100.0, 0.0).decimals(0).unit("ct").accent(acc).tip("Fine tune").show(ui);
                });
                if se.looped && self.params.sustain < 0.05 {
                    help(ui, "Tip: loops shine with some Sustain in the envelope below.");
                }
                let r = self.params.sample_root;
                slider_row(ui, "Root note", &mut self.params.sample_root, 12..=108, note_name(r), "The note the recording sounds at");
                if let Some((m, cents)) = self.detected {
                    ui.horizontal(|ui| {
                        help(ui, &format!("Detected {} ({:+.0} ct)", note_name(m), cents));
                        if chip(ui, "Use", false, acc).clicked() {
                            self.params.sample_root = m;
                            self.params.sample_edit.fine = -cents.round();
                        }
                    });
                }

                // ---- filter
                let se = &mut self.params.sample_edit;
                ui.add_space(SP_1);
                section(ui, "Filter");
                segmented(
                    ui,
                    &mut se.filter,
                    &[(SampleFilter::Off, "Off"), (SampleFilter::LowPass, "Low-pass"), (SampleFilter::HighPass, "High-pass"), (SampleFilter::BandPass, "Band")],
                );
                if se.filter != SampleFilter::Off {
                    filter_curve(ui, se.filter, se.cutoff, se.resonance, acc);
                    knob_row(ui, |ui| {
                        Knob::new("Cutoff", &mut se.cutoff, 20.0, 20000.0, 4000.0).log().unit("Hz").decimals(0).accent(acc).show(ui);
                        Knob::new("Resonance", &mut se.resonance, 0.0, 1.0, 0.2).percent().accent(acc).show(ui);
                        Knob::new("Env amount", &mut se.filter_env, -4.0, 4.0, 0.0).decimals(1).unit("oct").accent(acc).tip("The note's envelope sweeps the cutoff: positive opens, negative closes").show(ui);
                    });
                }
            },
        );
        if reset {
            self.params.sample_edit = SampleEdit::default();
        }
        if audition {
            self.audition_at = Some(self.shared.now());
            // push the latest edits before the note plays
            self.sync_params();
            let _ = self.tx.send(Command::Audition(self.params.sample_root));
        }
    }

    // ================================================================== SCENES
    pub(crate) fn tab_scenes(&mut self, ui: &mut Ui) {
        let time = self.shared.now();
        let mut pick = None;
        card(ui, "Scenes", ACC_SCENES, |ui| {
            help(ui, "Complete looks and sounds. Click one to start it from unison.");
            ui.add_space(SP_1);
            let scenes = &self.scenes;
            let current = self.current_scene;
            pick = thumb_grid(ui, scenes.len(), 2, 92.0, 22.0, ACC_SCENES, |i, painter, rect| {
                let u = 0.08 + ((time * 0.0035 + i as f64 * 0.017) % 0.32);
                visuals::draw_thumbnail(painter, rect, &scenes[i].1, u, time);
                (scenes[i].0.to_string(), current == Some(i))
            });
        });
        if let Some(i) = pick {
            let p = self.scenes[i].1.clone();
            self.apply_scene(p);
            self.current_scene = Some(i);
            self.notify(format!("Scene: {}", self.scenes[i].0));
        }

        card(ui, "Chance", ACC_SCENES, |ui| {
            ui.horizontal_wrapped(|ui| {
                if action_button(ui, Icon::Dice, "Surprise me", true).on_hover_text("New instrument, scale, drone, motion and look").clicked() {
                    let seed = (self.shared.now() * 1e6) as u64 ^ 0xA5A5_5A5A;
                    let p = scenes::surprise(&self.params, seed);
                    self.apply_scene(p);
                    self.current_scene = None;
                }
                if action_button(ui, Icon::Sparkle, "Shuffle look", false).on_hover_text("Keep the sound, change the visuals (L)").clicked() {
                    self.shuffle_look();
                }
            });
        });

        card(ui, "Your presets", ACC_SCENES, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.preset_name).hint_text("Preset name").desired_width(ui.available_width() - 90.0));
                if action_button(ui, Icon::Save, "Save", false).clicked() {
                    let name: String = self.preset_name.trim().chars().filter(|c| !"/\\:*?\"<>|".contains(*c)).collect();
                    let name = if name.is_empty() { "My preset".to_string() } else { name };
                    let path = presets_dir().join(format!("{name}.json"));
                    let s = serde_json::to_string_pretty(&self.params).unwrap_or_default();
                    let ok = std::fs::create_dir_all(presets_dir()).and_then(|_| std::fs::write(&path, s));
                    match ok {
                        Ok(()) => self.notify(format!("Saved preset “{name}”")),
                        Err(e) => self.notify(format!("Couldn't save: {e}")),
                    }
                    self.user_presets = crate::app::list_presets();
                }
            });
            if self.user_presets.is_empty() {
                help(ui, "Saved presets appear here.");
            } else {
                let mut load: Option<PathBuf> = None;
                for (name, path) in self.user_presets.iter() {
                    let r = ui.add(egui::Button::new(RichText::new(name).color(TEXT)).frame(false).min_size(vec2(ui.available_width(), 26.0)));
                    if r.clicked() {
                        load = Some(path.clone());
                    }
                }
                if let Some(p) = load {
                    self.load_preset_file(&p);
                    self.current_scene = None;
                }
            }
            ui.horizontal_wrapped(|ui| {
                if action_button(ui, Icon::Folder, "Open file…", false).clicked() {
                    self.open_dialog("load_preset");
                }
                if action_button(ui, Icon::Download, "Save as…", false).clicked() {
                    self.open_dialog("save_preset");
                }
            });
            help(ui, &format!("Folder: {}", presets_dir().display()));
        });

        card(ui, "Export audio", ACC_SCENES, |ui| {
            help(ui, "Render a WAV from the synchronized start, including drone and effects.");
            ui.horizontal(|ui| {
                ui.label(RichText::new("Length").color(TEXT_2));
                ui.add(egui::DragValue::new(&mut self.export_seconds).range(1.0..=1800.0).speed(1.0).suffix(" s"));
                if chip(ui, "One cycle", false, ACC_SCENES).clicked() {
                    self.export_seconds = self.params.cycle_seconds().min(1800.0) as f32;
                }
            });
            if let Some(p) = &self.export_progress {
                let v = f32::from_bits(p.load(Ordering::Relaxed));
                ui.add(egui::ProgressBar::new(v).text(format!("Rendering {:.0}%", v * 100.0)));
            } else if action_button(ui, Icon::Download, "Export WAV…", false).clicked() {
                self.open_dialog("export");
            }
        });
    }

    // ================================================================== MOTION
    pub(crate) fn tab_motion(&mut self, ui: &mut Ui) {
        let acc = ACC_MOTION;
        let p = &mut self.params;
        card(ui, "Pendulums", acc, |ui| {
            let n = p.pendulums;
            slider_row(ui, "Pendulums", &mut p.pendulums, 1..=MAX_PENDULUMS, format!("{n}"), "");
            let k = p.base_swings;
            slider_row(ui, "Swings per cycle", &mut p.base_swings, 1..=120, format!("{k}"), "How many swings the slowest pendulum makes before everything realigns");
            let s = p.spread;
            slider_row(ui, "Spread", &mut p.spread, 1..=6, format!("+{s} per pendulum"), "Extra swings for each next pendulum. 1 is the classic pendulum wave.");
            knob_row(ui, |ui| {
                Knob::new("Tempo", &mut p.tempo, 0.5, 120.0, 4.0).log().decimals(1).unit("spm").accent(acc).tip("Swings per minute of the slowest pendulum").show(ui);
                Knob::new("Swing", &mut p.amplitude, 0.1, 1.0, 0.85).percent().accent(acc).tip("How wide the pendulums swing on screen").show(ui);
            });
            let fastest = p.tempo as f64 * p.swings(p.pendulums - 1) / p.base_swings as f64;
            ui.label(
                RichText::new(format!("Full unison every {}  ·  fastest {:.1} swings/min", fmt_time(p.cycle_seconds()), fastest))
                    .font(body(12.0))
                    .color(TEXT_2),
            );
        });

        card(ui, "Collisions", acc, |ui| {
            help(ui, "Where a pendulum has to be to play its note.");
            chips(
                ui,
                &mut p.trigger,
                &[
                    (TriggerMode::BothWalls, "Both walls"),
                    (TriggerMode::LeftWall, "Left wall"),
                    (TriggerMode::RightWall, "Right wall"),
                    (TriggerMode::Center, "Center"),
                    (TriggerMode::WallsAndCenter, "Walls + center"),
                ],
                acc,
            );
        });

        card(ui, "Notes", acc, |ui| {
            combo_row(ui, "Scale", &mut p.scale, &ScaleKind::ALL, |v| v.label());
            ui.label(RichText::new("Root").color(TEXT_2));
            let mut root = p.root as usize;
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                for i in 0..12 {
                    if chip(ui, short_root(i), root == i, acc).clicked() {
                        root = i;
                    }
                }
            });
            p.root = root as i32;
            ui.label(RichText::new("Octave").color(TEXT_2));
            segmented(ui, &mut p.octave, &[(1, "1"), (2, "2"), (3, "3"), (4, "4"), (5, "5"), (6, "6")]);
            combo_row(ui, "Note order", &mut p.note_order, &NoteOrder::ALL, |v| v.label());
            if p.note_order == NoteOrder::Shuffled && chip(ui, "Reshuffle", false, acc).clicked() {
                p.shuffle_seed = p.shuffle_seed.wrapping_mul(747796405).wrapping_add(2891336453);
            }
            ui.label(RichText::new("Tuning").color(TEXT_2));
            segmented(ui, &mut p.tuning, &[(Tuning::Equal, "Equal (12-TET)"), (Tuning::Just, "Just intonation")]);
            let lo = (0..p.pendulums).map(|i| p.midi_note(i)).min().unwrap_or(60);
            let hi = (0..p.pendulums).map(|i| p.midi_note(i)).max().unwrap_or(60);
            ui.label(RichText::new(format!("Range {} – {}", note_name(lo), note_name(hi))).font(body(12.0)).color(TEXT_2));
        });

        card(ui, "Expression", acc, |ui| {
            knob_row(ui, |ui| {
                Knob::new("Chance", &mut p.probability, 0.0, 1.0, 1.0).percent().accent(acc).tip("Chance that a collision plays (the visuals agree)").show(ui);
                Knob::new("Humanize", &mut p.humanize, 0.0, 1.0, 0.25).percent().accent(acc).tip("Random loudness variation").show(ui);
                Knob::new("Tilt", &mut p.velocity_tilt, -1.0, 1.0, 0.35).accent(acc).tip("Positive: high notes softer. Negative: low notes softer.").show(ui);
                Knob::new("A4", &mut p.a4, 415.0, 466.0, 440.0).decimals(1).unit("Hz").accent(acc).tip("Reference pitch").show(ui);
            });
        });

        card(ui, "Mute pendulums", acc, |ui| {
            help(ui, "Lit chips play. You can also click a ball on the canvas.");
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                for i in 0..p.pendulums {
                    let on = !p.muted[i];
                    if chip(ui, &note_name(p.midi_note(i)), on, acc).clicked() {
                        p.muted[i] = !p.muted[i];
                    }
                }
            });
            ui.horizontal(|ui| {
                if chip(ui, "Unmute all", false, acc).clicked() {
                    p.muted.iter_mut().for_each(|m| *m = false);
                }
                if chip(ui, "Invert", false, acc).clicked() {
                    for i in 0..p.pendulums {
                        p.muted[i] = !p.muted[i];
                    }
                }
            });
        });
    }

    // ================================================================== SOUND
    pub(crate) fn tab_sound(&mut self, ui: &mut Ui) {
        let acc = ACC_SOUND;
        let mut want_dialog = false;
        let mut want_path: Option<PathBuf> = None;
        let before = self.params.instrument;
        {
            let cat_now = self.instr_cat;
            let p = &mut self.params;
            let mut cat = if cat_now.is_empty() { p.instrument.category() } else { cat_now };
            card(ui, "Instrument", acc, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    for c in InstrumentKind::CATEGORIES {
                        if chip(ui, c, cat == c, acc).clicked() {
                            cat = c;
                        }
                    }
                });
                ui.add_space(SP_1);
                let items: Vec<(InstrumentKind, &str)> = InstrumentKind::ALL
                    .iter()
                    .copied()
                    .filter(|k| k.category() == cat)
                    .map(|k| (k, k.label()))
                    .collect();
                egui::Frame::new().fill(WELL).corner_radius(CornerRadius::same(R_SM)).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    chips(ui, &mut p.instrument, &items, acc);
                });
                ui.horizontal(|ui| {
                    if icon_button(ui, Icon::ChevronLeft, "Previous instrument", 28.0, false).clicked() {
                        let all = InstrumentKind::ALL;
                        let i = all.iter().position(|k| *k == p.instrument).unwrap_or(0);
                        p.instrument = all[(i + all.len() - 1) % all.len()];
                        cat = p.instrument.category();
                    }
                    if icon_button(ui, Icon::ChevronRight, "Next instrument", 28.0, false).clicked() {
                        let all = InstrumentKind::ALL;
                        let i = all.iter().position(|k| *k == p.instrument).unwrap_or(0);
                        p.instrument = all[(i + 1) % all.len()];
                        cat = p.instrument.category();
                    }
                    ui.label(RichText::new(format!("Playing: {}", p.instrument.label())).font(body(12.5)).color(TEXT));
                });
            });
            self.instr_cat = cat;
        }
        if self.params.instrument != before && !self.lock_envelope {
            self.apply_envelope_defaults();
        }

        if self.instr_cat == "Your sample" || self.params.instrument == InstrumentKind::Sample {
            self.sample_editor(ui, acc, &mut want_dialog, &mut want_path);
        }
        if want_dialog {
            self.open_dialog("sample");
        }
        if let Some(p) = want_path {
            self.load_sample_async(p);
        }

        let lock = &mut self.lock_envelope;
        let p = &mut self.params;
        card(ui, "Tone", acc, |ui| {
            knob_row(ui, |ui| {
                Knob::new("Bright", &mut p.brightness, 0.0, 1.0, 0.7).percent().accent(acc).tip("Tone and filter brightness").show(ui);
                Knob::new("Level", &mut p.voice_volume, 0.0, 1.0, 0.7).percent().accent(acc).tip("Loudness of the pendulum notes").show(ui);
                Knob::new("Width", &mut p.stereo_width, 0.0, 1.0, 0.8).percent().accent(acc).tip("Stereo spread").show(ui);
            });
            combo_row(ui, "Panning", &mut p.pan_mode, &PanMode::ALL, |v| v.label());
            if disclosure(ui, "sound_more", "More") {
                let mv = p.max_voices;
                slider_row(ui, "Max voices", &mut p.max_voices, 8..=crate::engine::VOICE_CAP, format!("{mv}"), "Polyphony limit");
            }
        });

        let mut reset = false;
        card_with(
            ui,
            "Envelope",
            acc,
            |ui| {
                if chip(ui, "Reset", false, acc).on_hover_text("Use this instrument's own envelope").clicked() {
                    reset = true;
                }
            },
            |ui| {
                envelope_graph(ui, p, acc);
                knob_row(ui, |ui| {
                    Knob::new("Attack", &mut p.attack, 0.001, 4.0, 0.003).log().unit("s").accent(acc).show(ui);
                    Knob::new("Decay", &mut p.decay, 0.05, 20.0, 3.5).log().unit("s").decimals(1).accent(acc).show(ui);
                    Knob::new("Sustain", &mut p.sustain, 0.0, 1.0, 0.0).percent().accent(acc).show(ui);
                    Knob::new("Release", &mut p.release, 0.01, 12.0, 1.5).log().unit("s").decimals(1).accent(acc).show(ui);
                    Knob::new("Length", &mut p.note_length, 0.02, 8.0, 0.4).log().unit("s").accent(acc).tip("How long each note is held").show(ui);
                });
                toggle_row(ui, "Keep envelope when switching", lock, "");
            },
        );
        if reset {
            self.apply_envelope_defaults();
        }

        let p = &mut self.params;
        card(ui, "Reverb", acc, |ui| {
            knob_row(ui, |ui| {
                Knob::new("Mix", &mut p.reverb_mix, 0.0, 1.0, 0.45).percent().accent(acc).show(ui);
                Knob::new("Size", &mut p.reverb_size, 0.0, 1.0, 0.85).percent().accent(acc).show(ui);
                Knob::new("Damping", &mut p.reverb_damp, 0.0, 1.0, 0.45).percent().accent(acc).show(ui);
                Knob::new("Width", &mut p.reverb_width, 0.0, 1.0, 1.0).percent().accent(acc).show(ui);
                Knob::new("Pre-delay", &mut p.reverb_predelay, 0.0, 200.0, 30.0).unit("ms").decimals(0).accent(acc).show(ui);
            });
        });
        card(ui, "Echo", acc, |ui| {
            knob_row(ui, |ui| {
                Knob::new("Mix", &mut p.delay_mix, 0.0, 1.0, 0.18).percent().accent(acc).show(ui);
                Knob::new("Time", &mut p.delay_time, 20.0, 2000.0, 420.0).log().unit("ms").decimals(0).accent(acc).show(ui);
                Knob::new("Feedback", &mut p.delay_feedback, 0.0, 0.95, 0.45).percent().accent(acc).show(ui);
                Knob::new("Tone", &mut p.delay_tone, 0.0, 1.0, 0.55).percent().accent(acc).show(ui);
            });
        });
    }

    // ================================================================== DRONE
    pub(crate) fn tab_drone(&mut self, ui: &mut Ui) {
        let acc = ACC_DRONE;
        let mut preset: Option<usize> = None;
        let mut dialog = false;
        let mut path: Option<PathBuf> = None;
        let step = if self.params.drone_progression == DroneProgression::Static {
            0
        } else {
            (self.u_vis.max(0.0) * self.params.drone_change.steps_per_cycle()).floor() as i64
        };
        {
            let p = &mut self.params;
            card_with(
                ui,
                "Drone",
                acc,
                |ui| {
                    switch(ui, &mut p.drone_on).on_hover_text("Drone on/off");
                },
                |ui| {
                    egui::ComboBox::from_id_salt("drone_preset")
                        .selected_text(RichText::new("Choose a drone preset…").color(TEXT_2))
                        .width(ui.available_width() - 4.0)
                        .height(420.0)
                        .show_ui(ui, |ui| {
                            for (i, (name, _)) in scenes::drone_presets().iter().enumerate() {
                                if ui.selectable_label(false, *name).clicked() {
                                    preset = Some(i);
                                }
                            }
                        });
                    knob_row(ui, |ui| {
                        Knob::new("Level", &mut p.drone_volume, 0.0, 1.0, 0.35).percent().accent(acc).show(ui);
                        Knob::new("Fade", &mut p.drone_fade, 0.1, 30.0, 6.0).log().unit("s").decimals(1).accent(acc).tip("Fade time when turned on or off").show(ui);
                        Knob::new("Reverb", &mut p.drone_reverb, 0.0, 1.0, 0.5).percent().accent(acc).tip("Reverb send (50% = same as the notes)").show(ui);
                    });
                },
            );

            card(ui, "Source", acc, |ui| {
                let items: Vec<(DroneTimbre, &str)> = DroneTimbre::ALL.iter().map(|t| (*t, t.label())).collect();
                chips(ui, &mut p.drone_timbre, &items, acc);
                ui.add_space(SP_1);
                help(ui, p.drone_timbre.character_help());
                knob_row(ui, |ui| {
                    Knob::new("Character", &mut p.drone_character, 0.0, 1.0, 0.5).percent().accent(acc).tip(p.drone_timbre.character_help()).show(ui);
                    Knob::new("Detune", &mut p.drone_detune, 0.0, 50.0, 8.0).decimals(1).unit("ct").accent(acc).tip("Spread between unison voices").show(ui);
                    Knob::new("Width", &mut p.drone_width, 0.0, 1.0, 0.7).percent().accent(acc).show(ui);
                    if p.drone_timbre == DroneTimbre::Tanpura {
                        Knob::new("Pluck rate", &mut p.drone_pluck_rate, 0.1, 4.0, 0.8).log().decimals(2).unit("/s").accent(acc).show(ui);
                    }
                });
                let u = p.drone_unison;
                slider_row(ui, "Unison voices", &mut p.drone_unison, 1..=7, format!("{u}"), "");
            });

            card(ui, "Harmony", acc, |ui| {
                combo_row(ui, "Chord", &mut p.drone_chord, DroneChord::ALL, |v| v.label());
                combo_row(ui, "Voicing", &mut p.drone_voicing, DroneVoicing::ALL, |v| v.label());
                ui.label(RichText::new("Octave").color(TEXT_2));
                segmented(ui, &mut p.drone_octave, &[(0, "0"), (1, "1"), (2, "2"), (3, "3"), (4, "4"), (5, "5")]);
                combo_row(ui, "Progression", &mut p.drone_progression, DroneProgression::ALL, |v| v.label());
                if p.drone_progression != DroneProgression::Static {
                    combo_row(ui, "Changes", &mut p.drone_change, DroneChange::ALL, |v| v.label());
                }
                knob_row(ui, |ui| {
                    Knob::new("Glide", &mut p.drone_glide, 0.01, 20.0, 3.0).log().unit("s").decimals(2).accent(acc).tip("How slowly it slides into a new chord").show(ui);
                });
                let degree = p.drone_progression.degree(step);
                let mut st = p.drone_chord.semitones(p.scale, degree);
                st.truncate(crate::drone::MAX_TONES);
                p.drone_voicing.apply(&mut st);
                let tonic = 12 * (p.drone_octave + 1) + p.root;
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Sounding").font(body(12.0)).color(TEXT_2));
                    for s in &st {
                        chip(ui, &note_name(tonic + s), true, acc);
                    }
                });
            });

            card(ui, "Tone & motion", acc, |ui| {
                combo_row(ui, "Filter", &mut p.drone_filter, FilterType::ALL, |v| v.label());
                combo_row(ui, "LFO shape", &mut p.drone_lfo_shape, LfoShape::ALL, |v| v.label());
                knob_row(ui, |ui| {
                    Knob::new("Cutoff", &mut p.drone_tone, 0.0, 1.0, 0.35).percent().accent(acc).show(ui);
                    Knob::new("Resonance", &mut p.drone_resonance, 0.0, 1.0, 0.2).percent().accent(acc).show(ui);
                    Knob::new("LFO depth", &mut p.drone_motion, 0.0, 1.0, 0.3).percent().accent(acc).show(ui);
                    Knob::new("LFO rate", &mut p.drone_motion_rate, 0.005, 4.0, 0.05).log().decimals(3).unit("Hz").accent(acc).show(ui);
                    Knob::new("Sync swell", &mut p.drone_sync_swell, 0.0, 1.0, 0.6).percent().accent(acc).tip("Opens up as the pendulums realign").show(ui);
                });
                if disclosure(ui, "drone_motion_more", "Tremolo, pan and pitch drift") {
                    knob_row(ui, |ui| {
                        Knob::new("Tremolo", &mut p.drone_tremolo, 0.0, 1.0, 0.0).percent().accent(acc).show(ui);
                        Knob::new("Trem rate", &mut p.drone_tremolo_rate, 0.02, 12.0, 0.2).log().decimals(2).unit("Hz").accent(acc).show(ui);
                        Knob::new("Pan drift", &mut p.drone_pan_drift, 0.0, 1.0, 0.3).percent().accent(acc).show(ui);
                        Knob::new("Pan rate", &mut p.drone_pan_rate, 0.005, 2.0, 0.03).log().decimals(3).unit("Hz").accent(acc).show(ui);
                        Knob::new("Pitch drift", &mut p.drone_pitch_drift, 0.0, 40.0, 4.0).decimals(1).unit("ct").accent(acc).show(ui);
                    });
                }
            });

            card(ui, "Layers & effects", acc, |ui| {
                knob_row(ui, |ui| {
                    Knob::new("Sub", &mut p.drone_sub, 0.0, 1.0, 0.3).percent().accent(acc).tip("Sine an octave below").show(ui);
                    Knob::new("Shimmer", &mut p.drone_shimmer, 0.0, 1.0, 0.0).percent().accent(acc).tip("Octaves above every chord tone").show(ui);
                    Knob::new("Air", &mut p.drone_air, 0.0, 1.0, 0.0).percent().accent(acc).tip("Breathy noise").show(ui);
                    Knob::new("Air tone", &mut p.drone_air_tone, 0.0, 1.0, 0.5).percent().accent(acc).show(ui);
                    Knob::new("Drive", &mut p.drone_drive, 0.0, 1.0, 0.0).percent().accent(acc).show(ui);
                    Knob::new("Chorus", &mut p.drone_chorus, 0.0, 1.0, 0.3).percent().accent(acc).show(ui);
                    Knob::new("Duck", &mut p.drone_duck, 0.0, 1.0, 0.0).percent().accent(acc).tip("Dips when a pendulum note plays").show(ui);
                });
            });
        }

        card(ui, "Your sample", acc, |ui| {
            ui.label(RichText::new(&self.drone_sample_status).font(body(12.0)).color(TEXT_2));
            ui.horizontal(|ui| {
                if action_button(ui, Icon::Folder, "Load drone sample…", self.params.drone_timbre == DroneTimbre::Sample).clicked() {
                    dialog = true;
                }
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.drone_path_input).hint_text("/path/to/texture.wav").desired_width(ui.available_width() - 64.0));
                if ui.button("Load").clicked() && !self.drone_path_input.trim().is_empty() {
                    path = Some(PathBuf::from(self.drone_path_input.trim()));
                }
            });
            help(ui, "Anything works: a sung note, a field recording, rain. Up to 5 minutes.");
            if let Some(smp) = self.drone_sample.clone() {
                let dur = smp.duration().max(1e-3);
                let p = &self.params;
                let (a, b) = (p.drone_trim_start, p.drone_trim_end);
                let span = b - a;
                let window = match p.drone_sample_mode {
                    SampleDroneMode::Granular => {
                        let c = a + p.drone_grain_position * span;
                        let half = (p.drone_grain_spray * 0.5 * span).max(p.drone_grain_size / 1000.0 / dur * 0.5);
                        Some(((c - half).max(a), (c + half).min(b)))
                    }
                    SampleDroneMode::Loop => {
                        let ls = a + p.drone_loop_start * span;
                        Some((ls, (ls + p.drone_loop_length * (b - ls)).min(b)))
                    }
                };
                ui.add_space(SP_1);
                section(ui, "Region");
                let peaks = peaks_cached(&mut self.drone_peaks, &self.drone_sample);
                let p = &mut self.params;
                let marks = WaveMarks { window, ..Default::default() };
                wave_editor(ui, "drone_wave", peaks, &mut p.drone_trim_start, &mut p.drone_trim_end, marks, acc);
                help(
                    ui,
                    &format!(
                        "{} of {} in use. The tinted band is where {} play from.",
                        secs((p.drone_trim_end - p.drone_trim_start) * dur),
                        secs(dur),
                        if p.drone_sample_mode == SampleDroneMode::Loop { "the loop and its crossfade" } else { "grains" }
                    ),
                );
                knob_row(ui, |ui| {
                    Knob::new("Gain", &mut p.drone_sample_gain, -36.0, 18.0, 0.0).decimals(1).unit("dB").accent(acc).show(ui);
                    Knob::new("Low cut", &mut p.drone_low_cut, 20.0, 4000.0, 20.0).log().unit("Hz").decimals(0).accent(acc).tip("Removes rumble and handling noise").show(ui);
                    Knob::new("High cut", &mut p.drone_high_cut, 200.0, 20000.0, 20000.0).log().unit("Hz").decimals(0).accent(acc).tip("Softens hiss and harsh highs").show(ui);
                });
            }
            let p = &mut self.params;
            if self.drone_sample.is_some() || p.drone_timbre == DroneTimbre::Sample {
                ui.add_space(SP_1);
                segmented(ui, &mut p.drone_sample_mode, &[(SampleDroneMode::Granular, "Granular cloud"), (SampleDroneMode::Loop, "Crossfaded loop")]);
                toggle_row(ui, "Follow the chord", &mut p.drone_sample_pitched, "Off keeps the sound at its own pitch (good for rain or ocean)");
                if p.drone_sample_pitched {
                    let r = p.drone_sample_root;
                    slider_row(ui, "Sample root", &mut p.drone_sample_root, 12..=108, note_name(r), "");
                    if let Some((m, _)) = self.drone_detected {
                        if chip(ui, &format!("Use detected {}", note_name(m)), false, acc).clicked() {
                            p.drone_sample_root = m;
                        }
                    }
                }
                knob_row(ui, |ui| {
                    if p.drone_timbre != DroneTimbre::Sample {
                        Knob::new("Layer", &mut p.drone_sample_layer, 0.0, 1.0, 0.0).percent().accent(acc).tip("Blend under the synth source").show(ui);
                    }
                    match p.drone_sample_mode {
                        SampleDroneMode::Granular => {
                            Knob::new("Grain", &mut p.drone_grain_size, 10.0, 2000.0, 250.0).log().unit("ms").decimals(0).accent(acc).show(ui);
                            Knob::new("Density", &mut p.drone_grain_density, 0.5, 120.0, 12.0).log().unit("/s").decimals(1).accent(acc).show(ui);
                            Knob::new("Position", &mut p.drone_grain_position, 0.0, 1.0, 0.3).percent().accent(acc).show(ui);
                            Knob::new("Scan", &mut p.drone_grain_scan, -1.0, 1.0, 0.05).decimals(2).accent(acc).tip("File-lengths per minute").show(ui);
                            Knob::new("Spray", &mut p.drone_grain_spray, 0.0, 1.0, 0.15).percent().accent(acc).show(ui);
                            Knob::new("Jitter", &mut p.drone_grain_jitter, 0.0, 100.0, 6.0).unit("ct").decimals(0).accent(acc).show(ui);
                            Knob::new("Reverse", &mut p.drone_grain_reverse, 0.0, 1.0, 0.2).percent().accent(acc).show(ui);
                        }
                        SampleDroneMode::Loop => {
                            Knob::new("Start", &mut p.drone_loop_start, 0.0, 0.98, 0.1).percent().accent(acc).show(ui);
                            Knob::new("Length", &mut p.drone_loop_length, 0.01, 1.0, 0.5).percent().accent(acc).show(ui);
                            Knob::new("Crossfade", &mut p.drone_loop_xfade, 0.0, 1.0, 0.3).percent().accent(acc).show(ui);
                        }
                    }
                });
                if p.drone_timbre != DroneTimbre::Sample && chip(ui, "Use as the main source", false, acc).clicked() {
                    p.drone_timbre = DroneTimbre::Sample;
                }
            }
        });
        if dialog {
            self.open_dialog("drone_sample");
        }
        if let Some(p) = path {
            self.load_drone_sample_async(p);
        }
        if let Some(i) = preset {
            let f = scenes::drone_presets()[i].1;
            f(&mut self.params);
            self.notify(format!("Drone: {}", scenes::drone_presets()[i].0));
        }
    }

    // ================================================================== VISUALS
    pub(crate) fn tab_visuals(&mut self, ui: &mut Ui) {
        let acc = ACC_VIS;
        let time = self.shared.now();
        let u = self.u_vis;
        let mut chosen: Option<usize> = None;
        card(ui, "Visual", acc, |ui| {
            let base = &self.params;
            let cur = base.visual;
            chosen = thumb_grid(ui, VisualPreset::ALL.len(), 3, 62.0, 34.0, acc, |i, painter, rect| {
                let v = VisualPreset::ALL[i];
                let mut p = base.clone();
                p.visual = v;
                p.kaleidoscope = 1;
                p.zoom = 1.0;
                visuals::draw_thumbnail(painter, rect, &p, u.max(0.0).fract().max(0.06), time);
                (v.label().to_string(), v == cur)
            });
        });
        if let Some(i) = chosen {
            self.params.visual = VisualPreset::ALL[i];
        }

        let mut pal_pick: Option<usize> = None;
        card(ui, "Color", acc, |ui| {
            let cur = self.params.palette;
            let w = ui.available_width();
            let cols = 2;
            let gap = 8.0;
            let cw = (w - gap) / cols as f32;
            for row in 0..Palette::ALL.len().div_ceil(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for c in 0..cols {
                        let i = row * cols + c;
                        if i >= Palette::ALL.len() {
                            break;
                        }
                        let pal = Palette::ALL[i];
                        let (rect, resp) = ui.allocate_exact_size(vec2(cw, 40.0), Sense::click());
                        let (stops, top, _) = visuals::palette_swatch(pal);
                        let painter = ui.painter();
                        let sw = Rect::from_min_size(rect.min, vec2(cw, 18.0));
                        painter.rect_filled(sw, CornerRadius::same(4), top);
                        let mut b = Batch::new(1.0 / ui.ctx().pixels_per_point());
                        let n = stops.len().max(2);
                        let inner = sw.shrink2(vec2(5.0, 5.0));
                        for k in 0..n - 1 {
                            let x0 = inner.left() + inner.width() * k as f32 / (n - 1) as f32;
                            let x1 = inner.left() + inner.width() * (k + 1) as f32 / (n - 1) as f32;
                            b.quad_cols(
                                [pos2(x0, inner.top()), pos2(x1, inner.top()), pos2(x1, inner.bottom()), pos2(x0, inner.bottom())],
                                [stops[k], stops[k + 1], stops[k + 1], stops[k]],
                            );
                        }
                        b.flush(painter);
                        let sel = cur == pal;
                        painter.rect_stroke(
                            sw,
                            CornerRadius::same(4),
                            if sel { Stroke::new(2.0, acc) } else if resp.hovered() { Stroke::new(1.0, TEXT_3) } else { Stroke::new(1.0, CARD_BORDER) },
                            StrokeKind::Outside,
                        );
                        painter.text(
                            pos2(rect.left() + 1.0, sw.bottom() + 4.0),
                            egui::Align2::LEFT_TOP,
                            pal.label(),
                            if sel { strong(11.5) } else { body(11.5) },
                            if sel { TEXT } else { TEXT_2 },
                        );
                        focus_ring(ui, &resp, 4);
                        if resp.clicked() {
                            pal_pick = Some(i);
                        }
                    }
                });
            }
            ui.add_space(SP_1);
            combo_row(ui, "Color mode", &mut self.params.color_mode, ColorMode::ALL, |v| v.label());
        });
        if let Some(i) = pal_pick {
            self.params.palette = Palette::ALL[i];
        }

        let mut bg_pick: Option<usize> = None;
        card(ui, "Background", acc, |ui| {
            let base = &self.params;
            let cur = base.background;
            bg_pick = thumb_grid(ui, Background::ALL.len(), 3, 46.0, 22.0, acc, |i, painter, rect| {
                let mut p = base.clone();
                p.background = Background::ALL[i];
                visuals::draw_background_preview(painter, rect, &p, time);
                (Background::ALL[i].label().to_string(), Background::ALL[i] == cur)
            });
            let p = &mut self.params;
            knob_row(ui, |ui| {
                Knob::new("Motion", &mut p.bg_motion, 0.0, 1.0, 0.35).percent().accent(acc).tip("Background animation speed").show(ui);
                Knob::new("Dust", &mut p.dust, 0.0, 1.0, 0.35).percent().accent(acc).show(ui);
                Knob::new("Vignette", &mut p.vignette, 0.0, 1.0, 0.5).percent().accent(acc).show(ui);
                Knob::new("Audio react", &mut p.audio_react, 0.0, 1.0, 0.35).percent().accent(acc).tip("Glows pulse with the music").show(ui);
            });
        });
        if let Some(i) = bg_pick {
            self.params.background = Background::ALL[i];
        }

        let mut shape_pick: Option<BallShape> = None;
        card(ui, "Balls", acc, |ui| {
            let base = self.params.clone();
            let pal = visuals::palette_swatch(base.palette).0;
            let col = pal[pal.len() / 2];
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                for shape in BallShape::ALL {
                    let (rect, resp) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::click());
                    let sel = base.ball_shape == *shape;
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, CornerRadius::same(R_SM), if sel { gfx::alpha(acc, 0.16) } else if resp.hovered() { HOVER } else { WELL });
                    let mut p = base.clone();
                    p.ball_shape = *shape;
                    p.glow = 0.3;
                    visuals::draw_ball_preview(&painter, rect, &p, col, time);
                    if sel {
                        painter.rect_stroke(rect, CornerRadius::same(R_SM), Stroke::new(1.5, acc), StrokeKind::Inside);
                    }
                    focus_ring(ui, &resp, R_SM);
                    if resp.on_hover_text(shape.label()).clicked() {
                        shape_pick = Some(*shape);
                    }
                }
            });
            let p = &mut self.params;
            let styles: Vec<(BallStyle, &str)> = BallStyle::ALL.iter().map(|s| (*s, s.label())).collect();
            chips(ui, &mut p.ball_style, &styles, acc);
            knob_row(ui, |ui| {
                Knob::new("Size", &mut p.ball_size, 0.3, 3.0, 1.0).decimals(2).unit("x").accent(acc).show(ui);
                Knob::new("Glow", &mut p.glow, 0.0, 1.0, 0.6).percent().accent(acc).show(ui);
                Knob::new("Flash", &mut p.flash, 0.0, 1.0, 0.6).percent().accent(acc).tip("How long a ball lights up after its collision").show(ui);
                Knob::new("Spin", &mut p.shape_spin, -2.0, 2.0, 0.0).decimals(2).accent(acc).tip("Shapes rotate with the swing").show(ui);
            });
        });
        if let Some(s) = shape_pick {
            self.params.ball_shape = s;
        }

        let p = &mut self.params;
        card(ui, "Trails", acc, |ui| {
            let styles: Vec<(TrailStyle, &str)> = TrailStyle::ALL.iter().map(|s| (*s, s.label())).collect();
            chips(ui, &mut p.trail_style, &styles, acc);
            knob_row(ui, |ui| {
                Knob::new("Length", &mut p.trail, 0.0, 1.0, 0.45).percent().accent(acc).tip("1 = one full swing of the fastest pendulum").show(ui);
                Knob::new("Swing", &mut p.amplitude, 0.1, 1.0, 0.85).percent().accent(acc).show(ui);
            });
        });

        card(ui, "Effects", acc, |ui| {
            knob_row(ui, |ui| {
                Knob::new("Sparkles", &mut p.sparkles, 0.0, 1.0, 0.4).percent().accent(acc).tip("A burst on every collision").show(ui);
                Knob::new("Lifetime", &mut p.sparkle_life, 0.0, 1.0, 0.5).percent().accent(acc).show(ui);
                Knob::new("Gravity", &mut p.sparkle_gravity, -1.0, 1.0, 0.15).decimals(2).accent(acc).tip("Negative values float up like embers").show(ui);
                Knob::new("Shockwave", &mut p.shockwaves, 0.0, 1.0, 0.35).percent().accent(acc).show(ui);
                Knob::new("Flares", &mut p.flares, 0.0, 1.0, 0.25).percent().accent(acc).show(ui);
            });
            toggle_row(ui, "Unison burst", &mut p.unison_burst, "Light wave and rings every time the pendulums realign");
            combo_row(ui, "Connections", &mut p.connections, Connections::ALL, |v| v.label());
            if p.connections != Connections::None {
                knob_row(ui, |ui| {
                    Knob::new("Strength", &mut p.connection_amount, 0.0, 1.0, 0.4).percent().accent(acc).show(ui);
                });
            }
        });

        card(ui, "Camera", acc, |ui| {
            knob_row(ui, |ui| {
                Knob::new("Zoom", &mut p.zoom, 0.3, 3.0, 1.0).log().decimals(2).unit("x").accent(acc).show(ui);
                Knob::new("Breathe", &mut p.breathe, 0.0, 1.0, 0.3).percent().accent(acc).tip("Eases closer as the pendulums align").show(ui);
                Knob::new("Rotate", &mut p.rotation, -180.0, 180.0, 0.0).decimals(0).unit("deg").accent(acc).show(ui);
                Knob::new("Spin", &mut p.auto_rotate, -30.0, 30.0, 0.0).decimals(1).unit("deg/s").accent(acc).tip("Continuous rotation (off in Calm mode)").show(ui);
            });
            let k = p.kaleidoscope;
            slider_row(ui, "Kaleidoscope", &mut p.kaleidoscope, 1..=12, if k == 1 { "off".into() } else { format!("{k}×") }, "");
            if p.kaleidoscope > 1 {
                toggle_row(ui, "Mirror alternate copies", &mut p.mirror, "");
            }
            if matches!(p.visual, VisualPreset::Mandala) {
                let s = p.polygon_sides;
                slider_row(ui, "Sides / symmetry", &mut p.polygon_sides, 3..=12, format!("{s}"), "");
            }
        });

        card(ui, "Display", acc, |ui| {
            combo_row(ui, "At each unison", &mut p.auto_change, AutoChange::ALL, |v| v.label());
            toggle_row(ui, "Guides", &mut p.show_guides, "Arcs, walls and tracks behind the balls");
            toggle_row(ui, "Note labels", &mut p.show_labels, "");
        });
    }

    // ================================================================== SETTINGS
    /// Streamer mode: a new look every few minutes while the music carries on untouched.
    fn streamer_card(&mut self, ui: &mut Ui) {
        let acc = VIOLET;
        let mut skip = false;
        let was_on = self.params.streamer;
        let remaining = self.streamer_remaining();
        let no_presets = self.user_presets.is_empty();
        let name = self.streamer.name.clone();
        let mut on = was_on;
        let p = &mut self.params;
        card_with(
            ui,
            "Streamer mode",
            acc,
            |ui| {
                switch(ui, &mut on).on_hover_text("Streamer mode on/off");
            },
            |ui| {
                help(ui, "Changes the look on a timer with a slow crossfade. Only the visuals change: the music carries on exactly as it is.");
                ui.add_space(SP_1);
                let m = p.streamer_minutes.round() as u32;
                slider_row_log(
                    ui,
                    "Change every",
                    &mut p.streamer_minutes,
                    1.0..=120.0,
                    if m == 1 { "1 minute".into() } else if m < 60 || m % 60 != 0 { format!("{m} minutes") } else if m == 60 { "1 hour".into() } else { "2 hours".into() },
                    "From 1 minute to 2 hours. The timer only runs while the music plays.",
                );
                p.streamer_minutes = p.streamer_minutes.round().clamp(1.0, 120.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    for v in [1.0f32, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0] {
                        let label = if v >= 60.0 { format!("{} h", v / 60.0) } else { format!("{v} min") };
                        if chip(ui, &label, p.streamer_minutes == v, acc).clicked() {
                            p.streamer_minutes = v;
                        }
                    }
                });
                ui.add_space(SP_1);
                combo_row(ui, "Next look from", &mut p.streamer_source, StreamerSource::ALL, |v| v.label());
                help(
                    ui,
                    match p.streamer_source {
                        StreamerSource::Scenes => "Steps through the looks of the factory scenes, one after another.",
                        StreamerSource::ScenesShuffled => "The factory scenes' looks in a new random order each round, with no repeats.",
                        StreamerSource::Presets if no_presets => "You have no saved presets yet, so the factory scene looks are used.",
                        StreamerSource::Presets => "Steps through the looks of your saved presets.",
                        StreamerSource::Visuals => "Keeps your colors and effects and moves on to the next visual.",
                        StreamerSource::Random => "A freshly shuffled look every time: visual, palette, background, balls and effects.",
                    },
                );
                knob_row(ui, |ui| {
                    Knob::new("Crossfade", &mut p.streamer_fade, 0.5, 30.0, 8.0)
                        .log()
                        .unit("s")
                        .decimals(1)
                        .accent(acc)
                        .tip("How long one look takes to melt into the next")
                        .show(ui);
                });
                toggle_row(ui, "Wait for the next unison", &mut p.streamer_on_unison, "Times each change to the moment the pendulums realign. This can add up to one cycle.");
                ui.add_space(SP_1);
                if was_on {
                    let status = match remaining {
                        Some(s) => format!("Next look in {}", fmt_time(s)),
                        None => "Next look at the coming unison".to_string(),
                    };
                    let status = if name.is_empty() { status } else { format!("{status}  ·  now showing {name}") };
                    ui.label(RichText::new(status).font(body(12.0)).color(TEXT_2));
                }
                if action_button(ui, Icon::Sparkle, "Next look now", was_on).on_hover_text("Crossfade to the next look right away (N)").clicked() {
                    skip = true;
                }
                help(ui, "Tip: press H for clean view. The controls and the mouse pointer fade away when the mouse rests.");
            },
        );
        self.params.streamer = on;
        if self.params.streamer && !was_on {
            self.streamer.elapsed = 0.0;
            self.streamer.pending = false;
            self.notify(format!("Streamer mode on: a new look every {}", fmt_time(self.params.streamer_minutes as f64 * 60.0)));
        }
        if skip {
            self.next_look();
        }
    }

    pub(crate) fn tab_settings(&mut self, ui: &mut Ui) {
        self.streamer_card(ui);
        let acc = TEXT_2;
        let p = &mut self.params;
        card(ui, "Display", BLUE, |ui| {
            ui.label(RichText::new("Interface size").color(TEXT_2));
            segmented(ui, &mut p.ui_scale, &[(0.9, "90%"), (1.0, "100%"), (1.15, "115%"), (1.3, "130%")]);
            ui.add_space(SP_1);
            toggle_row(ui, "Calm mode", &mut p.calm, "Softer flashes, no full-screen flash, no camera motion. Recommended if you're sensitive to flashing light.");
            toggle_row(ui, "Launch intro", &mut p.show_intro, "");
            toggle_row(ui, "Logo in clean view", &mut p.show_watermark, "A faint mark in the corner while the controls are hidden");
            toggle_row(ui, "Stats overlay", &mut p.show_hud, "Frame rate, voices and latency in the corner");
        });

        card(ui, "Audio", TEAL, |ui| {
            if let Some(err) = &self.audio_error {
                ui.label(RichText::new(format!("No audio output: {err}")).font(body(12.5)).color(WARN));
                help(ui, "Visuals keep running. Check your output device (on Linux: pipewire-alsa or pulseaudio-alsa), then restart the app.");
            } else if let Some(a) = &self.audio {
                ui.label(RichText::new(a.device_name.clone()).color(TEXT));
                help(
                    ui,
                    &format!("{} Hz · latency ≈ {:.0} ms (compensated)", a.sample_rate, Shared::load_f32(&self.shared.latency_ms)),
                );
            }
            let off = p.av_offset_ms;
            slider_row(ui, "Picture offset", &mut p.av_offset_ms, -200.0..=200.0, format!("{off:+.0} ms"), "Nudge if the visuals look early (+) or late (−) on your system");
            ui.horizontal(|ui| {
                ui.label(RichText::new("Dropped audio files go to").color(TEXT_2));
            });
            segmented(ui, &mut self.drop_to_drone, &[(false, "Instrument"), (true, "Drone")]);
            if action_button(ui, Icon::Silence, "Silence all notes", false).clicked() {
                let _ = self.tx.send(Command::AllNotesOff);
            }
        });

        card(ui, "Keyboard", VIOLET, |ui| {
            let rows: [(&[&str], &str); 11] = [
                (&["Space"], "Play / pause"),
                (&["R"], "Restart in sync"),
                (&["H"], "Hide / show controls"),
                (&["F"], "Fullscreen (Esc leaves)"),
                (&["1", "–", "6"], "Switch tab"),
                (&["←", "→"], "Previous / next visual"),
                (&["P"], "Next palette"),
                (&["B"], "Next background"),
                (&["L"], "Shuffle the look"),
                (&["N"], "Next look (streamer mode)"),
                (&["Tab"], "Move between controls"),
            ];
            for (keys, what) in rows {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let (r, _) = ui.allocate_exact_size(vec2(96.0, 22.0), Sense::hover());
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::left_to_right(egui::Align::Center)));
                    child.spacing_mut().item_spacing.x = 4.0;
                    for k in keys {
                        if *k == "–" {
                            child.label(RichText::new("–").color(TEXT_3));
                        } else {
                            kbd(&mut child, k);
                        }
                    }
                    ui.label(RichText::new(what).color(TEXT_2));
                });
            }
            help(ui, "A focused knob follows the arrow keys (Shift for fine steps). Click a ball on the canvas to mute it; double-click the canvas to hide the controls.");
        });

        card(ui, "About", acc, |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                let mut b = Batch::new(1.0 / ui.ctx().pixels_per_point());
                crate::brand::draw_mark(&mut b, r.min, 44.0, 1.0, 1.0, None);
                b.flush(ui.painter());
                ui.vertical(|ui| {
                    ui.label(RichText::new(crate::brand::wordmark()).font(brand_font(13.0)).extra_letter_spacing(3.0).color(TEXT));
                    ui.label(RichText::new(format!("Version {}", crate::brand::VERSION)).font(body(12.0)).color(TEXT_3));
                });
            });
            ui.hyperlink_to("github.com/d3isui/pendulum-drift", crate::brand::REPO_URL);
        });
    }
}
