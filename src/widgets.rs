//! A rotary knob for egui. Drag up/right to increase (hold Shift for fine control),
//! double-click to reset.

use std::f32::consts::PI;

use egui::{pos2, vec2, Align2, Color32, FontId, Response, Sense, Stroke, Ui};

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
}

impl<'a> Knob<'a> {
    pub fn new(label: &'a str, value: &'a mut f32, min: f32, max: f32, default: f32) -> Self {
        Knob {
            value,
            label,
            min,
            max,
            default,
            log: false,
            unit: "",
            decimals: 2,
            percent: false,
            tip: "",
        }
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
        let size = vec2(64.0, 74.0);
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
        if resp.double_clicked() {
            *self.value = self.default;
            t = self.to_t(self.default);
            resp.mark_changed();
        }

        let visuals = ui.style().visuals.clone();
        let painter = ui.painter_at(rect.expand(2.0));
        let c = pos2(rect.center().x, rect.top() + 24.0);
        let r = 18.0;
        let hovered = resp.hovered() || resp.dragged();
        let accent = visuals.selection.bg_fill;
        let track = Color32::from_gray(if visuals.dark_mode { 55 } else { 190 });
        let a0 = 0.75 * PI;
        let span = 1.5 * PI;
        let arc = |from: f32, to: f32| -> Vec<egui::Pos2> {
            let steps = 40;
            (0..=steps)
                .map(|k| {
                    let a = from + (to - from) * k as f32 / steps as f32;
                    c + vec2(a.cos(), a.sin()) * r
                })
                .collect()
        };
        painter.circle_filled(c, r - 3.0, visuals.extreme_bg_color);
        painter.line(arc(a0, a0 + span), Stroke::new(4.0, track));
        if t > 0.001 {
            painter.line(arc(a0, a0 + span * t), Stroke::new(4.0, accent));
        }
        let ang = a0 + span * t;
        painter.line_segment(
            [c + vec2(ang.cos(), ang.sin()) * (r * 0.25), c + vec2(ang.cos(), ang.sin()) * (r - 5.0)],
            Stroke::new(2.0, if hovered { Color32::WHITE } else { visuals.text_color() }),
        );
        painter.text(
            pos2(c.x, rect.top() + 46.0),
            Align2::CENTER_TOP,
            self.label,
            FontId::proportional(11.0),
            visuals.text_color(),
        );
        painter.text(
            pos2(c.x, rect.top() + 59.0),
            Align2::CENTER_TOP,
            self.text(*self.value),
            FontId::monospace(10.0),
            if hovered { accent } else { visuals.weak_text_color() },
        );
        let tip = if self.tip.is_empty() {
            "Drag to change · Shift for fine · double-click to reset".to_string()
        } else {
            format!("{}\n\nDrag to change · Shift for fine · double-click to reset", self.tip)
        };
        resp.on_hover_text(tip)
    }
}
