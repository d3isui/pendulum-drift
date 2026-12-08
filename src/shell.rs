//! The application shell: a full-bleed canvas with the controls floating above it on glass.
//!
//!   ┌──────┬───────────────────┐
//!   │ rail │  tab content      │        (sidebar slides away with H)
//!   │      │  cards…           │
//!   └──────┴───────────────────┘   ╭──────── playback bar ────────╮
//!                                   ╰──────────────────────────────╯
//! The visuals fill the whole window; the scene centres itself in the area the sidebar leaves free.

use egui::{
    pos2, vec2, Align, Align2, Area, Color32, CornerRadius, Id, LayerId, Layout, Margin, Order, Rect,
    RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2, ViewportCommand,
};

use crate::app::{fmt_time, PendulumApp, Tab};
use crate::audio_out::Shared;
use crate::brand;
use crate::gfx::{self, Batch};
use crate::icons::{self, Icon};
use crate::params::*;
use crate::theme::*;
use crate::ui_kit::*;
use crate::visuals::{self, VisFrame};

impl eframe::App for PendulumApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if (self.applied_scale - self.params.ui_scale).abs() > 1e-3 {
            ctx.set_zoom_factor(self.params.ui_scale);
            self.applied_scale = self.params.ui_scale;
        }
        self.poll_jobs();
        self.handle_keys(&ctx);
        self.handle_drops(&ctx);
        if let Ok(mut e) = self.shared.error.lock() {
            if let Some(msg) = e.take() {
                self.toast = Some((msg, self.shared.now()));
            }
        }
        self.update_clock();
        if self.gallery_step(&ctx) {
            return;
        }

        let now = self.shared.now();
        if let Some(p) = ctx.input(|i| i.pointer.hover_pos()).filter(|_| self.gallery.is_none()) {
            if self.last_pointer.map(|q| (q - p).length() > 2.0).unwrap_or(true) {
                self.last_pointer_move = now;
            }
            self.last_pointer = Some(p);
        }

        let full = ctx.content_rect();
        let t = ctx.animate_bool_with_time(Id::unique("sidebar_open"), self.show_panel, 0.26);
        let ease = t * t * (3.0 - 2.0 * t);
        let inset = (SIDEBAR_W + 2.0 * SP_3) * ease;
        let scene = Rect::from_min_max(pos2(full.left() + inset, full.top()), full.max);

        self.canvas(ui, &ctx, full, scene);
        if ease > 0.002 {
            self.sidebar(&ctx, full, ease);
        }
        self.transport(&ctx, full, scene);
        self.overlays(&ctx, full, scene);
        if self.about_open {
            self.about_window(&ctx);
        }
        self.sync_params();
        ctx.request_repaint();
    }
}

impl PendulumApp {
    /// Advances the screenshot gallery (developer tool). Returns true once it has finished.
    fn gallery_step(&mut self, ctx: &egui::Context) -> bool {
        use std::sync::atomic::Ordering;
        let Some(g) = self.gallery.as_mut() else { return false };
        if g.idx >= g.items.len() {
            if g.pending.load(Ordering::SeqCst) == 0 {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            ctx.request_repaint();
            return true;
        }
        let (name, p, u) = g.items[g.idx].clone();
        self.params = p;
        self.u_vis = u;
        if g.frame == 2 {
            let path = g.dir.join(format!("{name}.ppm"));
            let pending = g.pending.clone();
            pending.fetch_add(1, Ordering::SeqCst);
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| {
                let mut out = format!("P6\n{} {}\n255\n", img.size[0], img.size[1]).into_bytes();
                out.reserve(img.pixels.len() * 3);
                for px in &img.pixels {
                    out.extend_from_slice(&[px.r(), px.g(), px.b()]);
                }
                let _ = std::fs::write(&path, out);
                pending.fetch_sub(1, Ordering::SeqCst);
            })));
        }
        g.frame += 1;
        if g.frame >= 5 {
            g.frame = 0;
            g.idx += 1;
        }
        false
    }

    // ------------------------------------------------------------------ canvas
    fn canvas(&mut self, ui: &mut Ui, ctx: &egui::Context, full: Rect, scene: Rect) {
        let painter = ctx.layer_painter(LayerId::background());
        let key = (self.params.pendulums, self.params.note_order, self.params.shuffle_seed);
        if key != self.note_key || self.note_pos.len() != self.params.pendulums {
            self.note_pos = self.params.note_positions();
            self.note_key = key;
        }
        let sync = if self.audio.is_some() {
            Shared::load_f32(&self.shared.sync)
        } else {
            visuals::sync_at(&self.params, self.u_vis)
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
            rect: scene,
            note_pos: &self.note_pos,
            sync,
            time: self.shared.now(),
            level,
            spin: if self.params.calm { 0.0 } else { self.spin },
            bg_rect: full,
            quality: 1.0,
            calm: self.params.calm,
        };
        // streamer mode: the outgoing look stays underneath while the new one fades in over it
        let fade = self.streamer.fade.as_ref().map(|(from, start)| {
            let t = ((frame.time - start) / self.params.streamer_fade.max(0.1) as f64).clamp(0.0, 1.0) as f32;
            (from, t * t * (3.0 - 2.0 * t))
        });
        let hits = if let Some((from, t)) = fade {
            let mut old = self.params.clone();
            old.copy_look(from);
            visuals::draw(&painter, &VisFrame { p: &old, quality: 0.7, ..frame });
            let mut over = painter.clone();
            over.set_opacity(t);
            visuals::draw(&over, &VisFrame { quality: 0.7 + 0.3 * t, ..frame })
        } else {
            visuals::draw(&painter, &frame)
        };

        let resp = ui.interact(scene, Id::unique("canvas"), Sense::click());
        if resp.clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                if let Some(h) = hits
                    .iter()
                    .filter(|h| (h.pos - pos).length() < h.radius * 2.2)
                    .min_by(|a, b| (a.pos - pos).length().partial_cmp(&(b.pos - pos).length()).unwrap())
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
    }

    // ------------------------------------------------------------------ sidebar
    fn sidebar(&mut self, ctx: &egui::Context, full: Rect, ease: f32) {
        let h = full.height() - 2.0 * SP_3;
        let x = full.left() + SP_3 - (1.0 - ease) * (SIDEBAR_W + 2.0 * SP_3);
        Area::new(Id::unique("sidebar"))
            .fixed_pos(pos2(x, full.top() + SP_3))
            .order(Order::Middle)
            .show(ctx, |ui| {
                ui.multiply_opacity(ease.max(0.2));
                floating_frame(0.86).show(ui, |ui| {
                    ui.set_width(SIDEBAR_W);
                    ui.set_height(h);
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                        self.rail(ui, h);
                        let (div, _) = ui.allocate_exact_size(vec2(1.0, h), Sense::hover());
                        ui.painter().rect_filled(div, 0.0, HAIRLINE);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing = vec2(SP_2, SP_2);
                            ui.set_width(SIDEBAR_W - RAIL_W - 1.0);
                            ui.set_height(h);
                            self.tab_content(ui);
                        });
                    });
                });
            });
    }

    fn rail(&mut self, ui: &mut Ui, h: f32) {
        ui.vertical(|ui| {
            ui.set_width(RAIL_W);
            ui.set_height(h);
            ui.add_space(SP_3);
            let (r, resp) = ui.allocate_exact_size(vec2(RAIL_W, 44.0), Sense::click());
            let mut b = Batch::new(1.0 / ui.ctx().pixels_per_point());
            let s = 30.0;
            brand::draw_mark(&mut b, r.center() - Vec2::splat(s / 2.0), s, if resp.hovered() { 1.0 } else { 0.85 }, 1.0, None);
            b.flush(ui.painter());
            focus_ring(ui, &resp, R_SM);
            if resp.on_hover_text("About Pendulum Drift").clicked() {
                self.about_open = !self.about_open;
            }
            ui.add_space(SP_3);
            for (k, tab) in Tab::MAIN.iter().enumerate() {
                self.rail_item(ui, *tab, k + 1);
            }
            let rest = ui.available_height() - 60.0 - SP_3;
            if rest > 0.0 {
                ui.add_space(rest);
            }
            self.rail_item(ui, Tab::Settings, 6);
        });
    }

    fn rail_item(&mut self, ui: &mut Ui, tab: Tab, key: usize) {
        let (rect, resp) = ui.allocate_exact_size(vec2(RAIL_W, 58.0), Sense::click());
        let active = self.tab == tab;
        let acc = tab_accent(tab.index());
        let p = ui.painter();
        let inner = rect.shrink2(vec2(6.0, 3.0));
        if active {
            p.rect_filled(inner, CornerRadius::same(R_MD), gfx::alpha(acc, 0.13));
            p.rect_filled(
                Rect::from_min_size(pos2(rect.left() + 1.0, inner.top() + 12.0), vec2(3.0, inner.height() - 24.0)),
                CornerRadius::same(2),
                acc,
            );
        } else if resp.hovered() {
            p.rect_filled(inner, CornerRadius::same(R_MD), HOVER);
        }
        let col = if active { acc } else if resp.hovered() { TEXT } else { TEXT_2 };
        icons::paint(p, tab.icon(), Rect::from_center_size(pos2(rect.center().x, rect.top() + 22.0), Vec2::splat(20.0)), col);
        p.text(
            pos2(rect.center().x, rect.top() + 39.0),
            Align2::CENTER_TOP,
            tab.label(),
            if active { strong(10.5) } else { body(10.5) },
            if active { TEXT } else { TEXT_2 },
        );
        focus_ring(ui, &resp, R_MD);
        if resp.on_hover_text(format!("{}  ({})", tab.label(), key)).clicked() {
            self.tab = tab;
        }
    }

    fn tab_content(&mut self, ui: &mut Ui) {
        ui.add_space(SP_4);
        ui.horizontal(|ui| {
            ui.add_space(SP_4);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width() - 48.0);
                ui.label(RichText::new(self.tab.label()).font(strong(19.0)).color(TEXT));
                ui.label(RichText::new(self.tab.subtitle()).font(body(12.0)).color(TEXT_3));
            });
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                ui.add_space(SP_2);
                if icon_button(ui, Icon::ChevronLeft, "Hide controls (H)", 30.0, false).clicked() {
                    self.show_panel = false;
                }
            });
        });
        ui.add_space(SP_3);
        let tab = self.tab;
        ScrollArea::vertical()
            .id_salt(("tab", tab.index()))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::new()
                    .inner_margin(Margin { left: 14, right: 14, top: 0, bottom: 16 })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        match tab {
                            Tab::Scenes => self.tab_scenes(ui),
                            Tab::Motion => self.tab_motion(ui),
                            Tab::Sound => self.tab_sound(ui),
                            Tab::Drone => self.tab_drone(ui),
                            Tab::Visuals => self.tab_visuals(ui),
                            Tab::Settings => self.tab_settings(ui),
                        }
                    });
            });
    }

    // ------------------------------------------------------------------ playback bar
    fn transport(&mut self, ctx: &egui::Context, full: Rect, scene: Rect) {
        let now = self.shared.now();
        let idle = now - self.last_pointer_move;
        let visible = self.show_panel || idle < 2.5 || !self.playing;
        if !visible && idle > 3.0 && self.gallery.is_none() {
            // clean view and a resting mouse: hide the pointer too, so nothing sits over the picture
            ctx.set_cursor_icon(egui::CursorIcon::None);
        }
        let t = ctx.animate_bool_with_time(Id::unique("transport_vis"), visible, if visible { 0.18 } else { 0.7 });
        if t < 0.01 {
            // controls hidden and idle: just a hairline of progress along the bottom
            if self.params.show_watermark || self.params.show_hud {
                let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("hairline")));
                let frac = self.cycle_frac();
                let y = full.bottom() - 2.0;
                p.line_segment([pos2(scene.left(), y), pos2(scene.right(), y)], Stroke::new(2.0, gfx::alpha(Color32::WHITE, 0.05)));
                p.line_segment(
                    [pos2(scene.left(), y), pos2(scene.left() + scene.width() * frac, y)],
                    Stroke::new(2.0, gfx::alpha(BLUE, 0.35)),
                );
            }
            return;
        }
        let w = (scene.width() - 2.0 * SP_4).clamp(420.0, 820.0);
        let bar_h = 64.0;
        let pos = pos2(scene.center().x - w / 2.0, full.bottom() - bar_h - SP_3 + (1.0 - t) * 24.0);
        Area::new(Id::unique("transport"))
            .fixed_pos(pos)
            .order(Order::Middle)
            .show(ctx, |ui| {
                ui.multiply_opacity(t);
                floating_frame(0.84).inner_margin(Margin::symmetric(12, 10)).show(ui, |ui| {
                    ui.set_width(w - 24.0);
                    ui.set_height(bar_h - 20.0);
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
                        self.play_button(ui);
                        if icon_button(ui, Icon::Restart, "Restart in sync (R)", 34.0, false).clicked() {
                            self.restart();
                        }
                        ui.add_space(SP_2);
                        let right_w = 300.0;
                        let prog_w = (ui.available_width() - right_w).max(140.0);
                        self.progress_block(ui, prog_w);
                        ui.add_space(SP_3);
                        self.volume_control(ui);
                        ui.add_space(SP_1);
                        if icon_button(ui, Icon::Dice, "Surprise me: new sound and look", 34.0, false).clicked() {
                            let seed = (self.shared.now() * 1e6) as u64 ^ 0xA5A5_5A5A;
                            let p = crate::scenes::surprise(&self.params, seed);
                            self.apply_scene(p);
                            self.current_scene = None;
                        }
                        if icon_button(ui, Icon::Sparkle, "Shuffle the look (L)", 34.0, false).clicked() {
                            self.shuffle_look();
                        }
                        let hide_icon = if self.show_panel { Icon::EyeOff } else { Icon::Eye };
                        let hide_tip = if self.show_panel { "Hide controls (H)" } else { "Show controls (H)" };
                        if icon_button(ui, hide_icon, hide_tip, 34.0, false).clicked() {
                            self.show_panel = !self.show_panel;
                        }
                        let fs_icon = if self.fullscreen { Icon::Shrink } else { Icon::Expand };
                        if icon_button(ui, fs_icon, "Fullscreen (F)", 34.0, self.fullscreen).clicked() {
                            self.fullscreen = !self.fullscreen;
                            ui.ctx().send_viewport_cmd(ViewportCommand::Fullscreen(self.fullscreen));
                        }
                    });
                });
            });
    }

    fn cycle_frac(&self) -> f32 {
        let u = self.u_vis.max(0.0);
        (u - u.floor()) as f32
    }

    fn play_button(&mut self, ui: &mut Ui) {
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::click());
        let p = ui.painter();
        let mut b = Batch::new(1.0 / ui.ctx().pixels_per_point());
        let c = rect.center();
        let hover = resp.hovered();
        b.glow(c, 34.0, BLUE, if hover { 0.35 } else { 0.18 });
        b.gradient_disc(c, 19.0, Color32::from_rgb(0x4C, 0xB8, 0xF5), Color32::from_rgb(0x6A, 0x5C, 0xE8));
        b.flush(p);
        let icon = if self.playing { Icon::Pause } else { Icon::Play };
        let off = if self.playing { 0.0 } else { 1.5 };
        icons::paint(p, icon, Rect::from_center_size(c + vec2(off, 0.0), Vec2::splat(18.0)), Color32::WHITE);
        focus_ring(ui, &resp, 21);
        if resp.on_hover_text(if self.playing { "Pause (Space)" } else { "Play (Space)" }).clicked() {
            let on = !self.playing;
            self.set_playing(on);
        }
    }

    fn progress_block(&mut self, ui: &mut Ui, w: f32) {
        let (rect, _) = ui.allocate_exact_size(vec2(w, 40.0), Sense::hover());
        let p = ui.painter();
        let frac = self.cycle_frac();
        let rate = self.params.cycle_rate();
        let remaining = (1.0 - frac as f64) / rate.max(1e-9);
        let cycle = self.u_vis.max(0.0).floor() as u64 + 1;
        let sync = if self.audio.is_some() { Shared::load_f32(&self.shared.sync) } else { visuals::sync_at(&self.params, self.u_vis) };
        let left = format!("Cycle {cycle}");
        let galley = p.layout_no_wrap(left, strong(12.5), TEXT);
        let lw = galley.size().x;
        p.galley(pos2(rect.left(), rect.top() + 3.0), galley, TEXT);
        let unison = format!("unison in {}", fmt_time(remaining));
        let ug = p.layout_no_wrap(unison, body(12.0), TEXT_2);
        let uw = ug.size().x;
        p.galley(pos2(rect.left() + lw + 8.0, rect.top() + 3.0), ug, TEXT_2);
        if self.params.streamer {
            let next = match self.streamer_remaining() {
                Some(s) => format!("·  next look in {}", fmt_time(s)),
                None => "·  next look at unison".to_string(),
            };
            p.text(pos2(rect.left() + lw + uw + 16.0, rect.top() + 3.0), Align2::LEFT_TOP, next, body(12.0), VIOLET);
        }
        p.text(
            pos2(rect.right(), rect.top() + 3.0),
            Align2::RIGHT_TOP,
            format!("sync {:.0}%", sync * 100.0),
            body(12.0),
            if sync > 0.8 { TEAL } else { TEXT_3 },
        );
        // track + gradient fill
        let track = Rect::from_min_size(pos2(rect.left(), rect.top() + 26.0), vec2(rect.width(), 6.0));
        p.rect_filled(track, CornerRadius::same(3), WELL);
        let mut b = Batch::new(1.0 / ui.ctx().pixels_per_point());
        let fill_w = (track.width() * frac).max(0.0);
        if fill_w > 1.0 {
            let fr = Rect::from_min_size(track.min, vec2(fill_w, track.height()));
            let mid = pos2(fr.center().x, fr.top());
            b.quad_cols(
                [fr.left_top(), mid, pos2(mid.x, fr.bottom()), fr.left_bottom()],
                [TEAL, BLUE, BLUE, TEAL],
            );
            b.quad_cols(
                [mid, fr.right_top(), fr.right_bottom(), pos2(mid.x, fr.bottom())],
                [BLUE, VIOLET, VIOLET, BLUE],
            );
            b.glow(pos2(fr.right(), fr.center().y), 14.0, VIOLET, 0.5);
        }
        // sync pulse: a soft glow across the bar as the pendulums align
        if sync > 0.5 {
            b.glow(track.center(), track.width() * 0.6, TEAL, (sync - 0.5) * 0.25);
        }
        b.flush(p);
    }

    fn volume_control(&mut self, ui: &mut Ui) {
        let muted = self.params.master_volume <= 0.001;
        let id = Id::unique("volume_before_mute");
        if icon_button(ui, if muted { Icon::Mute } else { Icon::Volume }, if muted { "Unmute" } else { "Mute" }, 30.0, false).clicked() {
            if muted {
                let v: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(0.8);
                self.params.master_volume = v.max(0.1);
            } else {
                ui.data_mut(|d| d.insert_temp(id, self.params.master_volume));
                self.params.master_volume = 0.0;
            }
        }
        crate::ui_kit::slider(ui, &mut self.params.master_volume, 0.0..=1.0, 84.0)
            .on_hover_text(format!("Master volume {:.0}%", self.params.master_volume * 100.0));
        // level meter: two thin bars
        let (rect, _) = ui.allocate_exact_size(vec2(10.0, 26.0), Sense::hover());
        let p = ui.painter();
        for (k, pk) in [Shared::load_f32(&self.shared.peak_l), Shared::load_f32(&self.shared.peak_r)].iter().enumerate() {
            let x = rect.left() + k as f32 * 5.0;
            let bar = Rect::from_min_size(pos2(x, rect.top()), vec2(3.0, rect.height()));
            p.rect_filled(bar, CornerRadius::same(1), WELL);
            let db = 20.0 * pk.max(1e-5).log10();
            let t = ((db + 48.0) / 48.0).clamp(0.0, 1.0);
            let fill = Rect::from_min_max(pos2(bar.left(), bar.bottom() - bar.height() * t), bar.max);
            p.rect_filled(fill, CornerRadius::same(1), if *pk > 0.9 { WARN } else { TEAL });
        }
    }

    // ------------------------------------------------------------------ overlays
    fn overlays(&mut self, ctx: &egui::Context, full: Rect, scene: Rect) {
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("overlays")));
        self.draw_brand_overlays(&painter, full, scene);

        // audio problem: a quiet but persistent chip in the top-right corner
        if self.audio_error.is_some() {
            let text = "No audio output — visuals only";
            let galley = painter.layout_no_wrap(text.to_string(), body(12.0), WARN);
            let r = Rect::from_min_size(pos2(scene.right() - galley.size().x - 40.0, full.top() + SP_3), vec2(galley.size().x + 24.0, 28.0));
            painter.rect(r, CornerRadius::same(14), glass(0.9), Stroke::new(1.0, gfx::alpha(WARN, 0.5)), StrokeKind::Inside);
            painter.galley(r.center() - galley.size() / 2.0, galley, WARN);
        }

        if self.params.show_hud {
            let lines = [
                format!("{} pendulums · {} voices", self.params.pendulums, self.shared.voices.load(std::sync::atomic::Ordering::Relaxed)),
                format!(
                    "{:.0} fps · latency {:.0} ms",
                    self.fps,
                    Shared::load_f32(&self.shared.latency_ms)
                ),
            ];
            for (k, l) in lines.iter().enumerate() {
                painter.text(
                    pos2(scene.right() - SP_4, full.top() + SP_4 + 18.0 * k as f32 + if self.audio_error.is_some() { 36.0 } else { 0.0 }),
                    Align2::RIGHT_TOP,
                    l,
                    body(12.0),
                    gfx::alpha(TEXT_2, 0.8),
                );
            }
        }

        if let Some((msg, t0)) = self.toast.clone() {
            let age = self.shared.now() - t0;
            if age < 3.2 {
                let a = ((age / 0.15).min(1.0) * (1.0 - ((age - 2.6) / 0.6).clamp(0.0, 1.0))) as f32;
                let galley = painter.layout_no_wrap(msg, body(13.0), TEXT);
                let size = galley.size() + vec2(32.0, 16.0);
                let r = Rect::from_center_size(pos2(scene.center().x, full.top() + 36.0 - (1.0 - a) * 8.0), size);
                painter.rect(r, CornerRadius::same(R_LG), gfx::alpha(Color32::from_rgb(0x0E, 0x15, 0x26), 0.95 * a), Stroke::new(1.0, gfx::alpha(BLUE, 0.35 * a)), StrokeKind::Inside);
                painter.galley(r.center() - galley.size() / 2.0, galley, gfx::alpha(TEXT, a));
            } else {
                self.toast = None;
            }
        }
    }

    /// Launch intro (first ~2.6 s) and the faint corner watermark when the controls are hidden.
    fn draw_brand_overlays(&self, painter: &egui::Painter, full: Rect, scene: Rect) {
        let ppp = painter.ctx().pixels_per_point();
        let mut b = Batch::new(1.0 / ppp);
        let t = (self.shared.now() - self.started_at) as f32;
        if self.params.show_intro && t < 2.8 {
            let fade_in = (t / 0.5).clamp(0.0, 1.0);
            let fade_out = 1.0 - ((t - 1.9) / 0.9).clamp(0.0, 1.0);
            let a = fade_in * fade_out;
            let size = scene.width().min(scene.height()) * 0.2;
            let c = scene.center() - vec2(0.0, size * 0.25);
            b.radial_rings(
                c,
                &[
                    (0.0, gfx::alpha(Color32::BLACK, 0.5 * a)),
                    (size * 1.6, gfx::alpha(Color32::BLACK, 0.32 * a)),
                    (size * 2.6, Color32::TRANSPARENT),
                ],
            );
            brand::draw_mark(&mut b, brand::center_square(c, size), size, a, ((t - 0.15) / 1.4).clamp(0.0, 1.0), None);
            b.flush(painter);
            let galley = painter.layout_job(egui::text::LayoutJob::single_section(
                brand::wordmark(),
                egui::TextFormat {
                    font_id: brand_font(17.0),
                    color: gfx::alpha(brand::MIST, a * 0.9),
                    extra_letter_spacing: 6.0,
                    ..Default::default()
                },
            ));
            let w = galley.size().x;
            painter.galley(c + vec2(-w * 0.5, size * 0.62), galley, Color32::WHITE);
        } else if !self.show_panel && self.params.show_watermark {
            let size = 20.0;
            let o = pos2(full.left() + 16.0, full.top() + 16.0);
            brand::draw_mark(&mut b, o, size, 0.3, 1.0, None);
            b.flush(painter);
            let galley = painter.layout_job(egui::text::LayoutJob::single_section(
                brand::wordmark(),
                egui::TextFormat {
                    font_id: brand_font(10.5),
                    color: gfx::alpha(brand::MIST, 0.26),
                    extra_letter_spacing: 2.5,
                    ..Default::default()
                },
            ));
            let h = galley.size().y;
            painter.galley(o + vec2(size + 8.0, size * 0.5 - h * 0.5), galley, Color32::WHITE);
        }
    }

    pub(crate) fn about_window(&mut self, ctx: &egui::Context) {
        let mut open = self.about_open;
        egui::Window::new(format!("About {}", brand::NAME))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .title_bar(false)
            .frame(floating_frame(0.96).inner_margin(Margin::same(24)))
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.set_width(320.0);
                ui.vertical_centered(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(104.0, 104.0), Sense::hover());
                    let mut b = Batch::new(1.0 / ui.ctx().pixels_per_point());
                    b.glow(rect.center(), 90.0, BLUE, 0.12);
                    let t = (self.shared.now() * 0.6).sin() as f32;
                    brand::draw_mark(&mut b, rect.min, 104.0, 1.0, 1.0 + 0.04 * t, None);
                    b.flush(ui.painter());
                    ui.add_space(SP_2);
                    ui.label(RichText::new(brand::wordmark()).font(brand_font(17.0)).extra_letter_spacing(5.0).color(brand::MIST));
                    ui.label(RichText::new(format!("Version {}", brand::VERSION)).font(body(12.0)).color(TEXT_3));
                    ui.add_space(SP_3);
                    ui.label(RichText::new(brand::TAGLINE).color(TEXT));
                    ui.label(RichText::new("Pendulums drift apart, then find each other again.").color(TEXT_2));
                    ui.add_space(SP_3);
                    ui.hyperlink_to("github.com/d3isui/pendulum-drift", brand::REPO_URL);
                    ui.add_space(SP_2);
                    ui.label(RichText::new("Rust · egui · cpal · symphonia  ·  MIT licensed").font(body(11.5)).color(TEXT_3));
                    ui.add_space(SP_4);
                    if action_button(ui, Icon::Close, "Close", false).clicked() {
                        self.about_open = false;
                    }
                });
            });
        self.about_open = open && self.about_open;
    }
}
