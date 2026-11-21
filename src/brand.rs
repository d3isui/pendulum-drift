//! Brand mark, drawn as vectors so it is crisp at every size.
//! Geometry mirrors tools/brand.py (which generates the icon and README art).

use egui::{pos2, vec2, Color32, Pos2};

use crate::gfx::{alpha, Batch};

pub const NAME: &str = "Pendulum Drift";
pub const TAGLINE: &str = "A generative ambient music machine";
pub const REPO_URL: &str = "https://github.com/d3isui/pendulum-drift";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub const TEAL: Color32 = Color32::from_rgb(0x3D, 0xF5, 0xC8);
pub const BLUE: Color32 = Color32::from_rgb(0x46, 0xB4, 0xFF);
pub const VIOLET: Color32 = Color32::from_rgb(0xA7, 0x7B, 0xFF);
pub const MIST: Color32 = Color32::from_rgb(0xC9, 0xD6, 0xEA);

const PIVOT: (f32, f32) = (0.5, 0.17);
const ARCS: [(f32, f32, Color32); 3] = [(0.27, -26.0, TEAL), (0.43, 7.0, BLUE), (0.59, 31.0, VIOLET)];
const SPAN: f32 = 38.0;
const BOB_R: f32 = 0.047;
const PIVOT_R: f32 = 0.024;
const ARC_W: f32 = 0.016;
const STRING_W: f32 = 0.008;

/// Draws the mark into a `size` square whose top-left corner is `origin`.
/// `swing` in 0..1 animates the bobs from perfect unison (0) to their drifted rest (1).
/// `a` is overall opacity; `mono` draws everything in one colour.
pub fn draw_mark(b: &mut Batch, origin: Pos2, size: f32, a: f32, swing: f32, mono: Option<Color32>) {
    if a <= 0.003 {
        return;
    }
    let p = |x: f32, y: f32| origin + vec2(x * size, y * size);
    let at = |r: f32, deg: f32| {
        let t = deg.to_radians();
        p(PIVOT.0 + r * t.sin(), PIVOT.1 + r * t.cos())
    };
    let pivot = p(PIVOT.0, PIVOT.1);
    let stroke = |w: f32| (w * size).max(0.8);
    for (r, _, col) in ARCS {
        let c = mono.unwrap_or(col);
        let pts: Vec<Pos2> = (0..=40).map(|k| at(r, -SPAN + 2.0 * SPAN * k as f32 / 40.0)).collect();
        b.polyline(&pts, stroke(ARC_W), alpha(c, 0.32 * a), false);
    }
    // swing: start aligned straight down (unison), ease out to the drifted positions with a little overshoot
    let e = ease_out_back(swing.clamp(0.0, 1.0));
    for (r, ang, col) in ARCS {
        let c = mono.unwrap_or(col);
        let bob = at(r, ang * e);
        b.line(pivot, bob, stroke(STRING_W), alpha(c, 0.4 * a));
    }
    b.disc(pivot, PIVOT_R * size, alpha(mono.unwrap_or(MIST), a));
    for (r, ang, col) in ARCS {
        let c = mono.unwrap_or(col);
        let bob = at(r, ang * e);
        if mono.is_none() {
            b.glow(bob, BOB_R * size * 3.2, c, 0.35 * a);
        }
        b.disc(bob, BOB_R * size, alpha(c, a));
    }
}

fn ease_out_back(t: f32) -> f32 {
    let c1 = 1.4;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// Letter-spaced wordmark text.
pub fn wordmark() -> String {
    "PENDULUM DRIFT".to_string()
}

pub fn center_square(center: Pos2, size: f32) -> Pos2 {
    pos2(center.x - size * 0.5, center.y - size * 0.5)
}
