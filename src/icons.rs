//! A small, consistent icon family drawn as vectors: one outline style, one stroke weight
//! (scaled with size), rounded caps. No emoji or font glyphs, so icons look identical everywhere.

use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Shape, Stroke};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Play,
    Pause,
    Restart,
    Dice,
    Sparkle,
    Eye,
    EyeOff,
    Expand,
    Shrink,
    Scenes,
    Pendulum,
    Wave,
    Drone,
    Visuals,
    Gear,
    Save,
    Folder,
    Download,
    ChevronLeft,
    ChevronRight,
    ChevronDown,
    ChevronUp,
    Volume,
    Mute,
    Info,
    Close,
    Plus,
    Note,
    Silence,
    Keyboard,
}

/// Draws `icon` centred in `rect` (uses the smaller side).
pub fn paint(p: &Painter, icon: Icon, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    let k = s / 2.0 * 0.86;
    let w = (crate::theme::ICON_STROKE * s / crate::theme::ICON_MD).max(1.1);
    let st = Stroke::new(w, color);
    let at = |x: f32, y: f32| pos2(c.x + x * k, c.y + y * k);
    let line = |pts: &[Pos2]| {
        p.add(Shape::line(pts.to_vec(), st));
    };
    let poly_fill = |pts: Vec<Pos2>| {
        p.add(Shape::convex_polygon(pts, color, Stroke::NONE));
    };
    let arc = |cx: f32, cy: f32, r: f32, a0: f32, a1: f32| -> Vec<Pos2> {
        let n = 24;
        (0..=n)
            .map(|i| {
                let a = a0 + (a1 - a0) * i as f32 / n as f32;
                at(cx + r * a.cos(), cy + r * a.sin())
            })
            .collect()
    };
    match icon {
        Icon::Play => poly_fill(vec![at(-0.42, -0.62), at(0.68, 0.0), at(-0.42, 0.62)]),
        Icon::Pause => {
            for x in [-0.32, 0.32] {
                p.rect_filled(
                    Rect::from_center_size(at(x, 0.0), vec2(0.26 * k, 1.2 * k)),
                    (0.08 * k) as u8,
                    color,
                );
            }
        }
        Icon::Restart => {
            let pts = arc(0.0, 0.05, 0.62, -PI * 0.15, PI * 1.45);
            line(&pts);
            let end = pts[0];
            p.add(Shape::convex_polygon(
                vec![end + vec2(0.0, -0.32 * k), end + vec2(0.32 * k, 0.05 * k), end + vec2(-0.12 * k, 0.12 * k)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Dice => {
            p.rect_stroke(
                Rect::from_center_size(c, vec2(1.36 * k, 1.36 * k)),
                (0.28 * k) as u8,
                st,
                egui::StrokeKind::Middle,
            );
            for (x, y) in [(-0.34, -0.34), (0.34, 0.34), (0.0, 0.0), (0.34, -0.34), (-0.34, 0.34)] {
                p.circle_filled(at(x, y), 0.11 * k, color);
            }
        }
        Icon::Sparkle | Icon::Visuals => {
            let star = |cx: f32, cy: f32, r: f32| {
                let pts: Vec<Pos2> = (0..8)
                    .map(|i| {
                        let a = TAU * i as f32 / 8.0 - PI / 2.0;
                        let rr = if i % 2 == 0 { r } else { r * 0.3 };
                        at(cx + rr * a.cos(), cy + rr * a.sin())
                    })
                    .collect();
                p.add(Shape::closed_line(pts, st));
            };
            star(-0.12, 0.08, 0.78);
            star(0.58, -0.58, 0.32);
        }
        Icon::Eye | Icon::EyeOff => {
            let top: Vec<Pos2> = (0..=20)
                .map(|i| {
                    let t = i as f32 / 20.0;
                    at(-0.9 + 1.8 * t, -0.55 * (PI * t).sin())
                })
                .collect();
            let bot: Vec<Pos2> = top.iter().map(|q| pos2(q.x, c.y + (c.y - q.y))).collect();
            line(&top);
            line(&bot);
            p.circle_stroke(c, 0.26 * k, st);
            if icon == Icon::EyeOff {
                line(&[at(-0.8, -0.8), at(0.8, 0.8)]);
            }
        }
        Icon::Expand | Icon::Shrink => {
            let (a, b) = if icon == Icon::Expand { (0.85, 0.35) } else { (0.35, 0.85) };
            for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                line(&[at(sx * a, sy * b), at(sx * a, sy * a), at(sx * b, sy * a)]);
            }
        }
        Icon::Scenes => {
            for (x, y) in [(-0.42, -0.42), (0.42, -0.42), (-0.42, 0.42), (0.42, 0.42)] {
                p.rect_stroke(
                    Rect::from_center_size(at(x, y), vec2(0.62 * k, 0.62 * k)),
                    (0.14 * k) as u8,
                    st,
                    egui::StrokeKind::Middle,
                );
            }
        }
        Icon::Pendulum => {
            line(&[at(-0.8, -0.78), at(0.8, -0.78)]);
            line(&[at(0.0, -0.78), at(0.42, 0.42)]);
            p.circle_filled(at(0.48, 0.58), 0.22 * k, color);
            let a = arc(0.0, -0.78, 1.25, PI * 0.32, PI * 0.68);
            p.add(Shape::dashed_line(&a, Stroke::new(w * 0.8, color.gamma_multiply(0.6)), 2.0, 2.5));
        }
        Icon::Wave => {
            let pts: Vec<Pos2> = (0..=40)
                .map(|i| {
                    let t = i as f32 / 40.0;
                    let env = (PI * t).sin();
                    at(-0.9 + 1.8 * t, -0.62 * env * (TAU * 2.0 * t).sin())
                })
                .collect();
            line(&pts);
        }
        Icon::Drone => {
            for (j, y) in [-0.45f32, 0.0, 0.45].iter().enumerate() {
                let pts: Vec<Pos2> = (0..=30)
                    .map(|i| {
                        let t = i as f32 / 30.0;
                        at(-0.9 + 1.8 * t, *y + 0.14 * (TAU * t + j as f32).sin())
                    })
                    .collect();
                line(&pts);
            }
        }
        Icon::Gear => {
            p.circle_stroke(c, 0.3 * k, st);
            let teeth: Vec<Pos2> = (0..=48)
                .map(|i| {
                    let a = TAU * i as f32 / 48.0;
                    let r = if (i / 3) % 2 == 0 { 0.86 } else { 0.66 };
                    at(r * a.cos(), r * a.sin())
                })
                .collect();
            line(&teeth);
        }
        Icon::Save => {
            line(&[at(-0.75, -0.8), at(0.45, -0.8), at(0.8, -0.45), at(0.8, 0.8), at(-0.75, 0.8), at(-0.75, -0.8)]);
            line(&[at(-0.4, -0.8), at(-0.4, -0.35), at(0.35, -0.35), at(0.35, -0.8)]);
            p.rect_stroke(
                Rect::from_min_max(at(-0.45, 0.15), at(0.5, 0.8)),
                0,
                st,
                egui::StrokeKind::Middle,
            );
        }
        Icon::Folder => {
            line(&[at(-0.85, -0.6), at(-0.25, -0.6), at(-0.1, -0.4), at(0.85, -0.4), at(0.85, 0.7), at(-0.85, 0.7), at(-0.85, -0.6)]);
        }
        Icon::Download => {
            line(&[at(0.0, -0.85), at(0.0, 0.35)]);
            line(&[at(-0.4, -0.05), at(0.0, 0.35), at(0.4, -0.05)]);
            line(&[at(-0.8, 0.35), at(-0.8, 0.8), at(0.8, 0.8), at(0.8, 0.35)]);
        }
        Icon::ChevronLeft => line(&[at(0.25, -0.55), at(-0.3, 0.0), at(0.25, 0.55)]),
        Icon::ChevronRight => line(&[at(-0.25, -0.55), at(0.3, 0.0), at(-0.25, 0.55)]),
        Icon::ChevronDown => line(&[at(-0.55, -0.22), at(0.0, 0.32), at(0.55, -0.22)]),
        Icon::ChevronUp => line(&[at(-0.55, 0.22), at(0.0, -0.32), at(0.55, 0.22)]),
        Icon::Volume | Icon::Mute => {
            poly_fill(vec![at(-0.85, -0.3), at(-0.4, -0.3), at(0.05, -0.75), at(0.05, 0.75), at(-0.4, 0.3), at(-0.85, 0.3)]);
            if icon == Icon::Volume {
                line(&arc(0.05, 0.0, 0.42, -0.9, 0.9));
                line(&arc(0.05, 0.0, 0.78, -0.85, 0.85));
            } else {
                line(&[at(0.35, -0.35), at(0.85, 0.35)]);
                line(&[at(0.35, 0.35), at(0.85, -0.35)]);
            }
        }
        Icon::Info => {
            p.circle_stroke(c, 0.85 * k, st);
            p.circle_filled(at(0.0, -0.42), 0.09 * k, color);
            line(&[at(0.0, -0.12), at(0.0, 0.48)]);
        }
        Icon::Close => {
            line(&[at(-0.55, -0.55), at(0.55, 0.55)]);
            line(&[at(0.55, -0.55), at(-0.55, 0.55)]);
        }
        Icon::Plus => {
            line(&[at(-0.6, 0.0), at(0.6, 0.0)]);
            line(&[at(0.0, -0.6), at(0.0, 0.6)]);
        }
        Icon::Note => {
            p.circle_filled(at(-0.32, 0.5), 0.27 * k, color);
            line(&[at(-0.07, 0.5), at(-0.07, -0.75), at(0.55, -0.55)]);
        }
        Icon::Silence => {
            p.circle_stroke(c, 0.8 * k, st);
            line(&[at(-0.55, 0.55), at(0.55, -0.55)]);
        }
        Icon::Keyboard => {
            p.rect_stroke(
                Rect::from_center_size(c, vec2(1.8 * k, 1.1 * k)),
                (0.18 * k) as u8,
                st,
                egui::StrokeKind::Middle,
            );
            for y in [-0.18f32, 0.12] {
                for i in 0..4 {
                    p.circle_filled(at(-0.48 + i as f32 * 0.32, y), 0.06 * k, color);
                }
            }
            line(&[at(-0.4, 0.38), at(0.4, 0.38)]);
        }
    }
}
