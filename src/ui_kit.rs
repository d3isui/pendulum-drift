//! The widget kit: cards, rows, toggles, segmented controls, chips, knobs, icon buttons.
//! Consistent rules: labels are always visible, values are readable (≥11.5 px), every interactive
//! element shows hover/press feedback and a focus ring, and nothing shifts layout when pressed.

use std::f32::consts::PI;
use std::ops::RangeInclusive;

use egui::{
    pos2, vec2, Align, Align2, Color32, ComboBox, CornerRadius, Id, Key, Layout, Rect, Response,
    RichText, Sense, Stroke, StrokeKind, Ui, Vec2, Widget,
};

use crate::icons::{self, Icon};
use crate::theme::*;

// ---------------------------------------------------------------- helpers
pub fn focus_ring(ui: &Ui, resp: &Response, radius: u8) {
    if resp.has_focus() {
        ui.painter().rect_stroke(
            resp.rect.expand(2.0),
            CornerRadius::same(radius.saturating_add(2)),
            Stroke::new(1.5, FOCUS),
            StrokeKind::Outside,
        );
    }
}

pub fn overline(ui: &mut Ui, text: &str, color: Color32) {
    ui.label(RichText::new(text.to_uppercase()).font(strong(10.5)).color(color).extra_letter_spacing(1.4));
}

pub fn help(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(body(12.0)).color(TEXT_3));
}

pub fn value_text(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).font(body(12.5)).color(TEXT)
}

// ---------------------------------------------------------------- cards
/// A titled card. `title_right` can add small controls (a toggle, a reset button) to the header.
pub fn card<R>(ui: &mut Ui, title: &str, accent: Color32, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_with(ui, title, accent, |_| {}, add)
}

pub fn card_with<R>(
    ui: &mut Ui,
    title: &str,
    accent: Color32,
    title_right: impl FnOnce(&mut Ui),
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let r = card_frame()
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (dot, _) = ui.allocate_exact_size(vec2(6.0, 14.0), Sense::hover());
                ui.painter().circle_filled(dot.center(), 3.0, accent);
                overline(ui, title, TEXT_2);
                ui.with_layout(Layout::right_to_left(Align::Center), title_right);
            });
            ui.add_space(SP_1);
            add(ui)
        })
        .inner;
    ui.add_space(SP_2 + 2.0);
    r
}

// ---------------------------------------------------------------- buttons
pub fn icon_button(ui: &mut Ui, icon: Icon, tip: &str, size: f32, active: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let p = ui.painter();
    let fill = if resp.is_pointer_button_down_on() {
        PRESSED
    } else if active {
        ACCENT_SOFT
    } else if resp.hovered() {
        HOVER
    } else {
        Color32::TRANSPARENT
    };
    p.rect_filled(rect, CornerRadius::same(R_SM), fill);
    let col = if active { TEXT } else if resp.hovered() { TEXT } else { TEXT_2 };
    let ir = Rect::from_center_size(rect.center(), Vec2::splat((size * 0.5).clamp(ICON_SM, 22.0)));
    icons::paint(p, icon, ir, col);
    focus_ring(ui, &resp, R_SM);
    resp.on_hover_text(tip)
}

/// A text button with a leading icon.
pub fn action_button(ui: &mut Ui, icon: Icon, label: &str, primary: bool) -> Response {
    let font = strong(12.5);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, TEXT);
    let size = vec2(galley.size().x + 20.0 + ICON_SM + 8.0, 32.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let (fill, stroke) = if primary {
        (
            if resp.hovered() { Color32::from_rgb(0x2A, 0x74, 0xA3) } else { Color32::from_rgb(0x1E, 0x5E, 0x86) },
            Stroke::new(1.0, Color32::from_rgb(0x3D, 0x92, 0xC6)),
        )
    } else {
        (
            if resp.is_pointer_button_down_on() { PRESSED } else if resp.hovered() { HOVER } else { CARD },
            Stroke::new(1.0, CARD_BORDER),
        )
    };
    p.rect(rect, CornerRadius::same(R_SM), fill, stroke, StrokeKind::Inside);
    let ir = Rect::from_center_size(pos2(rect.left() + 10.0 + ICON_SM / 2.0, rect.center().y), Vec2::splat(ICON_SM));
    icons::paint(p, icon, ir, TEXT);
    p.galley(pos2(ir.right() + 8.0, rect.center().y - galley.size().y / 2.0), galley, TEXT);
    focus_ring(ui, &resp, R_SM);
    resp
}

// ---------------------------------------------------------------- toggle switch
pub fn switch(ui: &mut Ui, on: &mut bool) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(36.0, 20.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(resp.id, *on, 0.14);
    let p = ui.painter();
    let track = crate::gfx::mix(Color32::from_rgb(0x2A, 0x32, 0x45), Color32::from_rgb(0x1E, 0x7E, 0xB3), t);
    p.rect_filled(rect, CornerRadius::same(10), track);
    let x = rect.left() + 10.0 + t * 16.0;
    p.circle_filled(pos2(x, rect.center().y), 7.0, if resp.hovered() { Color32::WHITE } else { TEXT });
    focus_ring(ui, &resp, 10);
    resp
}

/// Label on the left, switch on the right, optional help line underneath.
pub fn toggle_row(ui: &mut Ui, label: &str, on: &mut bool, helptext: &str) -> Response {
    let r = ui
        .horizontal(|ui| {
            ui.label(RichText::new(label).color(TEXT));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| switch(ui, on)).inner
        })
        .inner;
    if !helptext.is_empty() {
        help(ui, helptext);
    }
    r
}

// ---------------------------------------------------------------- segmented control
pub fn segmented<T: Copy + PartialEq>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> Response {
    let n = options.len().max(1);
    let w = ui.available_width();
    let h = 28.0;
    let (rect, mut resp) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(R_SM), WELL);
    let seg_w = w / n as f32;
    for (i, (v, label)) in options.iter().enumerate() {
        let r = Rect::from_min_size(pos2(rect.left() + seg_w * i as f32, rect.top()), vec2(seg_w, h)).shrink(2.0);
        let id = resp.id.with(i);
        let sr = ui.interact(r, id, Sense::click());
        let selected = *value == *v;
        if sr.clicked() && !selected {
            *value = *v;
            resp.mark_changed();
        }
        let fill = if selected {
            Color32::from_rgb(0x1E, 0x4D, 0x6E)
        } else if sr.hovered() {
            HOVER
        } else {
            Color32::TRANSPARENT
        };
        ui.painter().rect_filled(r, CornerRadius::same(R_SM - 1), fill);
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            *label,
            if selected { strong(12.0) } else { body(12.0) },
            if selected { TEXT } else { TEXT_2 },
        );
        focus_ring(ui, &sr, R_SM);
    }
    resp
}

// ---------------------------------------------------------------- chips
pub fn chip(ui: &mut Ui, label: &str, selected: bool, accent: Color32) -> Response {
    let galley = ui.painter().layout_no_wrap(label.to_string(), body(12.5), TEXT);
    let size = vec2(galley.size().x + 22.0, 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let (fill, stroke, text) = if selected {
        (crate::gfx::alpha(accent, 0.18), Stroke::new(1.0, crate::gfx::alpha(accent, 0.8)), TEXT)
    } else if resp.hovered() {
        (HOVER, Stroke::new(1.0, CARD_BORDER), TEXT)
    } else {
        (Color32::from_rgba_premultiplied(5, 6, 8, 10), Stroke::new(1.0, CARD_BORDER), TEXT_2)
    };
    p.rect(rect, CornerRadius::same(14), fill, stroke, StrokeKind::Inside);
    p.galley(rect.center() - galley.size() / 2.0, galley, text);
    focus_ring(ui, &resp, 14);
    resp
}

pub fn chips<T: Copy + PartialEq>(ui: &mut Ui, value: &mut T, items: &[(T, &str)], accent: Color32) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        for (v, label) in items {
            if chip(ui, label, *value == *v, accent).clicked() && *value != *v {
                *value = *v;
                changed = true;
            }
        }
    });
    changed
}

// ---------------------------------------------------------------- rows
/// Label + current value on one line, a full-width slider underneath.
pub fn slider_row<N: egui::emath::Numeric>(
    ui: &mut Ui,
    label: &str,
    value: &mut N,
    range: RangeInclusive<N>,
    shown: String,
    tip: &str,
) -> Response {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(TEXT_2));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(value_text(shown));
        });
    });
    let w = ui.available_width();
    let r = slider(ui, value, range, w - 2.0);
    let r = if tip.is_empty() { r } else { r.on_hover_text(tip) };
    ui.add_space(2.0);
    r
}

/// A slider with a solid, compact handle (egui's default handle is hollow with our button fills).
pub fn slider<N: egui::emath::Numeric>(ui: &mut Ui, value: &mut N, range: RangeInclusive<N>, width: f32) -> Response {
    slider_ex(ui, value, range, width, false)
}

/// Like `slider_row`, on a logarithmic track (more room for the small values).
pub fn slider_row_log<N: egui::emath::Numeric>(ui: &mut Ui, label: &str, value: &mut N, range: RangeInclusive<N>, shown: String, tip: &str) -> Response {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(TEXT_2));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(value_text(shown));
        });
    });
    let w = ui.available_width();
    let r = slider_ex(ui, value, range, w - 2.0, true);
    let r = if tip.is_empty() { r } else { r.on_hover_text(tip) };
    ui.add_space(2.0);
    r
}

pub fn slider_ex<N: egui::emath::Numeric>(ui: &mut Ui, value: &mut N, range: RangeInclusive<N>, width: f32, log: bool) -> Response {
    ui.scope(|ui| {
        ui.spacing_mut().slider_width = width;
        ui.spacing_mut().interact_size.y = 18.0;
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.bg_fill = TEXT;
        w.inactive.fg_stroke = Stroke::new(2.0, crate::theme::glass(1.0));
        w.hovered.bg_fill = Color32::WHITE;
        w.hovered.fg_stroke = Stroke::new(2.0, ACCENT);
        w.hovered.expansion = 1.0;
        w.active.bg_fill = Color32::WHITE;
        w.active.fg_stroke = Stroke::new(2.5, ACCENT);
        w.active.expansion = 1.5;
        egui::Slider::new(value, range).show_value(false).logarithmic(log).ui(ui)
    })
    .inner
}

/// Label on the left, a dropdown filling the rest of the row.
pub fn combo_row<T: Copy + PartialEq>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    all: &[T],
    name: impl Fn(T) -> &'static str,
) -> Response {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(TEXT_2));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let w = (ui.available_width() - 4.0).max(120.0);
            ComboBox::from_id_salt(("combo", label))
                .selected_text(RichText::new(name(*value)).color(TEXT))
                .width(w)
                .height(420.0)
                .show_ui(ui, |ui| {
                    for v in all {
                        ui.selectable_value(value, *v, name(*v));
                    }
                })
                .response
        })
        .inner
    })
    .inner
}

/// "More options" disclosure; remembers its state per id.
pub fn disclosure(ui: &mut Ui, id: &str, label: &str) -> bool {
    let id = Id::unique(("disclosure", id));
    let mut open = ui.data_mut(|d| *d.get_temp_mut_or(id, false));
    let resp = ui
        .horizontal(|ui| {
            let r = ui.add(egui::Label::new(RichText::new(label).font(body(12.0)).color(TEXT_3)).sense(Sense::click()));
            let (ir, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
            icons::paint(ui.painter(), if open { Icon::ChevronUp } else { Icon::ChevronDown }, ir, TEXT_3);
            r
        })
        .inner;
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(id, open));
    }
    open
}

pub fn kbd(ui: &mut Ui, key: &str) {
    let galley = ui.painter().layout_no_wrap(key.to_string(), strong(11.5), TEXT);
    let size = vec2(galley.size().x.max(14.0) + 12.0, 22.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    p.rect(rect, CornerRadius::same(5), WELL, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
    p.line_segment(
        [rect.left_bottom() + vec2(3.0, -1.0), rect.right_bottom() + vec2(-3.0, -1.0)],
        Stroke::new(1.0, HAIRLINE),
    );
    p.galley(rect.center() - galley.size() / 2.0, galley, TEXT);
}

// ---------------------------------------------------------------- knob
pub struct Knob<'a> {
    value: &'a mut f32,
    label: &'a str,
    min: f32,
    max: f32,
    default: f32,
    log: bool,
    unit: &'a str,
    decimals: usize,
    percent: bool,
    tip: &'a str,
    accent: Color32,
}

impl<'a> Knob<'a> {
    pub fn new(label: &'a str, value: &'a mut f32, min: f32, max: f32, default: f32) -> Self {
        Knob { value, label, min, max, default, log: false, unit: "", decimals: 2, percent: false, tip: "", accent: ACCENT }
    }
    pub fn log(mut self) -> Self {
        self.log = true;
        self
    }
    pub fn unit(mut self, u: &'a str) -> Self {
        self.unit = u;
        self
    }
    pub fn decimals(mut self, d: usize) -> Self {
        self.decimals = d;
        self
    }
    pub fn percent(mut self) -> Self {
        self.percent = true;
        self
    }
    pub fn tip(mut self, t: &'a str) -> Self {
        self.tip = t;
        self
    }
    pub fn accent(mut self, c: Color32) -> Self {
        self.accent = c;
        self
    }
    fn to_t(&self, v: f32) -> f32 {
        if self.log {
            ((v.max(self.min) / self.min).ln() / (self.max / self.min).ln()).clamp(0.0, 1.0)
        } else {
            ((v - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
        }
    }
    fn from_t(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        if self.log {
            self.min * (self.max / self.min).powf(t)
        } else {
            self.min + (self.max - self.min) * t
        }
    }
    fn text(&self, v: f32) -> String {
        if self.percent {
            format!("{:.0}%", v * 100.0)
        } else if self.unit == "ms" && v >= 1000.0 {
            format!("{:.2} s", v / 1000.0)
        } else if self.unit == "s" && v < 1.0 {
            format!("{:.0} ms", v * 1000.0)
        } else {
            format!("{:.*}{}{}", self.decimals, v, if self.unit.is_empty() { "" } else { " " }, self.unit)
        }
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let size = vec2(KNOB_W.with(|k| k.get()), 84.0);
        let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let mut t = self.to_t(*self.value);
        if resp.dragged() {
            let d = resp.drag_delta();
            let fine = ui.input(|i| i.modifiers.shift);
            let k = if fine { 0.0012 } else { 0.0055 };
            t = (t + (d.x - d.y) * k).clamp(0.0, 1.0);
            *self.value = self.from_t(t);
            resp.mark_changed();
        }
        if resp.clicked() {
            resp.request_focus();
        }
        if resp.has_focus() {
            let (up, down, fine, pgup, pgdn) = ui.input(|i| {
                (
                    i.key_pressed(Key::ArrowUp) || i.key_pressed(Key::ArrowRight),
                    i.key_pressed(Key::ArrowDown) || i.key_pressed(Key::ArrowLeft),
                    i.modifiers.shift,
                    i.key_pressed(Key::PageUp),
                    i.key_pressed(Key::PageDown),
                )
            });
            let step = if fine { 0.005 } else { 0.02 };
            let dt = (up as i32 - down as i32) as f32 * step + (pgup as i32 - pgdn as i32) as f32 * 0.1;
            if dt != 0.0 {
                t = (t + dt).clamp(0.0, 1.0);
                *self.value = self.from_t(t);
                resp.mark_changed();
            }
        }
        if resp.double_clicked() {
            *self.value = self.default;
            t = self.to_t(self.default);
            resp.mark_changed();
        }

        let p = ui.painter_at(rect.expand(4.0));
        let c = pos2(rect.center().x, rect.top() + 27.0);
        let r = 20.0;
        let active = resp.hovered() || resp.dragged() || resp.has_focus();
        let a0 = 0.75 * PI;
        let span = 1.5 * PI;
        let arc = |from: f32, to: f32| -> Vec<egui::Pos2> {
            let steps = 48;
            (0..=steps)
                .map(|k| {
                    let a = from + (to - from) * k as f32 / steps as f32;
                    c + vec2(a.cos(), a.sin()) * r
                })
                .collect()
        };
        // body
        p.circle_filled(c, r - 4.5, Color32::from_rgb(0x12, 0x18, 0x28));
        p.circle_stroke(c, r - 4.5, Stroke::new(1.0, Color32::from_rgba_premultiplied(18, 22, 28, 28)));
        // track + value arc (+ soft glow when active)
        p.add(egui::Shape::line(arc(a0, a0 + span), Stroke::new(3.5, Color32::from_rgb(0x24, 0x2C, 0x3E))));
        if t > 0.002 {
            if active {
                p.add(egui::Shape::line(arc(a0, a0 + span * t), Stroke::new(8.0, crate::gfx::alpha(self.accent, 0.18))));
            }
            p.add(egui::Shape::line(arc(a0, a0 + span * t), Stroke::new(3.5, self.accent)));
        }
        let ang = a0 + span * t;
        let d = vec2(ang.cos(), ang.sin());
        p.line_segment([c + d * 6.0, c + d * (r - 7.0)], Stroke::new(2.0, if active { Color32::WHITE } else { TEXT }));
        p.text(pos2(c.x, rect.top() + 53.0), Align2::CENTER_TOP, self.label, body(12.0), TEXT_2);
        p.text(
            pos2(c.x, rect.top() + 68.0),
            Align2::CENTER_TOP,
            self.text(*self.value),
            body(11.5),
            if active { TEXT } else { TEXT_3 },
        );
        if resp.has_focus() {
            p.circle_stroke(c, r + 3.0, Stroke::new(1.5, FOCUS));
        }
        let tip = if self.tip.is_empty() {
            "Drag up/down · Shift for fine · arrows when focused · double-click resets".to_string()
        } else {
            format!("{}\n\nDrag up/down · Shift for fine · arrows when focused · double-click resets", self.tip)
        };
        resp.on_hover_text(tip)
    }
}

thread_local! {
    static KNOB_W: std::cell::Cell<f32> = const { std::cell::Cell::new(70.0) };
}

/// Knobs laid out on an even four-column grid that fills the card width.
pub fn knob_row<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let gap = 2.0;
    let w = ((ui.available_width() - gap * 3.0) / 4.0).floor().clamp(56.0, 84.0);
    let prev = KNOB_W.with(|k| k.replace(w));
    let r = ui
        .horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(gap, 6.0);
            add(ui)
        })
        .inner;
    KNOB_W.with(|k| k.set(prev));
    r
}

// ---------------------------------------------------------------- waveform editor

/// What the waveform editor draws besides the waveform and the trim region.
#[derive(Clone, Copy, Default)]
pub struct WaveMarks {
    /// Fade in / fade out lengths as fractions of the whole file.
    pub fade_in: f32,
    pub fade_out: f32,
    pub reverse: bool,
    pub looped: bool,
    /// A position to draw as a playhead (fraction of the whole file).
    pub playhead: Option<f32>,
    /// An inner window to tint (e.g. the drone's grain area or loop), as fractions of the file.
    pub window: Option<(f32, f32)>,
    pub show_envelope: bool,
}

/// A waveform with a draggable trim region. Drag a handle to move one edge, drag inside the region
/// to slide it, double-click to keep the whole file. Returns true when the region changed.
pub fn wave_editor(
    ui: &mut Ui,
    id_salt: &str,
    peaks: &[(f32, f32)],
    start: &mut f32,
    end: &mut f32,
    marks: WaveMarks,
    accent: Color32,
) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 104.0), Sense::click_and_drag());
    let id = ui.make_persistent_id(id_salt);
    let inner = rect.shrink2(vec2(8.0, 10.0));
    let x_of = |f: f32| inner.left() + inner.width() * f.clamp(0.0, 1.0);
    let f_of = |x: f32| ((x - inner.left()) / inner.width().max(1.0)).clamp(0.0, 1.0);
    let min_len = 0.004;
    let mut changed = false;

    // ---- interaction
    #[derive(Clone, Copy, PartialEq)]
    enum Grab {
        Start,
        End,
        Body(f32),
    }
    let hover_pos = resp.hover_pos();
    let near = |x: f32, px: f32| (x - px).abs() < 10.0;
    if resp.drag_started() {
        if let Some(p) = resp.interact_pointer_pos() {
            let (xs, xe) = (x_of(*start), x_of(*end));
            let g = if near(xs, p.x) && (!near(xe, p.x) || (p.x - xs).abs() <= (p.x - xe).abs()) {
                Grab::Start
            } else if near(xe, p.x) {
                Grab::End
            } else if p.x > xs && p.x < xe {
                Grab::Body(f_of(p.x) - *start)
            } else if p.x < xs {
                Grab::Start
            } else {
                Grab::End
            };
            ui.data_mut(|d| d.insert_temp(id, Some(g)));
        }
    }
    let grab: Option<Grab> = ui.data(|d| d.get_temp(id)).flatten();
    if resp.dragged() {
        if let (Some(g), Some(p)) = (grab, resp.interact_pointer_pos()) {
            let f = f_of(p.x);
            match g {
                Grab::Start => *start = f.min(*end - min_len),
                Grab::End => *end = f.max(*start + min_len),
                Grab::Body(off) => {
                    let len = *end - *start;
                    let s = (f - off).clamp(0.0, 1.0 - len);
                    *start = s;
                    *end = s + len;
                }
            }
            changed = true;
        }
    }
    if resp.drag_stopped() {
        ui.data_mut(|d| d.insert_temp::<Option<Grab>>(id, None));
    }
    if resp.double_clicked() {
        *start = 0.0;
        *end = 1.0;
        changed = true;
    }
    if let Some(p) = hover_pos {
        let (xs, xe) = (x_of(*start), x_of(*end));
        if near(xs, p.x) || near(xe, p.x) || matches!(grab, Some(Grab::Start | Grab::End)) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        } else if p.x > xs && p.x < xe {
            ui.ctx().set_cursor_icon(if grab.is_some() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
        }
    }

    // ---- drawing
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(R_SM), WELL);
    let (xs, xe) = (x_of(*start), x_of(*end));
    let region = Rect::from_x_y_ranges(xs..=xe, rect.y_range());
    painter.rect_filled(region, CornerRadius::ZERO, crate::gfx::alpha(accent, 0.07));
    if let Some((a, b)) = marks.window {
        let wr = Rect::from_x_y_ranges(x_of(a)..=x_of(b).max(x_of(a) + 2.0), inner.y_range());
        painter.rect_filled(wr, CornerRadius::same(3), crate::gfx::alpha(accent, 0.10));
    }
    let mid = inner.center().y;
    let half = inner.height() * 0.5;
    painter.line_segment([pos2(inner.left(), mid), pos2(inner.right(), mid)], Stroke::new(1.0, HAIRLINE));
    if !peaks.is_empty() {
        let mut b = crate::gfx::Batch::new(1.0 / ui.ctx().pixels_per_point());
        let cols = inner.width().max(1.0) as usize;
        // normalise the drawing so quiet files are still readable
        let peak = peaks.iter().fold(0.0f32, |m, (lo, hi)| m.max(-lo).max(*hi)).max(1e-4);
        let scale = (0.95 / peak).min(8.0);
        for c in 0..cols {
            let f = (c as f32 + 0.5) / cols as f32;
            let k = ((f * peaks.len() as f32) as usize).min(peaks.len() - 1);
            let (lo, hi) = peaks[k];
            let x = inner.left() + c as f32 + 0.5;
            let inside = f >= *start && f <= *end;
            let col = if inside { crate::gfx::mix(accent, Color32::WHITE, 0.15) } else { crate::gfx::alpha(TEXT_3, 0.35) };
            let y0 = mid - (hi * scale).max(0.004) * half;
            let y1 = mid - (lo * scale).min(-0.004) * half;
            b.rect_v(Rect::from_min_max(pos2(x - 0.5, y0), pos2(x + 0.5, y1)), col, if inside { crate::gfx::alpha(accent, 0.85) } else { col });
        }
        // volume envelope over the region: fade in, hold, fade out (or the loop crossfade)
        if marks.show_envelope {
            let top = inner.top() + 1.0;
            let bot = inner.bottom() - 1.0;
            let fi = x_of(*start + marks.fade_in.min(*end - *start));
            let fo = x_of(*end - marks.fade_out.min(*end - *start));
            let env_col = crate::gfx::alpha(Color32::WHITE, 0.7);
            let pts = if marks.looped {
                vec![pos2(xs, bot), pos2(fi, top), pos2(xe, top)]
            } else {
                vec![pos2(xs, bot), pos2(fi, top), pos2(fo.max(fi), top), pos2(xe, bot)]
            };
            b.polyline(&pts, 1.2, env_col, false);
            if marks.looped {
                // crossfade zone at the end of the loop
                let zone = Rect::from_x_y_ranges(fo..=xe, inner.y_range());
                painter.rect_filled(zone, CornerRadius::ZERO, crate::gfx::alpha(accent, 0.12));
            }
        }
        b.flush(&painter);
    } else {
        painter.text(rect.center(), Align2::CENTER_CENTER, "No audio", body(12.0), TEXT_3);
    }
    // dim what's trimmed away
    for r in [Rect::from_x_y_ranges(rect.left()..=xs, rect.y_range()), Rect::from_x_y_ranges(xe..=rect.right(), rect.y_range())] {
        if r.width() > 0.5 {
            painter.rect_filled(r, CornerRadius::ZERO, crate::theme::glass(0.45));
        }
    }
    // handles
    let hover_s = hover_pos.is_some_and(|p| near(xs, p.x)) || grab == Some(Grab::Start);
    let hover_e = hover_pos.is_some_and(|p| near(xe, p.x)) || grab == Some(Grab::End);
    for (x, hot, left) in [(xs, hover_s, true), (xe, hover_e, false)] {
        let col = if hot { Color32::WHITE } else { accent };
        painter.line_segment([pos2(x, rect.top() + 2.0), pos2(x, rect.bottom() - 2.0)], Stroke::new(if hot { 2.0 } else { 1.5 }, col));
        let tab = if left {
            Rect::from_min_size(pos2(x, rect.top() + 2.0), vec2(9.0, 16.0))
        } else {
            Rect::from_min_size(pos2(x - 9.0, rect.top() + 2.0), vec2(9.0, 16.0))
        };
        painter.rect_filled(tab, CornerRadius::same(3), col);
    }
    // play direction and loop markers on the region's floor
    let tag_y = rect.bottom() - 9.0;
    let cx = (xs + xe) * 0.5;
    if xe - xs > 40.0 {
        let d = if marks.reverse { -1.0 } else { 1.0 };
        let tip = pos2(cx + 5.0 * d, tag_y);
        painter.add(egui::Shape::convex_polygon(
            vec![tip, pos2(cx - 4.0 * d, tag_y - 4.5), pos2(cx - 4.0 * d, tag_y + 4.5)],
            crate::gfx::alpha(TEXT, 0.75),
            Stroke::NONE,
        ));
        if marks.looped {
            painter.circle_stroke(pos2(cx + 16.0, tag_y), 4.0, Stroke::new(1.4, crate::gfx::alpha(TEXT, 0.75)));
        }
    }
    if let Some(ph) = marks.playhead {
        let x = x_of(ph);
        painter.line_segment([pos2(x, rect.top() + 4.0), pos2(x, rect.bottom() - 4.0)], Stroke::new(1.5, Color32::WHITE));
        painter.circle_filled(pos2(x, rect.top() + 5.0), 3.0, Color32::WHITE);
    }
    if resp.hovered() && grab.is_none() {
        resp.on_hover_text("Drag the edges to trim, drag the middle to slide, double-click to keep everything");
    }
    changed
}
