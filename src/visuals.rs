//! Visual presets and effects. Everything is computed analytically from the same master clock `u`
//! the audio engine uses, so a ball touches its wall — and sparkles — exactly when its note sounds.
//! Even the particle bursts are deterministic functions of (pendulum, hit number, time since hit),
//! so nothing has to be simulated or stored between frames.

use std::f32::consts::{PI, TAU};

use egui::{pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, Vec2};

use crate::gfx::{add, alpha, hsv, mix, Batch};
use crate::params::*;

pub struct VisFrame<'a> {
    pub p: &'a Params,
    pub u: f64,
    pub rate: f64,
    pub rect: Rect,
    pub note_pos: &'a [f32],
    pub sync: f32,
    /// Wall-clock seconds (for twinkles and background motion).
    pub time: f64,
    /// Current output level 0..1 (audio-reactive effects).
    pub level: f32,
    /// Accumulated auto-rotation in radians.
    pub spin: f32,
    /// Area the background fills (the whole window); `rect` is where the scene is centred.
    pub bg_rect: Rect,
    /// 1 = full detail, lower for thumbnails (fewer particles, shorter trails).
    pub quality: f32,
    /// Calm mode: softer flashes, no screen-wide flash, no camera motion.
    pub calm: bool,
}

#[derive(Clone, Copy, Default)]
pub struct PState {
    pub p: f64,
    pub q: f64,
    pub since: f32,
    pub vel: f32,
    pub flash: f32,
}

pub struct BallHit {
    pub pendulum: usize,
    pub pos: Pos2,
    pub radius: f32,
}

// ---------------------------------------------------------------- palettes

fn hex(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

pub struct Pal {
    stops: Vec<Color32>,
    pub bg_top: Color32,
    pub bg_bottom: Color32,
    pub guide: Color32,
}

pub fn palette(p: Palette) -> Pal {
    let (stops, top, bottom, guide): (&[u32], u32, u32, u32) = match p {
        Palette::Aurora => (&[0x3df5c8, 0x46b4ff, 0x8a6bff, 0xe86bff], 0x050b18, 0x0b1a2a, 0x5aa0c8),
        Palette::Sunset => (&[0xffd166, 0xff8c42, 0xef476f, 0x9b5de5], 0x1a0b1e, 0x2b1028, 0xc07090),
        Palette::Ocean => (&[0x90e0ef, 0x00b4d8, 0x0077b6, 0x4361ee], 0x020c1b, 0x04213a, 0x3a7ca5),
        Palette::Neon => (&[0x39ff14, 0x00f0ff, 0xff00e5, 0xfff200], 0x050505, 0x0d0d14, 0x707090),
        Palette::Ember => (&[0xfff3b0, 0xffb703, 0xfb5607, 0xd00000], 0x120604, 0x1f0a06, 0xa05030),
        Palette::Forest => (&[0xd8f3dc, 0x95d5b2, 0x52b788, 0x2d6a4f], 0x07120c, 0x0c1f15, 0x4f8a6a),
        Palette::Pastel => (&[0xffadad, 0xffd6a5, 0xcaffbf, 0x9bf6ff, 0xbdb2ff], 0x16151d, 0x22202c, 0x8a86a0),
        Palette::Vapor => (&[0xff71ce, 0x01cdfe, 0x05ffa1, 0xb967ff], 0x140a22, 0x24103a, 0x9a6ad0),
        Palette::Rainbow => (
            &[0xff4d4d, 0xffa64d, 0xfff24d, 0x4dff88, 0x4dc3ff, 0x9a4dff, 0xff4dd2],
            0x0a0a10,
            0x12121c,
            0x8080a0,
        ),
        Palette::Moonlight => (&[0xf8f9fa, 0xced4da, 0x8fa7c9, 0x6c7aa8], 0x05070d, 0x0d1220, 0x60708c),
        Palette::Gold => (&[0xfff1c1, 0xf6d365, 0xd4a017, 0xa67c00], 0x0d0a05, 0x1a140a, 0x9c8040),
        Palette::Mono => (&[0xffffff, 0xd0d0d0, 0xa0a0a0], 0x000000, 0x0a0a0a, 0x707070),
        Palette::Synthwave => (&[0xfff275, 0xff8c42, 0xff3c8e, 0xa23cff, 0x2de2e6], 0x0d0221, 0x261447, 0xff3c8e),
        Palette::Ice => (&[0xffffff, 0xcaf0f8, 0x90e0ef, 0x48cae4, 0x0096c7], 0x020617, 0x0b1a33, 0x7fb8d8),
        Palette::Candy => (&[0xff99c8, 0xfcf6bd, 0xd0f4de, 0xa9def9, 0xe4c1f9], 0x1b1424, 0x2a1d36, 0xc8a2d8),
        Palette::Jungle => (&[0xeeef20, 0xaacc00, 0x55a630, 0x2b9348, 0x007f5f], 0x03120a, 0x0a2214, 0x5c9a5c),
        Palette::Cosmic => (&[0xf72585, 0xb5179e, 0x7209b7, 0x4361ee, 0x4cc9f0], 0x03001c, 0x10002b, 0x7a5cff),
        Palette::Sakura => (&[0xfff0f3, 0xffccd5, 0xff8fa3, 0xff4d6d, 0xc9184a], 0x1a0d12, 0x2b141c, 0xd08098),
        Palette::Matrix => (&[0xd8ffd8, 0x7dff7d, 0x22e022, 0x00a000], 0x000500, 0x001400, 0x2a8a2a),
        Palette::FireIce => (&[0x48cae4, 0x90e0ef, 0xffffff, 0xffb703, 0xfb5607], 0x060812, 0x140a0a, 0x8a8aa0),
        Palette::Coral => (&[0xffcdb2, 0xffb4a2, 0xe5989b, 0x6d6875, 0x2ec4b6], 0x0b1416, 0x10222a, 0x6aa6a6),
        Palette::Twilight => (&[0xffe8d6, 0xf4a261, 0xe76f51, 0x6a4c93, 0x1982c4], 0x0b0c1f, 0x1a1235, 0x8a7ab0),
    };
    Pal {
        stops: stops.iter().map(|&c| hex(c)).collect(),
        bg_top: hex(top),
        bg_bottom: hex(bottom),
        guide: hex(guide),
    }
}

impl Pal {
    pub fn at(&self, t: f32) -> Color32 {
        let n = self.stops.len();
        if n == 1 {
            return self.stops[0];
        }
        let x = t.clamp(0.0, 1.0) * (n - 1) as f32;
        let i = (x as usize).min(n - 2);
        mix(self.stops[i], self.stops[i + 1], x - i as f32)
    }
}

#[inline]
fn h01(i: usize, salt: u64) -> f32 {
    hit_hash(i, 0x5eed, salt)
}

#[inline]
fn pingpong(x: f32) -> f32 {
    1.0 - (2.0 * (x - x.floor()) - 1.0).abs()
}

// ---------------------------------------------------------------- geometry

struct Geo {
    rect: Rect,
    c: Pos2,
    r: f32,
    rot: f32,
    mirror: bool,
    zoom: f32,
    amp: f32,
    n: usize,
    rate: f64,
    /// Master clock (sync cycles) and wall-clock seconds, for presets that draw more than balls.
    u: f64,
    /// Gentle camera sway -1..1 and slow orbit angle for the 3D presets (both still in Calm mode).
    sway: f32,
    orbit: f32,
    /// Detail 0..1 (thumbnails and kaleidoscope copies use less).
    detail: f32,
}

impl Geo {
    /// Camera transform: mirror, rotate, zoom about the centre.
    fn xf(&self, p: Pos2) -> Pos2 {
        let mut d = p - self.c;
        if self.mirror {
            d.x = -d.x;
        }
        if self.rot != 0.0 {
            let (s, c) = self.rot.sin_cos();
            d = vec2(d.x * c - d.y * s, d.x * s + d.y * c);
        }
        self.c + d * self.zoom
    }
    fn t(&self, i: usize) -> f32 {
        if self.n <= 1 {
            0.5
        } else {
            i as f32 / (self.n - 1) as f32
        }
    }
    fn col_x(&self, i: usize) -> f32 {
        let n = self.n.max(1) as f32;
        self.rect.left() + self.rect.width() * (0.05 + 0.9 * (i as f32 + 0.5) / n)
    }
}

#[inline]
fn tri(p: f64) -> f32 {
    let f = (p - p.floor()) as f32;
    if f < 0.5 {
        1.0 - 4.0 * f
    } else {
        -3.0 + 4.0 * f
    }
}

#[inline]
fn fracf(x: f64) -> f32 {
    (x - x.floor()) as f32
}

fn copies(p: &Params) -> usize {
    match p.visual {
        VisualPreset::Galaxy => 2,
        VisualPreset::Helix => 2,
        VisualPreset::Mandala => 2 * p.polygon_sides.max(3) as usize,
        _ => 1,
    }
}

fn depth_sorted(v: VisualPreset) -> bool {
    matches!(
        v,
        VisualPreset::PendulumRow3D
            | VisualPreset::Helix
            | VisualPreset::Globe
            | VisualPreset::Atom
            | VisualPreset::Tunnel
            | VisualPreset::TorusKnot
    )
}

/// Pendulum lengths for presets that show real pendulums (slowest = longest), 0..1.
fn pendulum_length(p: &Params, i: usize) -> f32 {
    let n = p.pendulums;
    if n <= 1 {
        return 1.0;
    }
    let w0 = p.swings(0) as f32;
    let wn = p.swings(n - 1) as f32;
    let wi = p.swings(i) as f32;
    let lo = (w0 / wn).powi(2);
    let li = (w0 / wi).powi(2);
    let norm = if (1.0 - lo).abs() < 1e-6 { 1.0 } else { (li - lo) / (1.0 - lo) };
    0.3 + 0.7 * norm
}

/// A small perspective camera for the 3D presets: turn about the vertical axis, tip forward, project.
/// World y points down (like the screen). Returns the screen position and the perspective scale
/// (larger = nearer).
fn cam3(g: &Geo, v: [f32; 3], yaw: f32, pitch: f32, dist: f32, scale: f32) -> (Pos2, f32) {
    let (sy, cy) = yaw.sin_cos();
    let x = v[0] * cy - v[2] * sy;
    let z = v[0] * sy + v[2] * cy;
    let (sp, cp) = pitch.sin_cos();
    let y = v[1] * cp - z * sp;
    let z2 = v[1] * sp + z * cp;
    let s = dist / (dist + z2).max(0.2);
    (pos2(g.c.x + x * s * scale, g.c.y + y * s * scale), s)
}

/// Pendulum-wave machine: x = swing, y = down from the bar, z = along the bar (0 = nearest pendulum).
fn row3d_project(g: &Geo, x: f32, y: f32, z: f32) -> (Pos2, f32) {
    let row_len: f32 = 3.6;
    let (q, s) = cam3(
        g,
        [x, y - 1.08, (z - 0.5) * row_len],
        0.46 + 0.12 * g.sway,
        0.26,
        7.5,
        g.r * 0.70,
    );
    (q, ((s - 0.78) / 0.56).clamp(0.0, 1.0))
}

/// A point on the torus: `th` around the ring, `phi` around the tube (0 = outer equator).
fn torus_point(g: &Geo, th: f32, phi: f32) -> (Pos2, f32) {
    let tube = 0.40 * (0.55 + 0.45 * g.amp);
    let ring = 1.0 + tube * phi.cos();
    let (q, s) = cam3(g, [ring * th.cos(), -tube * phi.sin(), ring * th.sin()], g.orbit, 0.66, 5.0, g.r * 0.72);
    (q, ((s - 0.78) / 0.50).clamp(0.0, 1.0))
}

/// Twist between neighbouring pendulums in turns, wrapped to the shortest way round (-0.5..0.5).
/// Curves drawn through the balls use it so they always take the simplest path the eye would.
fn neighbour_twist(p: &Params, u: f64) -> f32 {
    let d = p.spread as f64 * u;
    ((d + 0.5) - (d + 0.5).floor() - 0.5) as f32
}

/// Double helix: fractional rung index `s`, strand 0 or 1. Returns raw position and depth.
fn helix_point(g: &Geo, s: f32, turns: f32, strand: usize) -> (Pos2, f32) {
    let n1 = (g.n.max(2) - 1) as f32;
    let an = TAU * turns + strand as f32 * PI;
    let rad = g.rect.height() * 0.30 * (0.45 + 0.55 * g.amp);
    let xx = g.rect.left() + g.rect.width() * (0.07 + 0.86 * s / n1);
    let depth = 0.5 + 0.5 * an.sin();
    // a slight three-quarter view: the near side of each turn leans toward the viewer
    (pos2(xx + an.sin() * rad * 0.34, g.c.y - an.cos() * rad * (0.92 + 0.16 * depth)), depth)
}

/// Note highway: lane -1..1, z = 0 at the strike line, larger = further in the future.
fn highway(g: &Geo, lane: f32, z: f32) -> (Pos2, f32) {
    let h = g.rect.height();
    let horizon = g.rect.top() + h * 0.17;
    let strike = g.rect.bottom() - h * 0.15;
    let s = 1.0 / (1.0 + z.max(-0.4) * 1.55);
    (pos2(g.c.x + lane * g.rect.width().min(h * 1.9) * 0.46 * s, horizon + (strike - horizon) * s), s)
}

/// How much master clock one unit of highway depth covers (about one swing of the slowest pendulum).
fn highway_window(p: &Params) -> f64 {
    0.8 / (p.trigger.spec().0 * p.swings(0)).max(1.0)
}

const HIGHWAY_FAR: f32 = 6.5;

const POND_TILT: f32 = 0.5;

fn pond_anchor(g: &Geo, i: usize) -> Pos2 {
    let golden = PI * (3.0 - 5f32.sqrt());
    let rr = g.r * 1.25 * ((i as f32 + 0.5) / g.n.max(1) as f32).sqrt();
    let an = i as f32 * golden;
    g.c + vec2(an.cos() * rr, an.sin() * rr * POND_TILT + g.r * 0.22)
}

/// Things further up the pond are further away, so they draw a little smaller.
fn pond_scale(g: &Geo, at: Pos2) -> f32 {
    (0.78 + 0.3 * (at.y - g.c.y) / g.r.max(1.0)).clamp(0.5, 1.2)
}

/// Stained glass: every pane's seed swings on an arc around its home in a sunflower layout.
fn glass_seed(g: &Geo, i: usize, x: f32) -> Pos2 {
    let golden = PI * (3.0 - 5f32.sqrt());
    let rad = g.r * 0.93 * ((i as f32 + 0.5) / g.n.max(1) as f32).sqrt();
    let an = i as f32 * golden + 0.55 * g.amp * x;
    g.c + vec2(an.cos(), an.sin()) * rad
}

fn string_art_point(g: &Geo, angle: f32) -> Pos2 {
    g.c + vec2(angle.cos(), angle.sin()) * g.r * 0.93
}

/// Metronome layout: each one gets its own cell so arms never cross.
/// Returns (pivot, arm length, max angle, weight position along the arm 0..1).
fn metro_cell(p: &Params, g: &Geo, i: usize) -> (Pos2, f32, f32, f32) {
    let n = g.n.max(1);
    let aspect = g.rect.width() / g.rect.height().max(1.0);
    let cols = ((n as f32 * aspect * 1.4).sqrt().ceil() as usize).clamp(1, n);
    let rows = n.div_ceil(cols);
    let cols = n.div_ceil(rows); // balance the rows so the last one isn't a stub
    let cw = g.rect.width() * 0.96 / cols as f32;
    let ch = g.rect.height() * 0.9 / rows as f32;
    let (col, row) = (i % cols, i / cols);
    let in_row = if row == rows - 1 { n - row * cols } else { cols };
    let x0 = g.c.x - cw * in_row as f32 * 0.5;
    let top = g.c.y - ch * rows as f32 * 0.5;
    let pivot = pos2(x0 + cw * (col as f32 + 0.5), top + ch * (row as f32 + 0.84));
    let thmax = 0.18 + 0.42 * g.amp;
    let len = (ch * 0.74).min(cw * 0.47 / thmax.sin().max(0.05));
    // a slower metronome has its weight higher up the arm, just like the real thing
    let wf = 0.36 + 0.52 * pendulum_length(p, i);
    (pivot, len, thmax, wf)
}

fn row3d_len(p: &Params, i: usize) -> f32 {
    0.7 + 1.0 * pendulum_length(p, i)
}

const ROW3D_FLOOR: f32 = 1.95;

fn globe_project(g: &Geo, lat: f32, lon: f32) -> (Pos2, f32) {
    let (x, y, z) = (lat.cos() * lon.sin(), lat.sin(), lat.cos() * lon.cos());
    let tl: f32 = 0.38;
    let y2 = y * tl.cos() - z * tl.sin();
    let z2 = y * tl.sin() + z * tl.cos();
    let rr = g.r * 0.92;
    (g.c + vec2(x * rr, -y2 * rr), 0.5 + 0.5 * z2)
}

fn tunnel_scale(t: f32) -> f32 {
    1.0 / (0.55 + t * 2.4)
}

fn atom_point(g: &Geo, i: usize, a: f32) -> (Pos2, f32) {
    let rr = g.r * (0.25 + 0.72 * g.t(i));
    let tilt = PI * i as f32 / g.n.max(1) as f32;
    let local = vec2(a.cos() * rr, a.sin() * rr * 0.32);
    let (s, c) = tilt.sin_cos();
    (
        g.c + vec2(local.x * c - local.y * s, local.x * s + local.y * c),
        0.5 + 0.5 * a.sin(),
    )
}

/// Ridgelines: baseline of row i and the height of the travelling peak.
fn ridge_row(g: &Geo, i: usize) -> (f32, f32) {
    let n = g.n.max(1) as f32;
    let h = g.rect.height();
    let spacing = h * 0.66 / n;
    let y0 = g.rect.top() + h * 0.24 + spacing * (i as f32 + 0.5);
    (y0, (spacing * 2.4).min(h * 0.16))
}

fn strings_span(g: &Geo) -> (f32, f32) {
    (g.rect.top() + g.rect.height() * 0.1, g.rect.bottom() - g.rect.height() * 0.1)
}

/// Ball position (camera-transformed) and depth 0..1 (1 = nearest).
fn pos_at(p: &Params, g: &Geo, i: usize, c: usize, ph: f64, q: f64) -> (Pos2, f32) {
    let x = (ph * std::f64::consts::TAU).cos() as f32;
    let a = (ph * std::f64::consts::TAU) as f32;
    let t = g.t(i);
    let amp = g.amp;
    let rect = g.rect;
    let (w, h) = (rect.width(), rect.height());
    let res = match p.visual {
        VisualPreset::NestedPendulums => {
            let pivot = pos2(g.c.x, rect.top() + h * 0.07);
            let len = h * 0.86 * pendulum_length(p, i);
            let th = amp * 1.05 * x;
            (pivot + vec2(th.sin(), th.cos()) * len, 1.0)
        }
        VisualPreset::PendulumRow3D => {
            // real pendulum-wave machine: longer strings swing slower
            let len = row3d_len(p, i);
            let th = amp * 0.6 * x;
            row3d_project(g, len * th.sin(), len * th.cos(), t)
        }
        VisualPreset::TopDownSnake => {
            let y = rect.top() + h * (0.08 + 0.84 * t);
            (pos2(g.c.x + x * amp * w * 0.42, y), 1.0)
        }
        VisualPreset::ConcentricArcs => {
            let base = pos2(g.c.x, rect.top() + h * 0.78);
            let rr = g.r.min(h * 0.68) * (0.14 + 0.86 * t) * 1.05;
            let an = PI * (1.0 - tri(ph)) * 0.5;
            (base + vec2(an.cos(), -an.sin()) * rr, 1.0)
        }
        VisualPreset::Orbits | VisualPreset::Galaxy => {
            let rr = g.r * (0.1 + 0.88 * t);
            let an = a + c as f32 * PI;
            let wob = if p.visual == VisualPreset::Galaxy {
                1.0 + 0.05 * (an * 3.0).sin()
            } else {
                1.0
            };
            (g.c + vec2(an.cos(), -an.sin()) * rr * wob, 1.0)
        }
        VisualPreset::BouncingBalls => {
            let floor = rect.bottom() - h * 0.1;
            let ratio = (p.swings(0) / p.swings(i)) as f32;
            let hh = h * 0.78 * amp * ratio * ratio;
            let s = fracf(q);
            (pos2(g.col_x(i), floor - hh * 4.0 * s * (1.0 - s)), 1.0)
        }
        VisualPreset::Ripples => {
            // a pond seen from the bank: each pendulum is a drop hopping above its own spot
            let anchor = pond_anchor(g, i);
            let sq = fracf(q);
            (anchor - vec2(0.0, g.r * 0.5 * amp * 4.0 * sq * (1.0 - sq) * pond_scale(g, anchor)), 1.0)
        }
        VisualPreset::Flower => {
            let an = TAU * i as f32 / g.n.max(1) as f32 - PI * 0.5;
            let rr = g.r * (0.52 + 0.44 * amp * x);
            (g.c + vec2(an.cos(), an.sin()) * rr, 1.0)
        }
        VisualPreset::Lissajous => {
            let rr = g.r * (0.12 + 0.86 * t);
            let wv = p.swings(i);
            let partner = p.swings(g.n.saturating_sub(1).saturating_sub(i)) + 1.0;
            let yph = ph * partner / wv;
            let y = (yph * std::f64::consts::TAU).sin() as f32;
            (g.c + vec2(x, -y) * rr, 1.0)
        }
        VisualPreset::Helix => {
            let turns = fracf(ph);
            helix_point(g, i as f32, turns, c)
        }
        VisualPreset::Metronomes => {
            let (pivot, len, thmax, wf) = metro_cell(p, g, i);
            let th = thmax * x;
            (pivot + vec2(th.sin(), -th.cos()) * len * wf, 1.0)
        }
        VisualPreset::RibbonWave => {
            let xx = rect.left() + w * (0.05 + 0.9 * t);
            (pos2(xx, g.c.y - x * amp * h * 0.36), 1.0)
        }
        VisualPreset::Mandala => {
            // every sector holds a mirrored pair of arms, so the figure is truly symmetric
            let sides = p.polygon_sides.max(3) as f32;
            let rr = g.r * (0.10 + 0.88 * t);
            let wedge = PI / sides;
            let al = wedge * (0.5 + 0.5 * x * amp);
            let base = TAU * (c / 2) as f32 / sides - PI * 0.5;
            let an = if c % 2 == 0 { base + al } else { base - al };
            (g.c + vec2(an.cos(), an.sin()) * rr, 1.0)
        }
        VisualPreset::Spirograph => {
            let rr = g.r * (0.25 + 0.7 * t);
            let lobes = 2.0 + (i % 4) as f32;
            let a2 = -a * lobes;
            let r1 = rr * 0.68;
            let r2 = rr * 0.32 * amp;
            (
                g.c + vec2(a.cos(), -a.sin()) * r1 + vec2(a2.cos(), -a2.sin()) * r2,
                1.0,
            )
        }
        VisualPreset::Strings => {
            let (top, bot) = strings_span(g);
            let mid = (top + bot) * 0.5;
            (pos2(g.col_x(i), mid - tri(ph) * (bot - top) * 0.5 * amp), 1.0)
        }
        VisualPreset::Tunnel => {
            let s = tunnel_scale(t);
            let rad = g.r * 0.5 * s;
            (g.c + vec2(a.cos(), -a.sin()) * rad, (1.0 - t * 0.9).clamp(0.0, 1.0))
        }
        VisualPreset::Globe => {
            let lat = (-0.42 + 0.84 * t) * PI;
            globe_project(g, lat, a)
        }
        VisualPreset::Equalizer => {
            let base = rect.bottom() - h * 0.14;
            let (per, _) = p.trigger.spec();
            let dqdt = (p.swings(i) * per * g.rate).max(1e-9);
            let since = fracf(q) as f64 / dqdt;
            let env = (-since * 1.4).exp() as f32;
            let hh = h * 0.7 * (0.05 + 0.95 * env * amp);
            (pos2(g.col_x(i), base - hh), 1.0)
        }
        VisualPreset::Sunburst => {
            let turn = (ph / p.swings(i).max(1.0)) as f32 * TAU * 0.25; // the whole burst slowly turns once per 4 cycles
            let an = TAU * i as f32 / g.n.max(1) as f32 - PI * 0.5 + turn;
            let len = g.r * (0.32 + 0.6 * (0.5 + 0.5 * x * amp));
            (g.c + vec2(an.cos(), an.sin()) * len, 1.0)
        }
        VisualPreset::Fireflies => {
            let hx = h01(i, 1);
            let hy = h01(i, 2);
            let anchor = pos2(rect.left() + w * (0.1 + 0.8 * hx), rect.top() + h * (0.12 + 0.76 * hy));
            let wander = vec2(a.cos(), (a * 0.5 + hx * 6.0).sin() * 0.6) * g.r * 0.13 * amp;
            (anchor + wander, 1.0)
        }
        VisualPreset::Atom => atom_point(g, i, a),
        VisualPreset::Harmonograph => {
            // a pen moved by two pendulums at once: this one (x) and its faster neighbour (y)
            let nb = (i + 1).min(g.n.saturating_sub(1));
            let ratio = if nb == i { 1.0 + 1.0 / p.swings(i).max(1.0) } else { p.swings(nb) / p.swings(i) };
            let y = (ph * ratio * std::f64::consts::TAU + std::f64::consts::FRAC_PI_2 * 0.6).sin() as f32;
            let rr = g.r * (0.34 + 0.62 * t) * (0.55 + 0.45 * amp);
            let rot = PI * t * 0.5;
            let (s, cr) = rot.sin_cos();
            let v = vec2(x, y) * rr;
            (g.c + vec2(v.x * cr - v.y * s, v.x * s + v.y * cr), 1.0)
        }
        VisualPreset::Ridgelines => {
            let (y0, peak) = ridge_row(g, i);
            (pos2(g.c.x + x * amp * w * 0.4, y0 - peak), 1.0)
        }
        VisualPreset::AuroraCurtains => {
            let base = rect.top() + h * 0.66;
            (pos2(g.col_x(i), base - x * amp * h * 0.17), 1.0)
        }
        VisualPreset::TorusKnot => torus_point(g, TAU * i as f32 / g.n.max(1) as f32, TAU * fracf(ph)),
        VisualPreset::Cymatics => {
            let an = TAU * i as f32 / g.n.max(1) as f32 - PI * 0.5;
            (g.c + vec2(an.cos(), an.sin()) * g.r * (0.95 + 0.04 * x * amp), 1.0)
        }
        VisualPreset::StainedGlass => (glass_seed(g, i, x), 1.0),
        VisualPreset::NoteHighway => {
            let lane = (i as f32 + 0.5) / g.n.max(1) as f32 * 2.0 - 1.0;
            (highway(g, lane, 0.0).0, 1.0)
        }
        VisualPreset::StringArt => {
            let home = TAU * i as f32 / g.n.max(1) as f32 - PI * 0.5;
            (string_art_point(g, home + TAU * fracf(ph)), 1.0)
        }
    };
    (g.xf(res.0), res.1)
}

// ---------------------------------------------------------------- state & colour

pub fn pendulum_state(f: &VisFrame, i: usize, u: f64) -> PState {
    let p = f.p;
    let (per, off) = p.trigger.spec();
    let w = p.swings(i);
    let ph = w * u;
    let q = (ph - off) * per;
    let k = q.floor();
    let s = (q - k) as f32;
    let dqdt = (w * per * f.rate).max(1e-9) as f32;
    let since = s / dqdt;
    let pos = f.note_pos.get(i).copied().unwrap_or(0.5);
    let vel = hit_velocity(p, i, k as i64, pos).unwrap_or(0.0);
    let decay = 0.06 + 0.7 * p.flash;
    let mut flash = if p.flash > 0.0 { vel * (-since / decay).exp() } else { 0.0 };
    if f.calm {
        flash *= 0.55;
    }
    PState {
        p: ph,
        q,
        since,
        vel,
        flash,
    }
}

fn color_for(f: &VisFrame, pal: &Pal, g: &Geo, i: usize, st: &PState) -> Color32 {
    let t = g.t(i);
    match f.p.color_mode {
        ColorMode::ByPendulum => pal.at(t),
        ColorMode::ByPitch => pal.at(f.note_pos.get(i).copied().unwrap_or(t)),
        ColorMode::ByPhase => pal.at(0.5 + 0.5 * (st.p * std::f64::consts::TAU).cos() as f32),
        ColorMode::CycleShift => pal.at(pingpong(t + fracf(f.u))),
        ColorMode::Rainbow => hsv(t * 0.85 + (f.time * 0.025) as f32, 0.65, 1.0),
        ColorMode::Unison => pal.at(0.5 + (t - 0.5) * (1.0 - f.sync * f.sync)),
    }
}

// ---------------------------------------------------------------- shapes

fn shape_points(shape: BallShape, c: Pos2, r: f32, rot: f32) -> Vec<Pos2> {
    let poly = |n: usize, rr: f32, start: f32| -> Vec<Pos2> {
        (0..n)
            .map(|k| {
                let a = start + TAU * k as f32 / n as f32;
                c + vec2(a.cos(), a.sin()) * rr
            })
            .collect()
    };
    let starry = |n: usize, r1: f32, r2: f32| -> Vec<Pos2> {
        (0..n * 2)
            .map(|k| {
                let a = rot - PI * 0.5 + PI * k as f32 / n as f32;
                let rr = if k % 2 == 0 { r1 } else { r2 };
                c + vec2(a.cos(), a.sin()) * rr
            })
            .collect()
    };
    match shape {
        BallShape::Circle | BallShape::Ring => poly(((r * 0.8) as usize + 10).clamp(10, 48), r, rot),
        BallShape::Star => starry(5, r * 1.3, r * 0.55),
        BallShape::Spark => starry(4, r * 1.55, r * 0.32),
        BallShape::Diamond => poly(4, r * 1.3, rot - PI * 0.5),
        BallShape::Square => poly(4, r * 1.2, rot + PI * 0.25),
        BallShape::Triangle => poly(3, r * 1.4, rot - PI * 0.5),
        BallShape::Hexagon => poly(6, r * 1.12, rot),
        BallShape::Flower => (0..40)
            .map(|k| {
                let a = rot + TAU * k as f32 / 40.0;
                c + vec2(a.cos(), a.sin()) * r * (0.78 + 0.42 * (5.0 * a - 5.0 * rot).cos())
            })
            .collect(),
        BallShape::Heart => (0..36)
            .map(|k| {
                let tt = TAU * k as f32 / 36.0;
                let x = 16.0 * tt.sin().powi(3);
                let y = 13.0 * tt.cos() - 5.0 * (2.0 * tt).cos() - 2.0 * (3.0 * tt).cos() - (4.0 * tt).cos();
                let (s, cc) = rot.sin_cos();
                let v = vec2(x, -y - 2.5) * (r * 0.075);
                c + vec2(v.x * cc - v.y * s, v.x * s + v.y * cc)
            })
            .collect(),
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_ball(
    b: &mut Batch,
    p: &Params,
    pos: Pos2,
    r: f32,
    col: Color32,
    flash: f32,
    a: f32,
    rot: f32,
    time: f64,
    react: f32,
) {
    let glow = p.glow;
    if glow > 0.0 {
        b.glow(
            pos,
            r * (2.4 + 3.2 * flash + glow * 1.6),
            col,
            a * glow * (0.18 + 0.55 * flash) * react,
        );
    }
    let core = mix(col, Color32::WHITE, 0.08 + 0.6 * flash);
    let rr = r * (1.0 + 0.4 * flash);
    let shape = p.ball_shape;
    if shape == BallShape::Ring {
        b.ring(pos, rr, (rr * 0.32).max(1.5), alpha(core, a));
        if p.ball_style == BallStyle::Glass || p.ball_style == BallStyle::Gradient {
            b.disc(pos, rr * 0.3, alpha(core, a * 0.8));
        }
        if p.ball_style == BallStyle::Neon {
            b.ring(pos, rr, rr * 0.9, add(col, a * 0.35));
        }
        return;
    }
    let pts = shape_points(shape, pos, rr, rot);
    match p.ball_style {
        BallStyle::Glow => {
            b.fan(pos, &pts, alpha(core, a), alpha(core, a));
            b.disc(pos, rr * 0.45, add(Color32::WHITE, a * (0.25 + 0.5 * flash)));
        }
        BallStyle::Gradient => b.fan(
            pos,
            &pts,
            alpha(mix(core, Color32::WHITE, 0.45), a),
            alpha(mix(col, Color32::BLACK, 0.2), a),
        ),
        BallStyle::Glass => {
            b.fan(
                pos,
                &pts,
                alpha(mix(core, Color32::WHITE, 0.25), a),
                alpha(mix(col, Color32::BLACK, 0.45), a),
            );
            // specular highlight
            let hp = pos + vec2(-0.33, -0.38) * rr;
            b.radial_rings(
                hp,
                &[
                    (0.0, alpha(Color32::WHITE, 0.75 * a)),
                    (rr * 0.22, alpha(Color32::WHITE, 0.35 * a)),
                    (rr * 0.42, Color32::TRANSPARENT),
                ],
            );
            // rim light
            b.polyline(&pts, (rr * 0.1).max(0.8), add(col, a * 0.5), true);
        }
        BallStyle::Outline => {
            b.polyline(&pts, (rr * 0.22).max(1.4), alpha(core, a), true);
        }
        BallStyle::Neon => {
            b.polyline(&pts, rr * 1.1, add(col, a * 0.22), true);
            b.polyline(&pts, (rr * 0.24).max(1.5), alpha(mix(core, Color32::WHITE, 0.4), a), true);
        }
        BallStyle::Plasma => {
            let wob = 0.85 + 0.15 * ((time * 6.0) as f32 + rot * 3.0).sin();
            b.glow(pos, rr * 2.2 * wob, col, a * 0.9);
            b.fan(pos, &pts, add(Color32::WHITE, a * 0.9), add(col, a * 0.5));
        }
    }
}

// ---------------------------------------------------------------- backgrounds

fn draw_background(b: &mut Batch, f: &VisFrame, pal: &Pal) {
    let p = f.p;
    let rect = f.bg_rect;
    let q = f.quality.clamp(0.05, 1.0);
    let c = rect.center();
    let diag = rect.size().length() * 0.5;
    let mind = rect.width().min(rect.height());
    let speed = (0.15 + p.bg_motion * 1.8) as f64;
    let t = (f.time * speed) as f32;
    let react = 1.0 + p.audio_react * f.level * 1.6;

    if p.background == Background::Deep {
        b.rect_v(rect, mix(pal.bg_top, Color32::BLACK, 0.6), mix(pal.bg_bottom, Color32::BLACK, 0.6));
    } else {
        b.rect_v(rect, pal.bg_top, pal.bg_bottom);
    }

    match p.background {
        Background::Gradient | Background::Deep => {}
        Background::Radial => {
            b.glow(c, diag * 1.1, pal.at(0.45), 0.22 * react);
            b.glow(c, mind * 0.45, pal.at(0.8), 0.10 * react);
        }
        Background::Starfield => {
            let n = (320.0 * q) as usize;
            let ang = t * 0.012;
            let (sa, ca) = ang.sin_cos();
            for k in 0..n {
                let hx = h01(k, 11) * 2.0 - 1.0;
                let hy = h01(k, 12) * 2.0 - 1.0;
                let hs = h01(k, 13);
                let ht = h01(k, 14);
                let v = vec2(hx, hy) * diag;
                let pos = c + vec2(v.x * ca - v.y * sa, v.x * sa + v.y * ca);
                if !rect.contains(pos) {
                    continue;
                }
                let tw = 0.55 + 0.45 * ((f.time as f32) * (0.6 + 2.4 * ht) + ht * 40.0).sin();
                let size = 0.5 + 1.8 * hs.powi(3);
                let col = mix(Color32::WHITE, pal.at(h01(k, 15)), 0.4);
                b.disc(pos, size, add(col, (0.25 + 0.65 * tw) * (0.6 + 0.4 * react)));
                if hs > 0.94 {
                    let len = size * 7.0 * tw;
                    b.line(pos - vec2(len, 0.0), pos + vec2(len, 0.0), 1.0, add(col, 0.35 * tw));
                    b.line(pos - vec2(0.0, len), pos + vec2(0.0, len), 1.0, add(col, 0.35 * tw));
                    b.glow(pos, size * 6.0, col, 0.25 * tw);
                }
            }
            b.glow(c, diag, pal.at(0.6), 0.05 * react);
        }
        Background::Nebula => {
            for m in 0..8usize {
                let fm = m as f32;
                let cc = c + vec2(
                    (t * 0.07 * (1.0 + fm * 0.13) + fm * 1.3).sin(),
                    (t * 0.05 * (1.0 + fm * 0.11) + fm * 2.1).cos(),
                ) * mind * 0.48;
                let rr = mind * (0.35 + 0.35 * h01(m, 21));
                b.glow(cc, rr, pal.at(h01(m, 22)), (0.09 + 0.07 * h01(m, 23)) * react);
            }
            // a sprinkle of faint stars
            for k in 0..(120.0 * q) as usize {
                let pos = pos2(
                    rect.left() + rect.width() * h01(k, 31),
                    rect.top() + rect.height() * h01(k, 32),
                );
                let tw = 0.5 + 0.5 * ((f.time as f32) * (0.5 + 2.0 * h01(k, 33)) + k as f32).sin();
                b.disc(pos, 0.6 + 0.9 * h01(k, 34), add(Color32::WHITE, 0.15 + 0.35 * tw));
            }
        }
        Background::Aurora => {
            let steps = 64;
            for band in 0..4usize {
                let fb = band as f32;
                let col = pal.at(fb / 3.0);
                let mut prev: Option<(Pos2, Pos2, Pos2, f32)> = None;
                for s in 0..=steps {
                    let x = rect.left() + rect.width() * s as f32 / steps as f32;
                    let xn = x * 0.004;
                    let y = rect.top()
                        + rect.height() * (0.24 + 0.1 * fb)
                        + ((xn * 1.7 + t * 0.6 + fb * 1.7).sin() * 0.6 + (xn * 3.1 - t * 0.4 + fb).sin() * 0.4)
                            * rect.height()
                            * 0.06;
                    let bright = (0.55 + 0.45 * (xn * 5.0 + t * 0.9 + fb * 2.0).sin()) * react;
                    let topp = pos2(x, y - rect.height() * (0.18 + 0.06 * fb));
                    let mid = pos2(x, y);
                    let bot = pos2(x, y + rect.height() * 0.035);
                    if let Some((pt, pm, pb, pbr)) = prev {
                        let k0 = 0.2 * pbr;
                        let k1 = 0.2 * bright;
                        b.quad_cols([pt, topp, mid, pm], [Color32::TRANSPARENT, Color32::TRANSPARENT, add(col, k1), add(col, k0)]);
                        b.quad_cols([pm, mid, bot, pb], [add(col, k0), add(col, k1), Color32::TRANSPARENT, Color32::TRANSPARENT]);
                    }
                    prev = Some((topp, mid, bot, bright));
                }
            }
        }
        Background::Synthwave => {
            let horizon = rect.top() + rect.height() * 0.62;
            // sky glow
            b.quad_cols(
                [pos2(rect.left(), horizon - rect.height() * 0.35), pos2(rect.right(), horizon - rect.height() * 0.35), pos2(rect.right(), horizon), pos2(rect.left(), horizon)],
                [Color32::TRANSPARENT, Color32::TRANSPARENT, add(pal.at(0.6), 0.25 * react), add(pal.at(0.6), 0.25 * react)],
            );
            // sun with stripes
            let sr = mind * 0.26;
            let sc = pos2(c.x, horizon - sr * 0.45);
            b.glow(sc, sr * 2.2, pal.at(0.3), 0.25 * react);
            let n = 64;
            let pts: Vec<Pos2> = (0..n).map(|k| sc + vec2((TAU * k as f32 / n as f32).cos(), (TAU * k as f32 / n as f32).sin()) * sr).collect();
            b.fan(sc, &pts, pal.at(0.15), pal.at(0.55));
            let ground = mix(pal.bg_bottom, Color32::BLACK, 0.3);
            for s in 0..7 {
                let y0 = sc.y + sr * (0.05 + 0.14 * s as f32);
                let th = sr * (0.015 + 0.012 * s as f32);
                b.rect_v(Rect::from_min_max(pos2(sc.x - sr * 1.05, y0), pos2(sc.x + sr * 1.05, y0 + th)), pal.bg_top, pal.bg_top);
            }
            // ground
            b.rect_v(Rect::from_min_max(pos2(rect.left(), horizon), rect.right_bottom()), ground, mix(ground, pal.bg_bottom, 0.5));
            let gcol = pal.at(0.85);
            for k in -16..=16 {
                let xb = c.x + k as f32 * rect.width() * 0.09;
                b.line2(pos2(c.x + k as f32 * rect.width() * 0.004, horizon), pos2(xb, rect.bottom()), 0.8, 1.6, add(gcol, 0.05), add(gcol, 0.45 * react));
            }
            let scroll = (t * 0.35).fract();
            for m in 0..16 {
                let d = 1.0 + (m as f32 - scroll) * 0.55;
                if d <= 0.3 {
                    continue;
                }
                let y = horizon + (rect.bottom() - horizon) * (1.0 / d).min(1.4) - (rect.bottom() - horizon) * 0.0;
                if y > rect.bottom() || y < horizon {
                    continue;
                }
                let k = ((y - horizon) / (rect.bottom() - horizon)).clamp(0.0, 1.0);
                b.line(pos2(rect.left(), y), pos2(rect.right(), y), 0.8 + 1.2 * k, add(gcol, (0.08 + 0.45 * k) * react));
            }
            b.line(pos2(rect.left(), horizon), pos2(rect.right(), horizon), 2.0, add(pal.at(0.5), 0.8));
        }
        Background::Bokeh => {
            for k in 0..34 {
                let hs = h01(k, 41);
                let y = (h01(k, 42) - t * 0.008 * (0.4 + hs)).rem_euclid(1.2) - 0.1;
                let x = h01(k, 43) + 0.03 * (t * 0.2 + k as f32).sin();
                let pos = pos2(rect.left() + rect.width() * x, rect.top() + rect.height() * y);
                let rr = mind * (0.03 + 0.14 * hs * hs);
                let col = pal.at(h01(k, 44));
                b.gradient_disc(pos, rr, add(col, 0.05 * react), add(col, 0.09 * react));
                b.ring(pos, rr, 1.5, add(col, 0.12 * react));
            }
        }
        Background::Waves => {
            let lines = 22;
            for k in 0..lines {
                let fk = k as f32;
                let col = pal.at(fk / (lines - 1) as f32);
                let pts: Vec<Pos2> = (0..=80)
                    .map(|s| {
                        let x = rect.left() + rect.width() * s as f32 / 80.0;
                        let y = rect.top()
                            + rect.height() * (fk + 0.5) / lines as f32
                            + ((x * 0.008 + t * 0.7 + fk * 0.45).sin() * 0.7 + (x * 0.017 - t * 0.5).sin() * 0.3)
                                * rect.height()
                                * 0.018
                                * (1.0 + 2.5 * f.sync * f.sync);
                        pos2(x, y)
                    })
                    .collect();
                b.polyline(&pts, 1.2, add(col, 0.09 * react), false);
            }
        }
        Background::PolarGrid => {
            let rot = t * 0.03;
            let col = pal.guide;
            for k in 1..=10 {
                let rr = diag * k as f32 / 10.0;
                b.ring(c, rr, 1.0, add(col, (0.05 + 0.08 * f.sync) * react));
            }
            for k in 0..24 {
                let a = rot + TAU * k as f32 / 24.0;
                b.line(c, c + vec2(a.cos(), a.sin()) * diag, 1.0, add(col, 0.06 * react));
            }
        }
    }

    // central bloom that breathes with synchronisation (and the drone swell)
    let bloom = p.glow * (0.15 + 0.85 * f.sync * f.sync) * react;
    if bloom > 0.01 {
        b.glow(c, mind * 0.65, pal.at(0.5), 0.16 * bloom);
    }

    // floating dust motes
    if p.dust > 0.01 {
        let n = (p.dust * 140.0 * q) as usize;
        for k in 0..n {
            let sp = 0.2 + h01(k, 51);
            let x = (h01(k, 52) + 0.02 * (t * 0.3 * sp + k as f32).sin() + t * 0.004 * sp).rem_euclid(1.0);
            let y = (h01(k, 53) - t * 0.006 * sp).rem_euclid(1.0);
            let pos = pos2(rect.left() + rect.width() * x, rect.top() + rect.height() * y);
            let tw = 0.5 + 0.5 * ((f.time as f32) * (0.4 + 1.5 * h01(k, 54)) + k as f32 * 1.7).sin();
            let col = pal.at(h01(k, 55));
            let kk = (0.12 + 0.45 * tw) * (0.5 + 0.5 * f.sync) * react;
            b.disc(pos, 0.7 + 1.1 * h01(k, 56), add(col, kk));
            if h01(k, 57) > 0.8 {
                b.glow(pos, 7.0 + 8.0 * h01(k, 58), col, kk * 0.4);
            }
        }
    }
}

// ---------------------------------------------------------------- per-preset guides

#[allow(clippy::too_many_arguments)]
fn draw_guides(b: &mut Batch, f: &VisFrame, g: &Geo, pal: &Pal, states: &[PState], cols: &[Color32], base_r: f32) {
    let p = f.p;
    let n = p.pendulums;
    let guide = pal.guide;
    let gs = p.show_guides;
    let muted = |i: usize| p.muted.get(i).copied().unwrap_or(false);
    let rect = g.rect;
    let h = rect.height();

    match p.visual {
        VisualPreset::NestedPendulums => {
            let pivot = pos2(g.c.x, rect.top() + h * 0.07);
            let thmax = p.amplitude * 1.05;
            if gs {
                for i in 0..n {
                    let len = h * 0.86 * pendulum_length(p, i);
                    let pts: Vec<Pos2> = (0..=60)
                        .map(|k| {
                            let th = -thmax + 2.0 * thmax * k as f32 / 60.0;
                            g.xf(pivot + vec2(th.sin(), th.cos()) * len)
                        })
                        .collect();
                    b.polyline(&pts, 1.0, alpha(cols[i], 0.10 + 0.4 * states[i].flash), false);
                }
                let lmax = h * 0.92;
                for s in [-1.0f32, 1.0] {
                    let th = thmax * s;
                    let end = pivot + vec2(th.sin(), th.cos()) * lmax;
                    b.line(g.xf(pivot), g.xf(end), 1.5, alpha(guide, 0.3));
                }
            }
            for i in 0..n {
                let (bp, _) = pos_at(p, g, i, 0, states[i].p, states[i].q);
                let a = if muted(i) { 0.08 } else { 0.22 + 0.5 * states[i].flash };
                b.line2(g.xf(pivot), bp, 0.6, 1.3, alpha(cols[i], a * 0.4), alpha(cols[i], a));
            }
            b.disc(g.xf(pivot), 4.0, alpha(guide, 0.8));
            b.glow(g.xf(pivot), 30.0, guide, 0.2);
        }
        VisualPreset::PendulumRow3D => {
            let fy = ROW3D_FLOOR;
            let pr = |x: f32, y: f32, z: f32| {
                let (q, d) = row3d_project(g, x, y, z);
                (g.xf(q), d)
            };
            if gs {
                // floor: a fading grid, brighter near the viewer
                for k in 0..=12 {
                    let x = -1.8 + 3.6 * k as f32 / 12.0;
                    let (a0, d0) = pr(x, fy, -0.12);
                    let (a1, d1) = pr(x, fy, 1.12);
                    b.line2(a0, a1, 1.0, 1.0, alpha(guide, 0.03 + 0.1 * d0), alpha(guide, 0.03 + 0.1 * d1));
                }
                for k in 0..=10 {
                    let z = -0.12 + 1.24 * k as f32 / 10.0;
                    let (a0, d) = pr(-1.8, fy, z);
                    let (a1, _) = pr(1.8, fy, z);
                    b.line(a0, a1, 1.0, alpha(guide, 0.03 + 0.1 * d));
                }
                // A-frame at each end of the bar
                for z in [-0.08f32, 1.08] {
                    let (top, d) = pr(0.0, 0.0, z);
                    for sx in [-0.75f32, 0.75] {
                        let (foot, _) = pr(sx, fy, z);
                        b.line2(top, foot, 2.5 * (0.5 + d), 1.5 * (0.5 + d), alpha(guide, 0.55), alpha(guide, 0.25));
                    }
                }
            }
            // light pools and reflections on the floor, back to front
            for i in 0..n {
                let st = &states[i];
                let len = row3d_len(p, i);
                let th = p.amplitude * 0.6 * ((st.p * std::f64::consts::TAU).cos() as f32);
                let (bx, by) = (len * th.sin(), len * th.cos());
                let t = g.t(i);
                let (pool, d) = pr(bx, fy, t);
                let lift = (fy - by).max(0.05);
                let k = (1.0 / (1.0 + lift * 2.5)) * (0.4 + 0.6 * d);
                b.glow(pool, base_r * (3.0 + 4.0 * lift) * (0.6 + 0.6 * d), cols[i], (0.10 + 0.5 * st.flash) * k);
                let (refl, _) = pr(bx, 2.0 * fy - by, t);
                b.disc(refl, base_r * (0.5 + 0.5 * d), add(cols[i], 0.08 + 0.2 * st.flash));
            }
            // the bar itself, lit along its length
            let (b0, _) = pr(0.0, 0.0, -0.1);
            let (b1, _) = pr(0.0, 0.0, 1.1);
            b.line2(b0, b1, 5.0, 2.5, alpha(mix(guide, Color32::WHITE, 0.3), 0.85), alpha(guide, 0.5));
            b.line2(b0, b1, 14.0, 6.0, add(guide, 0.12), add(guide, 0.04));
        }
        VisualPreset::TopDownSnake => {
            if gs {
                for s in [-1.0f32, 1.0] {
                    let x = g.c.x + s * p.amplitude * rect.width() * 0.42;
                    b.line(g.xf(pos2(x, rect.top())), g.xf(pos2(x, rect.bottom())), 1.5, alpha(guide, 0.25));
                }
            }
            let pts: Vec<Pos2> = (0..n).map(|i| pos_at(p, g, i, 0, states[i].p, states[i].q).0).collect();
            if pts.len() >= 3 {
                let curve = catmull(&pts, false, 8);
                let m = curve.len();
                let cs: Vec<Color32> = (0..m).map(|k| alpha(pal.at(k as f32 / m as f32), 0.45)).collect();
                let ws = vec![2.0; m];
                b.strip(&curve, &ws, &cs, false);
            }
        }
        VisualPreset::ConcentricArcs => {
            let base = pos2(g.c.x, rect.top() + h * 0.78);
            let rmax = g.r.min(h * 0.68) * 1.05;
            b.line(g.xf(base - vec2(rmax * 1.05, 0.0)), g.xf(base + vec2(rmax * 1.05, 0.0)), 2.0, alpha(guide, 0.5));
            for i in 0..n {
                let rr = rmax * (0.14 + 0.86 * g.t(i));
                let pts: Vec<Pos2> = (0..=72)
                    .map(|k| {
                        let a = PI * k as f32 / 72.0;
                        g.xf(base + vec2(a.cos(), -a.sin()) * rr)
                    })
                    .collect();
                let fl = states[i].flash;
                let a = if muted(i) { 0.05 } else { 0.10 + 0.7 * fl };
                b.polyline(&pts, 1.0 + 2.5 * fl, alpha(cols[i], a), false);
                if fl > 0.05 {
                    b.polyline(&pts, 8.0 * fl + 2.0, add(cols[i], 0.18 * fl), false);
                }
            }
        }
        VisualPreset::Orbits | VisualPreset::Galaxy => {
            if gs && p.visual == VisualPreset::Orbits {
                for i in 0..n {
                    let rr = g.r * (0.1 + 0.88 * g.t(i)) * g.zoom;
                    b.ring(g.xf(g.c), rr, 1.0 + 1.5 * states[i].flash, alpha(cols[i], 0.07 + 0.5 * states[i].flash));
                }
            }
            if gs {
                let (per, off) = p.trigger.spec();
                for k in 0..per as usize {
                    let a = (std::f64::consts::TAU * (off + k as f64 / per)) as f32;
                    let end = g.c + vec2(a.cos(), -a.sin()) * g.r * 1.02;
                    b.line2(g.xf(g.c), g.xf(end), 0.6, 1.8, alpha(guide, 0.1), alpha(guide, 0.45));
                }
            }
            if p.visual == VisualPreset::Galaxy {
                b.glow(g.xf(g.c), g.r * 0.35 * g.zoom, pal.at(0.2), 0.25 + 0.3 * f.sync);
            }
        }
        VisualPreset::BouncingBalls => {
            let floor = rect.bottom() - h * 0.1;
            b.line(g.xf(pos2(rect.left(), floor)), g.xf(pos2(rect.right(), floor)), 2.0, alpha(guide, 0.5));
            b.quad_cols(
                [g.xf(pos2(rect.left(), floor)), g.xf(pos2(rect.right(), floor)), g.xf(pos2(rect.right(), floor + h * 0.12)), g.xf(pos2(rect.left(), floor + h * 0.12))],
                [add(guide, 0.10), add(guide, 0.10), Color32::TRANSPARENT, Color32::TRANSPARENT],
            );
            for i in 0..n {
                let x = g.col_x(i);
                let fl = states[i].flash;
                // the ball's reflection and its contact shadow sharpen as it nears the floor
                let (bp, _) = pos_at(p, g, i, 0, states[i].p, states[i].q);
                let fp = g.xf(pos2(x, floor));
                let lift = ((fp - bp).length() / (h * 0.78 * g.zoom).max(1.0)).clamp(0.0, 1.0);
                if !muted(i) {
                    let refl = fp + (fp - bp) * 0.28;
                    b.glow(refl, base_r * (2.0 + 2.5 * lift), cols[i], 0.22 * (1.0 - lift));
                    b.line2(g.xf(pos2(x - base_r * (1.2 + 2.0 * lift), floor + 1.0)), g.xf(pos2(x + base_r * (1.2 + 2.0 * lift), floor + 1.0)), 2.5, 2.5, add(cols[i], 0.35 * (1.0 - lift).powi(2)), add(cols[i], 0.35 * (1.0 - lift).powi(2)));
                }
                if fl > 0.02 {
                    let w = base_r * (2.0 + 5.0 * fl);
                    b.line2(g.xf(pos2(x - w, floor)), g.xf(pos2(x, floor)), 0.5, 4.0, Color32::TRANSPARENT, add(cols[i], fl));
                    b.line2(g.xf(pos2(x, floor)), g.xf(pos2(x + w, floor)), 4.0, 0.5, add(cols[i], fl), Color32::TRANSPARENT);
                }
            }
        }
        VisualPreset::Ripples => {
            let life = 5.0f32;
            let ellipse = |b: &mut Batch, c: Pos2, rr: f32, w: f32, col: Color32| {
                let pts: Vec<Pos2> = (0..44)
                    .map(|k| {
                        let a = TAU * k as f32 / 44.0;
                        g.xf(c + vec2(a.cos() * rr, a.sin() * rr * POND_TILT))
                    })
                    .collect();
                b.polyline(&pts, w, col, true);
            };
            // far drops first
            let mut order: Vec<usize> = (0..n).collect();
            order.sort_by(|a, b| pond_anchor(g, *a).y.partial_cmp(&pond_anchor(g, *b).y).unwrap());
            for i in order {
                let st = &states[i];
                let anchor = pond_anchor(g, i);
                let sc = pond_scale(g, anchor);
                let dqdt = (p.swings(i) * p.trigger.spec().0 * f.rate).max(1e-9);
                let pos01 = f.note_pos.get(i).copied().unwrap_or(0.5);
                for j in 0..6 {
                    let since = st.since + j as f32 / dqdt as f32;
                    if since > life {
                        break;
                    }
                    let k = st.q.floor() as i64 - j as i64;
                    let Some(vel) = hit_velocity(p, i, k, pos01) else { continue };
                    for (w, lag) in [(1.0f32, 0.0f32), (0.62, 0.3), (0.38, 0.6), (0.2, 0.9)] {
                        let s2 = since - lag;
                        if s2 <= 0.0 {
                            continue;
                        }
                        let kk = s2 / life;
                        let rr = (base_r + g.r * 0.62 * kk.powf(0.7)) * sc;
                        let a = (1.0 - kk).max(0.0).powf(1.8) * vel * 0.8 * w;
                        ellipse(b, anchor, rr, (1.0 + 2.6 * (1.0 - kk) * w) * g.zoom, add(mix(cols[i], Color32::WHITE, 0.25 * w), a));
                    }
                    if since < 0.6 {
                        b.glow(g.xf(anchor), base_r * 5.0 * sc, cols[i], (0.6 - since) * vel);
                    }
                }
                // the drop's reflection: closer and brighter as it falls
                let (drop, _) = pos_at(p, g, i, 0, st.p, st.q);
                let lift = (g.xf(anchor).y - drop.y).max(0.0);
                let near = (1.0 - lift / (g.r * 0.5 * g.zoom).max(1.0)).clamp(0.0, 1.0);
                if !muted(i) {
                    b.glow(g.xf(anchor), base_r * (1.5 + 2.0 * near) * sc, cols[i], 0.10 + 0.25 * near);
                    b.line2(g.xf(anchor), drop, 0.4, 1.0, Color32::TRANSPARENT, add(cols[i], 0.12));
                }
            }
        }
        VisualPreset::Flower | VisualPreset::Sunburst => {
            if gs && p.visual == VisualPreset::Flower {
                b.ring(g.xf(g.c), g.r * (0.52 + 0.44 * p.amplitude) * g.zoom, 1.0, alpha(guide, 0.18));
            }
            let pts: Vec<Pos2> = (0..n).map(|i| pos_at(p, g, i, 0, states[i].p, states[i].q).0).collect();
            let center = g.xf(g.c);
            if p.visual == VisualPreset::Flower {
                // one petal per pendulum, growing and shrinking with its swing
                let nn = pts.len().max(1) as f32;
                let half = (PI / nn).min(0.5) * 1.15;
                for (i, q) in pts.iter().enumerate() {
                    let d = *q - center;
                    let len = d.length().max(1.0);
                    let dir = d / len;
                    let nrm = vec2(-dir.y, dir.x);
                    let wmax = len * half.tan();
                    let fl = states[i].flash;
                    let mut outline: Vec<Pos2> = Vec::with_capacity(34);
                    for k in 0..=16 {
                        let s = k as f32 / 16.0;
                        let wv = wmax * (PI * s).sin().powf(0.75) * (1.0 - 0.35 * s);
                        outline.push(center + dir * len * s + nrm * wv);
                    }
                    for k in (1..16).rev() {
                        let s = k as f32 / 16.0;
                        let wv = wmax * (PI * s).sin().powf(0.75) * (1.0 - 0.35 * s);
                        outline.push(center + dir * len * s - nrm * wv);
                    }
                    let a = if muted(i) { 0.25 } else { 1.0 };
                    b.fan(center, &outline, alpha(pal.at(0.05), 0.05 * a), alpha(cols[i], (0.22 + 0.35 * fl) * a));
                    b.polyline(&outline, 1.0 + fl, add(mix(cols[i], Color32::WHITE, 0.2), (0.35 + 0.5 * fl) * a), true);
                    // a vein down the middle
                    b.line2(center, center + dir * len * 0.92, 0.6, 1.2, Color32::TRANSPARENT, add(cols[i], 0.25 + 0.4 * fl));
                }
                // stamen: a glowing heart that brightens towards unison
                b.glow(center, g.r * 0.16 * g.zoom, pal.at(0.1), 0.55 + 0.4 * f.sync);
                for k in 0..10 {
                    let an = TAU * k as f32 / 10.0 + f.time as f32 * 0.1;
                    b.disc(center + vec2(an.cos(), an.sin()) * g.r * 0.05 * g.zoom, base_r * 0.25, add(pal.at(0.0), 0.7));
                }
            } else {
                // sunburst wedges
                let nn = pts.len().max(1);
                let half = PI / nn as f32 * 0.42;
                for (i, q) in pts.iter().enumerate() {
                    let d = *q - center;
                    let len = d.length();
                    let a = d.y.atan2(d.x);
                    let l = center + vec2((a - half).cos(), (a - half).sin()) * len * 0.92;
                    let r = center + vec2((a + half).cos(), (a + half).sin()) * len * 0.92;
                    let fl = states[i].flash;
                    b.quad_cols(
                        [center, l, *q, r],
                        [add(cols[i], 0.02), add(cols[i], 0.15 + 0.4 * fl), add(cols[i], 0.35 + 0.5 * fl), add(cols[i], 0.15 + 0.4 * fl)],
                    );
                }
                // the sun itself: corona, limb and a hot core that swells toward unison
                let sr = g.r * 0.19 * g.zoom * (1.0 + 0.12 * f.sync);
                b.glow(center, sr * 3.2, pal.at(0.1), 0.45 + 0.4 * f.sync);
                for k in 0..nn * 2 {
                    let a = PI * k as f32 / nn as f32 + f.time as f32 * 0.04;
                    let len = sr * (1.25 + 0.35 * h01(k, 61) + 0.25 * ((f.time as f32) * (0.7 + h01(k, 62)) + k as f32).sin());
                    let d = vec2(a.cos(), a.sin());
                    b.line2(center + d * sr * 0.9, center + d * len, 3.0 * g.zoom, 0.4, add(pal.at(0.15), 0.35), Color32::TRANSPARENT);
                }
                b.gradient_disc(center, sr, alpha(mix(pal.at(0.0), Color32::WHITE, 0.75), 1.0), alpha(pal.at(0.2), 0.96));
                b.ring(center, sr, 2.0 * g.zoom, add(pal.at(0.05), 0.6));
            }
        }
        VisualPreset::Lissajous => {
            b.glow(g.xf(g.c), g.r * 0.2, pal.at(0.5), 0.15 * f.sync);
        }
        VisualPreset::Helix => {
            // two backbones wound around a common axis; each pendulum is one rung of the ladder.
            // In unison the ladder lies flat; as the pendulums drift it twists tighter and tighter.
            let turns0 = fracf(states.first().map(|s| s.p).unwrap_or(0.0));
            let twist = neighbour_twist(p, g.u);
            let sub = 8;
            let m = (n.max(2) - 1) * sub;
            let flash_at = |s: f32| -> f32 {
                let i0 = (s as usize).min(n - 1);
                let i1 = (i0 + 1).min(n - 1);
                let fr = s - i0 as f32;
                states[i0].flash * (1.0 - fr) + states[i1].flash * fr
            };
            // far halves first, then rungs, then the near halves
            for pass in 0..2 {
                for strand in 0..2 {
                    let mut pts = Vec::with_capacity(m + 1);
                    let mut ws = Vec::with_capacity(m + 1);
                    let mut cs = Vec::with_capacity(m + 1);
                    for k in 0..=m {
                        let s = k as f32 / sub as f32;
                        let (q, d) = helix_point(g, s, turns0 + twist * s, strand);
                        let near = d >= 0.5;
                        let show = if pass == 0 { !near } else { near };
                        let col = mix(pal.at(s / (n.max(2) - 1) as f32), Color32::WHITE, 0.12 * d);
                        let fl = flash_at(s);
                        pts.push(g.xf(q));
                        ws.push((1.2 + 3.4 * d) * g.zoom);
                        cs.push(if show { alpha(col, 0.25 + 0.6 * d + 0.3 * fl) } else { Color32::TRANSPARENT });
                    }
                    b.strip(&pts, &ws, &cs, false);
                    if pass == 1 {
                        let glow: Vec<Color32> = cs.iter().map(|c| add(*c, 0.10)).collect();
                        let wide: Vec<f32> = ws.iter().map(|w| w * 3.5).collect();
                        b.strip(&pts, &wide, &glow, false);
                    }
                }
                if pass == 0 {
                    for i in 0..n {
                        let (a, da) = pos_at(p, g, i, 0, states[i].p, states[i].q);
                        let (bb, db) = pos_at(p, g, i, 1, states[i].p, states[i].q);
                        let fl = states[i].flash;
                        let k = if muted(i) { 0.3 } else { 1.0 };
                        b.line2(a, bb, 1.0 + da * 2.0, 1.0 + db * 2.0, alpha(cols[i], (0.12 + 0.3 * da + 0.5 * fl) * k), alpha(cols[i], (0.12 + 0.3 * db + 0.5 * fl) * k));
                    }
                }
            }
        }
        VisualPreset::Metronomes => {
            for i in 0..n {
                let (pivot, len, thmax, _) = metro_cell(p, g, i);
                let st = &states[i];
                let fl = st.flash;
                let th = thmax * ((st.p * std::f64::consts::TAU).cos() as f32);
                let tip = pivot + vec2(th.sin(), -th.cos()) * len;
                // pyramid body
                let bw = len * thmax.sin() * 1.25;
                let foot = pivot.y + len * 0.12;
                let head = pivot.y - len * 1.02;
                let body = [
                    g.xf(pos2(pivot.x - bw * 0.36, head)),
                    g.xf(pos2(pivot.x + bw * 0.36, head)),
                    g.xf(pos2(pivot.x + bw, foot)),
                    g.xf(pos2(pivot.x - bw, foot)),
                ];
                let top_c = alpha(mix(pal.bg_top, cols[i], 0.10), 0.92);
                let bot_c = alpha(mix(pal.bg_bottom, cols[i], 0.22 + 0.25 * fl), 0.95);
                b.quad_cols(body, [top_c, top_c, bot_c, bot_c]);
                b.polyline(&body, 1.0, alpha(cols[i], 0.18 + 0.4 * fl), true);
                // tempo scale behind the arm, tick marks light up at the extremes
                if gs {
                    for k in 0..=8 {
                        let tm = -thmax + 2.0 * thmax * k as f32 / 8.0;
                        let d = vec2(tm.sin(), -tm.cos());
                        let end = k == 0 || k == 8;
                        let a = if end { 0.35 + 0.65 * fl } else { 0.14 };
                        b.line(g.xf(pivot + d * len * 0.86), g.xf(pivot + d * len * if end { 0.98 } else { 0.92 }), if end { 2.0 } else { 1.0 }, alpha(guide, a));
                    }
                }
                b.line2(g.xf(pivot), g.xf(tip), 2.6, 1.4, alpha(mix(cols[i], Color32::WHITE, 0.3), if muted(i) { 0.2 } else { 0.85 }), alpha(cols[i], 0.6));
                b.disc(g.xf(pivot), 3.2, alpha(mix(guide, Color32::WHITE, 0.4), 0.9));
                b.disc(g.xf(tip), 2.0, alpha(cols[i], 0.8));
            }
        }
        VisualPreset::RibbonWave => {
            let pts: Vec<Pos2> = (0..n).map(|i| pos_at(p, g, i, 0, states[i].p, states[i].q).0).collect();
            if pts.len() >= 2 {
                let curve = catmull(&pts, false, 10);
                let m = curve.len();
                for k in 0..m - 1 {
                    let t0 = k as f32 / (m - 1) as f32;
                    let t1 = (k + 1) as f32 / (m - 1) as f32;
                    let mid0 = g.xf(pos2(curve[k].x, g.c.y));
                    let mid1 = g.xf(pos2(curve[k + 1].x, g.c.y));
                    b.quad_cols(
                        [curve[k], curve[k + 1], mid1, mid0],
                        [add(pal.at(t0), 0.35), add(pal.at(t1), 0.35), add(pal.at(t1), 0.02), add(pal.at(t0), 0.02)],
                    );
                }
                let refl: Vec<Pos2> = curve.iter().map(|q| pos2(q.x, 2.0 * g.c.y - q.y)).collect();
                b.polyline(&refl, 1.0, alpha(pal.at(0.5), 0.15), false);
                let cs: Vec<Color32> = (0..m).map(|k| alpha(pal.at(k as f32 / m as f32), 0.9)).collect();
                b.strip(&curve, &vec![2.5; m], &cs, false);
                b.strip(&curve, &vec![10.0; m], &cs.iter().map(|c| add(*c, 0.15)).collect::<Vec<_>>(), false);
            }
        }
        VisualPreset::Mandala => {
            let sides = p.polygon_sides.max(3) as usize;
            if gs {
                for c in 0..sides * 2 {
                    let a = PI * c as f32 / sides as f32 - PI * 0.5;
                    let end = g.c + vec2(a.cos(), a.sin()) * g.r;
                    b.line2(g.xf(g.c), g.xf(end), 0.5, 1.2, alpha(guide, 0.02), alpha(guide, if c % 2 == 0 { 0.22 } else { 0.10 }));
                }
                for k in 1..=3 {
                    b.ring(g.xf(g.c), g.r * (0.10 + 0.88 * k as f32 / 3.0) * g.zoom, 1.0, alpha(guide, 0.07));
                }
            }
            // lace: a thread through every arm, and a veil between each mirrored pair
            if n >= 2 {
                let arm = |c: usize| -> Vec<Pos2> {
                    let pts: Vec<Pos2> = (0..n).map(|i| pos_at(p, g, i, c, states[i].p, states[i].q).0).collect();
                    if n >= 3 { catmull(&pts, false, 5) } else { pts }
                };
                for k in 0..sides {
                    let (l, r) = (arm(2 * k), arm(2 * k + 1));
                    let m = l.len();
                    for j in 0..m - 1 {
                        let (t0, t1) = (j as f32 / (m - 1) as f32, (j + 1) as f32 / (m - 1) as f32);
                        b.quad_cols([l[j], l[j + 1], r[j + 1], r[j]], [add(pal.at(t0), 0.07), add(pal.at(t1), 0.07), add(pal.at(t1), 0.07), add(pal.at(t0), 0.07)]);
                    }
                    for curve in [&l, &r] {
                        let cs: Vec<Color32> = (0..m).map(|j| alpha(mix(pal.at(j as f32 / (m - 1) as f32), Color32::WHITE, 0.2), 0.55)).collect();
                        b.strip(curve, &vec![1.3 * g.zoom; m], &cs, false);
                    }
                }
            }
            b.glow(g.xf(g.c), g.r * 0.3 * g.zoom, pal.at(0.3), 0.2 + 0.4 * f.sync);
        }
        VisualPreset::Spirograph => {
            b.glow(g.xf(g.c), g.r * 0.25 * g.zoom, pal.at(0.5), 0.15 + 0.3 * f.sync);
        }
        VisualPreset::Strings => {
            let (top, bot) = strings_span(g);
            let spacing = rect.width() * 0.9 / n.max(1) as f32;
            let lb = rect.left() + rect.width() * 0.03;
            let rb = rect.right() - rect.width() * 0.03;
            b.line(g.xf(pos2(lb, top)), g.xf(pos2(rb, top)), 3.0, alpha(guide, 0.55));
            b.line(g.xf(pos2(lb, bot)), g.xf(pos2(rb, bot)), 3.0, alpha(guide, 0.55));
            for i in 0..n {
                let st = &states[i];
                let x = g.col_x(i);
                let amp = spacing * 0.42 * st.vel * (-st.since * 1.8).exp();
                let fr = 3.0 + 0.35 * i as f32;
                let osc = (st.since * TAU * fr).cos();
                let pts: Vec<Pos2> = (0..=32)
                    .map(|k| {
                        let yy = k as f32 / 32.0;
                        let d = amp * osc * (PI * yy).sin();
                        g.xf(pos2(x + d, top + (bot - top) * yy))
                    })
                    .collect();
                let a = if muted(i) { 0.1 } else { 0.35 + 0.5 * st.flash };
                b.polyline(&pts, 1.2 + 1.5 * st.flash, alpha(cols[i], a), false);
                if st.flash > 0.05 {
                    b.polyline(&pts, 7.0, add(cols[i], 0.2 * st.flash), false);
                }
            }
        }
        VisualPreset::Tunnel => {
            // flight: segments rush toward the viewer, fog swallows the far end
            let speed = if f.calm { 0.05 } else { 0.08 + 0.22 * f.sync * f.sync };
            let travel = (f.time * speed as f64) as f32 + fracf(f.u) * 2.0;
            let segs = 14;
            for k in 0..segs {
                let z = (k as f32 / segs as f32 + travel).fract(); // 0 = far, 1 = at the camera
                let t = 1.0 - z;
                let rad = g.r * 0.5 * tunnel_scale(t) * g.zoom;
                let fog = (z * z * (1.0 - z).powf(0.4) * 2.2).min(1.0);
                let sides = 10;
                let pts: Vec<Pos2> = (0..sides)
                    .map(|m| {
                        let a = TAU * m as f32 / sides as f32 + g.rot + z * 0.6;
                        g.c + vec2(a.cos(), a.sin()) * rad
                    })
                    .collect();
                b.polyline(&pts, 0.8 + 2.2 * z, alpha(pal.at(t), 0.22 * fog), true);
            }
            // warp streaks
            let streaks = (70.0 * f.quality.clamp(0.2, 1.0)) as usize;
            for m in 0..streaks {
                let h1 = h01(m, 31);
                let h2 = h01(m, 32);
                let z = (h2 + travel * (1.0 + h1)).fract();
                let a = h1 * TAU + g.rot;
                let d = vec2(a.cos(), a.sin());
                let r0 = g.r * 0.5 * tunnel_scale(1.0 - z) * g.zoom;
                let r1 = g.r * 0.5 * tunnel_scale((1.0 - z - 0.06).max(0.0)) * g.zoom;
                b.line2(g.c + d * r0, g.c + d * r1, 0.3, 1.4 * z + 0.3, Color32::TRANSPARENT, add(pal.at(h2), 0.5 * z * z));
            }
            let spokes = 16;
            let far = g.r * 0.5 * tunnel_scale(1.0) * g.zoom;
            let near = g.r * 1.4 * g.zoom;
            for k in 0..spokes {
                let a = TAU * k as f32 / spokes as f32 + g.rot;
                let d = vec2(a.cos(), a.sin());
                b.line2(g.c + d * far, g.c + d * near, 0.5, 1.5, alpha(guide, 0.05), alpha(guide, 0.3));
            }
            for i in 0..n {
                let t = g.t(i);
                let rad = g.r * 0.5 * tunnel_scale(t) * g.zoom;
                let fl = states[i].flash;
                b.ring(g.c, rad, 1.0 + 3.0 * fl * (1.0 - t * 0.7), alpha(cols[i], (0.06 + 0.6 * fl) * (1.0 - t * 0.6)));
            }
            b.glow(g.c, far * 2.5, pal.at(0.5), 0.3 + 0.4 * f.sync);
        }
        VisualPreset::Globe => {
            let center = g.xf(g.c);
            let rr = g.r * 0.92 * g.zoom;
            b.gradient_disc(center, rr, alpha(pal.at(0.3), 0.05), alpha(pal.at(0.7), 0.13));
            b.ring(center, rr, 1.5, alpha(guide, 0.4));
            let ring_pts = |lat_or_lon: f32, is_lat: bool| -> (Vec<Pos2>, Vec<f32>) {
                let mut pts = Vec::with_capacity(73);
                let mut ds = Vec::with_capacity(73);
                for k in 0..72 {
                    let a = TAU * k as f32 / 72.0;
                    let (pp, d) = if is_lat {
                        globe_project(g, lat_or_lon, a)
                    } else {
                        globe_project(g, a, lat_or_lon)
                    };
                    pts.push(g.xf(pp));
                    ds.push(d);
                }
                (pts, ds)
            };
            if gs {
                for m in 0..6 {
                    let (pts, ds) = ring_pts(PI * m as f32 / 6.0, false);
                    let cs: Vec<Color32> = ds.iter().map(|d| alpha(guide, 0.03 + 0.12 * d)).collect();
                    b.strip(&pts, &vec![1.0; pts.len()], &cs, true);
                }
            }
            for i in 0..n {
                let lat = (-0.42 + 0.84 * g.t(i)) * PI;
                let (pts, ds) = ring_pts(lat, true);
                let fl = states[i].flash;
                let cs: Vec<Color32> = ds.iter().map(|d| alpha(cols[i], (0.03 + 0.18 * d) * (1.0 + 2.0 * fl))).collect();
                b.strip(&pts, &vec![1.0 + fl * 2.0; pts.len()], &cs, true);
            }
        }
        VisualPreset::Equalizer => {
            let base = rect.bottom() - h * 0.14;
            let w = rect.width() * 0.9 / n.max(1) as f32 * 0.55;
            for i in 0..n {
                let (top, _) = pos_at(p, g, i, 0, states[i].p, states[i].q);
                let x = g.col_x(i);
                let b0 = g.xf(pos2(x - w * 0.5, base));
                let b1 = g.xf(pos2(x + w * 0.5, base));
                let topy = g.xf(pos2(x, base)) + (top - g.xf(pos2(x, base)));
                let t0 = topy + (b0 - g.xf(pos2(x, base)));
                let t1 = topy + (b1 - g.xf(pos2(x, base)));
                let fl = states[i].flash;
                b.quad_cols([t0, t1, b1, b0], [alpha(cols[i], 0.75), alpha(cols[i], 0.75), alpha(cols[i], 0.15), alpha(cols[i], 0.15)]);
                b.quad_cols([t0, t1, b1, b0], [add(cols[i], 0.3 * fl), add(cols[i], 0.3 * fl), Color32::TRANSPARENT, Color32::TRANSPARENT]);
                // reflection
                let r0 = b0 + (b0 - t0) * 0.35;
                let r1 = b1 + (b1 - t1) * 0.35;
                b.quad_cols([b0, b1, r1, r0], [alpha(cols[i], 0.18), alpha(cols[i], 0.18), Color32::TRANSPARENT, Color32::TRANSPARENT]);
            }
            b.line(g.xf(pos2(rect.left(), base)), g.xf(pos2(rect.right(), base)), 1.0, alpha(guide, 0.5));
        }
        VisualPreset::Fireflies => {
            // each firefly lights up the air around it when it sings
            for i in 0..n {
                let st = &states[i];
                if !muted(i) {
                    let (q, _) = pos_at(p, g, i, 0, st.p, st.q);
                    let tw = 0.6 + 0.4 * ((f.time as f32) * (1.3 + h01(i, 5)) + h01(i, 6) * 30.0).sin();
                    b.glow(q, base_r * (7.0 + 14.0 * st.flash), cols[i], 0.22 * tw + 0.45 * st.flash);
                    b.glow(q, base_r * 2.2, Color32::WHITE, 0.10 * tw + 0.3 * st.flash);
                }
            }
            // a low mist glowing with the music near the ground
            let mist = 0.06 + 0.10 * f.sync;
            b.rect_v(Rect::from_min_max(pos2(f.bg_rect.left(), rect.bottom() - h * 0.3), f.bg_rect.right_bottom()), Color32::TRANSPARENT, add(pal.at(0.3), mist));
            // the meadow: tall grass swaying in front of the mist
            let blades = (150.0 * g.detail.clamp(0.2, 1.0)) as usize;
            let ground = f.bg_rect.bottom() + 2.0;
            let dark = mix(pal.bg_bottom, Color32::BLACK, 0.72);
            let tnow = f.time as f32;
            for k in 0..blades {
                let x = f.bg_rect.left() + f.bg_rect.width() * ((k as f32 + h01(k, 71)) / blades as f32);
                let hgt = h * (0.035 + 0.15 * h01(k, 72).powi(2));
                let lean = (h01(k, 73) - 0.5) * hgt * 0.5 + (tnow * (0.5 + 0.4 * h01(k, 74)) + k as f32 * 0.7).sin() * hgt * 0.10;
                let wb = 2.0 + 3.5 * h01(k, 75);
                let mid = pos2(x + lean * 0.35, ground - hgt * 0.6);
                let tip = pos2(x + lean, ground - hgt);
                b.quad_cols([pos2(x - wb, ground), pos2(x + wb, ground), pos2(mid.x + wb * 0.45, mid.y), pos2(mid.x - wb * 0.45, mid.y)], [dark; 4]);
                b.quad_cols([pos2(mid.x - wb * 0.45, mid.y), pos2(mid.x + wb * 0.45, mid.y), tip, tip], [dark; 4]);
            }
        }
        VisualPreset::Harmonograph => {
            // the paper: faint concentric guides and a warm center
            if gs {
                for k in 1..=4 {
                    b.ring(g.xf(g.c), g.r * 0.24 * k as f32 * g.zoom, 1.0, alpha(guide, 0.05));
                }
            }
            b.glow(g.xf(g.c), g.r * 0.5 * g.zoom, pal.at(0.6), 0.10 + 0.25 * f.sync);
        }
        VisualPreset::Ridgelines => {
            // back to front, every ridge hides the ones behind it
            let left = rect.left() + rect.width() * 0.06;
            let right = rect.right() - rect.width() * 0.06;
            let samples = (60.0 + 80.0 * f.quality.clamp(0.2, 1.0)) as usize;
            let tnow = f.time as f32;
            for i in 0..n {
                let st = &states[i];
                let (y0, peak) = ridge_row(g, i);
                let (ball, _) = pos_at(p, g, i, 0, st.p, st.q);
                let bx = ball.x;
                let fl = st.flash;
                let sigma = rect.width() * (0.045 + 0.02 * (1.0 - g.t(i)));
                let mut line: Vec<Pos2> = Vec::with_capacity(samples + 1);
                for k in 0..=samples {
                    let s = k as f32 / samples as f32;
                    let x = left + (right - left) * s;
                    let env = (PI * s).sin().powf(1.5);
                    let dx = (x - bx) / sigma;
                    let bump = (-dx * dx).exp();
                    let noise = ((x * 0.031 + i as f32 * 1.7 + tnow * 0.6).sin() * 0.5 + (x * 0.071 - tnow * 0.9 + i as f32).sin() * 0.3)
                        * peak * 0.12 * env;
                    // after a hit the ridge rings for a moment
                    let ring = fl * peak * 0.35 * (dx * 1.6 - st.since * 14.0).sin() * (-dx.abs() * 0.35).exp();
                    line.push(pos2(x, y0 - peak * bump - noise - ring));
                }
                let bg = mix(pal.bg_top, pal.bg_bottom, g.t(i));
                let body = alpha(mix(bg, cols[i], 0.05 + 0.10 * fl), 0.97);
                let foot = peak * 0.16;
                for k in 0..samples {
                    let (a0, a1) = (line[k], line[k + 1]);
                    let (m0, m1) = (pos2(a0.x, a0.y.max(y0 - foot)), pos2(a1.x, a1.y.max(y0 - foot)));
                    b.quad_cols([g.xf(a0), g.xf(a1), g.xf(m1), g.xf(m0)], [body, body, body, body]);
                    b.quad_cols(
                        [g.xf(m0), g.xf(m1), g.xf(pos2(a1.x, m1.y + foot)), g.xf(pos2(a0.x, m0.y + foot))],
                        [body, body, Color32::TRANSPARENT, Color32::TRANSPARENT],
                    );
                }
                let pts: Vec<Pos2> = line.iter().map(|q| g.xf(*q)).collect();
                let a = if muted(i) { 0.25 } else { 0.6 + 0.4 * fl };
                b.polyline(&pts, 1.3 + 1.2 * fl, alpha(mix(cols[i], Color32::WHITE, 0.15), a), false);
                if fl > 0.05 {
                    b.polyline(&pts, 6.0, add(cols[i], 0.15 * fl), false);
                }
            }
        }
        VisualPreset::AuroraCurtains => {
            let pts: Vec<Pos2> = (0..n).map(|i| pos_at(p, g, i, 0, states[i].p, states[i].q).0).collect();
            if pts.len() >= 2 {
                let curve = if pts.len() >= 3 { catmull(&pts, false, 8) } else { pts.clone() };
                let m = curve.len();
                let tnow = f.time as f32;
                let horizon = rect.top() + h * 0.86;
                let up = |k: usize| -> Vec2 {
                    // rays lean slightly in the solar wind
                    let s = k as f32 / (m - 1).max(1) as f32;
                    let wav = 0.55 + 0.25 * (s * 9.0 + tnow * 0.35).sin() + 0.2 * (s * 23.0 - tnow * 0.7).sin();
                    vec2(h * 0.04 * (s * 4.0 + tnow * 0.2).sin(), -h * (0.22 + 0.3 * wav))
                };
                let flash_at = |k: usize| -> f32 {
                    let s = k as f32 / (m - 1).max(1) as f32 * (n - 1).max(1) as f32;
                    let i0 = (s as usize).min(n - 1);
                    let i1 = (i0 + 1).min(n - 1);
                    let fr = s - i0 as f32;
                    states[i0].flash * (1.0 - fr) + states[i1].flash * fr
                };
                for k in 0..m - 1 {
                    let s0 = k as f32 / (m - 1) as f32;
                    let s1 = (k + 1) as f32 / (m - 1) as f32;
                    let (c0, c1) = (pal.at(s0), pal.at(s1));
                    let (f0, f1) = (flash_at(k), flash_at(k + 1));
                    let (p0, p1) = (curve[k], curve[k + 1]);
                    let (u0, u1) = (up(k), up(k + 1));
                    // tall faint veil
                    b.quad_cols([p0 + u0 * 1.4, p1 + u1 * 1.4, p1, p0], [Color32::TRANSPARENT, Color32::TRANSPARENT, add(c1, 0.07 + 0.2 * f1), add(c0, 0.07 + 0.2 * f0)]);
                    // bright lower curtain
                    let lo0 = mix(c0, Color32::WHITE, 0.15);
                    let lo1 = mix(c1, Color32::WHITE, 0.15);
                    b.quad_cols([p0 + u0 * 0.45, p1 + u1 * 0.45, p1, p0], [Color32::TRANSPARENT, Color32::TRANSPARENT, add(lo1, 0.18 + 0.45 * f1), add(lo0, 0.18 + 0.45 * f0)]);
                    // reflection in the still lake below
                    let r0 = pos2(p0.x, 2.0 * horizon - p0.y);
                    let r1 = pos2(p1.x, 2.0 * horizon - p1.y);
                    b.quad_cols([r0, r1, r1 + vec2(0.0, -u1.y * 0.5), r0 + vec2(0.0, -u0.y * 0.5)], [add(c0, 0.06 + 0.1 * f0), add(c1, 0.06 + 0.1 * f1), Color32::TRANSPARENT, Color32::TRANSPARENT]);
                }
                // vertical rays shimmering inside the curtain
                let rays = (m as f32 * 1.5 * f.quality.clamp(0.3, 1.0)) as usize;
                for r in 0..rays {
                    let s = h01(r, 41);
                    let kf = s * (m - 1) as f32;
                    let k0 = (kf as usize).min(m - 2);
                    let fr = kf - k0 as f32;
                    let base = curve[k0] + (curve[k0 + 1] - curve[k0]) * fr;
                    let flick = 0.5 + 0.5 * (tnow * (0.6 + 1.4 * h01(r, 42)) + h01(r, 43) * 40.0).sin();
                    let len = 0.35 + 0.9 * h01(r, 44) * flick;
                    let col = mix(pal.at(s), Color32::WHITE, 0.25);
                    b.line2(base, base + up(k0) * len, 1.0 + 1.5 * h01(r, 45), 0.4, add(col, (0.10 + 0.25 * flash_at(k0)) * (0.4 + 0.6 * flick)), Color32::TRANSPARENT);
                }
                let cs: Vec<Color32> = (0..m).map(|k| add(mix(pal.at(k as f32 / (m - 1) as f32), Color32::WHITE, 0.35), 0.45 + 0.5 * flash_at(k))).collect();
                b.strip(&curve, &vec![1.6; m], &cs, false);
                b.line(pos2(f.bg_rect.left(), horizon), pos2(f.bg_rect.right(), horizon), 1.0, alpha(guide, 0.18));
            }
        }
        VisualPreset::TorusKnot => {
            // Each pendulum circles the tube at its own station around the ring. In unison they form a
            // flat hoop; as they drift the hoop winds into a knot that tightens turn by turn.
            let tp = |th: f32, phi: f32| {
                let (q, d) = torus_point(g, th, phi);
                (g.xf(q), d)
            };
            let seg = 96;
            if gs {
                // the glass torus: hoops around the ring, and the two equators where notes sound
                for (phi, a) in (0..12).map(|k| (TAU * k as f32 / 12.0, if k == 0 { 0.34f32 } else if k == 6 { 0.26 } else { 0.07 })) {
                    let mut pts = Vec::with_capacity(seg);
                    let mut cs = Vec::with_capacity(seg);
                    for k in 0..seg {
                        let (q, d) = tp(TAU * k as f32 / seg as f32, phi);
                        pts.push(q);
                        cs.push(alpha(guide, a * (0.25 + 0.75 * d)));
                    }
                    b.strip(&pts, &vec![1.0; seg], &cs, true);
                }
            }
            for i in 0..n {
                let th = TAU * i as f32 / n as f32;
                let fl = states[i].flash;
                let k = if muted(i) { 0.3 } else { 1.0 };
                let mut pts = Vec::with_capacity(28);
                let mut cs = Vec::with_capacity(28);
                for j in 0..28 {
                    let (q, d) = tp(th, TAU * j as f32 / 28.0);
                    pts.push(q);
                    cs.push(alpha(cols[i], (0.05 + 0.16 * d + 0.55 * fl) * k));
                }
                b.strip(&pts, &vec![1.0 + 1.5 * fl; 28], &cs, true);
            }
            let turns0 = fracf(states[0].p);
            let twist = neighbour_twist(p, g.u);
            let sub = 10;
            let m = n * sub;
            for strand in (0..2).rev() {
                let mut pts = Vec::with_capacity(m + 1);
                let mut ws = Vec::with_capacity(m + 1);
                let mut cs = Vec::with_capacity(m + 1);
                for k in 0..=m {
                    let sx = k as f32 / sub as f32;
                    let (q, d) = tp(TAU * sx / n as f32, TAU * (turns0 + twist * sx) + strand as f32 * PI);
                    // the ring closes on itself, so the last gap fades out instead of jumping
                    let seam = if sx > (n - 1) as f32 { 1.0 - (sx - (n - 1) as f32) } else { 1.0 };
                    let col = mix(pal.at(sx / n as f32), Color32::WHITE, 0.18 * d);
                    let a = if strand == 0 { 0.30 + 0.65 * d } else { 0.05 + 0.15 * d };
                    pts.push(q);
                    ws.push((1.0 + 3.4 * d) * g.zoom * if strand == 0 { 1.0 } else { 0.6 });
                    cs.push(alpha(col, a * seam));
                }
                b.strip(&pts, &ws, &cs, false);
                if strand == 0 {
                    let glow: Vec<Color32> = cs.iter().map(|c| add(*c, 0.12)).collect();
                    let wide: Vec<f32> = ws.iter().map(|w| w * 4.0).collect();
                    b.strip(&pts, &wide, &glow, false);
                }
            }
            b.glow(g.xf(g.c), g.r * 0.5 * g.zoom, pal.at(0.4), 0.08 + 0.3 * f.sync);
        }
        VisualPreset::Cymatics => {
            // Every pendulum is a wave source on the rim, pulsing at its own rate. Their waves add up:
            // in unison the pool rings like a bell; as they drift the pattern spirals and shatters.
            let kal = p.kaleidoscope.max(1) as f32;
            let res = ((84.0 * g.detail.sqrt()) / kal.sqrt() * (24.0 / n.max(16) as f32).sqrt().min(1.0)).clamp(14.0, 90.0) as usize;
            let rad = g.r * 1.04;
            let lambda = g.r * 0.30;
            let kw = TAU / lambda;
            let src: Vec<(Vec2, f32, f32)> = (0..n)
                .filter(|i| !muted(*i))
                .map(|i| {
                    let an = TAU * i as f32 / n as f32 - PI * 0.5;
                    let x = (states[i].p * std::f64::consts::TAU).cos() as f32;
                    let pos = vec2(an.cos(), an.sin()) * g.r * (0.95 + 0.04 * x * g.amp);
                    (pos, TAU * fracf(states[i].p), 0.55 + 1.4 * states[i].flash)
                })
                .collect();
            let norm = src.iter().map(|s| s.2).sum::<f32>().max(1e-3) * 0.30;
            let stride = res + 1;
            // field value, position and edge mask at every grid vertex
            let mut verts: Vec<(Pos2, f32, f32)> = Vec::with_capacity(stride * stride);
            for gy in 0..=res {
                for gx in 0..=res {
                    let v = vec2(-rad + 2.0 * rad * gx as f32 / res as f32, -rad + 2.0 * rad * gy as f32 / res as f32);
                    let rr = v.length() / rad;
                    if rr > 1.03 {
                        verts.push((g.xf(g.c + v), 0.0, 0.0));
                        continue;
                    }
                    let mut acc = 0.0;
                    for (sp, ph, a) in &src {
                        let d = (v - *sp).length();
                        acc += a * (kw * d - ph).cos() / (1.0 + d / lambda * 0.30).sqrt();
                    }
                    let edge = 1.0 - ((rr - 0.82) / 0.18).clamp(0.0, 1.0);
                    verts.push((g.xf(g.c + v), (acc / norm).clamp(-1.0, 1.0), edge * edge * (3.0 - 2.0 * edge)));
                }
            }
            let shade = |x: f32, mask: f32| -> Color32 {
                if x >= 0.0 {
                    add(mix(pal.at(0.35 + 0.65 * x), Color32::WHITE, 0.25 * x * x), (0.02 + 0.42 * x.powf(1.3)) * mask)
                } else {
                    add(pal.at(0.0), 0.16 * (-x).powf(1.3) * mask)
                }
            };
            let line_col = mix(pal.at(0.55), Color32::WHITE, 0.7);
            let cross = |a: (Pos2, f32, f32), c: (Pos2, f32, f32)| -> Option<(Pos2, f32)> {
                if (a.1 < 0.0) == (c.1 < 0.0) {
                    return None;
                }
                let t = a.1 / (a.1 - c.1);
                Some((a.0 + (c.0 - a.0) * t, a.2 + (c.2 - a.2) * t))
            };
            for gy in 0..res {
                for gx in 0..res {
                    let (a, bq, c, d) = (
                        verts[gy * stride + gx],
                        verts[gy * stride + gx + 1],
                        verts[(gy + 1) * stride + gx + 1],
                        verts[(gy + 1) * stride + gx],
                    );
                    if a.2 + bq.2 + c.2 + d.2 <= 0.0 {
                        continue;
                    }
                    b.quad_cols([a.0, bq.0, c.0, d.0], [shade(a.1, a.2), shade(bq.1, bq.2), shade(c.1, c.2), shade(d.1, d.2)]);
                    // where the surface stands still the sand gathers: trace those still lines exactly
                    let xs: Vec<(Pos2, f32)> = [cross(a, bq), cross(bq, c), cross(c, d), cross(d, a)].into_iter().flatten().collect();
                    if xs.len() >= 2 {
                        let m = (xs[0].1 + xs[1].1) * 0.5;
                        b.line(xs[0].0, xs[1].0, 1.3 * g.zoom, add(line_col, 0.75 * m));
                        b.line(xs[0].0, xs[1].0, 5.0 * g.zoom, add(pal.at(0.6), 0.10 * m));
                        if xs.len() == 4 {
                            b.line(xs[2].0, xs[3].0, 1.3 * g.zoom, add(line_col, 0.75 * m));
                        }
                    }
                }
            }
            if gs {
                b.ring(g.xf(g.c), g.r * 0.95 * g.zoom, 1.0, alpha(guide, 0.25));
            }
        }
        VisualPreset::StainedGlass => {
            // A window of living glass: each pane belongs to one pendulum and is shaped by its
            // neighbours. In unison the whole window turns as one; as they drift the panes shear and morph.
            let seeds: Vec<Pos2> = (0..n)
                .map(|i| glass_seed(g, i, (states[i].p * std::f64::consts::TAU).cos() as f32))
                .collect();
            let rim = g.r * 1.0;
            let lead = mix(pal.bg_top, Color32::BLACK, 0.6);
            let mut poly: Vec<Pos2> = Vec::with_capacity(48);
            let mut tmp: Vec<Pos2> = Vec::with_capacity(48);
            for i in 0..n {
                poly.clear();
                for k in 0..36 {
                    let a = TAU * k as f32 / 36.0;
                    poly.push(g.c + vec2(a.cos(), a.sin()) * rim);
                }
                let si = seeds[i];
                for (j, sj) in seeds.iter().enumerate() {
                    if j == i || poly.len() < 3 {
                        continue;
                    }
                    let nrm = *sj - si;
                    let mid = si + nrm * 0.5;
                    tmp.clear();
                    let m = poly.len();
                    for a in 0..m {
                        let (pa, pb) = (poly[a], poly[(a + 1) % m]);
                        let (da, db) = ((pa - mid).dot(nrm), (pb - mid).dot(nrm));
                        if da <= 0.0 {
                            tmp.push(pa);
                        }
                        if (da < 0.0) != (db < 0.0) && (da - db).abs() > 1e-9 {
                            tmp.push(pa + (pb - pa) * (da / (da - db)));
                        }
                    }
                    std::mem::swap(&mut poly, &mut tmp);
                }
                if poly.len() < 3 {
                    continue;
                }
                let pts: Vec<Pos2> = poly.iter().map(|q| g.xf(*q)).collect();
                let fl = states[i].flash;
                let k = if muted(i) { 0.3 } else { 1.0 };
                let seed = g.xf(si);
                // light through the pane: bright around the seed, deeper toward the lead
                b.fan(
                    seed,
                    &pts,
                    alpha(mix(cols[i], Color32::WHITE, 0.15 + 0.6 * fl), (0.55 + 0.4 * fl) * k),
                    alpha(mix(cols[i], Color32::BLACK, 0.38), (0.45 + 0.3 * fl) * k),
                );
                if fl > 0.03 {
                    b.fan(seed, &pts, add(cols[i], 0.4 * fl * k), add(cols[i], 0.06 * fl * k));
                }
                b.polyline(&pts, 3.4 * g.zoom, alpha(lead, 0.96), true);
                b.polyline(&pts, 0.8, add(mix(cols[i], Color32::WHITE, 0.4), 0.08 + 0.5 * fl), true);
            }
            b.ring(g.xf(g.c), rim * g.zoom, 5.0 * g.zoom, alpha(lead, 0.96));
            b.ring(g.xf(g.c), rim * g.zoom + 4.0 * g.zoom, 1.2, alpha(guide, 0.4));
        }
        VisualPreset::NoteHighway => {
            // The score, written out ahead of time: every upcoming note flies toward the strike line.
            // The drifting pendulums draw sweeping curves across the lanes, and the next unison
            // arrives as a single wall of light.
            let (per, off) = p.trigger.spec();
            let win = highway_window(p);
            let far = HIGHWAY_FAR;
            let hw = |lane: f32, z: f32| {
                let (q, sc) = highway(g, lane, z);
                (g.xf(q), sc)
            };
            let lane_of = |i: usize| (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let lw = 1.0 / n as f32;
            let fade = |z: f32| (1.0 - z / far).clamp(0.0, 1.0).powf(0.8);
            let near = -0.24f32;
            // the road, fading into the distance
            let road = mix(pal.bg_top, Color32::BLACK, 0.5);
            let (l0, r0, l1, r1) = (hw(-1.05, near).0, hw(1.05, near).0, hw(-1.05, far).0, hw(1.05, far).0);
            b.quad_cols([l1, r1, r0, l0], [alpha(road, 0.0), alpha(road, 0.0), alpha(road, 0.85), alpha(road, 0.85)]);
            b.glow(hw(0.0, far).0, g.r * 0.7 * g.zoom, pal.at(0.5), 0.22 + 0.3 * f.sync);
            if gs {
                let step = (n / 24).max(1);
                for k in (0..=n).step_by(step) {
                    let lane = k as f32 / n as f32 * 2.0 - 1.0;
                    let edge = k == 0 || k == n;
                    b.line2(hw(lane, near).0, hw(lane, far).0, if edge { 2.0 } else { 1.0 }, 0.4, alpha(guide, if edge { 0.55 } else { 0.16 }), Color32::TRANSPARENT);
                }
                // one bar per swing of the slowest pendulum
                let q0 = states[0].q;
                for k in 0..10 {
                    let z = ((q0.floor() + 1.0 + k as f64 - q0) / (per * p.swings(0)) / win) as f32;
                    if z > far {
                        break;
                    }
                    b.line(hw(-1.0, z).0, hw(1.0, z).0, 1.0, alpha(guide, 0.12 * fade(z)));
                }
            }
            let pos01 = |i: usize| f.note_pos.get(i).copied().unwrap_or(0.5);
            let hit_z = |i: usize, k: i64| -> f32 { ((((k as f64) / per + off) / p.swings(i) - g.u) / win) as f32 };
            // wavefronts: link each note to the nearest note in the next lane
            for i in 0..n.saturating_sub(1) {
                let k0 = states[i].q.floor() as i64;
                let w2 = p.swings(i + 1);
                for j in 0..40 {
                    let k = k0 + j;
                    let z = hit_z(i, k);
                    if z > far {
                        break;
                    }
                    let u_h = ((k as f64) / per + off) / p.swings(i);
                    let k2 = ((u_h * w2 - off) * per).round() as i64;
                    let z2 = hit_z(i + 1, k2);
                    let dz = (z2 - z).abs();
                    if dz < 0.5 && z > 0.05 && z2 > 0.05 && z2 < far {
                        let a = (1.0 - dz / 0.5).powi(2) * 0.85 * fade(z);
                        let (qa, sa) = hw(lane_of(i), z);
                        let (qb, sb) = hw(lane_of(i + 1), z2);
                        b.line2(qa, qb, 2.4 * sa * g.zoom, 2.4 * sb * g.zoom, add(mix(cols[i], Color32::WHITE, 0.3), a), add(mix(cols[i + 1], Color32::WHITE, 0.3), a));
                        b.line2(qa, qb, 9.0 * sa * g.zoom, 9.0 * sb * g.zoom, add(cols[i], a * 0.18), add(cols[i + 1], a * 0.18));
                    }
                }
            }
            // the notes themselves
            for i in 0..n {
                let st = &states[i];
                let lane = lane_of(i);
                let k0 = st.q.floor() as i64;
                for j in 0..40 {
                    let k = k0 + j;
                    let z = hit_z(i, k);
                    if z > far {
                        break;
                    }
                    if z < near {
                        continue;
                    }
                    let Some(vel) = hit_velocity(p, i, k, pos01(i)) else { continue };
                    let passed = if z < 0.0 { 1.0 - z / near } else { 1.0 };
                    let a = fade(z) * passed * (0.45 + 0.55 * vel);
                    let half = 0.07;
                    let (a0, a1) = (hw(lane - lw * 0.74, z + half).0, hw(lane + lw * 0.74, z + half).0);
                    let (b0, b1) = (hw(lane - lw * 0.74, z - half).0, hw(lane + lw * 0.74, z - half).0);
                    let (cq, sc) = hw(lane, z);
                    b.glow(cq, g.rect.width() * lw * 0.9 * sc * g.zoom, cols[i], 0.4 * a);
                    let hot = mix(cols[i], Color32::WHITE, 0.45);
                    b.quad_cols([a0, a1, b1, b0], [alpha(cols[i], 0.75 * a), alpha(cols[i], 0.75 * a), alpha(hot, 0.95 * a), alpha(hot, 0.95 * a)]);
                }
            }
            // the next unison, approaching
            let zu = ((g.u.floor() + 1.0 - g.u) / win) as f32;
            if zu < far {
                let (qa, sa) = hw(-1.03, zu);
                let (qb, _) = hw(1.03, zu);
                let a = fade(zu);
                b.line(qa, qb, 12.0 * sa * g.zoom, add(pal.at(0.5), 0.18 * a));
                b.line(qa, qb, 2.5 * sa * g.zoom, add(Color32::WHITE, 0.75 * a));
            }
            // strike line and the pads that light up
            let (sl, sr) = (hw(-1.05, 0.0).0, hw(1.05, 0.0).0);
            b.line(sl, sr, 16.0 * g.zoom, add(guide, 0.10 + 0.10 * f.sync));
            b.line(sl, sr, 2.5 * g.zoom, alpha(mix(guide, Color32::WHITE, 0.55), 0.9));
            for i in 0..n {
                let fl = states[i].flash;
                if fl > 0.02 && !muted(i) {
                    let lane = lane_of(i);
                    let (a0, a1) = (hw(lane - lw * 0.9, 0.1).0, hw(lane + lw * 0.9, 0.1).0);
                    let (b0, b1) = (hw(lane - lw * 0.9, -0.1).0, hw(lane + lw * 0.9, -0.1).0);
                    b.quad_cols([a0, a1, b1, b0], [add(cols[i], 0.8 * fl); 4]);
                    let (pad, _) = hw(lane, 0.0);
                    let beam = vec2(0.0, -h * 0.34 * fl * g.zoom);
                    let wpx = g.rect.width() * lw * 0.5 * g.zoom;
                    b.line2(pad, pad + beam, wpx, wpx * 0.3, add(cols[i], 0.55 * fl), Color32::TRANSPARENT);
                }
            }
        }
        VisualPreset::StringArt => {
            // A thread from every peg to its pendulum, which runs around the rim. In unison the threads
            // form a star; as the pendulums drift, their envelope blooms into cardioids and many-cusped roses.
            let center = g.xf(g.c);
            let rr = g.r * 0.93 * g.zoom;
            b.ring(center, rr, 1.6 * g.zoom, alpha(guide, 0.5));
            b.ring(center, rr + 6.0 * g.zoom, 1.0, alpha(guide, 0.14));
            let turns0 = fracf(states[0].p);
            let twist = neighbour_twist(p, g.u);
            let total = (520.0 * g.detail.clamp(0.25, 1.0)) as usize;
            let sub = (total / n.max(1)).clamp(2, 28);
            // where the winding flips direction the filler threads fade, so nothing ever jumps
            let soft = 1.0 - (2.0 * twist.abs()).powi(12);
            let pt = |ang: f32| g.xf(string_art_point(g, ang));
            for k in 0..n * sub {
                if k % sub == 0 {
                    continue;
                }
                let sx = k as f32 / sub as f32;
                let seam = if sx > (n - 1) as f32 { (1.0 - (sx - (n - 1) as f32)).powi(2) } else { 1.0 };
                let home = TAU * sx / n as f32 - PI * 0.5;
                let end = home + TAU * (turns0 + twist * sx);
                b.line(pt(home), pt(end), 1.0, add(pal.at(sx / n as f32), 0.15 * soft * seam));
            }
            for i in 0..n {
                let home = TAU * i as f32 / n as f32 - PI * 0.5;
                let peg = pt(home);
                let (ball, _) = pos_at(p, g, i, 0, states[i].p, states[i].q);
                let fl = states[i].flash;
                let k = if muted(i) { 0.25 } else { 1.0 };
                b.line(peg, ball, 1.5, add(mix(cols[i], Color32::WHITE, 0.2), (0.38 + 0.6 * fl) * k));
                if fl > 0.03 {
                    b.line(peg, ball, 7.0, add(cols[i], 0.22 * fl * k));
                    b.glow(peg, base_r * (2.0 + 5.0 * fl), cols[i], 0.6 * fl * k);
                }
                b.disc(peg, 2.4 * g.zoom, alpha(mix(guide, Color32::WHITE, 0.45), 0.95));
            }
            b.glow(center, g.r * 0.4 * g.zoom, pal.at(0.5), 0.05 + 0.25 * f.sync);
        }
        VisualPreset::Atom => {
            if gs {
                for i in 0..n {
                    let pts: Vec<Pos2> = (0..72).map(|k| atom_point(g, i, TAU * k as f32 / 72.0).0).map(|q| g.xf(q)).collect();
                    b.polyline(&pts, 1.0, alpha(cols[i], 0.08 + 0.35 * states[i].flash), true);
                }
            }
            let cc = g.xf(g.c);
            let pulse = 0.6 + 0.4 * f.sync;
            b.glow(cc, g.r * 0.32 * g.zoom * pulse, pal.at(0.2), 0.6);
            b.gradient_disc(cc, base_r * 2.2, alpha(Color32::WHITE, 0.9), alpha(pal.at(0.3), 0.8));
        }
    }
}

// ---------------------------------------------------------------- helpers

fn catmull(points: &[Pos2], closed: bool, sub: usize) -> Vec<Pos2> {
    let n = points.len();
    if n < 3 {
        return points.to_vec();
    }
    let get = |i: isize| -> Pos2 {
        if closed {
            points[i.rem_euclid(n as isize) as usize]
        } else {
            points[i.clamp(0, n as isize - 1) as usize]
        }
    };
    let segs = if closed { n } else { n - 1 };
    let mut out = Vec::with_capacity(segs * sub + 1);
    for s in 0..segs {
        let (p0, p1, p2, p3) = (get(s as isize - 1), get(s as isize), get(s as isize + 1), get(s as isize + 2));
        for j in 0..sub {
            let t = j as f32 / sub as f32;
            let t2 = t * t;
            let t3 = t2 * t;
            let v = (p1.to_vec2() * 2.0
                + (p2 - p0) * t
                + (p0.to_vec2() * 2.0 - p1.to_vec2() * 5.0 + p2.to_vec2() * 4.0 - p3.to_vec2()) * t2
                + (p3.to_vec2() - p0.to_vec2() + p1.to_vec2() * 3.0 - p2.to_vec2() * 3.0) * t3)
                * 0.5;
            out.push(v.to_pos2());
        }
    }
    if closed {
        out.push(out[0]);
    } else {
        out.push(points[n - 1]);
    }
    out
}

// ---------------------------------------------------------------- connections

fn draw_connections(b: &mut Batch, f: &VisFrame, g: &Geo, pal: &Pal, pos: &[Pos2], cols: &[Color32], states: &[PState]) {
    let p = f.p;
    let amt = p.connection_amount;
    let n = pos.len();
    if amt <= 0.0 || n < 2 {
        return;
    }
    match p.connections {
        Connections::None => {}
        Connections::Neighbors | Connections::Loop => {
            let closed = p.connections == Connections::Loop;
            let curve = if n >= 3 { catmull(pos, closed, 6) } else { pos.to_vec() };
            let m = curve.len();
            let cs: Vec<Color32> = (0..m).map(|k| alpha(pal.at(k as f32 / m as f32), amt * 0.8)).collect();
            let mut pts = curve.clone();
            let mut cs2 = cs.clone();
            if closed && pts.len() > 2 {
                pts.pop();
                cs2.pop();
                let centroid = pts.iter().fold(vec2(0.0, 0.0), |a, q| a + q.to_vec2()) / pts.len() as f32;
                b.fan(centroid.to_pos2(), &pts, add(pal.at(0.3), amt * 0.12), add(pal.at(0.8), amt * 0.06));
            }
            b.strip(&pts, &vec![1.6; pts.len()], &cs2, closed);
            b.strip(&pts, &vec![7.0; pts.len()], &cs2.iter().map(|c| add(*c, amt * 0.12)).collect::<Vec<_>>(), closed);
        }
        Connections::Constellation => {
            let dmax = g.r * 0.4 * g.zoom;
            for i in 0..n {
                for j in i + 1..n {
                    let d = (pos[i] - pos[j]).length();
                    if d < dmax {
                        let k = (1.0 - d / dmax).powf(1.5) * amt;
                        b.line2(pos[i], pos[j], 1.0, 1.0, add(cols[i], k * 0.7), add(cols[j], k * 0.7));
                    }
                }
            }
        }
        Connections::Web => {
            let c = g.xf(g.c);
            for i in 0..n {
                let fl = states[i].flash;
                b.line2(c, pos[i], 0.4, 1.4, Color32::TRANSPARENT, add(cols[i], amt * (0.25 + 0.6 * fl)));
            }
        }
        Connections::SyncNet => {
            let k = amt * f.sync.powi(3) * 0.5;
            if k > 0.01 {
                for i in 0..n {
                    for j in i + 1..n {
                        b.line2(pos[i], pos[j], 1.0, 1.0, add(cols[i], k), add(cols[j], k));
                    }
                }
            }
            // and always a faint thread to the nearest neighbour
            for i in 0..n.saturating_sub(1) {
                b.line(pos[i], pos[i + 1], 1.0, add(cols[i], amt * 0.15));
            }
        }
    }
}

// ---------------------------------------------------------------- trails

fn draw_trails(b: &mut Batch, f: &VisFrame, g: &Geo, cols: &[Color32], base_r: f32, budget: usize) {
    let p = f.p;
    let n = p.pendulums;
    if p.trail <= 0.01
        || matches!(
            p.visual,
            VisualPreset::Ripples
                | VisualPreset::Equalizer
                | VisualPreset::Ridgelines
                | VisualPreset::AuroraCurtains
                | VisualPreset::Cymatics
                | VisualPreset::StainedGlass
                | VisualPreset::NoteHighway
        )
    {
        return;
    }
    // some presets read better with a longer or shorter memory
    let span_k: f32 = match p.visual {
        VisualPreset::Harmonograph => 3.0,
        VisualPreset::Spirograph | VisualPreset::Lissajous => 1.6,
        VisualPreset::Metronomes | VisualPreset::Fireflies | VisualPreset::StringArt => 0.6,
        _ => 1.0,
    };
    let ncopies = copies(p);
    let mut m = ((8.0 + p.trail * 56.0) * span_k.sqrt()) as usize;
    m = m.min(budget / (n * ncopies).max(1)).max(3);
    // trail length is measured in swing phase, so it looks the same at any tempo:
    // at full length it covers one whole oscillation of the fastest pendulum.
    let wmax = p.swings(n.saturating_sub(1)).max(1.0);
    let span_u = (0.02 + 0.98 * p.trail as f64 * p.trail as f64) * span_k as f64 / wmax;
    let du = span_u / m as f64;
    let jump = g.r * 0.35 * g.zoom;
    let (per, off) = p.trigger.spec();
    let hue0 = (f.time * 0.05) as f32;
    for i in 0..n {
        if p.muted.get(i).copied().unwrap_or(false) {
            continue;
        }
        let col = cols[i];
        let w = p.swings(i);
        for c in 0..ncopies {
            // collect points newest → oldest, split at jumps
            let mut seg: Vec<Pos2> = Vec::with_capacity(m + 1);
            let mut ks: Vec<f32> = Vec::with_capacity(m + 1);
            let mut ds: Vec<f32> = Vec::with_capacity(m + 1);
            let flush = |seg: &mut Vec<Pos2>, ks: &mut Vec<f32>, ds: &mut Vec<f32>, b: &mut Batch| {
                if seg.len() >= 2 {
                    emit_trail(b, p.trail_style, seg, ks, ds, col, base_r, hue0 + i as f32 * 0.05);
                }
                seg.clear();
                ks.clear();
                ds.clear();
            };
            for j in 0..=m {
                let uu = f.u - du * j as f64;
                let ph = w * uu;
                let q = (ph - off) * per;
                let (pt, depth) = pos_at(p, g, i, c, ph, q);
                if let Some(last) = seg.last() {
                    if (pt - *last).length() > jump {
                        flush(&mut seg, &mut ks, &mut ds, b);
                    }
                }
                seg.push(pt);
                ks.push(j as f32 / m as f32);
                ds.push(depth);
            }
            flush(&mut seg, &mut ks, &mut ds, b);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_trail(b: &mut Batch, style: TrailStyle, pts: &[Pos2], ks: &[f32], ds: &[f32], col: Color32, base_r: f32, hue: f32) {
    let n = pts.len();
    let fadek = |k: f32, d: f32| (1.0 - k).powf(1.3) * (0.4 + 0.6 * d);
    match style {
        TrailStyle::Line => {
            let ws: Vec<f32> = ks.iter().map(|k| base_r * 0.45 * (1.0 - k) + 0.6).collect();
            let cs: Vec<Color32> = (0..n).map(|j| alpha(col, 0.6 * fadek(ks[j], ds[j]))).collect();
            b.strip(pts, &ws, &cs, false);
        }
        TrailStyle::Ribbon => {
            let ws: Vec<f32> = ks.iter().map(|k| base_r * 1.7 * (1.0 - k) + 0.5).collect();
            let cs: Vec<Color32> = (0..n).map(|j| alpha(col, 0.45 * fadek(ks[j], ds[j]))).collect();
            b.strip(pts, &ws, &cs, false);
        }
        TrailStyle::Comet => {
            let ws: Vec<f32> = ks.iter().map(|k| base_r * 3.2 * (1.0 - k).powf(0.7) + 0.5).collect();
            let cs: Vec<Color32> = (0..n).map(|j| add(col, 0.22 * fadek(ks[j], ds[j]))).collect();
            b.strip(pts, &ws, &cs, false);
            let ws2: Vec<f32> = ks.iter().map(|k| base_r * 0.6 * (1.0 - k) + 0.5).collect();
            let cs2: Vec<Color32> = (0..n).map(|j| add(mix(col, Color32::WHITE, 0.4), 0.7 * fadek(ks[j], ds[j]))).collect();
            b.strip(pts, &ws2, &cs2, false);
        }
        TrailStyle::Dots => {
            for j in (1..n).step_by(2) {
                let k = ks[j];
                b.disc(pts[j], base_r * 0.42 * (1.0 - k) + 0.6, alpha(col, 0.7 * fadek(k, ds[j])));
            }
        }
        TrailStyle::Rainbow => {
            let ws: Vec<f32> = ks.iter().map(|k| base_r * 1.2 * (1.0 - k) + 0.5).collect();
            let cs: Vec<Color32> = (0..n).map(|j| add(hsv(hue + ks[j] * 0.8, 0.8, 1.0), 0.6 * fadek(ks[j], ds[j]))).collect();
            b.strip(pts, &ws, &cs, false);
        }
        TrailStyle::Smoke => {
            for j in (1..n).step_by(2) {
                let k = ks[j];
                b.glow(pts[j], base_r * (1.2 + 5.0 * k), col, 0.16 * (1.0 - k) * (0.4 + 0.6 * ds[j]));
            }
        }
    }
}

// ---------------------------------------------------------------- hit effects

#[allow(clippy::too_many_arguments)]
fn draw_effects(b: &mut Batch, f: &VisFrame, g: &Geo, cols: &[Color32], states: &[PState], base_r: f32, budget_scale: f32, flares_pass: bool) {
    let p = f.p;
    let n = p.pendulums;
    let (per, _) = p.trigger.spec();
    let life = 0.5 + 2.8 * p.sparkle_life;
    let shock_life = 1.6;
    let tnow = f.time as f32;
    for i in 0..n {
        let st = &states[i];
        let col = cols[i];
        if flares_pass {
            if p.flares > 0.0 && st.flash > 0.03 {
                let (pos, _) = pos_at(p, g, i, 0, st.p, st.q);
                let rays = 6;
                let k = st.q.floor() as i64;
                let rot0 = hit_hash(i, k, 7) * TAU;
                for r in 0..rays {
                    let a = rot0 + TAU * r as f32 / rays as f32;
                    let len = base_r * (3.0 + 14.0 * st.flash) * p.flares * if r % 2 == 0 { 1.0 } else { 0.55 };
                    let d = vec2(a.cos(), a.sin());
                    b.line2(pos, pos + d * len, (base_r * 0.35).max(1.0), 0.3, add(mix(col, Color32::WHITE, 0.5), st.flash * 0.9), Color32::TRANSPARENT);
                }
            }
            continue;
        }
        let w = p.swings(i);
        let dqdt = (w * per * f.rate).max(1e-9);
        let s = fracf(st.q) as f64;
        let pos01 = f.note_pos.get(i).copied().unwrap_or(0.5);
        let max_life = life.max(shock_life) as f64;
        for j in 0..4 {
            let since = ((s + j as f64) / dqdt) as f32;
            if since as f64 > max_life {
                break;
            }
            let k = st.q.floor() as i64 - j as i64;
            let vel = match hit_velocity(p, i, k, pos01) {
                Some(v) => v,
                None => continue,
            };
            // where the ball was when it hit
            let u_hit = f.u - since as f64 * f.rate;
            let ph_hit = w * u_hit;
            let q_hit = k as f64 + 1e-6;
            let (hp, _) = pos_at(p, g, i, 0, ph_hit, q_hit);

            if p.shockwaves > 0.0 && since < shock_life {
                let kk = since / shock_life;
                let rr = base_r * (1.2 + 10.0 * p.shockwaves * kk.sqrt());
                b.ring(hp, rr, 1.0 + 3.0 * (1.0 - kk), add(col, (1.0 - kk).powi(2) * vel * 0.8 * p.shockwaves.sqrt()));
            }
            if p.sparkles > 0.0 && since < life {
                let kk = since / life;
                let count = ((6.0 + 34.0 * p.sparkles) * vel * budget_scale) as usize;
                for m in 0..count {
                    let hm = i * 977 + m;
                    let h1 = hit_hash(hm, k, 21);
                    let h2 = hit_hash(hm, k, 22);
                    let h3 = hit_hash(hm, k, 23);
                    let ang = h1 * TAU;
                    let spd = g.r * g.zoom * (0.06 + 0.32 * h2 * h2) * (0.5 + p.sparkles);
                    let drag = 2.2;
                    let dist = spd * (1.0 - (-since * drag).exp()) / drag;
                    let grav = p.sparkle_gravity * g.r * g.zoom * 0.22 * since * since;
                    let pos = hp + vec2(ang.cos(), ang.sin()) * dist + vec2(0.0, grav);
                    let tw = 0.55 + 0.45 * (tnow * (8.0 + 14.0 * h3) + h3 * 50.0).sin();
                    let a = (1.0 - kk).powf(1.6) * tw * vel;
                    let size = base_r * (0.12 + 0.22 * h3) * (1.0 - 0.5 * kk);
                    let c = mix(col, Color32::WHITE, 0.35 + 0.4 * h3);
                    b.disc(pos, size.max(0.6), add(c, a));
                    if h3 > 0.82 {
                        let l = size * 4.0 * tw;
                        b.line(pos - vec2(l, 0.0), pos + vec2(l, 0.0), 1.0, add(c, a * 0.6));
                        b.line(pos - vec2(0.0, l), pos + vec2(0.0, l), 1.0, add(c, a * 0.6));
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- main entry

pub fn draw(painter: &Painter, f: &VisFrame) -> Vec<BallHit> {
    let p = f.p;
    let rect = f.rect;
    let pal = palette(p.palette);
    let feather = 1.0 / painter.ctx().pixels_per_point().max(0.5);
    let mut b = Batch::new(feather);
    draw_background(&mut b, f, &pal);

    let n = p.pendulums;
    let breathe = if f.calm { 1.0 } else { 1.0 + p.breathe * 0.07 * f.sync * f.sync };
    let kal = p.kaleidoscope.max(1) as usize;
    let base_geo = |k: usize| Geo {
        rect: rect.shrink(rect.width().min(rect.height()) * 0.03),
        c: rect.center(),
        r: rect.width().min(rect.height()) * 0.46,
        rot: p.rotation.to_radians() + f.spin + TAU * k as f32 / kal as f32,
        mirror: p.mirror && k % 2 == 1,
        zoom: p.zoom * breathe,
        amp: p.amplitude,
        n,
        rate: f.rate,
        u: f.u,
        sway: if f.calm { 0.0 } else { (f.time * 0.11).sin() as f32 },
        orbit: if f.calm { 0.6 } else { 0.6 + (f.time * 0.07) as f32 },
        detail: f.quality.clamp(0.05, 1.0),
    };
    let g0 = base_geo(0);
    let states: Vec<PState> = (0..n).map(|i| pendulum_state(f, i, f.u)).collect();
    let cols: Vec<Color32> = (0..n).map(|i| color_for(f, &pal, &g0, i, &states[i])).collect();
    let base_r = g0.r * 0.026 * p.ball_size * g0.zoom * (16.0 / n.max(4) as f32).sqrt().clamp(0.45, 1.5);
    let muted = |i: usize| p.muted.get(i).copied().unwrap_or(false);
    let react = 1.0 + p.audio_react * f.level * 1.2;
    let ncopies = copies(p);
    let budget_scale = (2400.0 / (n.max(1) * kal) as f32 / 40.0).clamp(0.15, 1.0) * f.quality.clamp(0.1, 1.0);

    let mut hits = Vec::with_capacity(n);
    for k in 0..kal {
        let g = base_geo(k);
        draw_guides(&mut b, f, &g, &pal, &states, &cols, base_r);
        let first_pos: Vec<Pos2> = (0..n).map(|i| pos_at(p, &g, i, 0, states[i].p, states[i].q).0).collect();
        draw_connections(&mut b, f, &g, &pal, &first_pos, &cols, &states);
        draw_trails(&mut b, f, &g, &cols, base_r, ((24_000.0 * f.quality.clamp(0.1, 1.0)) as usize) / kal);
        draw_effects(&mut b, f, &g, &cols, &states, base_r, budget_scale, false);

        // balls
        let mut order: Vec<(usize, usize, Pos2, f32)> = Vec::with_capacity(n * ncopies);
        for i in 0..n {
            for c in 0..ncopies {
                let (pos, depth) = pos_at(p, &g, i, c, states[i].p, states[i].q);
                order.push((i, c, pos, depth));
            }
        }
        if depth_sorted(p.visual) {
            order.sort_by(|a, b| a.3.partial_cmp(&b.3).unwrap());
        }
        for (i, c, pos, depth) in order {
            let st = &states[i];
            let mut a = if muted(i) { 0.22 } else { 0.35 + 0.65 * depth.max(0.0) };
            let mut r = base_r * (0.5 + 0.5 * depth);
            match p.visual {
                VisualPreset::PendulumRow3D => {
                    let (pv, _) = row3d_project(&g, 0.0, 0.0, g.t(i));
                    b.line2(g.xf(pv), pos, 0.6, 1.2, alpha(cols[i], 0.15), alpha(cols[i], 0.3 + 0.4 * st.flash));
                    r *= 1.25;
                }
                VisualPreset::Ripples => r *= 0.8,
                VisualPreset::Galaxy => r *= 0.7,
                VisualPreset::Mandala => r *= 0.75,
                VisualPreset::Tunnel => r *= 1.4,
                VisualPreset::Fireflies => {
                    a *= 0.65 + 0.35 * st.flash;
                }
                VisualPreset::NoteHighway => r *= 1.25,
                VisualPreset::AuroraCurtains => r *= 0.75,
                VisualPreset::Ridgelines => r *= 0.8,
                VisualPreset::Cymatics => r *= 0.8,
                VisualPreset::StainedGlass => r *= 0.55,
                VisualPreset::Helix => r *= 1.15,
                VisualPreset::TorusKnot => r *= 1.2,
                _ => {}
            }
            let rot = p.shape_spin * (st.p as f32 * TAU) + i as f32 * 0.37 + c as f32 * 0.9;
            if n * ncopies * kal > 700 && (c > 0 || k > 0) {
                // a great many mirrored copies: draw the echoes as simple lights so the frame stays quick
                let fl = if muted(i) { 0.0 } else { st.flash };
                b.disc(pos, r * (1.0 + 0.4 * fl), alpha(mix(cols[i], Color32::WHITE, 0.1 + 0.6 * fl), a));
            } else {
                draw_ball(&mut b, p, pos, r, cols[i], if muted(i) { 0.0 } else { st.flash }, a, rot, f.time, react);
            }
            if k == 0 && c == 0 {
                hits.push(BallHit {
                    pendulum: i,
                    pos,
                    radius: r.max(6.0),
                });
            }
        }
        draw_effects(&mut b, f, &g, &cols, &states, base_r, budget_scale, true);
    }

    // unison burst: anticipation, shockwave, light rays and flash every time all pendulums realign
    if p.unison_burst && f.rate > 0.0 {
        let since = (fracf(f.u.max(0.0)) as f64 / f.rate) as f32;
        let c = rect.center();
        let mind = rect.width().min(rect.height());
        let col = pal.at(0.5);
        // the light gathers as the pendulums converge
        let gather = f.sync.powi(6);
        if gather > 0.01 {
            b.glow(c, mind * (0.25 + 0.25 * gather), pal.at(0.3), 0.16 * gather);
        }
        // slow god rays after the moment of unison
        if since < 6.0 && !f.calm {
            let k = (1.0 - since / 6.0).powi(2) * (since * 3.0).min(1.0);
            let rays = 14;
            let turn = since * 0.05;
            for j in 0..rays {
                let a0 = TAU * j as f32 / rays as f32 + turn;
                let wid = 0.05 + 0.04 * h01(j, 77);
                let len = mind * (0.55 + 0.35 * h01(j, 78));
                let d0 = vec2((a0 - wid).cos(), (a0 - wid).sin());
                let d1 = vec2((a0 + wid).cos(), (a0 + wid).sin());
                let cj = pal.at(h01(j, 79));
                b.quad_cols([c, c, c + d1 * len, c + d0 * len], [add(cj, 0.10 * k), add(cj, 0.10 * k), Color32::TRANSPARENT, Color32::TRANSPARENT]);
            }
        }
        for (j, delay) in [0.0f32, 0.35, 0.8].iter().enumerate() {
            let s = since - delay;
            if (0.0..5.0).contains(&s) {
                let kk = s / 5.0;
                let rr = mind * (0.05 + 0.75 * kk.sqrt());
                b.ring(c, rr, 2.0 + 10.0 * (1.0 - kk), add(pal.at(j as f32 * 0.4), (1.0 - kk).powi(2) * 0.6));
            }
        }
        if since < 1.0 && !f.calm {
            let k = (1.0 - since).powi(2);
            b.rect_v(f.bg_rect, add(col, 0.10 * k), add(col, 0.10 * k));
            b.glow(c, mind * 0.8, Color32::WHITE, 0.28 * k);
        }
    }

    // vignette (over the whole window, centred on the scene)
    if p.vignette > 0.0 {
        let c = rect.center();
        let diag = f.bg_rect.size().length() * 0.55;
        b.radial_rings(
            c,
            &[
                (0.0, Color32::TRANSPARENT),
                (diag * 0.55, Color32::TRANSPARENT),
                (diag * 0.85, alpha(Color32::BLACK, p.vignette * 0.45)),
                (diag * 1.05, alpha(Color32::BLACK, p.vignette * 0.85)),
                (f.bg_rect.size().length() * 1.2, alpha(Color32::BLACK, p.vignette * 0.85)),
            ],
        );
    }

    b.flush(painter);

    if p.show_labels {
        for h in &hits {
            painter.text(
                h.pos + vec2(0.0, -h.radius - 4.0),
                Align2::CENTER_BOTTOM,
                note_name(p.midi_note(h.pendulum)),
                FontId::proportional(10.0),
                alpha(Color32::WHITE, 0.6),
            );
        }
    }
    hits
}

#[cfg(test)]
mod bench {
    use super::*;

    #[test]
    fn frame_build_time_is_reasonable() {
        let ctx = egui::Context::default();
        let mut worst = (0.0f64, String::new());
        for v in VisualPreset::ALL {
            let mut p = Params::default();
            p.visual = v;
            p.pendulums = 64;
            p.trail = 1.0;
            p.sparkles = 1.0;
            p.sparkle_life = 1.0;
            p.shockwaves = 1.0;
            p.flares = 1.0;
            p.dust = 1.0;
            p.background = Background::Starfield;
            p.connections = Connections::Constellation;
            p.kaleidoscope = 4;
            let note_pos = p.note_positions();
            let mut total = 0.0;
            let mut verts = 0;
            for frame in 0..5 {
                let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                    let painter = ui.painter().clone();
                    let f = VisFrame {
                        p: &p,
                        u: 0.137 + frame as f64 * 0.0001,
                        rate: p.cycle_rate(),
                        rect: Rect::from_min_size(pos2(0.0, 0.0), vec2(1600.0, 1000.0)),
                        note_pos: &note_pos,
                        sync: 0.3,
                        time: 1.0,
                        level: 0.5,
                        spin: 0.0,
                        bg_rect: Rect::from_min_size(pos2(0.0, 0.0), vec2(1600.0, 1000.0)),
                        quality: 1.0,
                        calm: false,
                    };
                    let t = std::time::Instant::now();
                    draw(&painter, &f);
                    total += t.elapsed().as_secs_f64();
                    verts = 1;
                });
            }
            let ms = total / 5.0 * 1000.0;
            let _ = verts;
            if ms > 4.0 {
                println!("  {:>6.2} ms  {}", ms, v.label());
            }
            if ms > worst.0 {
                worst = (ms, v.label().to_string());
            }
        }
        println!("worst-case frame build: {:.2} ms ({})", worst.0, worst.1);
        assert!(worst.0 < 60.0);
    }
}


// ---------------------------------------------------------------- previews for the UI

/// Order parameter (0..1): how aligned the pendulums are at cycle position `u`.
pub fn sync_at(p: &Params, u: f64) -> f32 {
    let n = p.pendulums.max(1);
    let (mut c, mut s) = (0.0, 0.0);
    for i in 0..n {
        let ph = p.swings(i) * u * std::f64::consts::TAU;
        c += ph.cos();
        s += ph.sin();
    }
    ((c * c + s * s).sqrt() / n as f64) as f32
}

/// A small live rendering of `p` (scene and preset thumbnails).
pub fn draw_thumbnail(painter: &Painter, rect: Rect, p: &Params, u: f64, time: f64) {
    let note_pos = p.note_positions();
    let f = VisFrame {
        p,
        u,
        rate: p.cycle_rate(),
        rect,
        note_pos: &note_pos,
        sync: sync_at(p, u),
        time,
        level: 0.0,
        spin: 0.0,
        bg_rect: rect,
        quality: 0.28,
        calm: true,
    };
    draw(painter, &f);
}

/// Just the background style, for the background picker.
pub fn draw_background_preview(painter: &Painter, rect: Rect, p: &Params, time: f64) {
    let pal = palette(p.palette);
    let note_pos: Vec<f32> = Vec::new();
    let f = VisFrame {
        p,
        u: 0.0,
        rate: p.cycle_rate(),
        rect,
        note_pos: &note_pos,
        sync: 0.4,
        time,
        level: 0.0,
        spin: 0.0,
        bg_rect: rect,
        quality: 0.35,
        calm: true,
    };
    let mut b = Batch::new(1.0 / painter.ctx().pixels_per_point().max(0.5));
    draw_background(&mut b, &f, &pal);
    b.flush(painter);
}

/// One ball in the given shape/style, for the shape and style pickers.
pub fn draw_ball_preview(painter: &Painter, rect: Rect, p: &Params, col: Color32, time: f64) {
    let mut b = Batch::new(1.0 / painter.ctx().pixels_per_point().max(0.5));
    let r = rect.width().min(rect.height()) * 0.22;
    draw_ball(&mut b, p, rect.center(), r, col, 0.25, 1.0, (time * 0.6) as f32 * p.shape_spin.signum() * 0.0, time, 1.0);
    b.flush(painter);
}

/// The palette's colour stops plus its background colours (for swatches).
pub fn palette_swatch(p: Palette) -> (Vec<Color32>, Color32, Color32) {
    let pal = palette(p);
    (pal.stops.clone(), pal.bg_top, pal.bg_bottom)
}
