//! Factory scenes (complete audio + visual setups) and the "surprise me" randomizer.

use crate::engine::Engine;
use crate::params::*;

/// Applies a factory drone preset by name and switches the drone on.
fn with_drone(mut p: Params, name: &str) -> Params {
    if let Some((_, f)) = drone_presets().into_iter().find(|(n, _)| *n == name) {
        f(&mut p);
        p.drone_on = true;
    }
    p
}

fn with_instrument(mut p: Params, k: InstrumentKind) -> Params {
    p.instrument = k;
    let e = Engine::default_envelope(k);
    p.attack = e[0];
    p.decay = e[1];
    p.sustain = e[2];
    p.release = e[3];
    p.note_length = e[4];
    p
}

pub fn scenes() -> Vec<(&'static str, Params)> {
    let d = Params::default;
    let mut v = Vec::new();

    // The famous demonstration: 15 pendulums, 51..65 swings, realigning every 60 s.
    let mut p = with_instrument(d(), InstrumentKind::Vibraphone);
    p.pendulums = 15;
    p.base_swings = 51;
    p.tempo = 8.5;
    p.visual = VisualPreset::PendulumRow3D;
    p.palette = Palette::Moonlight;
    p.scale = ScaleKind::PentatonicMajor;
    p.root = 0;
    p.octave = 3;
    p.trigger = TriggerMode::BothWalls;
    p.pan_mode = PanMode::CollisionSide;
    p.drone_chord = DroneChord::Open;
    p.trail = 0.2;
    v.push(("Classic pendulum wave", p));

    let mut p = with_instrument(d(), InstrumentKind::Kalimba);
    p.pendulums = 21;
    p.base_swings = 30;
    p.tempo = 6.0;
    p.visual = VisualPreset::ConcentricArcs;
    p.palette = Palette::Aurora;
    p.scale = ScaleKind::Lydian;
    p.root = 5;
    p.octave = 3;
    p.trigger = TriggerMode::BothWalls;
    p.drone_timbre = DroneTimbre::Pure;
    p.trail = 0.35;
    v.push(("Lucid arcs", p));

    // ---- showcases for the 0.8 visuals, instruments and drones
    let mut p = with_instrument(d(), InstrumentKind::FeltPiano);
    p.pendulums = 20;
    p.base_swings = 24;
    p.tempo = 5.0;
    p.visual = VisualPreset::NoteHighway;
    p.palette = Palette::Twilight;
    p.background = Background::Starfield;
    p.scale = ScaleKind::PentatonicMajor;
    p.root = 3;
    p.octave = 3;
    p.trigger = TriggerMode::RightWall;
    p.reverb_mix = 0.5;
    p.reverb_size = 0.9;
    p.sparkles = 0.5;
    p.trail = 0.0;
    p = with_drone(p, "String ensemble");
    v.push(("Felt piano highway", p));

    let mut p = with_instrument(d(), InstrumentKind::Tingsha);
    p.pendulums = 12;
    p.base_swings = 12;
    p.tempo = 3.0;
    p.visual = VisualPreset::Cymatics;
    p.palette = Palette::Ice;
    p.background = Background::Deep;
    p.scale = ScaleKind::Hirajoshi;
    p.root = 2;
    p.octave = 4;
    p.reverb_mix = 0.6;
    p.reverb_size = 0.93;
    p.sparkles = 0.2;
    p.shockwaves = 0.5;
    p = with_drone(p, "Singing bowls");
    v.push(("Cymatic chimes", p));

    let mut p = with_instrument(d(), InstrumentKind::Choir);
    p.pendulums = 24;
    p.base_swings = 20;
    p.tempo = 3.5;
    p.visual = VisualPreset::StainedGlass;
    p.palette = Palette::Twilight;
    p.background = Background::Deep;
    p.scale = ScaleKind::Dorian;
    p.root = 2;
    p.octave = 3;
    p.trigger = TriggerMode::LeftWall;
    p.reverb_mix = 0.6;
    p.reverb_size = 0.95;
    p.flash = 0.85;
    p.sparkles = 0.15;
    p = with_drone(p, "Sunken cathedral");
    v.push(("Stained glass choir", p));

    let mut p = with_instrument(d(), InstrumentKind::Dulcimer);
    p.pendulums = 24;
    p.base_swings = 30;
    p.tempo = 6.0;
    p.visual = VisualPreset::TorusKnot;
    p.palette = Palette::Cosmic;
    p.background = Background::Starfield;
    p.scale = ScaleKind::Lydian;
    p.root = 7;
    p.octave = 3;
    p.trail = 0.5;
    p.trail_style = TrailStyle::Comet;
    p.reverb_mix = 0.5;
    p = with_drone(p, "Deep space");
    v.push(("Torus knot dulcimer", p));

    let mut p = with_instrument(d(), InstrumentKind::Harp);
    p.pendulums = 36;
    p.base_swings = 36;
    p.tempo = 5.0;
    p.visual = VisualPreset::StringArt;
    p.palette = Palette::Gold;
    p.background = Background::Deep;
    p.scale = ScaleKind::PentatonicMajor;
    p.root = 0;
    p.octave = 3;
    p.trigger = TriggerMode::RightWall;
    p.trail = 0.15;
    p.ball_size = 0.7;
    p.max_voices = 128;
    p = with_drone(p, "Cello section");
    v.push(("String art harp", p));

    let mut p = with_instrument(d(), InstrumentKind::AnalogPluck);
    p.pendulums = 16;
    p.base_swings = 16;
    p.tempo = 5.0;
    p.visual = VisualPreset::Ridgelines;
    p.palette = Palette::Vapor;
    p.scale = ScaleKind::NaturalMinor;
    p.root = 9;
    p.octave = 3;
    p.delay_mix = 0.3;
    p.delay_time = 375.0;
    p.delay_feedback = 0.5;
    p = with_drone(p, "Supersaw sunrise");
    v.push(("Ridgeline plucks", p));

    let mut p = with_instrument(d(), InstrumentKind::Celesta);
    p.pendulums = 18;
    p.base_swings = 18;
    p.tempo = 3.0;
    p.visual = VisualPreset::AuroraCurtains;
    p.palette = Palette::Aurora;
    p.background = Background::Starfield;
    p.scale = ScaleKind::Lydian;
    p.root = 5;
    p.octave = 4;
    p.reverb_mix = 0.55;
    p.reverb_size = 0.92;
    p = with_drone(p, "Aurora shimmer");
    v.push(("Northern lights", p));

    let mut p = with_instrument(d(), InstrumentKind::Handpan);
    p.pendulums = 9;
    p.base_swings = 9;
    p.tempo = 3.0;
    p.visual = VisualPreset::Harmonograph;
    p.palette = Palette::Ocean;
    p.background = Background::Radial;
    p.scale = ScaleKind::Dorian;
    p.root = 2;
    p.octave = 3;
    p.trail = 1.0;
    p.trail_style = TrailStyle::Ribbon;
    p.reverb_mix = 0.5;
    p = with_drone(p, "Ocean breath");
    v.push(("Tidal harmonograph", p));

    let mut p = with_instrument(d(), InstrumentKind::Crystal);
    p.pendulums = 12;
    p.base_swings = 16;
    p.tempo = 4.0;
    p.visual = VisualPreset::Flower;
    p.palette = Palette::Pastel;
    p.scale = ScaleKind::Major;
    p.tuning = Tuning::Just;
    p.root = 7;
    p.octave = 4;
    p.drone_timbre = DroneTimbre::Shimmer;
    p.drone_chord = DroneChord::ScaleTriad;
    p.reverb_size = 0.92;
    p.reverb_mix = 0.55;
    p = with_drone(p, "Glass halo");
    v.push(("Glass garden", p));

    let mut p = with_instrument(d(), InstrumentKind::SingingBowl);
    p.pendulums = 8;
    p.base_swings = 10;
    p.tempo = 2.5;
    p.visual = VisualPreset::Ripples;
    p.palette = Palette::Gold;
    p.scale = ScaleKind::InSen;
    p.root = 9;
    p.octave = 3;
    p.drone_timbre = DroneTimbre::Pure;
    p.drone_chord = DroneChord::Fifth;
    p.reverb_size = 0.95;
    p.reverb_mix = 0.6;
    p.delay_mix = 0.1;
    p = with_drone(p, "Singing bowls");
    v.push(("Temple bowls", p));

    let mut p = with_instrument(d(), InstrumentKind::MusicBox);
    p.pendulums = 18;
    p.base_swings = 20;
    p.tempo = 5.0;
    p.visual = VisualPreset::NoteHighway;
    p.palette = Palette::Ocean;
    p.scale = ScaleKind::PentatonicMinor;
    p.root = 4;
    p.octave = 4;
    p.trigger = TriggerMode::RightWall;
    p.drone_timbre = DroneTimbre::Warm;
    p.trail = 0.0;
    v.push(("Night rain", p));

    let mut p = with_instrument(d(), InstrumentKind::Celesta);
    p.pendulums = 24;
    p.base_swings = 24;
    p.tempo = 6.0;
    p.visual = VisualPreset::Metronomes;
    p.palette = Palette::Moonlight;
    p.scale = ScaleKind::Dorian;
    p.root = 2;
    p.octave = 4;
    p.trigger = TriggerMode::RightWall;
    p.trail = 0.0;
    v.push(("Clockwork celesta", p));

    let mut p = with_instrument(d(), InstrumentKind::Harp);
    p.pendulums = 32;
    p.base_swings = 40;
    p.tempo = 8.0;
    p.visual = VisualPreset::Galaxy;
    p.palette = Palette::Vapor;
    p.scale = ScaleKind::Hirajoshi;
    p.root = 9;
    p.octave = 3;
    p.trigger = TriggerMode::RightWall;
    p.trail = 0.85;
    p.ball_size = 0.8;
    p.max_voices = 128;
    p = with_drone(p, "Deep space");
    v.push(("Galaxy harp", p));

    let mut p = with_instrument(d(), InstrumentKind::Handpan);
    p.pendulums = 9;
    p.base_swings = 12;
    p.tempo = 4.0;
    p.visual = VisualPreset::Orbits;
    p.palette = Palette::Ember;
    p.scale = ScaleKind::NaturalMinor;
    p.root = 2;
    p.octave = 3;
    p.trigger = TriggerMode::BothWalls;
    p.trail = 0.6;
    p.drone_chord = DroneChord::Fifth;
    v.push(("Handpan orbits", p));

    let mut p = with_instrument(d(), InstrumentKind::ElectricPiano);
    p.pendulums = 18;
    p.base_swings = 24;
    p.tempo = 6.0;
    p.visual = VisualPreset::Mandala;
    p.polygon_sides = 6;
    p.palette = Palette::Gold;
    p.scale = ScaleKind::Mixolydian;
    p.root = 10;
    p.octave = 3;
    p.trail = 0.5;
    p.delay_mix = 0.25;
    v.push(("Mandala keys", p));

    let mut p = with_instrument(d(), InstrumentKind::SoftPad);
    p.pendulums = 10;
    p.base_swings = 8;
    p.tempo = 2.0;
    p.visual = VisualPreset::Helix;
    p.palette = Palette::Aurora;
    p.scale = ScaleKind::Lydian;
    p.root = 0;
    p.octave = 3;
    p.trigger = TriggerMode::RightWall;
    p.drone_on = false;
    p.reverb_mix = 0.6;
    p.trail = 0.4;
    v.push(("Helix pads", p));

    let mut p = with_instrument(d(), InstrumentKind::Marimba);
    p.pendulums = 16;
    p.base_swings = 20;
    p.tempo = 6.0;
    p.visual = VisualPreset::BouncingBalls;
    p.palette = Palette::Sunset;
    p.scale = ScaleKind::Major;
    p.root = 7;
    p.octave = 3;
    p.trigger = TriggerMode::BothWalls;
    p.trail = 0.15;
    p.drone_on = false;
    v.push(("Bouncing marimba", p));

    let mut p = with_instrument(d(), InstrumentKind::Vibraphone);
    p.pendulums = 10;
    p.base_swings = 12;
    p.tempo = 3.0;
    p.visual = VisualPreset::Lissajous;
    p.palette = Palette::Pastel;
    p.scale = ScaleKind::PentatonicMajor;
    p.root = 5;
    p.octave = 3;
    p.trail = 0.95;
    v.push(("Lissajous dream", p));

    let mut p = with_instrument(d(), InstrumentKind::SteelPan);
    p.pendulums = 16;
    p.base_swings = 18;
    p.tempo = 4.5;
    p.visual = VisualPreset::RibbonWave;
    p.palette = Palette::Ember;
    p.scale = ScaleKind::Mixolydian;
    p.root = 7;
    p.octave = 3;
    p.trail = 0.0;
    v.push(("Ribbon steel", p));

    let mut p = with_instrument(d(), InstrumentKind::Crystal);
    p.pendulums = 24;
    p.base_swings = 20;
    p.tempo = 4.0;
    p.visual = VisualPreset::Globe;
    p.palette = Palette::Ice;
    p.background = Background::Starfield;
    p.scale = ScaleKind::Lydian;
    p.root = 4;
    p.octave = 4;
    p.ball_style = BallStyle::Glass;
    p.trail_style = TrailStyle::Comet;
    p.trail = 0.55;
    p.sparkles = 0.5;
    p.auto_rotate = 2.0;
    p = with_drone(p, "Aurora shimmer");
    v.push(("Crystal globe", p));

    let mut p = with_instrument(d(), InstrumentKind::AnalogPluck);
    p.pendulums = 20;
    p.base_swings = 16;
    p.tempo = 5.0;
    p.visual = VisualPreset::Tunnel;
    p.palette = Palette::Synthwave;
    p.background = Background::Synthwave;
    p.scale = ScaleKind::NaturalMinor;
    p.root = 9;
    p.octave = 3;
    p.ball_shape = BallShape::Diamond;
    p.ball_style = BallStyle::Neon;
    p.trail_style = TrailStyle::Rainbow;
    p.trail = 0.5;
    p.shape_spin = 0.5;
    p.delay_mix = 0.3;
    p.delay_mix = 0.28;
    p.delay_time = 380.0;
    p = with_drone(p, "Supersaw sunrise");
    v.push(("Synthwave tunnel", p));

    let mut p = with_instrument(d(), InstrumentKind::Harp);
    p.pendulums = 18;
    p.base_swings = 18;
    p.tempo = 4.0;
    p.visual = VisualPreset::Strings;
    p.palette = Palette::Aurora;
    p.background = Background::Aurora;
    p.scale = ScaleKind::PentatonicMajor;
    p.root = 7;
    p.octave = 3;
    p.trail = 0.0;
    p.sparkles = 0.6;
    p.sparkle_gravity = -0.4;
    p = with_drone(p, "String ensemble");
    v.push(("Aurora strings", p));

    let mut p = with_instrument(d(), InstrumentKind::MusicBox);
    p.pendulums = 28;
    p.base_swings = 22;
    p.tempo = 4.5;
    p.visual = VisualPreset::Fireflies;
    p.palette = Palette::Jungle;
    p.background = Background::Bokeh;
    p.scale = ScaleKind::Yo;
    p.root = 2;
    p.octave = 4;
    p.ball_style = BallStyle::Plasma;
    p.trail_style = TrailStyle::Smoke;
    p.trail = 0.35;
    p.glow = 0.9;
    p.sparkles = 0.55;
    p.sparkle_gravity = -0.6;
    p.connections = Connections::Constellation;
    p.connection_amount = 0.3;
    p = with_drone(p, "Night wind");
    v.push(("Firefly meadow", p));

    let mut p = with_instrument(d(), InstrumentKind::SineBell);
    p.pendulums = 12;
    p.base_swings = 12;
    p.tempo = 3.0;
    p.visual = VisualPreset::Atom;
    p.palette = Palette::Cosmic;
    p.background = Background::Nebula;
    p.scale = ScaleKind::WholeTone;
    p.root = 0;
    p.octave = 4;
    p.trail_style = TrailStyle::Comet;
    p.trail = 0.7;
    p.flares = 0.6;
    v.push(("Atom bells", p));

    let mut p = with_instrument(d(), InstrumentKind::Crystal);
    p.pendulums = 10;
    p.base_swings = 10;
    p.tempo = 2.5;
    p.visual = VisualPreset::Spirograph;
    p.palette = Palette::Candy;
    p.background = Background::Radial;
    p.scale = ScaleKind::Major;
    p.tuning = Tuning::Just;
    p.root = 5;
    p.octave = 4;
    p.trail_style = TrailStyle::Rainbow;
    p.trail = 1.0;
    p.ball_shape = BallShape::Star;
    p.shape_spin = 1.0;
    v.push(("Spirograph glass", p));

    let mut p = with_instrument(d(), InstrumentKind::Marimba);
    p.pendulums = 24;
    p.base_swings = 16;
    p.tempo = 6.0;
    p.visual = VisualPreset::Equalizer;
    p.palette = Palette::Neon;
    p.background = Background::Deep;
    p.scale = ScaleKind::PentatonicMinor;
    p.root = 4;
    p.octave = 3;
    p.trail = 0.0;
    p.ball_shape = BallShape::Square;
    p.ball_style = BallStyle::Neon;
    p.sparkles = 0.3;
    p.drone_on = false;
    v.push(("Neon equalizer", p));

    let mut p = with_instrument(d(), InstrumentKind::Vibraphone);
    p.pendulums = 20;
    p.base_swings = 20;
    p.tempo = 4.0;
    p.visual = VisualPreset::Sunburst;
    p.palette = Palette::Gold;
    p.background = Background::PolarGrid;
    p.scale = ScaleKind::Mixolydian;
    p.root = 7;
    p.octave = 3;
    p.ball_shape = BallShape::Spark;
    p.flares = 0.8;
    p.sparkles = 0.7;
    v.push(("Golden sunburst", p));

    let mut p = with_instrument(d(), InstrumentKind::Handpan);
    p.pendulums = 9;
    p.base_swings = 9;
    p.tempo = 3.0;
    p.visual = VisualPreset::Lissajous;
    p.kaleidoscope = 6;
    p.mirror = true;
    p.palette = Palette::Sakura;
    p.background = Background::Waves;
    p.scale = ScaleKind::Hirajoshi;
    p.root = 2;
    p.octave = 3;
    p.ball_shape = BallShape::Flower;
    p.shape_spin = 0.4;
    p.trail = 0.5;
    p.auto_rotate = 3.0;
    v.push(("Kaleidoscope blossom", p));

    let mut p = with_instrument(d(), InstrumentKind::WindChimes);
    p.pendulums = 10;
    p.base_swings = 10;
    p.tempo = 3.0;
    p.visual = VisualPreset::Strings;
    p.palette = Palette::Moonlight;
    p.background = Background::Starfield;
    p.scale = ScaleKind::PentatonicMajor;
    p.root = 0;
    p.octave = 4;
    p.trail = 0.0;
    p.sparkles = 0.5;
    p.drone_timbre = DroneTimbre::Pure;
    p = with_drone(p, "Night wind");
    v.push(("Porch wind chimes", p));

    let mut p = with_instrument(d(), InstrumentKind::BallBearing);
    p.pendulums = 12;
    p.base_swings = 12;
    p.tempo = 3.0;
    p.visual = VisualPreset::BouncingBalls;
    p.palette = Palette::Ice;
    p.background = Background::Deep;
    p.scale = ScaleKind::WholeTone;
    p.root = 4;
    p.octave = 4;
    p.ball_style = BallStyle::Glass;
    p.shockwaves = 0.7;
    p.drone_on = false;
    p.reverb_mix = 0.35;
    v.push(("Ball bearings on steel", p));

    let mut p = with_instrument(d(), InstrumentKind::BlownBottle);
    p.pendulums = 9;
    p.base_swings = 8;
    p.tempo = 2.5;
    p.visual = VisualPreset::Equalizer;
    p.palette = Palette::Jungle;
    p.background = Background::Bokeh;
    p.scale = ScaleKind::Dorian;
    p.root = 2;
    p.octave = 3;
    p.ball_shape = BallShape::Circle;
    p.drone_chord = DroneChord::Fifth;
    v.push(("Bottle choir", p));

    let mut p = with_instrument(d(), InstrumentKind::PvcSlap);
    p.pendulums = 14;
    p.base_swings = 12;
    p.tempo = 6.0;
    p.visual = VisualPreset::NoteHighway;
    p.palette = Palette::Candy;
    p.background = Background::Radial;
    p.scale = ScaleKind::PentatonicMinor;
    p.root = 9;
    p.octave = 2;
    p.drone_on = false;
    p.reverb_mix = 0.25;
    v.push(("PVC pipe band", p));

    let mut p = with_instrument(d(), InstrumentKind::SpinningCoin);
    p.pendulums = 16;
    p.base_swings = 16;
    p.tempo = 3.0;
    p.visual = VisualPreset::Orbits;
    p.palette = Palette::Gold;
    p.background = Background::PolarGrid;
    p.scale = ScaleKind::Lydian;
    p.root = 7;
    p.octave = 4;
    p.ball_shape = BallShape::Hexagon;
    p.shape_spin = 1.5;
    v.push(("Coin spinners", p));

    let mut p = with_instrument(d(), InstrumentKind::BowedBowl);
    p.pendulums = 6;
    p.base_swings = 6;
    p.tempo = 1.5;
    p.visual = VisualPreset::Ripples;
    p.palette = Palette::Twilight;
    p.background = Background::Waves;
    p.scale = ScaleKind::Yo;
    p.root = 5;
    p.octave = 3;
    p.drone_on = false;
    p.reverb_mix = 0.55;
    v.push(("Bowed bowls", p));

    let mut p = with_instrument(d(), InstrumentKind::SineBell);
    p.visual = VisualPreset::NestedPendulums;
    v.push(("Default: nested bells", p));

    v
}

struct R(u64);
impl R {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn pick(&mut self, n: usize) -> usize {
        ((self.f() * n as f64) as usize).min(n - 1)
    }
    fn f32(&mut self) -> f32 {
        self.f() as f32
    }
}

/// Randomizes only the look: preset, colours, shapes, trails, effects, background, camera.
pub fn shuffle_look(current: &Params, seed: u64) -> Params {
    let mut r = R(seed | 1);
    for _ in 0..4 {
        r.f();
    }
    let mut p = current.clone();
    p.visual = VisualPreset::ALL[r.pick(VisualPreset::ALL.len())];
    p.palette = Palette::ALL[r.pick(Palette::ALL.len())];
    p.background = Background::ALL[r.pick(Background::ALL.len())];
    p.color_mode = if r.pick(3) == 0 { ColorMode::ALL[r.pick(ColorMode::ALL.len())] } else { ColorMode::ByPendulum };
    p.ball_shape = if r.pick(2) == 0 { BallShape::Circle } else { BallShape::ALL[r.pick(BallShape::ALL.len())] };
    p.ball_style = BallStyle::ALL[r.pick(BallStyle::ALL.len())];
    p.shape_spin = if r.pick(2) == 0 { 0.0 } else { r.f32() };
    p.trail_style = TrailStyle::ALL[r.pick(TrailStyle::ALL.len())];
    p.trail = 0.15 + 0.8 * r.f32();
    p.glow = 0.3 + 0.6 * r.f32();
    p.sparkles = r.f32() * 0.8;
    p.sparkle_gravity = r.f32() * 1.4 - 0.7;
    p.shockwaves = r.f32() * 0.7;
    p.flares = r.f32() * 0.7;
    p.connections = if r.pick(3) == 0 { Connections::ALL[r.pick(Connections::ALL.len())] } else { Connections::None };
    p.dust = r.f32() * 0.7;
    p.bg_motion = 0.2 + 0.5 * r.f32();
    p.polygon_sides = 3 + r.pick(6) as u32;
    p.kaleidoscope = if r.pick(5) == 0 { 2 + r.pick(5) as u32 } else { 1 };
    p.mirror = r.pick(2) == 0;
    p.auto_rotate = if r.pick(4) == 0 { r.f32() * 8.0 - 4.0 } else { 0.0 };
    p
}

/// Randomizes sound and look (keeps the user's sample, volume and A/V offset).
pub fn surprise(current: &Params, seed: u64) -> Params {
    let mut r = R(seed | 1);
    for _ in 0..4 {
        r.f();
    }
    let instruments: Vec<InstrumentKind> = InstrumentKind::ALL
        .iter()
        .copied()
        .filter(|k| *k != InstrumentKind::Sample)
        .collect();
    let looked = shuffle_look(current, seed.wrapping_mul(31) ^ 0xBEEF);
    let mut p = with_instrument(looked, instruments[r.pick(instruments.len())]);
    let nice_scales = [
        ScaleKind::PentatonicMajor,
        ScaleKind::PentatonicMinor,
        ScaleKind::Lydian,
        ScaleKind::Dorian,
        ScaleKind::Mixolydian,
        ScaleKind::Major,
        ScaleKind::NaturalMinor,
        ScaleKind::Hirajoshi,
        ScaleKind::InSen,
        ScaleKind::Yo,
        ScaleKind::Egyptian,
        ScaleKind::WholeTone,
    ];
    p.scale = nice_scales[r.pick(nice_scales.len())];
    p.root = r.pick(12) as i32;
    p.octave = 3 + r.pick(2) as i32;
    p.pendulums = 6 + r.pick(27);
    p.base_swings = 8 + r.pick(40) as u32;
    p.spread = if r.pick(5) == 0 { 2 } else { 1 };
    p.tempo = 2.0 + r.f32() * 8.0;
    let modes = [
        TriggerMode::BothWalls,
        TriggerMode::BothWalls,
        TriggerMode::RightWall,
        TriggerMode::Center,
        TriggerMode::LeftWall,
    ];
    p.trigger = modes[r.pick(modes.len())];
    p.note_order = NoteOrder::ALL[r.pick(3)];
    p.drone_on = r.pick(4) != 0;
    let synth_drones: Vec<DroneTimbre> = DroneTimbre::ALL.iter().copied().filter(|t| *t != DroneTimbre::Sample).collect();
    p.drone_timbre = synth_drones[r.pick(synth_drones.len())];
    p.drone_unison = 1 + r.pick(4) as u32;
    p.drone_character = r.f32();
    p.drone_progression = if r.pick(3) == 0 { DroneProgression::ALL[r.pick(DroneProgression::ALL.len())] } else { DroneProgression::Static };
    p.drone_shimmer = if r.pick(3) == 0 { r.f32() * 0.5 } else { 0.0 };
    p.drone_chord = DroneChord::ALL[r.pick(DroneChord::ALL.len())];
    p.reverb_mix = 0.3 + 0.35 * r.f() as f32;
    p.reverb_size = 0.7 + 0.28 * r.f() as f32;
    p.delay_mix = 0.25 * r.f() as f32;
    p.probability = if r.pick(3) == 0 { 0.7 + 0.3 * r.f() as f32 } else { 1.0 };
    p.muted = vec![false; MAX_PENDULUMS];
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scene_and_random_patch_renders_cleanly() {
        let mut all: Vec<Params> = scenes().into_iter().map(|s| s.1).collect();
        for seed in 1..12u64 {
            all.push(surprise(&Params::default(), seed * 7919));
        }
        for p in all {
            let mut e = Engine::new(48_000.0, p);
            let mut buf = vec![0.0f32; 1024 * 2];
            let mut peak = 0.0f32;
            for _ in 0..47 {
                e.process_interleaved(&mut buf, 2);
                for s in &buf {
                    assert!(s.is_finite());
                    peak = peak.max(s.abs());
                }
            }
            assert!(peak <= 1.0);
        }
    }

    #[test]
    fn every_drone_preset_sounds_and_stays_clean() {
        for (name, f) in drone_presets() {
            let mut p = Params::default();
            f(&mut p);
            p.drone_on = true;
            p.voice_volume = 0.0;
            p.drone_fade = 0.2;
            let needs_sample = p.drone_timbre == DroneTimbre::Sample;
            let mut e = Engine::new(48_000.0, p);
            let mut buf = vec![0.0f32; 1024 * 2];
            let mut peak = 0.0f32;
            for _ in 0..140 {
                e.process_interleaved(&mut buf, 2);
                for s in &buf {
                    assert!(s.is_finite(), "{name}");
                    peak = peak.max(s.abs());
                }
            }
            assert!(peak <= 1.0, "{name} clips");
            assert!(needs_sample || peak > 0.003, "{name} is silent ({peak})");
        }
    }

    #[test]
    fn swapping_the_look_never_changes_the_sound() {
        let render = |p: &Params| -> Vec<f32> {
            let mut e = Engine::new(48_000.0, p.clone());
            let mut out = Vec::new();
            let mut buf = vec![0.0f32; 1024 * 2];
            for _ in 0..60 {
                e.process_interleaved(&mut buf, 2);
                out.extend_from_slice(&buf);
            }
            out
        };
        let all = scenes();
        for (k, (name, sound)) in all.iter().enumerate().step_by(4) {
            let mut base = sound.clone();
            base.tempo = 40.0; // plenty of notes in a short render
            let before = render(&base);
            let (_, look) = &all[(k + 7) % all.len()];
            let mut after = base.clone();
            after.copy_look(look);
            let mut random = base.clone();
            random.copy_look(&shuffle_look(&base, k as u64 + 1));
            assert!(before.iter().any(|s| s.abs() > 1e-4), "{name} is silent");
            assert!(before == render(&after), "a scene look changed the sound of {name}");
            assert!(before == render(&random), "a random look changed the sound of {name}");
        }
    }

    #[test]
    fn presets_saved_with_retired_names_still_load() {
        let old = [
            ("NoteRain", VisualPreset::BouncingBalls),
            ("Clockwork", VisualPreset::Metronomes),
            ("PolygonPaths", VisualPreset::Orbits),
        ];
        for (name, now) in old {
            let p: Params = serde_json::from_str(&format!(r#"{{"visual":"{name}"}}"#)).unwrap();
            assert_eq!(p.visual, now);
        }
        let old = [
            ("ToyPiano", InstrumentKind::MusicBox),
            ("TinCan", InstrumentKind::Cowbell),
            ("Guiro", InstrumentKind::Woodblock),
        ];
        for (name, now) in old {
            let p: Params = serde_json::from_str(&format!(r#"{{"instrument":"{name}"}}"#)).unwrap();
            assert_eq!(p.instrument, now);
        }
    }
}

// ---------------------------------------------------------------- drone presets

pub type DronePresetFn = fn(&mut Params);

/// Resets every drone setting to its default, keeping the on/off state, level and loaded sample.
fn reset_drone(p: &mut Params) {
    let d = Params::default();
    let keep = (p.drone_on, p.drone_volume, p.drone_sample_path.clone(), p.drone_sample_root, p.drone_sample_pitched);
    p.drone_timbre = d.drone_timbre;
    p.drone_chord = d.drone_chord;
    p.drone_octave = d.drone_octave;
    p.drone_tone = d.drone_tone;
    p.drone_motion = d.drone_motion;
    p.drone_sync_swell = d.drone_sync_swell;
    p.drone_fade = d.drone_fade;
    p.drone_unison = d.drone_unison;
    p.drone_detune = d.drone_detune;
    p.drone_width = d.drone_width;
    p.drone_character = d.drone_character;
    p.drone_voicing = d.drone_voicing;
    p.drone_progression = d.drone_progression;
    p.drone_change = d.drone_change;
    p.drone_glide = d.drone_glide;
    p.drone_filter = d.drone_filter;
    p.drone_resonance = d.drone_resonance;
    p.drone_motion_rate = d.drone_motion_rate;
    p.drone_lfo_shape = d.drone_lfo_shape;
    p.drone_tremolo = d.drone_tremolo;
    p.drone_tremolo_rate = d.drone_tremolo_rate;
    p.drone_pan_drift = d.drone_pan_drift;
    p.drone_pan_rate = d.drone_pan_rate;
    p.drone_pitch_drift = d.drone_pitch_drift;
    p.drone_sub = d.drone_sub;
    p.drone_air = d.drone_air;
    p.drone_air_tone = d.drone_air_tone;
    p.drone_shimmer = d.drone_shimmer;
    p.drone_drive = d.drone_drive;
    p.drone_chorus = d.drone_chorus;
    p.drone_duck = d.drone_duck;
    p.drone_reverb = d.drone_reverb;
    p.drone_pluck_rate = d.drone_pluck_rate;
    p.drone_sample_mode = d.drone_sample_mode;
    p.drone_sample_layer = d.drone_sample_layer;
    p.drone_grain_size = d.drone_grain_size;
    p.drone_grain_density = d.drone_grain_density;
    p.drone_grain_position = d.drone_grain_position;
    p.drone_grain_scan = d.drone_grain_scan;
    p.drone_grain_spray = d.drone_grain_spray;
    p.drone_grain_jitter = d.drone_grain_jitter;
    p.drone_grain_reverse = d.drone_grain_reverse;
    p.drone_loop_start = d.drone_loop_start;
    p.drone_loop_length = d.drone_loop_length;
    p.drone_loop_xfade = d.drone_loop_xfade;
    p.drone_on = keep.0;
    p.drone_volume = keep.1;
    p.drone_sample_path = keep.2;
    p.drone_sample_root = keep.3;
    p.drone_sample_pitched = keep.4;
}

pub fn drone_presets() -> Vec<(&'static str, DronePresetFn)> {
    vec![
        ("Warm analog bed", |p| {
            reset_drone(p);
        }),
        ("Cathedral organ", |p| {
            reset_drone(p);
            p.drone_timbre = DroneTimbre::Organ;
            p.drone_character = 0.8;
            p.drone_unison = 1;
            p.drone_chord = DroneChord::Open;
            p.drone_tone = 0.55;
            p.drone_motion = 0.1;
            p.drone_sub = 0.2;
            p.drone_chorus = 0.2;
            p.drone_reverb = 0.9;
        }),
        ("Tanpura (Sa-Pa)", |p| {
            reset_drone(p);
            p.drone_timbre = DroneTimbre::Tanpura;
            p.drone_chord = DroneChord::Open;
            p.drone_unison = 1;
            p.drone_character = 0.65;
            p.drone_pluck_rate = 0.7;
            p.drone_tone = 0.75;
            p.drone_sub = 0.0;
            p.drone_chorus = 0.1;
            p.drone_motion = 0.05;
            p.drone_sync_swell = 0.2;
        }),
        ("Ghost choir", |p| {
            reset_drone(p);
            p.drone_timbre = DroneTimbre::Choir;
            p.drone_character = 0.75;
            p.drone_unison = 4;
            p.drone_detune = 12.0;
            p.drone_chord = DroneChord::ScaleTriad;
            p.drone_octave = 3;
            p.drone_tone = 0.6;
            p.drone_chorus = 0.6;
            p.drone_pitch_drift = 8.0;
            p.drone_reverb = 0.9;
            p.drone_sub = 0.1;
        }),
        ("Glass halo", |p| {
            reset_drone(p);
            p.drone_timbre = DroneTimbre::Glass;
            p.drone_character = 0.7;
            p.drone_chord = DroneChord::Add9;
            p.drone_octave = 3;
            p.drone_shimmer = 0.6;
            p.drone_tone = 0.7;
            p.drone_tremolo = 0.1;
            p.drone_tremolo_rate = 0.15;
            p.drone_chorus = 0.4;
            p.drone_sub = 0.1;
        }),
        ("Night wind", |p| {
            reset_drone(p);
            p.drone_timbre = DroneTimbre::Wind;
            p.drone_character = 0.35;
            p.drone_chord = DroneChord::Fifth;
            p.drone_octave = 3;
            p.drone_air = 0.3;
            p.drone_air_tone = 0.6;
            p.drone_tone = 0.6;
            p.drone_pan_drift = 0.6;
            p.drone_pan_rate = 0.02;
            p.drone_lfo_shape = LfoShape::Drift;
            p.drone_motion = 0.5;
            p.drone_motion_rate = 0.04;
            p.drone_sub = 0.0;
        }),
        ("Cello section", |p| {
            reset_drone(p);
            p.drone_timbre = DroneTimbre::Bowed;
            p.drone_character = 0.5;
            p.drone_chord = DroneChord::Open;
            p.drone_octave = 2;
            p.drone_unison = 2;
            p.drone_detune = 5.0;
            p.drone_tone = 0.55;
            p.drone_chorus = 0.35;
            p.drone_reverb = 0.7;
            p.drone_sub = 0.25;
            p.drone_pitch_drift = 6.0;
        }),
        ("FM shimmer pad", |p| {
            reset_drone(p);
            p.drone_timbre = DroneTimbre::FmBell;
            p.drone_character = 0.45;
            p.drone_chord = DroneChord::Maj7;
            p.drone_octave = 3;
            p.drone_detune = 6.0;
            p.drone_shimmer = 0.25;
            p.drone_chorus = 0.4;
            p.drone_tone = 0.6;
        }),
        ("Supersaw sunrise", |p| {
            reset_drone(p);
            p.drone_timbre = DroneTimbre::Supersaw;
            p.drone_unison = 7;
            p.drone_detune = 10.0;
            p.drone_chord = DroneChord::Sus2;
            p.drone_tone = 0.3;
            p.drone_motion = 0.6;
            p.drone_motion_rate = 0.02;
            p.drone_sync_swell = 0.9;
            p.drone_drive = 0.2;
        }),
        ("String ensemble", |p| {
            reset_drone(p);
            p.drone_timbre = DroneTimbre::Strings;
            p.drone_unison = 3;
            p.drone_detune = 6.0;
            p.drone_chord = DroneChord::ScaleTriad;
            p.drone_voicing = DroneVoicing::Open;
            p.drone_tone = 0.5;
            p.drone_chorus = 0.5;
        }),
        ("Drifting progression", |p| {
            reset_drone(p);
            p.drone_chord = DroneChord::ScaleTriad;
            p.drone_voicing = DroneVoicing::Open;
            p.drone_progression = DroneProgression::Dreamy;
            p.drone_change = DroneChange::EveryCycle;
            p.drone_glide = 6.0;
            p.drone_tone = 0.45;
        }),
        ("Dark dub", |p| {
            reset_drone(p);
            p.drone_chord = DroneChord::Root;
            p.drone_octave = 1;
            p.drone_tone = 0.18;
            p.drone_resonance = 0.55;
            p.drone_drive = 0.5;
            p.drone_sub = 0.7;
            p.drone_duck = 0.6;
            p.drone_lfo_shape = LfoShape::Steps;
            p.drone_motion = 0.6;
            p.drone_motion_rate = 0.25;
        }),
        ("Aurora shimmer", |p| {
            reset_drone(p);
            p.drone_timbre = DroneTimbre::Glass;
            p.drone_character = 0.55;
            p.drone_chord = DroneChord::Maj7;
            p.drone_voicing = DroneVoicing::Open;
            p.drone_octave = 3;
            p.drone_unison = 2;
            p.drone_detune = 7.0;
            p.drone_shimmer = 0.85;
            p.drone_air = 0.18;
            p.drone_air_tone = 0.85;
            p.drone_tone = 0.6;
            p.drone_lfo_shape = LfoShape::Drift;
            p.drone_motion = 0.55;
            p.drone_motion_rate = 0.03;
            p.drone_pan_drift = 0.5;
            p.drone_pan_rate = 0.02;
            p.drone_chorus = 0.6;
            p.drone_sync_swell = 0.85;
            p.drone_sub = 0.15;
            p.drone_reverb = 0.9;
        }),
        ("Deep space", |p| {
            reset_drone(p);
            p.drone_timbre = DroneTimbre::Pure;
            p.drone_chord = DroneChord::Stack;
            p.drone_voicing = DroneVoicing::Wide;
            p.drone_octave = 1;
            p.drone_unison = 2;
            p.drone_detune = 5.0;
            p.drone_tone = 0.42;
            p.drone_sub = 0.45;
            p.drone_shimmer = 0.25;
            p.drone_air = 0.2;
            p.drone_air_tone = 0.15;
            p.drone_pitch_drift = 12.0;
            p.drone_lfo_shape = LfoShape::Drift;
            p.drone_motion = 0.7;
            p.drone_motion_rate = 0.015;
            p.drone_pan_drift = 0.7;
            p.drone_pan_rate = 0.012;
            p.drone_chorus = 0.45;
            p.drone_reverb = 1.0;
            p.drone_fade = 10.0;
        }),
        ("Singing bowls", |p| {
            reset_drone(p);
            p.drone_timbre = DroneTimbre::Pure;
            p.drone_chord = DroneChord::Open;
            p.drone_octave = 3;
            p.drone_unison = 2;
            p.drone_detune = 3.5; // two bowls a hair apart: a slow, living beat
            p.drone_tone = 0.6;
            p.drone_shimmer = 0.55;
            p.drone_tremolo = 0.12;
            p.drone_tremolo_rate = 0.35;
            p.drone_motion = 0.15;
            p.drone_sub = 0.12;
            p.drone_chorus = 0.2;
            p.drone_reverb = 0.85;
            p.drone_sync_swell = 0.4;
        }),
        ("Sunken cathedral", |p| {
            reset_drone(p);
            p.drone_timbre = DroneTimbre::Organ;
            p.drone_character = 0.6;
            p.drone_chord = DroneChord::ScaleTriad;
            p.drone_voicing = DroneVoicing::Open;
            p.drone_octave = 2;
            p.drone_progression = DroneProgression::Pedal;
            p.drone_change = DroneChange::EveryCycle;
            p.drone_glide = 9.0;
            p.drone_tone = 0.42;
            p.drone_sub = 0.25;
            p.drone_shimmer = 0.2;
            p.drone_air = 0.08;
            p.drone_air_tone = 0.3;
            p.drone_chorus = 0.35;
            p.drone_motion = 0.25;
            p.drone_motion_rate = 0.02;
            p.drone_reverb = 1.0;
            p.drone_fade = 9.0;
        }),
        ("Ocean breath", |p| {
            reset_drone(p);
            p.drone_timbre = DroneTimbre::Wind;
            p.drone_character = 0.25;
            p.drone_chord = DroneChord::Fifth;
            p.drone_octave = 2;
            p.drone_tone = 0.5;
            p.drone_air = 0.75;
            p.drone_air_tone = 0.4;
            p.drone_lfo_shape = LfoShape::Sine; // one wave about every twelve seconds
            p.drone_motion = 0.9;
            p.drone_motion_rate = 0.085;
            p.drone_tremolo = 0.5;
            p.drone_tremolo_rate = 0.085;
            p.drone_pan_drift = 0.6;
            p.drone_pan_rate = 0.03;
            p.drone_sub = 0.1;
            p.drone_reverb = 0.8;
        }),
        ("Granular cloud (your sample)", |p| {
            reset_drone(p);
            p.drone_timbre = DroneTimbre::Sample;
            p.drone_sample_mode = SampleDroneMode::Granular;
            p.drone_grain_size = 350.0;
            p.drone_grain_density = 20.0;
            p.drone_grain_spray = 0.3;
            p.drone_grain_reverse = 0.3;
            p.drone_grain_jitter = 8.0;
            p.drone_tone = 0.7;
            p.drone_sub = 0.0;
            p.drone_reverb = 0.8;
        }),
        ("Frozen loop (your sample)", |p| {
            reset_drone(p);
            p.drone_timbre = DroneTimbre::Sample;
            p.drone_sample_mode = SampleDroneMode::Loop;
            p.drone_loop_start = 0.2;
            p.drone_loop_length = 0.1;
            p.drone_loop_xfade = 0.5;
            p.drone_tone = 0.75;
            p.drone_sub = 0.0;
        }),
    ]
}
