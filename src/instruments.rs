//! Built-in synthesized instruments ("recipes") and the polyphonic voice that plays them
//! (or a user-loaded sample).

use crate::dsp::*;
use crate::params::{InstrumentKind, SampleEdit, SampleFilter};
use crate::sample::SampleData;
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Partial {
    pub ratio: f32,
    pub amp: f32,
    /// Extra exponential decay of this partial (T60 in seconds; 0 = none).
    pub t60: f32,
}

const fn p(ratio: f32, amp: f32, t60: f32) -> Partial {
    Partial { ratio, amp, t60 }
}

#[derive(Clone, Copy)]
pub struct Fm {
    pub ratio: f32,
    pub index: f32,
    pub index_t60: f32,
    pub amp: f32,
}

#[derive(Clone, Copy)]
pub enum Body {
    None,
    /// Karplus-Strong string: brightness 0..1, T60 seconds.
    String { brightness: f32, t60: f32 },
    /// Detuned band-limited saws.
    SuperSaw { voices: usize, cents: f32 },
    /// Band-limited pulse.
    Pulse { width: f32 },
    Sample,
}

/// How a modal (resonator-bank) instrument is set vibrating.
#[derive(Clone, Copy)]
pub enum Exciter {
    /// A single strike. Hardness 0 = soft felt mallet, 1 = steel.
    Mallet { hardness: f32 },
    /// A bouncing object: strikes whose spacing shrinks by `ratio` and loudness by `damp`.
    Bounce { first_ms: f32, ratio: f32, damp: f32, hardness: f32 },
    /// Several strikes at random times (wind chimes, ice cubes).
    Cluster { strikes: u8, spread_ms: f32, hardness: f32 },
    /// Continuous noise drive (blowing, bowing, rubbing). `tone` = drive brightness, `hiss` = audible air.
    Breath { tone: f32, hiss: f32 },
}

#[derive(Clone, Copy)]
pub struct Modal {
    /// Resonant modes (frequency ratio, level, T60 seconds at middle C).
    pub modes: &'static [Partial],
    pub exciter: Exciter,
}

pub struct Recipe {
    pub modal: Option<Modal>,
    pub partials: &'static [Partial],
    pub fm: Option<Fm>,
    pub body: Body,
    /// Noise click at the onset (amount).
    pub click: f32,
    /// Pitch starts this many semitones high and settles.
    pub pitch_drop: f32,
    pub tremolo: (f32, f32),
    pub vibrato: (f32, f32),
    /// Resonant low-pass: (cutoff as multiple of note freq, envelope amount in octaves).
    pub filter: Option<(f32, f32)>,
    /// Default envelope: attack, decay, sustain, release, note length.
    pub env: [f32; 5],
    pub gain: f32,
}

const NOFX: (f32, f32) = (0.0, 0.0);


#[allow(clippy::too_many_arguments)]
const fn modal_recipe(
    modes: &'static [Partial],
    exciter: Exciter,
    env: [f32; 5],
    gain: f32,
    click: f32,
    pitch_drop: f32,
    vibrato: (f32, f32),
    tremolo: (f32, f32),
) -> Recipe {
    Recipe {
        modal: Some(Modal { modes, exciter }),
        partials: &[],
        fm: None,
        body: Body::None,
        click,
        pitch_drop,
        tremolo,
        vibrato,
        filter: None,
        env,
        gain,
    }
}

const fn struck(modes: &'static [Partial], hardness: f32, env: [f32; 5], gain: f32, click: f32) -> Recipe {
    modal_recipe(modes, Exciter::Mallet { hardness }, env, gain, click, 0.0, NOFX, NOFX)
}

const fn blown(modes: &'static [Partial], tone: f32, hiss: f32, env: [f32; 5], gain: f32, vibrato: (f32, f32)) -> Recipe {
    modal_recipe(modes, Exciter::Breath { tone, hiss }, env, gain, 0.0, 0.0, vibrato, NOFX)
}

// ----- mode tables (ratio, level, T60 seconds) -----
const BAR: &[Partial] = &[p(1.0, 1.0, 3.0), p(2.756, 0.38, 1.5), p(5.404, 0.2, 0.8), p(8.933, 0.08, 0.4)];
const TUBE_CHIME: &[Partial] = &[
    p(1.0, 1.0, 6.0),
    p(1.0028, 0.6, 6.0),
    p(2.756, 0.5, 3.5),
    p(2.762, 0.3, 3.5),
    p(5.404, 0.28, 2.0),
    p(8.933, 0.14, 1.2),
];
const TUBULAR: &[Partial] = &[
    p(1.0, 1.0, 7.0),
    p(2.0, 0.55, 6.0),
    p(2.99, 0.45, 5.0),
    p(3.98, 0.25, 4.0),
    p(5.3, 0.15, 3.0),
    p(6.6, 0.08, 2.0),
];
const CHURCH: &[Partial] = &[
    p(0.5, 0.55, 10.0),  // hum
    p(1.0, 1.0, 7.0),    // prime
    p(1.19, 0.6, 6.0),   // tierce (minor third — the "bell" sound)
    p(1.5, 0.4, 5.0),    // quint
    p(2.0, 0.5, 4.0),    // nominal
    p(2.51, 0.22, 3.0),
    p(3.0, 0.15, 2.5),
    p(4.06, 0.1, 2.0),
];
const GONG: &[Partial] = &[
    p(1.0, 1.0, 8.0),
    p(1.42, 0.8, 7.0),
    p(1.79, 0.7, 7.0),
    p(2.31, 0.6, 6.0),
    p(2.84, 0.5, 5.0),
    p(3.36, 0.42, 5.0),
    p(4.12, 0.35, 4.0),
    p(4.9, 0.3, 3.5),
    p(5.6, 0.25, 3.0),
    p(6.5, 0.2, 2.5),
    p(7.3, 0.15, 2.0),
    p(8.2, 0.12, 2.0),
];
const BONANG: &[Partial] = &[p(1.0, 1.0, 2.6), p(1.52, 0.25, 1.4), p(2.0, 0.42, 1.8), p(3.04, 0.15, 1.0), p(4.6, 0.06, 0.6)];
const CROTALE: &[Partial] = &[p(1.0, 1.0, 7.0), p(2.04, 0.5, 4.5), p(3.82, 0.3, 3.0), p(6.1, 0.15, 2.0), p(8.7, 0.06, 1.2)];
const COWBELL: &[Partial] = &[p(1.0, 1.0, 0.4), p(1.48, 0.85, 0.35), p(2.62, 0.3, 0.18), p(3.3, 0.15, 0.12)];
const TONGUE: &[Partial] = &[p(1.0, 1.0, 2.4), p(2.0, 0.32, 1.5), p(3.0, 0.12, 0.9), p(4.13, 0.05, 0.5)];
const GLASS: &[Partial] = &[p(1.0, 1.0, 1.4), p(2.32, 0.42, 0.8), p(4.25, 0.22, 0.45), p(6.63, 0.1, 0.25)];
const PIPE_CLOSED: &[Partial] = &[p(1.0, 1.0, 0.38), p(3.0, 0.32, 0.22), p(5.0, 0.14, 0.13), p(7.0, 0.06, 0.08)];
const PIPE_OPEN: &[Partial] = &[p(1.0, 1.0, 0.42), p(2.0, 0.4, 0.26), p(3.0, 0.2, 0.16), p(4.0, 0.1, 0.1)];
const BAMBOO: &[Partial] = &[p(1.0, 1.0, 0.38), p(2.53, 0.5, 0.2), p(4.62, 0.25, 0.12), p(7.1, 0.08, 0.06)];
const WOOD: &[Partial] = &[p(1.0, 1.0, 0.09), p(2.57, 0.42, 0.05), p(4.1, 0.2, 0.03)];
const SLIT: &[Partial] = &[p(1.0, 1.0, 0.6), p(1.98, 0.3, 0.35), p(3.1, 0.1, 0.2)];
const STEEL_PLATE: &[Partial] = &[
    p(1.0, 1.0, 1.8),
    p(1.59, 0.8, 1.6),
    p(2.14, 0.6, 1.3),
    p(2.65, 0.5, 1.1),
    p(3.16, 0.4, 0.9),
    p(3.65, 0.35, 0.8),
    p(4.15, 0.25, 0.6),
    p(5.2, 0.2, 0.45),
];
const GLASS_BOWL: &[Partial] = &[p(1.0, 1.0, 3.2), p(1.004, 0.5, 3.2), p(2.71, 0.5, 2.0), p(5.15, 0.25, 1.2), p(8.4, 0.1, 0.6)];
const TABLE: &[Partial] = &[p(1.0, 1.0, 0.14), p(1.7, 0.6, 0.1), p(2.9, 0.3, 0.07), p(4.4, 0.12, 0.05)];
const COIN: &[Partial] = &[p(1.0, 1.0, 0.9), p(2.3, 0.6, 0.7), p(3.9, 0.35, 0.45), p(5.7, 0.15, 0.3)];
const HELMHOLTZ: &[Partial] = &[p(1.0, 1.0, 0.32), p(2.42, 0.05, 0.08)];
const OCARINA: &[Partial] = &[p(1.0, 1.0, 0.45)];
const PANPIPE: &[Partial] = &[p(1.0, 1.0, 0.30), p(3.0, 0.1, 0.12), p(5.0, 0.04, 0.08)];
const AEOLIAN: &[Partial] = &[p(1.0, 1.0, 0.22), p(2.0, 0.6, 0.16), p(3.0, 0.45, 0.13), p(4.0, 0.3, 0.1), p(5.0, 0.2, 0.08)];
const WINEGLASS: &[Partial] = &[p(1.0, 1.0, 2.5), p(2.32, 0.12, 1.2)];
const BOWL_RUB: &[Partial] = &[p(1.0, 1.0, 6.0), p(1.0035, 0.8, 6.0), p(2.71, 0.25, 3.0)];
const SAW_BLADE: &[Partial] = &[p(1.0, 1.0, 2.0), p(2.01, 0.04, 1.0)];
const WATERPHONE: &[Partial] = &[p(1.0, 1.0, 2.5), p(1.62, 0.6, 2.0), p(2.71, 0.45, 1.6), p(3.93, 0.3, 1.2), p(5.4, 0.15, 0.9)];

// Two small cymbals on a cord, tuned a hair apart so they shimmer against each other.
const TINGSHA_MODES: &[Partial] = &[
    p(1.0, 1.0, 9.0),
    p(1.009, 0.5, 9.0),
    p(2.32, 0.36, 5.0),
    p(2.338, 0.2, 5.0),
    p(4.05, 0.16, 3.0),
    p(4.09, 0.12, 3.0),
    p(6.2, 0.07, 1.6),
];
static TINGSHA: Recipe = struck(TINGSHA_MODES, 0.97, [0.001, 14.0, 0.0, 5.0, 3.0], 0.2, 0.0);

/// An upright piano with the felt strip down: soft hammers, a little string stiffness,
/// and two strings a hair apart on the lowest partials so the note blooms.
static FELT_PIANO: Recipe = Recipe {
    modal: None,
    partials: &[
        p(1.0, 1.0, 0.0),
        p(1.0011, 0.55, 0.0),
        p(2.002, 0.42, 4.0),
        p(2.0055, 0.2, 4.0),
        p(3.005, 0.24, 2.8),
        p(4.011, 0.13, 2.0),
        p(5.02, 0.075, 1.5),
        p(6.035, 0.04, 1.1),
        p(7.055, 0.022, 0.8),
        p(8.08, 0.012, 0.6),
    ],
    fm: None,
    body: Body::None,
    click: 0.10,
    pitch_drop: 0.0,
    tremolo: NOFX,
    vibrato: NOFX,
    filter: None,
    env: [0.004, 5.5, 0.0, 1.8, 1.4],
    gain: 0.18,
};
/// Pairs of steel strings struck with light hammers: bright, with a slow shimmer between each pair.
static DULCIMER: Recipe = Recipe {
    modal: None,
    partials: &[
        p(1.0, 1.0, 0.0),
        p(1.003, 0.8, 0.0),
        p(2.0, 0.62, 3.2),
        p(2.007, 0.45, 3.2),
        p(3.0, 0.46, 2.4),
        p(3.011, 0.3, 2.4),
        p(4.0, 0.3, 1.8),
        p(5.0, 0.22, 1.4),
        p(6.0, 0.15, 1.1),
        p(7.0, 0.1, 0.8),
    ],
    fm: None,
    body: Body::None,
    click: 0.16,
    pitch_drop: 0.0,
    tremolo: NOFX,
    vibrato: NOFX,
    filter: None,
    env: [0.001, 4.5, 0.0, 2.0, 1.6],
    gain: 0.17,
};
/// A sung "ooh": harmonics shaped by vowel formants (see `extras`), with a slow breath in and a gentle vibrato.
static CHOIR: Recipe = Recipe {
    modal: None,
    partials: &[
        p(1.0, 1.0, 0.0),
        p(2.0, 0.5, 0.0),
        p(3.0, 0.33, 0.0),
        p(4.0, 0.25, 0.0),
        p(5.0, 0.2, 0.0),
        p(6.0, 0.16, 0.0),
        p(7.0, 0.14, 0.0),
        p(8.0, 0.12, 0.0),
        p(9.0, 0.11, 0.0),
        p(10.0, 0.1, 0.0),
    ],
    fm: None,
    body: Body::None,
    click: 0.0,
    pitch_drop: -0.25,
    tremolo: (4.3, 0.08),
    vibrato: (5.1, 13.0),
    filter: None,
    env: [0.22, 1.6, 0.8, 1.1, 1.3],
    gain: 0.16,
};
/// The classic synth pluck: two detuned saws through a resonant filter that snaps shut.
static ANALOG_PLUCK: Recipe = Recipe {
    modal: None,
    partials: &[],
    fm: None,
    body: Body::SuperSaw { voices: 3, cents: 9.0 },
    click: 0.0,
    pitch_drop: 0.0,
    tremolo: NOFX,
    vibrato: NOFX,
    filter: Some((1.1, 4.6)),
    env: [0.002, 1.1, 0.0, 0.7, 0.35],
    gain: 0.5,
};

/// Refinements only a few instruments need, kept out of the recipe table.
pub struct Extras {
    /// Vowel formants (centre Hz, bandwidth Hz, level) that shape the additive partials.
    pub formants: &'static [(f32, f32, f32)],
    /// Resonance of the recipe's low-pass filter.
    pub filter_q: f32,
}

pub fn extras(kind: InstrumentKind) -> Extras {
    match kind {
        InstrumentKind::Choir => Extras {
            formants: &[(420.0, 120.0, 1.0), (840.0, 140.0, 0.6), (2650.0, 240.0, 0.16)],
            filter_q: 0.9,
        },
        InstrumentKind::AnalogPluck => Extras { formants: &[], filter_q: 2.4 },
        _ => Extras { formants: &[], filter_q: 0.9 },
    }
}

static GLOCK: Recipe = struck(BAR, 0.92, [0.001, 8.0, 0.0, 1.5, 0.6], 0.3, 0.02);
static WIND_CHIMES: Recipe = modal_recipe(
    TUBE_CHIME,
    Exciter::Cluster { strikes: 4, spread_ms: 1400.0, hardness: 0.85 },
    [0.001, 12.0, 0.0, 4.0, 3.0],
    0.2,
    0.0,
    0.0,
    NOFX,
    NOFX,
);
static TUBULAR_BELL: Recipe = struck(TUBULAR, 0.75, [0.001, 14.0, 0.0, 5.0, 3.0], 0.26, 0.02);
static CHURCH_BELL: Recipe = struck(CHURCH, 0.8, [0.001, 16.0, 0.0, 6.0, 4.0], 0.2, 0.0);
static GONG_R: Recipe = modal_recipe(GONG, Exciter::Mallet { hardness: 0.3 }, [0.06, 16.0, 0.0, 6.0, 4.0], 0.2, 0.0, -0.15, NOFX, NOFX);
static GAMELAN: Recipe = modal_recipe(BONANG, Exciter::Mallet { hardness: 0.6 }, [0.001, 6.0, 0.0, 2.0, 1.5], 0.34, 0.02, 0.12, NOFX, NOFX);
static CROTALES: Recipe = struck(CROTALE, 0.95, [0.001, 12.0, 0.0, 4.0, 3.0], 0.24, 0.0);
static COWBELL_R: Recipe = struck(COWBELL, 0.9, [0.001, 1.5, 0.0, 0.3, 0.3], 0.26, 0.08);
static TONGUE_DRUM: Recipe = struck(TONGUE, 0.35, [0.001, 6.0, 0.0, 2.0, 1.2], 0.45, 0.0);
static TAPPED_BOTTLE: Recipe = struck(GLASS, 0.96, [0.001, 5.0, 0.0, 1.5, 1.0], 0.34, 0.05);
static ICE: Recipe = modal_recipe(
    GLASS,
    Exciter::Cluster { strikes: 5, spread_ms: 450.0, hardness: 0.98 },
    [0.001, 4.0, 0.0, 1.0, 1.0],
    0.3,
    0.04,
    0.0,
    NOFX,
    NOFX,
);
static PVC: Recipe = modal_recipe(PIPE_CLOSED, Exciter::Mallet { hardness: 0.22 }, [0.001, 2.0, 0.0, 0.3, 0.3], 0.5, 0.22, 0.35, NOFX, NOFX);
static BOOMWHACKER: Recipe = modal_recipe(PIPE_OPEN, Exciter::Mallet { hardness: 0.3 }, [0.001, 2.0, 0.0, 0.3, 0.3], 0.45, 0.12, 0.2, NOFX, NOFX);
static BAMBOO_CHIMES: Recipe = modal_recipe(
    BAMBOO,
    Exciter::Cluster { strikes: 5, spread_ms: 800.0, hardness: 0.7 },
    [0.001, 2.0, 0.0, 0.5, 1.0],
    0.42,
    0.06,
    0.0,
    NOFX,
    NOFX,
);
static WOODBLOCK: Recipe = struck(WOOD, 0.97, [0.001, 0.6, 0.0, 0.1, 0.1], 0.6, 0.2);
static SLIT_DRUM: Recipe = modal_recipe(SLIT, Exciter::Mallet { hardness: 0.4 }, [0.001, 2.5, 0.0, 0.5, 0.5], 0.45, 0.05, 0.1, NOFX, NOFX);
static BALL_BEARING: Recipe = modal_recipe(
    STEEL_PLATE,
    Exciter::Bounce { first_ms: 170.0, ratio: 0.8, damp: 0.8, hardness: 1.0 },
    [0.001, 8.0, 0.0, 1.5, 2.0],
    0.18,
    0.0,
    0.0,
    NOFX,
    NOFX,
);
static MARBLE: Recipe = modal_recipe(
    GLASS_BOWL,
    Exciter::Bounce { first_ms: 230.0, ratio: 0.78, damp: 0.76, hardness: 0.95 },
    [0.001, 8.0, 0.0, 2.0, 2.0],
    0.22,
    0.0,
    0.0,
    NOFX,
    NOFX,
);
static PING_PONG: Recipe = modal_recipe(
    TABLE,
    Exciter::Bounce { first_ms: 280.0, ratio: 0.84, damp: 0.8, hardness: 0.7 },
    [0.001, 3.0, 0.0, 0.5, 2.0],
    0.45,
    0.15,
    0.0,
    NOFX,
    NOFX,
);
static COIN_SPIN: Recipe = modal_recipe(
    COIN,
    Exciter::Bounce { first_ms: 75.0, ratio: 0.94, damp: 0.975, hardness: 1.0 },
    [0.001, 4.0, 0.0, 0.8, 2.0],
    0.26,
    0.0,
    0.0,
    NOFX,
    NOFX,
);
static BLOWN_BOTTLE: Recipe = blown(HELMHOLTZ, 0.55, 0.1, [0.12, 1.5, 0.8, 0.45, 0.9], 0.16, (4.5, 5.0));
static OCARINA_R: Recipe = blown(OCARINA, 0.4, 0.04, [0.05, 1.2, 0.8, 0.35, 0.8], 0.135, (5.0, 7.0));
static PAN_FLUTE: Recipe = blown(PANPIPE, 0.6, 0.15, [0.04, 1.2, 0.7, 0.4, 0.7], 0.2, (5.2, 6.0));
static AEOLIAN_PIPE: Recipe = blown(AEOLIAN, 0.7, 0.25, [0.6, 2.0, 0.8, 1.5, 1.5], 0.15, (0.4, 10.0));
static WINE_GLASS: Recipe = blown(WINEGLASS, 0.25, 0.015, [0.7, 2.5, 0.85, 1.6, 1.6], 0.075, (0.0, 0.0));
static BOWED_BOWL: Recipe = blown(BOWL_RUB, 0.2, 0.0, [1.4, 4.0, 0.85, 3.0, 2.5], 0.055, (0.0, 0.0));
static MUSICAL_SAW: Recipe = blown(SAW_BLADE, 0.3, 0.01, [0.35, 2.0, 0.85, 0.9, 1.4], 0.085, (5.5, 35.0));
static WATERPHONE_R: Recipe = blown(WATERPHONE, 0.35, 0.0, [0.5, 3.0, 0.8, 2.0, 1.8], 0.08, (0.45, 45.0));

static WATER_DROP: Recipe = Recipe {
    modal: None,
    partials: &[p(1.0, 1.0, 0.0), p(2.0, 0.05, 0.05)],
    fm: None,
    body: Body::None,
    click: 0.0,
    pitch_drop: -9.0,
    tremolo: NOFX,
    vibrato: NOFX,
    filter: None,
    env: [0.001, 0.28, 0.0, 0.08, 0.1],
    gain: 0.5,
};
static THEREMIN: Recipe = Recipe {
    modal: None,
    partials: &[p(1.0, 1.0, 0.0), p(2.0, 0.08, 0.0), p(3.0, 0.03, 0.0)],
    fm: None,
    body: Body::None,
    click: 0.0,
    pitch_drop: -2.0,
    tremolo: NOFX,
    vibrato: (6.0, 28.0),
    filter: None,
    env: [0.22, 1.5, 0.75, 0.9, 1.0],
    gain: 0.2,
};
static RULER: Recipe = Recipe {
    modal: None,
    partials: &[],
    fm: None,
    body: Body::Pulse { width: 0.42 },
    click: 0.25,
    pitch_drop: 5.0,
    tremolo: (22.0, 0.6),
    vibrato: NOFX,
    filter: Some((5.0, 2.5)),
    env: [0.001, 0.9, 0.0, 0.3, 0.3],
    gain: 0.4,
};
static RUBBER_BAND: Recipe = Recipe {
    modal: None,
    partials: &[],
    fm: None,
    body: Body::String { brightness: 0.35, t60: 0.9 },
    click: 0.0,
    pitch_drop: 1.5,
    tremolo: NOFX,
    vibrato: (7.0, 12.0),
    filter: None,
    env: [0.001, 1.5, 0.0, 0.4, 0.3],
    gain: 1.0,
};
static PIZZICATO: Recipe = Recipe {
    modal: None,
    partials: &[],
    fm: None,
    // a fingertip on a cello string: round, woody and short
    body: Body::String { brightness: 0.38, t60: 0.9 },
    click: 0.0,
    pitch_drop: 0.0,
    tremolo: NOFX,
    vibrato: NOFX,
    filter: None,
    env: [0.001, 1.2, 0.0, 0.4, 0.3],
    gain: 1.3,
};
static JAW_HARP: Recipe = Recipe {
    modal: None,
    partials: &[],
    fm: None,
    body: Body::Pulse { width: 0.12 },
    click: 0.05,
    pitch_drop: 0.0,
    tremolo: (5.0, 0.2),
    vibrato: (4.5, 4.0),
    filter: Some((10.0, 3.5)),
    env: [0.002, 1.2, 0.2, 0.4, 0.5],
    gain: 0.17,
};

fn recipe_extra(kind: InstrumentKind) -> Option<&'static Recipe> {
    use InstrumentKind::*;
    Some(match kind {
        Glockenspiel => &GLOCK,
        Tingsha => &TINGSHA,
        FeltPiano => &FELT_PIANO,
        Dulcimer => &DULCIMER,
        Choir => &CHOIR,
        AnalogPluck => &ANALOG_PLUCK,
        WindChimes => &WIND_CHIMES,
        TubularBell => &TUBULAR_BELL,
        ChurchBell => &CHURCH_BELL,
        Gong => &GONG_R,
        Gamelan => &GAMELAN,
        Crotales => &CROTALES,
        Cowbell => &COWBELL_R,
        TongueDrum => &TONGUE_DRUM,
        TappedBottle => &TAPPED_BOTTLE,
        IceInGlass => &ICE,
        PvcSlap => &PVC,
        Boomwhacker => &BOOMWHACKER,
        BambooChimes => &BAMBOO_CHIMES,
        Woodblock => &WOODBLOCK,
        SlitDrum => &SLIT_DRUM,
        BallBearing => &BALL_BEARING,
        MarbleBowl => &MARBLE,
        PingPong => &PING_PONG,
        SpinningCoin => &COIN_SPIN,
        BlownBottle => &BLOWN_BOTTLE,
        Ocarina => &OCARINA_R,
        PanFlute => &PAN_FLUTE,
        AeolianPipe => &AEOLIAN_PIPE,
        WineGlass => &WINE_GLASS,
        BowedBowl => &BOWED_BOWL,
        MusicalSaw => &MUSICAL_SAW,
        Waterphone => &WATERPHONE_R,
        WaterDrop => &WATER_DROP,
        Theremin => &THEREMIN,
        RulerTwang => &RULER,
        RubberBand => &RUBBER_BAND,
        Pizzicato => &PIZZICATO,
        JawHarp => &JAW_HARP,
        _ => return None,
    })
}

pub fn recipe(kind: InstrumentKind) -> &'static Recipe {
    if let Some(r) = recipe_extra(kind) {
        return r;
    }
    recipe_base(kind)
}

fn recipe_base(kind: InstrumentKind) -> &'static Recipe {
    use InstrumentKind::*;
    static SINE_BELL: Recipe = Recipe {
        modal: None,
        partials: &[
            p(1.0, 1.0, 0.0),
            p(2.76, 0.42, 2.5),
            p(5.40, 0.22, 1.4),
            p(8.93, 0.12, 0.8),
            p(13.34, 0.05, 0.5),
        ],
        fm: None,
        body: Body::None,
        click: 0.0,
        pitch_drop: 0.0,
        tremolo: NOFX,
        vibrato: NOFX,
        filter: None,
        env: [0.002, 4.0, 0.0, 2.0, 0.5],
        gain: 0.32,
    };
    static CRYSTAL: Recipe = Recipe {
        modal: None,
        partials: &[
            p(1.0, 1.0, 0.0),
            p(2.0, 0.32, 5.0),
            p(3.0, 0.16, 3.0),
            p(4.17, 0.07, 1.8),
        ],
        fm: None,
        body: Body::None,
        click: 0.0,
        pitch_drop: 0.0,
        tremolo: (4.6, 0.18),
        vibrato: NOFX,
        filter: None,
        env: [0.06, 6.0, 0.0, 3.0, 0.8],
        gain: 0.26,
    };
    static KALIMBA: Recipe = Recipe {
        modal: None,
        // a clamped tine: warm fundamental, a touch of box resonance, and the bright overtone that gives the "plink"
        partials: &[p(1.0, 1.0, 0.0), p(2.0, 0.07, 1.4), p(5.93, 0.4, 0.6), p(11.7, 0.12, 0.2)],
        fm: None,
        body: Body::None,
        click: 0.25,
        pitch_drop: 0.0,
        tremolo: NOFX,
        vibrato: NOFX,
        filter: None,
        env: [0.001, 3.0, 0.0, 0.9, 0.4],
        gain: 0.4,
    };
    static MARIMBA: Recipe = Recipe {
        modal: None,
        // tuned bars: the second mode sits two octaves up, the third a major third above three octaves
        partials: &[p(1.0, 1.0, 0.0), p(4.0, 0.42, 0.6), p(10.0, 0.12, 0.2)],
        fm: None,
        body: Body::None,
        click: 0.18,
        pitch_drop: 0.0,
        tremolo: NOFX,
        vibrato: NOFX,
        filter: None,
        env: [0.001, 1.6, 0.0, 0.45, 0.3],
        gain: 0.46,
    };
    static VIBES: Recipe = Recipe {
        modal: None,
        partials: &[p(1.0, 1.0, 0.0), p(4.0, 0.24, 1.6), p(10.0, 0.06, 0.6)],
        fm: None,
        body: Body::None,
        click: 0.05,
        pitch_drop: 0.0,
        tremolo: (5.5, 0.35),
        vibrato: NOFX,
        filter: None,
        env: [0.002, 5.0, 0.0, 1.5, 0.5],
        gain: 0.34,
    };
    static EPIANO: Recipe = Recipe {
        modal: None,
        partials: &[p(14.0, 0.07, 0.3)],
        fm: Some(Fm {
            ratio: 1.0,
            index: 2.2,
            index_t60: 2.5,
            amp: 1.0,
        }),
        body: Body::None,
        click: 0.0,
        pitch_drop: 0.0,
        tremolo: (4.0, 0.08),
        vibrato: NOFX,
        filter: None,
        env: [0.002, 3.5, 0.0, 0.8, 0.5],
        gain: 0.32,
    };
    static CELESTA: Recipe = Recipe {
        modal: None,
        // felt hammers on steel plates over wooden resonators: bell-like and soft, never harsh
        partials: &[p(1.0, 1.0, 0.0), p(2.0, 0.14, 1.4), p(4.0, 0.36, 1.0), p(9.2, 0.12, 0.4)],
        fm: None,
        body: Body::None,
        click: 0.05,
        pitch_drop: 0.0,
        tremolo: NOFX,
        vibrato: NOFX,
        filter: None,
        env: [0.001, 2.6, 0.0, 1.0, 0.4],
        gain: 0.4,
    };
    static STEELPAN: Recipe = Recipe {
        modal: None,
        partials: &[p(1.0, 0.8, 0.0), p(2.0, 0.35, 1.2), p(3.01, 0.1, 0.6)],
        fm: Some(Fm {
            ratio: 2.0,
            index: 1.3,
            index_t60: 0.4,
            amp: 0.45,
        }),
        body: Body::None,
        click: 0.08,
        pitch_drop: 0.0,
        tremolo: NOFX,
        vibrato: NOFX,
        filter: None,
        env: [0.002, 2.6, 0.0, 0.8, 0.4],
        gain: 0.3,
    };
    static MUSICBOX: Recipe = Recipe {
        modal: None,
        // a steel comb: each tooth rings with the high, glassy overtones of a clamped bar
        partials: &[p(1.0, 1.0, 0.0), p(2.0, 0.08, 1.6), p(6.27, 0.3, 0.9), p(17.55, 0.1, 0.3)],
        fm: None,
        body: Body::None,
        click: 0.12,
        pitch_drop: 0.0,
        tremolo: NOFX,
        vibrato: NOFX,
        filter: None,
        env: [0.001, 3.0, 0.0, 1.0, 0.4],
        gain: 0.36,
    };
    static HANDPAN: Recipe = Recipe {
        modal: None,
        partials: &[
            p(1.0, 1.0, 0.0),
            p(2.0, 0.5, 2.6),
            p(3.0, 0.24, 1.4),
            p(4.02, 0.08, 0.7),
        ],
        fm: None,
        body: Body::None,
        click: 0.1,
        pitch_drop: 0.25,
        tremolo: NOFX,
        vibrato: NOFX,
        filter: None,
        env: [0.003, 3.6, 0.0, 1.2, 0.5],
        gain: 0.34,
    };
    static BOWL: Recipe = Recipe {
        modal: None,
        partials: &[
            p(1.0, 1.0, 0.0),
            p(1.0035, 0.75, 0.0),
            p(2.71, 0.38, 6.0),
            p(2.716, 0.3, 6.0),
            p(5.15, 0.14, 2.5),
        ],
        fm: None,
        body: Body::None,
        click: 0.0,
        pitch_drop: 0.0,
        tremolo: NOFX,
        vibrato: NOFX,
        filter: None,
        env: [0.03, 9.0, 0.0, 4.0, 1.0],
        gain: 0.16,
    };
    static HARP: Recipe = Recipe {
        modal: None,
        partials: &[],
        fm: None,
        body: Body::String {
            brightness: 0.62,
            t60: 5.0,
        },
        click: 0.0,
        pitch_drop: 0.0,
        tremolo: NOFX,
        vibrato: NOFX,
        filter: None,
        // harp strings are left to ring
        env: [0.001, 7.0, 0.0, 2.6, 2.2],
        gain: 0.95,
    };
    static KOTO: Recipe = Recipe {
        modal: None,
        partials: &[],
        fm: None,
        // plucked hard near the bridge with a pick: bright and nasal, with the bend pressed in behind the bridge
        body: Body::String {
            brightness: 0.92,
            t60: 2.4,
        },
        click: 0.08,
        pitch_drop: 0.3,
        tremolo: NOFX,
        vibrato: (5.2, 11.0),
        filter: None,
        env: [0.001, 3.5, 0.0, 1.1, 0.9],
        gain: 0.85,
    };
    static PAD: Recipe = Recipe {
        modal: None,
        partials: &[],
        fm: None,
        body: Body::SuperSaw {
            voices: 5,
            cents: 14.0,
        },
        click: 0.0,
        pitch_drop: 0.0,
        tremolo: NOFX,
        vibrato: (0.3, 4.0),
        filter: Some((2.5, 1.5)),
        env: [0.9, 2.5, 0.6, 3.0, 1.2],
        gain: 0.22,
    };
    static CHIP: Recipe = Recipe {
        modal: None,
        partials: &[],
        fm: None,
        body: Body::Pulse { width: 0.32 },
        click: 0.0,
        pitch_drop: 0.0,
        tremolo: NOFX,
        vibrato: (5.5, 8.0),
        filter: Some((6.0, 2.5)),
        env: [0.004, 0.9, 0.25, 0.5, 0.25],
        gain: 0.22,
    };
    static FLUTE: Recipe = Recipe {
        modal: None,
        partials: &[p(1.0, 1.0, 0.0), p(2.0, 0.14, 0.0), p(3.0, 0.05, 0.0)],
        fm: None,
        body: Body::None,
        click: 0.04,
        pitch_drop: 0.0,
        tremolo: NOFX,
        vibrato: (4.8, 9.0),
        filter: None,
        env: [0.14, 1.2, 0.6, 1.2, 0.7],
        gain: 0.24,
    };
    static SAMPLE: Recipe = Recipe {
        modal: None,
        partials: &[],
        fm: None,
        body: Body::Sample,
        click: 0.0,
        pitch_drop: 0.0,
        tremolo: NOFX,
        vibrato: NOFX,
        filter: None,
        env: [0.002, 8.0, 1.0, 1.0, 4.0],
        gain: 0.8,
    };
    match kind {
        SineBell => &SINE_BELL,
        Crystal => &CRYSTAL,
        Kalimba => &KALIMBA,
        Marimba => &MARIMBA,
        Vibraphone => &VIBES,
        ElectricPiano => &EPIANO,
        Celesta => &CELESTA,
        SteelPan => &STEELPAN,
        MusicBox => &MUSICBOX,
        Handpan => &HANDPAN,
        SingingBowl => &BOWL,
        Harp => &HARP,
        Koto => &KOTO,
        SoftPad => &PAD,
        ChipPulse => &CHIP,
        SoftFlute => &FLUTE,
        Sample => &SAMPLE,
        _ => &SINE_BELL,
    }
}

// ---------------------------------------------------------------- voice

const MAX_PARTIALS: usize = 10;
const MAX_MODES: usize = 12;
const MAX_EVENTS: usize = 48;
const MAX_SAWS: usize = 7;

pub struct NoteOn {
    pub freq: f32,
    pub velocity: f32,
    pub pan: f32,
    pub pendulum: usize,
    pub delay: usize,
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub length: f32,
    pub brightness: f32,
    pub sample_root_freq: f32,
    pub sample_edit: SampleEdit,
}

pub struct Voice {
    pub env: Adsr,
    pub pendulum: usize,
    pub age: u64,
    recipe: &'static Recipe,
    delay: usize,
    gate: u64,
    freq: f32,
    gl: f32,
    gr: f32,
    vel: f32,
    // additive
    n_part: usize,
    ph: [f32; MAX_PARTIALS],
    inc: [f32; MAX_PARTIALS],
    amp: [f32; MAX_PARTIALS],
    coef: [f32; MAX_PARTIALS],
    // fm
    fm_car: f32,
    fm_mod: f32,
    fm_index: f32,
    fm_coef: f32,
    // pitch / modulation
    pitch_mul: f32,
    pitch_coef: f32,
    lfo: f32,
    // body
    ks: Vec<f32>,
    ks_w: usize,
    ks_delay: f32,
    ks_fb: f32,
    ks_s: f32,
    ks_prev: f32,
    saw_ph: [f32; MAX_SAWS],
    saw_ratio: [f32; MAX_SAWS],
    n_saw: usize,
    pulse_ph: f32,
    sample: Option<Arc<SampleData>>,
    s_pos: f64,
    s_step: f64,
    s_edit: SampleEdit,
    s_off: f64,
    s_len: f64,
    s_fin: f64,
    s_fout: f64,
    s_gain: f32,
    s_wrapped: bool,
    svf_r: Svf,
    // filters
    svf: Svf,
    svf_base: f32,
    svf_env: f32,
    svf_q: f32,
    tone: OnePole,
    click: f32,
    click_env: f32,
    rng: Rng,
    // modal resonator bank
    m_n: usize,
    m_y1: [f32; MAX_MODES],
    m_y2: [f32; MAX_MODES],
    m_a1: [f32; MAX_MODES],
    m_a2: [f32; MAX_MODES],
    m_g: [f32; MAX_MODES],
    m_amp: [f32; MAX_MODES],
    m_w: [f32; MAX_MODES],
    m_r: [f32; MAX_MODES],
    ev_t: [u32; MAX_EVENTS],
    ev_a: [f32; MAX_EVENTS],
    ev_n: usize,
    ev_i: usize,
    pulse_w: u32,
    pulse_pos: u32,
    pulse_amp: f32,
    breath: bool,
    breath_lp: OnePole,
    breath_norm: f32,
    hiss: f32,
    hiss_lp: f32,
}

impl Voice {
    pub fn new(sr: f32, seed: u32) -> Self {
        Voice {
            env: Adsr::new(),
            pendulum: 0,
            age: 0,
            recipe: recipe(InstrumentKind::SineBell),
            delay: 0,
            gate: 0,
            freq: 440.0,
            gl: 0.7,
            gr: 0.7,
            vel: 1.0,
            n_part: 0,
            ph: [0.0; MAX_PARTIALS],
            inc: [0.0; MAX_PARTIALS],
            amp: [0.0; MAX_PARTIALS],
            coef: [1.0; MAX_PARTIALS],
            fm_car: 0.0,
            fm_mod: 0.0,
            fm_index: 0.0,
            fm_coef: 1.0,
            pitch_mul: 1.0,
            pitch_coef: 0.0,
            lfo: 0.0,
            ks: vec![0.0; (sr / 18.0) as usize + 4],
            ks_w: 0,
            ks_delay: 100.0,
            ks_fb: 0.99,
            ks_s: 0.5,
            ks_prev: 0.0,
            saw_ph: [0.0; MAX_SAWS],
            saw_ratio: [1.0; MAX_SAWS],
            n_saw: 0,
            pulse_ph: 0.0,
            sample: None,
            s_pos: 0.0,
            s_step: 1.0,
            svf: Svf::default(),
            svf_r: Svf::default(),
            s_edit: SampleEdit::default(),
            s_off: 0.0,
            s_len: 0.0,
            s_fin: 1.0,
            s_fout: 1.0,
            s_gain: 1.0,
            s_wrapped: false,
            svf_base: 1000.0,
            svf_env: 0.0,
            svf_q: 0.9,
            tone: OnePole::default(),
            click: 0.0,
            click_env: 0.0,
            rng: Rng::new(seed),
            m_n: 0,
            m_y1: [0.0; MAX_MODES],
            m_y2: [0.0; MAX_MODES],
            m_a1: [0.0; MAX_MODES],
            m_a2: [0.0; MAX_MODES],
            m_g: [0.0; MAX_MODES],
            m_amp: [0.0; MAX_MODES],
            m_w: [0.0; MAX_MODES],
            m_r: [0.0; MAX_MODES],
            ev_t: [0; MAX_EVENTS],
            ev_a: [0.0; MAX_EVENTS],
            ev_n: 0,
            ev_i: 0,
            pulse_w: 1,
            pulse_pos: u32::MAX,
            pulse_amp: 0.0,
            breath: false,
            breath_lp: OnePole::default(),
            breath_norm: 1.0,
            hiss: 0.0,
            hiss_lp: 0.0,
        }
    }

    pub fn active(&self) -> bool {
        self.env.active()
    }

    /// Loudness estimate used for voice stealing.
    pub fn loudness(&self) -> f32 {
        self.env.level * self.vel
    }

    pub fn start(
        &mut self,
        kind: InstrumentKind,
        n: &NoteOn,
        sample: Option<&Arc<SampleData>>,
        sr: f32,
    ) {
        let r = recipe(kind);
        let extra = extras(kind);
        self.svf_q = extra.filter_q;
        self.recipe = r;
        self.pendulum = n.pendulum;
        self.age = 0;
        self.delay = n.delay;
        self.freq = n.freq;
        self.vel = n.velocity;
        let (gl, gr) = pan_gains(n.pan);
        self.gl = gl;
        self.gr = gr;
        self.gate = (n.length.max(0.01) * sr) as u64;
        self.env.trigger(n.attack, n.decay, n.sustain, n.release, sr);

        // additive partials (skip anything above Nyquist-ish)
        self.n_part = 0;
        for part in r.partials.iter() {
            let f = n.freq * part.ratio;
            if f > sr * 0.45 || self.n_part >= MAX_PARTIALS {
                continue;
            }
            let k = self.n_part;
            self.ph[k] = 0.0;
            self.inc[k] = f / sr;
            // brightness tames upper partials
            let tame = if part.ratio > 1.5 {
                (0.25 + 0.75 * n.brightness).powf(part.ratio.log2().max(0.0) * 0.6)
            } else {
                1.0
            };
            // a sung vowel: each harmonic is as loud as the mouth's resonances make it at that pitch
            let vowel = if extra.formants.is_empty() {
                1.0
            } else {
                0.05 + extra.formants.iter().map(|(fc, bw, g)| g / (1.0 + ((f - fc) / bw).powi(2))).sum::<f32>()
            };
            self.amp[k] = part.amp * tame * vowel;
            self.coef[k] = if part.t60 > 0.0 {
                t60_coef(part.t60, sr)
            } else {
                1.0
            };
            self.n_part += 1;
        }
        if !extra.formants.is_empty() && self.n_part > 0 {
            // keep a voice equally loud whichever harmonics its pitch happens to put under the formants
            let energy: f32 = self.amp[..self.n_part].iter().map(|a| a * a).sum();
            let k = 1.0 / energy.sqrt().max(1e-3);
            self.amp[..self.n_part].iter_mut().for_each(|a| *a *= k);
        }
        if let Some(fm) = r.fm {
            self.fm_car = 0.0;
            self.fm_mod = 0.0;
            self.fm_index = fm.index * (0.35 + 0.65 * n.brightness) * (0.6 + 0.4 * n.velocity);
            self.fm_coef = t60_coef(fm.index_t60, sr);
        }
        self.pitch_mul = 2f32.powf(r.pitch_drop / 12.0);
        self.pitch_coef = t60_coef(0.08, sr);
        self.lfo = self.rng.unit();

        match r.body {
            Body::String { brightness, t60 } => {
                let b = (brightness * (0.5 + 0.5 * n.brightness)).clamp(0.0, 1.0);
                self.ks_s = 0.5 + 0.5 * b;
                let period = sr / n.freq.max(20.0);
                self.ks_delay = (period - (1.0 - self.ks_s)).clamp(2.0, self.ks.len() as f32 - 3.0);
                self.ks_fb = 0.001f32.powf(1.0 / (n.freq * t60.max(0.1)));
                self.ks_prev = 0.0;
                self.ks.iter_mut().for_each(|x| *x = 0.0);
                // excitation: filtered noise burst, one period long
                let len = (period as usize).min(self.ks.len() - 1);
                let mut lp = 0.0;
                let a = 0.2 + 0.8 * b;
                for i in 0..len {
                    lp += a * (self.rng.bipolar() - lp);
                    self.ks[i] = lp;
                }
                self.ks_w = len;
            }
            Body::SuperSaw { voices, cents } => {
                self.n_saw = voices.min(MAX_SAWS);
                for k in 0..self.n_saw {
                    let spread = if self.n_saw > 1 {
                        k as f32 / (self.n_saw - 1) as f32 * 2.0 - 1.0
                    } else {
                        0.0
                    };
                    self.saw_ratio[k] = 2f32.powf(spread * cents / 1200.0);
                    self.saw_ph[k] = self.rng.unit();
                }
            }
            Body::Pulse { .. } => {
                self.pulse_ph = 0.0;
            }
            Body::Sample => {
                self.sample = sample.cloned();
                if let Some(s) = sample {
                    let se = n.sample_edit;
                    let total = s.frames() as f64;
                    let a = (se.start as f64 * total).floor().clamp(0.0, (total - 3.0).max(0.0));
                    let b = (se.end as f64 * total).floor().clamp(a + 2.0, (total - 1.0).max(a + 2.0));
                    self.s_edit = se;
                    self.s_off = a;
                    self.s_len = b - a;
                    self.s_pos = 0.0;
                    self.s_wrapped = false;
                    let pitch = if se.keytrack { (n.freq / n.sample_root_freq.max(1.0)) as f64 } else { 1.0 };
                    self.s_step = pitch * 2f64.powf(se.fine as f64 / 1200.0) * (s.sample_rate as f64 / sr as f64);
                    let ms = s.sample_rate as f64 / 1000.0;
                    self.s_fin = (se.fade_in as f64 * ms).max(1.0).min(self.s_len * 0.5);
                    self.s_fout = (se.fade_out as f64 * ms).max(1.0).min(self.s_len * 0.45);
                    self.s_gain = 10f32.powf(se.gain_db / 20.0);
                    self.svf.reset();
                    self.svf_r.reset();
                }
            }
            Body::None => {}
        }

        self.m_n = 0;
        self.ev_n = 0;
        self.ev_i = 0;
        self.pulse_pos = u32::MAX;
        self.breath = false;
        self.hiss = 0.0;
        if let Some(m) = r.modal {
            // higher notes ring shorter, like real objects
            let size = (261.6 / n.freq.max(20.0)).powf(0.3).clamp(0.35, 2.5);
            let is_breath = matches!(m.exciter, Exciter::Breath { .. });
            for mode in m.modes.iter() {
                let f = n.freq * mode.ratio;
                if f > sr * 0.45 || f < 15.0 || self.m_n >= MAX_MODES {
                    continue;
                }
                let k = self.m_n;
                let w = std::f32::consts::TAU * f / sr;
                let rr = 0.001f32.powf(1.0 / (mode.t60 * size * sr).max(1.0));
                self.m_w[k] = w;
                self.m_r[k] = rr;
                self.m_a1[k] = 2.0 * rr * w.cos();
                self.m_a2[k] = rr * rr;
                // noise-driven resonators: normalise so steady-state level ≈ drive level at any pitch
                self.m_g[k] = if is_breath { (2.0 * (1.0 - rr)).sqrt() * w.sin() * std::f32::consts::SQRT_2 } else { w.sin() };
                let tame = if mode.ratio > 1.5 {
                    (0.25 + 0.75 * n.brightness).powf(mode.ratio.log2().max(0.0) * 0.6)
                } else {
                    1.0
                };
                self.m_amp[k] = mode.amp * tame;
                self.m_y1[k] = 0.0;
                self.m_y2[k] = 0.0;
                self.m_n += 1;
            }
            let hard = |h: f32| (h * (0.7 + 0.3 * n.velocity)).clamp(0.0, 1.0);
            let set_pulse = |v: &mut Voice, h: f32| {
                // a soft mallet stays in contact longer, but never longer than half a period
                let width_s = (0.0032 + (0.00006 - 0.0032) * hard(h)).min(0.5 / n.freq.max(20.0));
                v.pulse_w = ((width_s * sr) as u32).max(1);
            };
            match m.exciter {
                Exciter::Mallet { hardness } => {
                    set_pulse(self, hardness);
                    self.ev_t[0] = 0;
                    self.ev_a[0] = 1.0;
                    self.ev_n = 1;
                }
                Exciter::Bounce { first_ms, ratio, damp, hardness } => {
                    set_pulse(self, hardness);
                    let mut t = 0.0f32;
                    let mut gap = first_ms * (0.85 + 0.3 * self.rng.unit());
                    let mut a = 1.0f32;
                    while self.ev_n < MAX_EVENTS && a > 0.02 {
                        self.ev_t[self.ev_n] = (t / 1000.0 * sr) as u32;
                        self.ev_a[self.ev_n] = a * (0.9 + 0.2 * self.rng.unit());
                        self.ev_n += 1;
                        t += gap;
                        gap *= ratio;
                        a *= damp;
                        if gap < 1.5 {
                            break;
                        }
                    }
                }
                Exciter::Cluster { strikes, spread_ms, hardness } => {
                    set_pulse(self, hardness);
                    let k = (strikes as usize).clamp(1, MAX_EVENTS);
                    self.ev_t[0] = 0;
                    self.ev_a[0] = 1.0;
                    for j in 1..k {
                        self.ev_t[j] = (self.rng.unit() * spread_ms / 1000.0 * sr) as u32;
                        self.ev_a[j] = 0.2 + 0.55 * self.rng.unit();
                    }
                    self.ev_n = k;
                    // keep events in time order
                    let mut ev: Vec<(u32, f32)> = (0..k).map(|j| (self.ev_t[j], self.ev_a[j])).collect();
                    ev.sort_by_key(|e| e.0);
                    for (j, e) in ev.into_iter().enumerate() {
                        self.ev_t[j] = e.0;
                        self.ev_a[j] = e.1;
                    }
                }
                Exciter::Breath { tone, hiss } => {
                    self.breath = true;
                    self.breath_lp.z = 0.0;
                    self.breath_lp.set(250.0 * 2f32.powf(tone * 6.0), sr);
                    let a = self.breath_lp.a.max(1e-4);
                    self.breath_norm = (1.0 / (a / (2.0 - a))).sqrt().min(40.0) * 0.6;
                    self.hiss = hiss;
                    self.hiss_lp = 0.0;
                    self.ks_prev = 0.0;
                }
            }
        }

        if let Some((mult, env_oct)) = r.filter {
            self.svf.reset();
            self.svf_base = n.freq * mult * (0.4 + 1.6 * n.brightness);
            self.svf_env = env_oct;
            self.svf.set(self.svf_base * 2f32.powf(env_oct), self.svf_q, sr);
        }
        // overall tone (one-pole) from brightness
        self.tone.z = 0.0;
        self.tone
            .set(700.0 * 2f32.powf(n.brightness * 5.0), sr);
        self.click = r.click * n.velocity;
        self.click_env = 1.0;
    }

    pub fn steal(&mut self, sr: f32) {
        self.env.kill(sr);
    }

    /// Mixes this voice into `out_l`/`out_r`.
    pub fn render(&mut self, out_l: &mut [f32], out_r: &mut [f32], sr: f32, table: &[f32]) {
        let n = out_l.len();
        let start = self.delay.min(n);
        self.delay -= start;
        let r = self.recipe;
        let gain = r.gain * self.vel;
        let trem_inc = r.tremolo.0 / sr;
        let vib_inc = r.vibrato.0 / sr;
        let vib_depth = r.vibrato.1 / 1200.0 * std::f32::consts::LN_2; // approx exp
        let has_vib = r.vibrato.1 > 0.0;
        let has_trem = r.tremolo.1 > 0.0;
        let has_pitch = (self.pitch_mul - 1.0).abs() > 1e-5;
        let click_coef = 0.992f32;

        for i in start..n {
            if !self.env.active() {
                break;
            }
            if self.age == self.gate {
                self.env.release();
            }
            self.age += 1;
            let e = self.env.next();

            // pitch modifiers
            let mut pm = 1.0;
            if has_pitch {
                self.pitch_mul = 1.0 + (self.pitch_mul - 1.0) * self.pitch_coef;
                pm *= self.pitch_mul;
            }
            if has_vib || has_trem {
                self.lfo += vib_inc.max(trem_inc);
                if self.lfo > 1.0 {
                    self.lfo -= 1.0;
                }
            }
            if has_vib {
                pm *= 1.0 + vib_depth * sin_cyc(table, self.lfo);
            }

            let mut s = 0.0f32;
            for k in 0..self.n_part {
                s += self.amp[k] * sin_cyc(table, self.ph[k]);
                self.ph[k] += self.inc[k] * pm;
                if self.ph[k] >= 1.0 {
                    self.ph[k] -= 1.0;
                }
                self.amp[k] *= self.coef[k];
            }

            if let Some(fm) = r.fm {
                let m = sin_cyc(table, self.fm_mod) * self.fm_index;
                s += fm.amp * sin_cyc(table, self.fm_car + m);
                let inc = self.freq / sr * pm;
                self.fm_car += inc;
                self.fm_mod += inc * fm.ratio;
                if self.fm_car >= 1.0 {
                    self.fm_car -= 1.0;
                }
                if self.fm_mod >= 1.0 {
                    self.fm_mod -= 1.0;
                }
                self.fm_index *= self.fm_coef;
            }

            match r.body {
                Body::None => {}
                Body::String { .. } => {
                    let len = self.ks.len();
                    let d = self.ks_delay / pm;
                    let pos = self.ks_w as f32 + len as f32 - d;
                    let ip = pos as usize;
                    let f = pos - ip as f32;
                    let a = self.ks[ip % len];
                    let b = self.ks[(ip + 1) % len];
                    let x = a + (b - a) * f;
                    let y = (self.ks_s * x + (1.0 - self.ks_s) * self.ks_prev) * self.ks_fb;
                    self.ks_prev = x;
                    self.ks[self.ks_w] = y;
                    self.ks_w = (self.ks_w + 1) % len;
                    s += x;
                }
                Body::SuperSaw { .. } => {
                    let base = self.freq / sr * pm;
                    let mut acc = 0.0;
                    for k in 0..self.n_saw {
                        let dt = base * self.saw_ratio[k];
                        self.saw_ph[k] += dt;
                        if self.saw_ph[k] >= 1.0 {
                            self.saw_ph[k] -= 1.0;
                        }
                        acc += saw_blep(self.saw_ph[k], dt);
                    }
                    s += acc / (self.n_saw as f32).sqrt();
                }
                Body::Pulse { width } => {
                    let dt = self.freq / sr * pm;
                    self.pulse_ph += dt;
                    if self.pulse_ph >= 1.0 {
                        self.pulse_ph -= 1.0;
                    }
                    s += pulse_blep(self.pulse_ph, dt, width);
                }
                Body::Sample => {
                    if let Some(smp) = &self.sample {
                        let se = self.s_edit;
                        let (off, len) = (self.s_off, self.s_len);
                        let x = self.s_pos;
                        if !se.looped && x >= len - 1.0 {
                            self.env.stage = Stage::Idle;
                            break;
                        }
                        let last = smp.frames().saturating_sub(2);
                        let read = |x: f64| -> (f32, f32) {
                            let p = if se.reverse { off + len - 1.0 - x } else { off + x };
                            let p = p.max(0.0);
                            let idx = (p as usize).min(last);
                            let f = (p - idx as f64).clamp(0.0, 1.0) as f32;
                            let (l0, r0) = smp.frame(idx);
                            let (l1, r1) = smp.frame(idx + 1);
                            (l0 + (l1 - l0) * f, r0 + (r1 - r0) * f)
                        };
                        let (mut l, mut rr) = read(x);
                        let mut g = 1.0f32;
                        if !self.s_wrapped && x < self.s_fin {
                            g *= (x / self.s_fin) as f32;
                        }
                        let xf = self.s_fout;
                        if se.looped {
                            if x >= len - xf {
                                // equal-power crossfade from the region's end into its start
                                let t = ((x - (len - xf)) / xf).clamp(0.0, 1.0) as f32;
                                let (l2, r2) = read(x - (len - xf));
                                let (ga, gb) = ((1.0 - t).sqrt(), t.sqrt());
                                l = l * ga + l2 * gb;
                                rr = rr * ga + r2 * gb;
                            }
                        } else if x > len - xf {
                            g *= ((len - x) / xf).clamp(0.0, 1.0) as f32;
                        }
                        self.s_pos += self.s_step * pm as f64;
                        if se.looped && self.s_pos >= len {
                            self.s_pos -= len - xf;
                            self.s_wrapped = true;
                        }
                        if se.filter != SampleFilter::Off {
                            if self.age % 32 == 1 {
                                let cut = se.cutoff * 2f32.powf(se.filter_env * e);
                                let q = 0.6 + se.resonance * se.resonance * 11.0;
                                self.svf.set(cut, q, sr);
                                self.svf_r.set(cut, q, sr);
                            }
                            let (al, bl, hl) = self.svf.process3(l);
                            let (ar, br, hr) = self.svf_r.process3(rr);
                            (l, rr) = match se.filter {
                                SampleFilter::LowPass => (al, ar),
                                SampleFilter::HighPass => (hl, hr),
                                _ => (bl, br),
                            };
                        }
                        let k = e * gain * g * self.s_gain;
                        let tl = l * k;
                        let tr = rr * k;
                        // sample keeps its own stereo image, pan as balance
                        out_l[i] += tl * self.gl * std::f32::consts::SQRT_2;
                        out_r[i] += tr * self.gr * std::f32::consts::SQRT_2;
                        continue;
                    } else {
                        self.env.stage = Stage::Idle;
                        break;
                    }
                }
            }

            if self.m_n > 0 {
                let mut x = 0.0f32;
                if self.breath {
                    x = self.breath_lp.process(self.rng.bipolar()) * self.breath_norm;
                } else {
                    let now = (self.age - 1) as u32;
                    while self.ev_i < self.ev_n && self.ev_t[self.ev_i] <= now {
                        self.pulse_pos = 0;
                        self.pulse_amp = self.ev_a[self.ev_i];
                        self.ev_i += 1;
                    }
                    if self.pulse_pos < self.pulse_w {
                        let w = self.pulse_w as f32;
                        let ph = (self.pulse_pos as f32 + 0.5) / w;
                        x = self.pulse_amp * (1.0 - sin_cyc(table, ph + 0.25)) / w;
                        self.pulse_pos += 1;
                    }
                }
                if has_vib && self.age % 32 == 1 {
                    for k in 0..self.m_n {
                        self.m_a1[k] = 2.0 * self.m_r[k] * (self.m_w[k] * pm).cos();
                    }
                }
                let mut acc = 0.0f32;
                for k in 0..self.m_n {
                    let y = self.m_a1[k] * self.m_y1[k] - self.m_a2[k] * self.m_y2[k] + self.m_g[k] * x;
                    self.m_y2[k] = self.m_y1[k];
                    self.m_y1[k] = y;
                    acc += self.m_amp[k] * y;
                }
                s += acc;
                if self.hiss > 0.0 {
                    // airy band-limited noise (~0.7–5 kHz) rather than bright white hiss
                    let nz = self.rng.bipolar();
                    let hp = nz - self.hiss_lp;
                    self.hiss_lp += 0.09 * (nz - self.hiss_lp);
                    self.ks_prev += 0.45 * (hp - self.ks_prev);
                    s += self.ks_prev * self.hiss * 0.3;
                }
                // a struck object that has stopped ringing frees its voice early
                if !self.breath && self.ev_i >= self.ev_n && self.age % 256 == 0 {
                    // resonator energy invariant ≈ amplitude² · sin²(w)
                    let mut energy = 0.0;
                    for k in 0..self.m_n {
                        let (y1, y2) = (self.m_y1[k], self.m_y2[k]);
                        let e = y1 * y1 - self.m_a1[k] * y1 * y2 + self.m_a2[k] * y2 * y2;
                        let sw = self.m_w[k].sin().max(1e-3);
                        energy += e.max(0.0) / (sw * sw) * self.m_amp[k] * self.m_amp[k];
                    }
                    if energy < 1e-8 && self.pulse_pos >= self.pulse_w {
                        self.env.stage = Stage::Idle;
                    }
                }
            }

            if self.click > 0.0 {
                s += self.rng.bipolar() * self.click * self.click_env;
                self.click_env *= click_coef;
                if self.click_env < 1e-3 {
                    self.click = 0.0;
                }
            }

            if r.filter.is_some() {
                if self.age % 32 == 1 {
                    let env_oct = self.svf_env * e;
                    self.svf.set(self.svf_base * 2f32.powf(env_oct), self.svf_q, sr);
                }
                s = self.svf.lowpass(s);
            }
            if has_trem {
                s *= 1.0 - r.tremolo.1 * 0.5 * (1.0 + sin_cyc(table, self.lfo));
            }
            s = self.tone.process(s);
            let v = s * e * gain;
            out_l[i] += v * self.gl;
            out_r[i] += v * self.gr;
        }
        if !self.env.active() {
            self.sample = None;
        }
    }
}
