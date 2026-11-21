//! A tiny batched vector renderer on top of egui meshes.
//!
//! Everything for a frame goes into one mesh (fast), edges get a 1-px feather (anti-aliased),
//! and because egui blends with premultiplied alpha, colours with alpha = 0 but non-zero RGB
//! are *additive* — that's what makes the glows, sparkles and flares luminous.

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{vec2, Color32, Painter, Pos2, Rect, Shape, Vec2};
use std::f32::consts::TAU;

/// Straight-alpha colour → premultiplied `Color32`.
#[inline]
pub fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

/// Additive colour: adds `k`·rgb to whatever is underneath.
#[inline]
pub fn add(c: Color32, k: f32) -> Color32 {
    let k = k.clamp(0.0, 1.0);
    Color32::from_rgba_premultiplied(
        (c.r() as f32 * k) as u8,
        (c.g() as f32 * k) as u8,
        (c.b() as f32 * k) as u8,
        0,
    )
}

#[inline]
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

/// Scale a premultiplied colour (works for normal and additive colours).
#[inline]
pub fn fade(c: Color32, k: f32) -> Color32 {
    let k = k.clamp(0.0, 1.0);
    Color32::from_rgba_premultiplied(
        (c.r() as f32 * k) as u8,
        (c.g() as f32 * k) as u8,
        (c.b() as f32 * k) as u8,
        (c.a() as f32 * k) as u8,
    )
}

pub fn hsv(h: f32, s: f32, v: f32) -> Color32 {
    let h = (h - h.floor()) * 6.0;
    let i = h as i32;
    let f = h - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    let (r, g, b) = match i {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

const T: Color32 = Color32::TRANSPARENT;

pub struct Batch {
    pub mesh: Mesh,
    pub feather: f32,
}

impl Batch {
    pub fn new(feather: f32) -> Self {
        Batch {
            mesh: Mesh::default(),
            feather,
        }
    }

    #[inline]
    fn v(&mut self, pos: Pos2, color: Color32) -> u32 {
        let i = self.mesh.vertices.len() as u32;
        self.mesh.vertices.push(Vertex {
            pos,
            uv: WHITE_UV,
            color,
        });
        i
    }
    #[inline]
    fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.mesh.indices.extend_from_slice(&[a, b, c]);
    }
    #[inline]
    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.mesh.indices.extend_from_slice(&[a, b, c, a, c, d]);
    }

    fn segs(r: f32) -> usize {
        ((r * 0.8) as usize + 8).clamp(8, 72)
    }

    pub fn flush(&mut self, painter: &Painter) {
        if !self.mesh.indices.is_empty() {
            painter.add(Shape::mesh(std::mem::take(&mut self.mesh)));
        }
    }

    /// Concentric rings with colours at given radii (centre first). A general radial gradient.
    pub fn radial_rings(&mut self, c: Pos2, rings: &[(f32, Color32)]) {
        if rings.len() < 2 {
            return;
        }
        let rmax = rings.last().unwrap().0;
        let n = Self::segs(rmax.min(400.0));
        let center = self.v(c, rings[0].1);
        let mut prev: Option<u32> = None; // index of first vertex of previous ring
        let dirs: Vec<Vec2> = (0..n)
            .map(|k| {
                let a = TAU * k as f32 / n as f32;
                vec2(a.cos(), a.sin())
            })
            .collect();
        for (ri, &(r, col)) in rings.iter().enumerate() {
            if ri == 0 && r <= 0.0 {
                continue;
            }
            let start = self.mesh.vertices.len() as u32;
            for d in &dirs {
                self.v(c + *d * r, col);
            }
            match prev {
                None => {
                    for k in 0..n as u32 {
                        self.tri(center, start + k, start + (k + 1) % n as u32);
                    }
                }
                Some(p) => {
                    for k in 0..n as u32 {
                        let k1 = (k + 1) % n as u32;
                        self.quad(p + k, start + k, start + k1, p + k1);
                    }
                }
            }
            prev = Some(start);
        }
    }

    /// Solid anti-aliased disc.
    pub fn disc(&mut self, c: Pos2, r: f32, col: Color32) {
        if r < 1.2 {
            // tiny: a soft diamond is cheaper and looks the same
            let k = (r / 1.2).max(0.15);
            let col = fade(col, k);
            let rr = 1.3;
            let center = self.v(c, col);
            let pts = [
                self.v(c + vec2(rr, 0.0), T),
                self.v(c + vec2(0.0, rr), T),
                self.v(c + vec2(-rr, 0.0), T),
                self.v(c + vec2(0.0, -rr), T),
            ];
            for k in 0..4 {
                self.tri(center, pts[k], pts[(k + 1) % 4]);
            }
            return;
        }
        let f = self.feather;
        self.radial_rings(c, &[(0.0, col), (r - f * 0.5, col), (r + f * 0.5, T)]);
    }

    /// Radial gradient disc with an anti-aliased rim.
    pub fn gradient_disc(&mut self, c: Pos2, r: f32, inner: Color32, outer: Color32) {
        let f = self.feather;
        self.radial_rings(c, &[(0.0, inner), (r - f * 0.5, outer), (r + f * 0.5, T)]);
    }

    /// Soft additive glow (gaussian-ish falloff).
    pub fn glow(&mut self, c: Pos2, r: f32, col: Color32, k: f32) {
        if k <= 0.003 || r < 0.5 {
            return;
        }
        self.radial_rings(
            c,
            &[
                (0.0, add(col, k)),
                (r * 0.18, add(col, k * 0.75)),
                (r * 0.42, add(col, k * 0.32)),
                (r * 0.7, add(col, k * 0.09)),
                (r, T),
            ],
        );
    }

    /// Anti-aliased ring (circle outline).
    pub fn ring(&mut self, c: Pos2, r: f32, w: f32, col: Color32) {
        let (w, col) = if w < 1.0 { (1.0, fade(col, w)) } else { (w, col) };
        let f = self.feather;
        let r0 = (r - w * 0.5).max(0.0);
        let n = Self::segs(r);
        let radii = [(r0 - f).max(0.0), r0, r0 + w, r0 + w + f];
        let cols = [T, col, col, T];
        let base = self.mesh.vertices.len() as u32;
        for k in 0..n {
            let a = TAU * k as f32 / n as f32;
            let d = vec2(a.cos(), a.sin());
            for j in 0..4 {
                self.v(c + d * radii[j], cols[j]);
            }
        }
        for k in 0..n as u32 {
            let k1 = (k + 1) % n as u32;
            for j in 0..3u32 {
                self.quad(base + k * 4 + j, base + k * 4 + j + 1, base + k1 * 4 + j + 1, base + k1 * 4 + j);
            }
        }
    }

    pub fn line(&mut self, a: Pos2, b: Pos2, w: f32, col: Color32) {
        self.strip(&[a, b], &[w, w], &[col, col], false);
    }

    pub fn line2(&mut self, a: Pos2, b: Pos2, wa: f32, wb: f32, ca: Color32, cb: Color32) {
        self.strip(&[a, b], &[wa, wb], &[ca, cb], false);
    }

    pub fn polyline(&mut self, pts: &[Pos2], w: f32, col: Color32, closed: bool) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        let ws = vec![w; n];
        let cs = vec![col; n];
        self.strip(pts, &ws, &cs, closed);
    }

    /// A ribbon through `pts` with per-point width and colour, anti-aliased on both edges.
    pub fn strip(&mut self, pts: &[Pos2], widths: &[f32], cols: &[Color32], closed: bool) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        let f = self.feather;
        let base = self.mesh.vertices.len() as u32;
        for i in 0..n {
            let prev = if i > 0 {
                pts[i - 1]
            } else if closed {
                pts[n - 1]
            } else {
                pts[i]
            };
            let next = if i + 1 < n {
                pts[i + 1]
            } else if closed {
                pts[0]
            } else {
                pts[i]
            };
            let mut t = next - prev;
            let len = t.length();
            if len < 1e-4 {
                t = vec2(1.0, 0.0);
            } else {
                t /= len;
            }
            let nrm = vec2(-t.y, t.x);
            let (mut w, mut c) = (widths[i], cols[i]);
            if w < 1.0 {
                c = fade(c, w.max(0.0));
                w = 1.0;
            }
            let h = w * 0.5;
            let p = pts[i];
            self.v(p - nrm * (h + f), T);
            self.v(p - nrm * h, c);
            self.v(p + nrm * h, c);
            self.v(p + nrm * (h + f), T);
        }
        let segs = if closed { n } else { n - 1 };
        for i in 0..segs as u32 {
            let a = base + i * 4;
            let b = base + ((i + 1) % n as u32) * 4;
            for j in 0..3 {
                self.quad(a + j, a + j + 1, b + j + 1, b + j);
            }
        }
    }

    /// Filled star-shaped polygon (relative to `c`) with a radial colour gradient and AA rim.
    pub fn fan(&mut self, c: Pos2, pts: &[Pos2], center_col: Color32, edge_col: Color32) {
        let n = pts.len();
        if n < 3 {
            return;
        }
        let f = self.feather;
        let center = self.v(c, center_col);
        let base = self.mesh.vertices.len() as u32;
        for p in pts {
            let d = *p - c;
            let len = d.length().max(1e-3);
            let dir = d / len;
            self.v(*p - dir * f * 0.5, edge_col);
            self.v(*p + dir * f * 0.5, T);
        }
        for k in 0..n as u32 {
            let k1 = (k + 1) % n as u32;
            self.tri(center, base + k * 2, base + k1 * 2);
            self.quad(base + k * 2, base + k * 2 + 1, base + k1 * 2 + 1, base + k1 * 2);
        }
    }

    pub fn quad_cols(&mut self, p: [Pos2; 4], c: [Color32; 4]) {
        let a = self.v(p[0], c[0]);
        let b = self.v(p[1], c[1]);
        let cc = self.v(p[2], c[2]);
        let d = self.v(p[3], c[3]);
        self.quad(a, b, cc, d);
    }

    pub fn rect_v(&mut self, r: Rect, top: Color32, bottom: Color32) {
        self.quad_cols(
            [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()],
            [top, top, bottom, bottom],
        );
    }
}
