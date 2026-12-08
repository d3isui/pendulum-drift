//! All user-facing parameters, enums, scales and the pendulum/trigger math shared
//! by the audio engine and the visuals (so both always agree on what happens when).

use serde::{Deserialize, Serialize};

pub const MAX_PENDULUMS: usize = 64;

macro_rules! labeled_enum {
    ($name:ident { $($v:ident => $l:expr),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $name { $($v),+ }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$v),+];
            pub fn label(self) -> &'static str {
                match self { $($name::$v => $l),+ }
            }
        }
    };
}


// ---------------------------------------------------------------- trigger / collision

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TriggerMode {
    BothWalls,
    LeftWall,
    RightWall,
    Center,
    WallsAndCenter,
}

impl TriggerMode {
    pub const ALL: [TriggerMode; 5] = [
        TriggerMode::BothWalls,
        TriggerMode::LeftWall,
        TriggerMode::RightWall,
        TriggerMode::Center,
        TriggerMode::WallsAndCenter,
    ];
    pub fn label(self) -> &'static str {
        match self {
            TriggerMode::BothWalls => "Collide: both walls",
            TriggerMode::LeftWall => "Collide: left wall",
            TriggerMode::RightWall => "Collide: right wall",
            TriggerMode::Center => "Center crossing",
            TriggerMode::WallsAndCenter => "Walls + center",
        }
    }
    /// (triggers per oscillation, phase offset in oscillations).
    /// A trigger happens whenever `q = (p - offset) * per` crosses an integer,
    /// where `p` is the pendulum phase measured in oscillations.
    pub fn spec(self) -> (f64, f64) {
        match self {
            TriggerMode::BothWalls => (2.0, 0.0),
            TriggerMode::RightWall => (1.0, 0.0),
            TriggerMode::LeftWall => (1.0, 0.5),
            TriggerMode::Center => (2.0, 0.25),
            TriggerMode::WallsAndCenter => (4.0, 0.0),
        }
    }
}

// ---------------------------------------------------------------- scales

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScaleKind {
    Major,
    NaturalMinor,
    Dorian,
    Phrygian,
    Lydian,
    Mixolydian,
    Locrian,
    HarmonicMinor,
    MelodicMinor,
    PentatonicMajor,
    PentatonicMinor,
    Blues,
    WholeTone,
    Hirajoshi,
    InSen,
    Iwato,
    Yo,
    Egyptian,
    Pelog,
    DoubleHarmonic,
    HungarianMinor,
    Prometheus,
    LydianDominant,
    Chromatic,
    Fifths,
    Octaves,
}

impl ScaleKind {
    pub const ALL: [ScaleKind; 26] = [
        ScaleKind::Major,
        ScaleKind::NaturalMinor,
        ScaleKind::Dorian,
        ScaleKind::Phrygian,
        ScaleKind::Lydian,
        ScaleKind::Mixolydian,
        ScaleKind::Locrian,
        ScaleKind::HarmonicMinor,
        ScaleKind::MelodicMinor,
        ScaleKind::PentatonicMajor,
        ScaleKind::PentatonicMinor,
        ScaleKind::Blues,
        ScaleKind::WholeTone,
        ScaleKind::Hirajoshi,
        ScaleKind::InSen,
        ScaleKind::Iwato,
        ScaleKind::Yo,
        ScaleKind::Egyptian,
        ScaleKind::Pelog,
        ScaleKind::DoubleHarmonic,
        ScaleKind::HungarianMinor,
        ScaleKind::Prometheus,
        ScaleKind::LydianDominant,
        ScaleKind::Chromatic,
        ScaleKind::Fifths,
        ScaleKind::Octaves,
    ];
    pub fn label(self) -> &'static str {
        match self {
            ScaleKind::Major => "Major (Ionian)",
            ScaleKind::NaturalMinor => "Natural minor (Aeolian)",
            ScaleKind::Dorian => "Dorian",
            ScaleKind::Phrygian => "Phrygian",
            ScaleKind::Lydian => "Lydian",
            ScaleKind::Mixolydian => "Mixolydian",
            ScaleKind::Locrian => "Locrian",
            ScaleKind::HarmonicMinor => "Harmonic minor",
            ScaleKind::MelodicMinor => "Melodic minor",
            ScaleKind::PentatonicMajor => "Pentatonic major",
            ScaleKind::PentatonicMinor => "Pentatonic minor",
            ScaleKind::Blues => "Blues",
            ScaleKind::WholeTone => "Whole tone",
            ScaleKind::Hirajoshi => "Hirajoshi",
            ScaleKind::InSen => "In Sen",
            ScaleKind::Iwato => "Iwato",
            ScaleKind::Yo => "Yo",
            ScaleKind::Egyptian => "Egyptian (suspended)",
            ScaleKind::Pelog => "Pelog (approx.)",
            ScaleKind::DoubleHarmonic => "Double harmonic",
            ScaleKind::HungarianMinor => "Hungarian minor",
            ScaleKind::Prometheus => "Prometheus",
            ScaleKind::LydianDominant => "Lydian dominant",
            ScaleKind::Chromatic => "Chromatic",
            ScaleKind::Fifths => "Stacked fifths",
            ScaleKind::Octaves => "Octaves only",
        }
    }
    /// Semitone offsets within one octave (first is always 0).
    pub fn intervals(self) -> &'static [i32] {
        match self {
            ScaleKind::Major => &[0, 2, 4, 5, 7, 9, 11],
            ScaleKind::NaturalMinor => &[0, 2, 3, 5, 7, 8, 10],
            ScaleKind::Dorian => &[0, 2, 3, 5, 7, 9, 10],
            ScaleKind::Phrygian => &[0, 1, 3, 5, 7, 8, 10],
            ScaleKind::Lydian => &[0, 2, 4, 6, 7, 9, 11],
            ScaleKind::Mixolydian => &[0, 2, 4, 5, 7, 9, 10],
            ScaleKind::Locrian => &[0, 1, 3, 5, 6, 8, 10],
            ScaleKind::HarmonicMinor => &[0, 2, 3, 5, 7, 8, 11],
            ScaleKind::MelodicMinor => &[0, 2, 3, 5, 7, 9, 11],
            ScaleKind::PentatonicMajor => &[0, 2, 4, 7, 9],
            ScaleKind::PentatonicMinor => &[0, 3, 5, 7, 10],
            ScaleKind::Blues => &[0, 3, 5, 6, 7, 10],
            ScaleKind::WholeTone => &[0, 2, 4, 6, 8, 10],
            ScaleKind::Hirajoshi => &[0, 2, 3, 7, 8],
            ScaleKind::InSen => &[0, 1, 5, 7, 10],
            ScaleKind::Iwato => &[0, 1, 5, 6, 10],
            ScaleKind::Yo => &[0, 2, 5, 7, 9],
            ScaleKind::Egyptian => &[0, 2, 5, 7, 10],
            ScaleKind::Pelog => &[0, 1, 3, 7, 8],
            ScaleKind::DoubleHarmonic => &[0, 1, 4, 5, 7, 8, 11],
            ScaleKind::HungarianMinor => &[0, 2, 3, 6, 7, 8, 11],
            ScaleKind::Prometheus => &[0, 2, 4, 6, 9, 10],
            ScaleKind::LydianDominant => &[0, 2, 4, 6, 7, 9, 10],
            ScaleKind::Chromatic => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            ScaleKind::Fifths => &[0, 7],
            ScaleKind::Octaves => &[0],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tuning {
    Equal,
    Just,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NoteOrder {
    SlowIsLow,
    SlowIsHigh,
    Zigzag,
    Shuffled,
}

impl NoteOrder {
    pub const ALL: [NoteOrder; 4] = [
        NoteOrder::SlowIsLow,
        NoteOrder::SlowIsHigh,
        NoteOrder::Zigzag,
        NoteOrder::Shuffled,
    ];
    pub fn label(self) -> &'static str {
        match self {
            NoteOrder::SlowIsLow => "Slowest = lowest",
            NoteOrder::SlowIsHigh => "Slowest = highest",
            NoteOrder::Zigzag => "Zigzag",
            NoteOrder::Shuffled => "Shuffled",
        }
    }
}

// ---------------------------------------------------------------- instruments

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstrumentKind {
    FeltPiano,
    SineBell,
    Kalimba,
    Marimba,
    Vibraphone,
    Glockenspiel,
    ElectricPiano,
    Celesta,
    /// Also loads presets saved with the retired "ToyPiano" instrument.
    #[serde(alias = "ToyPiano")]
    MusicBox,
    WindChimes,
    TubularBell,
    ChurchBell,
    Gong,
    Gamelan,
    Crotales,
    Tingsha,
    /// Also loads presets saved with the retired "TinCan" instrument.
    #[serde(alias = "TinCan")]
    Cowbell,
    SteelPan,
    Handpan,
    TongueDrum,
    SingingBowl,
    Crystal,
    TappedBottle,
    IceInGlass,
    WineGlass,
    PvcSlap,
    Boomwhacker,
    BambooChimes,
    /// Also loads presets saved with the retired "Guiro" instrument.
    #[serde(alias = "Guiro")]
    Woodblock,
    SlitDrum,
    BallBearing,
    MarbleBowl,
    PingPong,
    SpinningCoin,
    WaterDrop,
    Choir,
    BlownBottle,
    Ocarina,
    PanFlute,
    SoftFlute,
    AeolianPipe,
    BowedBowl,
    MusicalSaw,
    Waterphone,
    Harp,
    Dulcimer,
    Koto,
    Pizzicato,
    RubberBand,
    RulerTwang,
    JawHarp,
    SoftPad,
    AnalogPluck,
    ChipPulse,
    Theremin,
    Sample,
}

impl InstrumentKind {
    pub const ALL: [InstrumentKind; 56] = [
        InstrumentKind::FeltPiano,
        InstrumentKind::SineBell,
        InstrumentKind::Kalimba,
        InstrumentKind::Marimba,
        InstrumentKind::Vibraphone,
        InstrumentKind::Glockenspiel,
        InstrumentKind::ElectricPiano,
        InstrumentKind::Celesta,
        InstrumentKind::MusicBox,
        InstrumentKind::WindChimes,
        InstrumentKind::TubularBell,
        InstrumentKind::ChurchBell,
        InstrumentKind::Gong,
        InstrumentKind::Gamelan,
        InstrumentKind::Crotales,
        InstrumentKind::Tingsha,
        InstrumentKind::Cowbell,
        InstrumentKind::SteelPan,
        InstrumentKind::Handpan,
        InstrumentKind::TongueDrum,
        InstrumentKind::SingingBowl,
        InstrumentKind::Crystal,
        InstrumentKind::TappedBottle,
        InstrumentKind::IceInGlass,
        InstrumentKind::WineGlass,
        InstrumentKind::PvcSlap,
        InstrumentKind::Boomwhacker,
        InstrumentKind::BambooChimes,
        InstrumentKind::Woodblock,
        InstrumentKind::SlitDrum,
        InstrumentKind::BallBearing,
        InstrumentKind::MarbleBowl,
        InstrumentKind::PingPong,
        InstrumentKind::SpinningCoin,
        InstrumentKind::WaterDrop,
        InstrumentKind::Choir,
        InstrumentKind::BlownBottle,
        InstrumentKind::Ocarina,
        InstrumentKind::PanFlute,
        InstrumentKind::SoftFlute,
        InstrumentKind::AeolianPipe,
        InstrumentKind::BowedBowl,
        InstrumentKind::MusicalSaw,
        InstrumentKind::Waterphone,
        InstrumentKind::Harp,
        InstrumentKind::Dulcimer,
        InstrumentKind::Koto,
        InstrumentKind::Pizzicato,
        InstrumentKind::RubberBand,
        InstrumentKind::RulerTwang,
        InstrumentKind::JawHarp,
        InstrumentKind::SoftPad,
        InstrumentKind::AnalogPluck,
        InstrumentKind::ChipPulse,
        InstrumentKind::Theremin,
        InstrumentKind::Sample,
    ];
    pub const CATEGORIES: [&'static str; 9] = ["Keys & mallets", "Bells & metal", "Glass", "Wood & pipes", "Bouncing & rattling", "Sung, blown & bowed", "Strings & twangs", "Synth", "Your sample"];
    pub fn label(self) -> &'static str {
        match self {
            InstrumentKind::FeltPiano => "Felt piano",
            InstrumentKind::SineBell => "Sine bell",
            InstrumentKind::Kalimba => "Kalimba",
            InstrumentKind::Marimba => "Marimba",
            InstrumentKind::Vibraphone => "Vibraphone",
            InstrumentKind::Glockenspiel => "Glockenspiel",
            InstrumentKind::ElectricPiano => "Electric piano",
            InstrumentKind::Celesta => "Celesta",
            InstrumentKind::MusicBox => "Music box",
            InstrumentKind::WindChimes => "Wind chimes",
            InstrumentKind::TubularBell => "Tubular bell",
            InstrumentKind::ChurchBell => "Church bell",
            InstrumentKind::Gong => "Gong",
            InstrumentKind::Gamelan => "Gamelan bonang",
            InstrumentKind::Crotales => "Crotales",
            InstrumentKind::Tingsha => "Tingsha chimes",
            InstrumentKind::Cowbell => "Cowbell",
            InstrumentKind::SteelPan => "Steel pan",
            InstrumentKind::Handpan => "Handpan",
            InstrumentKind::TongueDrum => "Steel tongue drum",
            InstrumentKind::SingingBowl => "Singing bowl (struck)",
            InstrumentKind::Crystal => "Crystal glass",
            InstrumentKind::TappedBottle => "Bottle tapped with a spoon",
            InstrumentKind::IceInGlass => "Ice cubes in a glass",
            InstrumentKind::WineGlass => "Rubbed wine glass",
            InstrumentKind::PvcSlap => "PVC pipe slap",
            InstrumentKind::Boomwhacker => "Boomwhacker",
            InstrumentKind::BambooChimes => "Bamboo chimes",
            InstrumentKind::Woodblock => "Woodblock",
            InstrumentKind::SlitDrum => "Slit log drum",
            InstrumentKind::BallBearing => "Ball bearing on steel",
            InstrumentKind::MarbleBowl => "Marble in a glass bowl",
            InstrumentKind::PingPong => "Ping-pong ball",
            InstrumentKind::SpinningCoin => "Spinning coin",
            InstrumentKind::WaterDrop => "Water drop",
            InstrumentKind::Choir => "Choir voices",
            InstrumentKind::BlownBottle => "Glass bottle (blown)",
            InstrumentKind::Ocarina => "Ocarina",
            InstrumentKind::PanFlute => "Pan flute",
            InstrumentKind::SoftFlute => "Soft flute",
            InstrumentKind::AeolianPipe => "Aeolian wind pipe",
            InstrumentKind::BowedBowl => "Bowed singing bowl",
            InstrumentKind::MusicalSaw => "Musical saw",
            InstrumentKind::Waterphone => "Waterphone",
            InstrumentKind::Harp => "Harp",
            InstrumentKind::Dulcimer => "Hammered dulcimer",
            InstrumentKind::Koto => "Koto pluck",
            InstrumentKind::Pizzicato => "Pizzicato strings",
            InstrumentKind::RubberBand => "Rubber band",
            InstrumentKind::RulerTwang => "Ruler twanged on a desk",
            InstrumentKind::JawHarp => "Jaw harp",
            InstrumentKind::SoftPad => "Soft pad",
            InstrumentKind::AnalogPluck => "Analog pluck",
            InstrumentKind::ChipPulse => "Chip pulse",
            InstrumentKind::Theremin => "Theremin",
            InstrumentKind::Sample => "Your sample...",
        }
    }
    pub fn category(self) -> &'static str {
        match self {
            InstrumentKind::FeltPiano => "Keys & mallets",
            InstrumentKind::SineBell => "Keys & mallets",
            InstrumentKind::Kalimba => "Keys & mallets",
            InstrumentKind::Marimba => "Keys & mallets",
            InstrumentKind::Vibraphone => "Keys & mallets",
            InstrumentKind::Glockenspiel => "Keys & mallets",
            InstrumentKind::ElectricPiano => "Keys & mallets",
            InstrumentKind::Celesta => "Keys & mallets",
            InstrumentKind::MusicBox => "Keys & mallets",
            InstrumentKind::WindChimes => "Bells & metal",
            InstrumentKind::TubularBell => "Bells & metal",
            InstrumentKind::ChurchBell => "Bells & metal",
            InstrumentKind::Gong => "Bells & metal",
            InstrumentKind::Gamelan => "Bells & metal",
            InstrumentKind::Crotales => "Bells & metal",
            InstrumentKind::Tingsha => "Bells & metal",
            InstrumentKind::Cowbell => "Bells & metal",
            InstrumentKind::SteelPan => "Bells & metal",
            InstrumentKind::Handpan => "Bells & metal",
            InstrumentKind::TongueDrum => "Bells & metal",
            InstrumentKind::SingingBowl => "Bells & metal",
            InstrumentKind::Crystal => "Glass",
            InstrumentKind::TappedBottle => "Glass",
            InstrumentKind::IceInGlass => "Glass",
            InstrumentKind::WineGlass => "Glass",
            InstrumentKind::PvcSlap => "Wood & pipes",
            InstrumentKind::Boomwhacker => "Wood & pipes",
            InstrumentKind::BambooChimes => "Wood & pipes",
            InstrumentKind::Woodblock => "Wood & pipes",
            InstrumentKind::SlitDrum => "Wood & pipes",
            InstrumentKind::BallBearing => "Bouncing & rattling",
            InstrumentKind::MarbleBowl => "Bouncing & rattling",
            InstrumentKind::PingPong => "Bouncing & rattling",
            InstrumentKind::SpinningCoin => "Bouncing & rattling",
            InstrumentKind::WaterDrop => "Bouncing & rattling",
            InstrumentKind::Choir => "Sung, blown & bowed",
            InstrumentKind::BlownBottle => "Sung, blown & bowed",
            InstrumentKind::Ocarina => "Sung, blown & bowed",
            InstrumentKind::PanFlute => "Sung, blown & bowed",
            InstrumentKind::SoftFlute => "Sung, blown & bowed",
            InstrumentKind::AeolianPipe => "Sung, blown & bowed",
            InstrumentKind::BowedBowl => "Sung, blown & bowed",
            InstrumentKind::MusicalSaw => "Sung, blown & bowed",
            InstrumentKind::Waterphone => "Sung, blown & bowed",
            InstrumentKind::Harp => "Strings & twangs",
            InstrumentKind::Dulcimer => "Strings & twangs",
            InstrumentKind::Koto => "Strings & twangs",
            InstrumentKind::Pizzicato => "Strings & twangs",
            InstrumentKind::RubberBand => "Strings & twangs",
            InstrumentKind::RulerTwang => "Strings & twangs",
            InstrumentKind::JawHarp => "Strings & twangs",
            InstrumentKind::SoftPad => "Synth",
            InstrumentKind::AnalogPluck => "Synth",
            InstrumentKind::ChipPulse => "Synth",
            InstrumentKind::Theremin => "Synth",
            InstrumentKind::Sample => "Your sample",
        }
    }

    pub fn natural_midi(self) -> i32 {
        use InstrumentKind::*;
        match self {
            ChurchBell | Gong | TubularBell | BowedBowl | SingingBowl | SlitDrum | Boomwhacker | PvcSlap => 48,
            Glockenspiel | Crotales | WindChimes | IceInGlass | SpinningCoin | TappedBottle | MusicBox | Celesta | BallBearing => 72,
            WaterDrop | PingPong | MarbleBowl | WineGlass | Cowbell | Woodblock => 67,
            Tingsha => 79,
            _ => 60,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PanMode {
    Spread,
    CollisionSide,
    Mono,
}

impl PanMode {
    pub const ALL: [PanMode; 3] = [PanMode::Spread, PanMode::CollisionSide, PanMode::Mono];
    pub fn label(self) -> &'static str {
        match self {
            PanMode::Spread => "Spread by pendulum",
            PanMode::CollisionSide => "Follow collision side",
            PanMode::Mono => "Centered",
        }
    }
}

// ---------------------------------------------------------------- drone

labeled_enum!(SampleFilter {
    Off => "Off",
    LowPass => "Low-pass",
    HighPass => "High-pass",
    BandPass => "Band-pass",
});

/// How a user-loaded instrument sample is trimmed, shaped and filtered before it plays.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SampleEdit {
    /// Region start and end as fractions of the file (0..1).
    pub start: f32,
    pub end: f32,
    /// Fade in / fade out at the region edges, in ms. When looping, the fade out is the loop crossfade.
    pub fade_in: f32,
    pub fade_out: f32,
    pub reverse: bool,
    /// Loop the region while the note is held (pairs with sustain).
    pub looped: bool,
    pub gain_db: f32,
    /// Fine tune in cents.
    pub fine: f32,
    /// Follow the pendulum notes. Off plays every hit at the sample's own pitch (drums, textures).
    pub keytrack: bool,
    pub filter: SampleFilter,
    pub cutoff: f32,
    pub resonance: f32,
    /// How far the amplitude envelope opens the filter, in octaves (negative closes it).
    pub filter_env: f32,
}

impl Default for SampleEdit {
    fn default() -> Self {
        SampleEdit {
            start: 0.0,
            end: 1.0,
            fade_in: 2.0,
            fade_out: 30.0,
            reverse: false,
            looped: false,
            gain_db: 0.0,
            fine: 0.0,
            keytrack: true,
            filter: SampleFilter::Off,
            cutoff: 4000.0,
            resonance: 0.2,
            filter_env: 0.0,
        }
    }
}

impl SampleEdit {
    pub fn sanitize(&mut self) {
        let fin = |v: f32, d: f32| if v.is_finite() { v } else { d };
        self.start = fin(self.start, 0.0).clamp(0.0, 0.995);
        self.end = fin(self.end, 1.0).clamp(self.start + 0.004, 1.0);
        self.fade_in = fin(self.fade_in, 2.0).clamp(0.0, 2000.0);
        self.fade_out = fin(self.fade_out, 30.0).clamp(0.0, 4000.0);
        self.gain_db = fin(self.gain_db, 0.0).clamp(-36.0, 18.0);
        self.fine = fin(self.fine, 0.0).clamp(-100.0, 100.0);
        self.cutoff = fin(self.cutoff, 4000.0).clamp(20.0, 20000.0);
        self.resonance = fin(self.resonance, 0.2).clamp(0.0, 1.0);
        self.filter_env = fin(self.filter_env, 0.0).clamp(-4.0, 4.0);
    }
}

labeled_enum!(DroneTimbre {
    Warm => "Warm saws",
    Pure => "Pure sines",
    Organ => "Organ",
    Shimmer => "Shimmer",
    Supersaw => "Supersaw pad",
    Hollow => "Hollow pulse (PWM)",
    Choir => "Choir (formants)",
    Strings => "String ensemble",
    Glass => "Glass harmonics",
    FmBell => "FM bell pad",
    Wind => "Whistling wind",
    Tanpura => "Tanpura",
    Bowed => "Bowed strings",
    Sample => "Your sample (drone)",
});

impl DroneTimbre {
    /// What the "Character" knob does for this source.
    pub fn character_help(self) -> &'static str {
        match self {
            DroneTimbre::Warm => "Character: saw brightness / sub-octave blend",
            DroneTimbre::Pure => "Character: amount of slow beating between voices",
            DroneTimbre::Organ => "Character: drawbars, from soft flute to full organ",
            DroneTimbre::Shimmer => "Character: level of the upper octaves",
            DroneTimbre::Supersaw => "Character: extra detune spread",
            DroneTimbre::Hollow => "Character: pulse width and PWM depth",
            DroneTimbre::Choir => "Character: vowel (A - E - I - O - U)",
            DroneTimbre::Strings => "Character: ensemble vibrato depth",
            DroneTimbre::Glass => "Character: level of the inharmonic partials",
            DroneTimbre::FmBell => "Character: FM brightness (modulation index)",
            DroneTimbre::Wind => "Character: whistle focus (breathy to pure)",
            DroneTimbre::Tanpura => "Character: jawari buzz",
            DroneTimbre::Bowed => "Character: bow pressure",
            DroneTimbre::Sample => "Character: grain window softness / loop brightness",
        }
    }
}

labeled_enum!(DroneChord {
    Root => "Root + low octave",
    Fifth => "Root + fifth",
    Open => "Open fifth (1-5-8)",
    Octaves => "Octaves (1-8-15)",
    Sus2 => "Sus2",
    Sus4 => "Sus4",
    Major => "Major triad",
    Minor => "Minor triad",
    Maj7 => "Major 7th",
    Min7 => "Minor 7th",
    Add9 => "Add 9",
    Quartal => "Quartal (stacked 4ths)",
    Stack => "Stacked (1-5-9-12)",
    Cluster => "Scale cluster (1-2-3)",
    ScaleTriad => "Scale triad",
    ScaleSeventh => "Scale 7th chord",
});

impl DroneChord {
    /// Semitones above the drone tonic for this chord built on scale degree `degree` (0 = tonic).
    pub fn semitones(self, scale: ScaleKind, degree: usize) -> Vec<i32> {
        let iv = scale.intervals();
        let deg = |d: usize| iv[d % iv.len()] + 12 * (d / iv.len()) as i32;
        let root = deg(degree);
        let diatonic = |steps: &[usize]| steps.iter().map(|s| deg(degree + s)).collect::<Vec<i32>>();
        let fixed = |v: &[i32]| v.iter().map(|x| root + x).collect::<Vec<i32>>();
        match self {
            DroneChord::Root => fixed(&[0, -12]),
            DroneChord::Fifth => fixed(&[0, 7]),
            DroneChord::Open => fixed(&[0, 7, 12]),
            DroneChord::Octaves => fixed(&[0, 12, 24]),
            DroneChord::Sus2 => fixed(&[0, 2, 7]),
            DroneChord::Sus4 => fixed(&[0, 5, 7]),
            DroneChord::Major => fixed(&[0, 4, 7]),
            DroneChord::Minor => fixed(&[0, 3, 7]),
            DroneChord::Maj7 => fixed(&[0, 4, 7, 11]),
            DroneChord::Min7 => fixed(&[0, 3, 7, 10]),
            DroneChord::Add9 => fixed(&[0, 4, 7, 14]),
            DroneChord::Quartal => fixed(&[0, 5, 10, 15]),
            DroneChord::Stack => fixed(&[0, 7, 14, 19]),
            DroneChord::Cluster => diatonic(&[0, 1, 2]),
            DroneChord::ScaleTriad => diatonic(&[0, 2, 4]),
            DroneChord::ScaleSeventh => diatonic(&[0, 2, 4, 6]),
        }
    }
}

labeled_enum!(DroneVoicing {
    Close => "Close",
    Open => "Open (alternate tones up an octave)",
    Drop => "Drop (upper tones down an octave)",
    Wide => "Wide (fanned over 3 octaves)",
});

impl DroneVoicing {
    pub fn apply(self, tones: &mut [i32]) {
        let n = tones.len();
        for (k, t) in tones.iter_mut().enumerate() {
            match self {
                DroneVoicing::Close => {}
                DroneVoicing::Open => {
                    if k % 2 == 1 {
                        *t += 12;
                    }
                }
                DroneVoicing::Drop => {
                    if k > 0 && k + 1 == n {
                        *t -= 12;
                    }
                }
                DroneVoicing::Wide => *t += 12 * (k as i32).min(2),
            }
        }
    }
}

labeled_enum!(DroneProgression {
    Static => "Static (always the tonic)",
    OneFour => "I - IV",
    OneFive => "I - V",
    Classic => "I - V - vi - IV",
    Dreamy => "I - vi - IV - V",
    Descending => "Stepping down (I - vii - vi - v)",
    Climbing => "Climbing (I - ii - iii - IV)",
    Pedal => "Pedal (I - ii - I - IV)",
    Wander => "Wander (random degree)",
});

impl DroneProgression {
    /// Scale degree (0-based) for step `step` of the progression.
    pub fn degree(self, step: i64) -> usize {
        let seq: &[usize] = match self {
            DroneProgression::Static => &[0],
            DroneProgression::OneFour => &[0, 3],
            DroneProgression::OneFive => &[0, 4],
            DroneProgression::Classic => &[0, 4, 5, 3],
            DroneProgression::Dreamy => &[0, 5, 3, 4],
            DroneProgression::Descending => &[0, 6, 5, 4],
            DroneProgression::Climbing => &[0, 1, 2, 3],
            DroneProgression::Pedal => &[0, 1, 0, 3],
            DroneProgression::Wander => {
                if step <= 0 {
                    return 0;
                }
                let opts = [0usize, 2, 3, 4, 5];
                return opts[(hit_hash(7, step, 99) * opts.len() as f32) as usize % opts.len()];
            }
        };
        seq[step.rem_euclid(seq.len() as i64) as usize]
    }
}

labeled_enum!(DroneChange {
    EveryHalfCycle => "Every half cycle",
    EveryCycle => "Every unison",
    EveryTwoCycles => "Every 2 unisons",
    EveryFourCycles => "Every 4 unisons",
});

impl DroneChange {
    pub fn steps_per_cycle(self) -> f64 {
        match self {
            DroneChange::EveryHalfCycle => 2.0,
            DroneChange::EveryCycle => 1.0,
            DroneChange::EveryTwoCycles => 0.5,
            DroneChange::EveryFourCycles => 0.25,
        }
    }
}

labeled_enum!(FilterType {
    Lowpass => "Low-pass",
    Bandpass => "Band-pass",
    Highpass => "High-pass",
    Notch => "Notch",
});

labeled_enum!(LfoShape {
    Sine => "Sine",
    Triangle => "Triangle",
    Drift => "Random drift",
    Steps => "Random steps",
});

labeled_enum!(SampleDroneMode {
    Granular => "Granular cloud",
    Loop => "Crossfaded loop",
});

// ---------------------------------------------------------------- visuals

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VisualPreset {
    NestedPendulums,
    PendulumRow3D,
    TopDownSnake,
    /// Also loads presets saved with the retired "Clockwork" visual.
    #[serde(alias = "Clockwork")]
    Metronomes,
    ConcentricArcs,
    /// Also loads presets saved with the retired "PolygonPaths" visual.
    #[serde(alias = "PolygonPaths")]
    Orbits,
    Galaxy,
    Atom,
    Globe,
    TorusKnot,
    Tunnel,
    Lissajous,
    Spirograph,
    Harmonograph,
    StringArt,
    Mandala,
    Flower,
    Sunburst,
    RibbonWave,
    Helix,
    Ridgelines,
    AuroraCurtains,
    Cymatics,
    Ripples,
    NoteHighway,
    /// Also loads presets saved with the retired "NoteRain" visual.
    #[serde(alias = "NoteRain")]
    BouncingBalls,
    Strings,
    Equalizer,
    StainedGlass,
    Fireflies,
}

impl VisualPreset {
    pub const ALL: [VisualPreset; 30] = [
        VisualPreset::NestedPendulums,
        VisualPreset::PendulumRow3D,
        VisualPreset::TopDownSnake,
        VisualPreset::Metronomes,
        VisualPreset::ConcentricArcs,
        VisualPreset::Orbits,
        VisualPreset::Galaxy,
        VisualPreset::Atom,
        VisualPreset::Globe,
        VisualPreset::TorusKnot,
        VisualPreset::Tunnel,
        VisualPreset::Lissajous,
        VisualPreset::Spirograph,
        VisualPreset::Harmonograph,
        VisualPreset::StringArt,
        VisualPreset::Mandala,
        VisualPreset::Flower,
        VisualPreset::Sunburst,
        VisualPreset::RibbonWave,
        VisualPreset::Helix,
        VisualPreset::Ridgelines,
        VisualPreset::AuroraCurtains,
        VisualPreset::Cymatics,
        VisualPreset::Ripples,
        VisualPreset::NoteHighway,
        VisualPreset::BouncingBalls,
        VisualPreset::Strings,
        VisualPreset::Equalizer,
        VisualPreset::StainedGlass,
        VisualPreset::Fireflies,
    ];
    pub fn label(self) -> &'static str {
        match self {
            VisualPreset::NestedPendulums => "Nested pendulums",
            VisualPreset::PendulumRow3D => "Pendulum row (3D)",
            VisualPreset::TopDownSnake => "Top-down snake",
            VisualPreset::Metronomes => "Metronomes",
            VisualPreset::ConcentricArcs => "Concentric arcs",
            VisualPreset::Orbits => "Orbits",
            VisualPreset::Galaxy => "Galaxy",
            VisualPreset::Atom => "Atom orbits",
            VisualPreset::Globe => "Globe (3D)",
            VisualPreset::TorusKnot => "Torus knot (3D)",
            VisualPreset::Tunnel => "Tunnel (3D)",
            VisualPreset::Lissajous => "Lissajous rings",
            VisualPreset::Spirograph => "Spirograph",
            VisualPreset::Harmonograph => "Harmonograph",
            VisualPreset::StringArt => "String art",
            VisualPreset::Mandala => "Mandala",
            VisualPreset::Flower => "Flower pulse",
            VisualPreset::Sunburst => "Sunburst",
            VisualPreset::RibbonWave => "Ribbon wave",
            VisualPreset::Helix => "Double helix (3D)",
            VisualPreset::Ridgelines => "Ridgelines",
            VisualPreset::AuroraCurtains => "Aurora curtains",
            VisualPreset::Cymatics => "Cymatics",
            VisualPreset::Ripples => "Ripples",
            VisualPreset::NoteHighway => "Note highway (3D)",
            VisualPreset::BouncingBalls => "Bouncing balls",
            VisualPreset::Strings => "Plucked strings",
            VisualPreset::Equalizer => "Equalizer bars",
            VisualPreset::StainedGlass => "Stained glass",
            VisualPreset::Fireflies => "Fireflies",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Palette {
    Aurora,
    Sunset,
    Ocean,
    Neon,
    Ember,
    Forest,
    Pastel,
    Vapor,
    Rainbow,
    Moonlight,
    Gold,
    Mono,
    Synthwave,
    Ice,
    Candy,
    Jungle,
    Cosmic,
    Sakura,
    Matrix,
    FireIce,
    Coral,
    Twilight,
}

impl Palette {
    pub const ALL: [Palette; 22] = [
        Palette::Aurora,
        Palette::Sunset,
        Palette::Ocean,
        Palette::Neon,
        Palette::Ember,
        Palette::Forest,
        Palette::Pastel,
        Palette::Vapor,
        Palette::Rainbow,
        Palette::Moonlight,
        Palette::Gold,
        Palette::Mono,
        Palette::Synthwave,
        Palette::Ice,
        Palette::Candy,
        Palette::Jungle,
        Palette::Cosmic,
        Palette::Sakura,
        Palette::Matrix,
        Palette::FireIce,
        Palette::Coral,
        Palette::Twilight,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Palette::Aurora => "Aurora",
            Palette::Sunset => "Sunset",
            Palette::Ocean => "Ocean",
            Palette::Neon => "Neon",
            Palette::Ember => "Ember",
            Palette::Forest => "Forest",
            Palette::Pastel => "Pastel",
            Palette::Vapor => "Vaporwave",
            Palette::Rainbow => "Rainbow",
            Palette::Moonlight => "Moonlight",
            Palette::Gold => "Gold leaf",
            Palette::Mono => "Monochrome",
            Palette::Synthwave => "Synthwave",
            Palette::Ice => "Glacier",
            Palette::Candy => "Candy",
            Palette::Jungle => "Jungle",
            Palette::Cosmic => "Cosmic",
            Palette::Sakura => "Sakura",
            Palette::Matrix => "Matrix",
            Palette::FireIce => "Fire & ice",
            Palette::Coral => "Coral reef",
            Palette::Twilight => "Twilight",
        }
    }
}



labeled_enum!(BallShape {
    Circle => "Circle",
    Ring => "Ring",
    Star => "Star",
    Spark => "Spark",
    Diamond => "Diamond",
    Square => "Square",
    Triangle => "Triangle",
    Hexagon => "Hexagon",
    Flower => "Flower",
    Heart => "Heart",
});

labeled_enum!(BallStyle {
    Glow => "Glow",
    Gradient => "Gradient",
    Glass => "Glass orb",
    Outline => "Outline",
    Neon => "Neon",
    Plasma => "Plasma",
});

labeled_enum!(TrailStyle {
    Line => "Line",
    Ribbon => "Ribbon",
    Comet => "Comet",
    Dots => "Beads",
    Rainbow => "Rainbow",
    Smoke => "Smoke",
});

labeled_enum!(Background {
    Gradient => "Gradient",
    Deep => "Deep black",
    Radial => "Radial glow",
    Starfield => "Starfield",
    Nebula => "Nebula",
    Aurora => "Aurora",
    Synthwave => "Synthwave sun",
    Bokeh => "Bokeh",
    Waves => "Contour waves",
    PolarGrid => "Polar grid",
});

labeled_enum!(ColorMode {
    ByPendulum => "By pendulum",
    ByPitch => "By pitch",
    ByPhase => "By swing phase",
    CycleShift => "Shifting with cycle",
    Rainbow => "Rainbow drift",
    Unison => "Converge at unison",
});

labeled_enum!(Connections {
    None => "None",
    Neighbors => "Neighbor thread",
    Loop => "Closed loop",
    Constellation => "Constellation",
    Web => "Spokes to center",
    SyncNet => "Sync web",
});

labeled_enum!(StreamerSource {
    Scenes => "Scene looks, in order",
    ScenesShuffled => "Scene looks, shuffled",
    Presets => "Your presets' looks",
    Visuals => "Next visual only",
    Random => "Random looks",
});

labeled_enum!(AutoChange {
    Off => "Off",
    NextVisual => "Next visual",
    RandomVisual => "Random visual",
    ShuffleLook => "Shuffle whole look",
    NextPalette => "Next palette",
});

// ---------------------------------------------------------------- the big struct

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    // motion
    pub pendulums: usize,
    pub base_swings: u32,
    pub spread: u32,
    pub tempo: f32,
    pub trigger: TriggerMode,
    pub amplitude: f32,

    // music
    pub scale: ScaleKind,
    pub root: i32,
    pub octave: i32,
    pub tuning: Tuning,
    pub a4: f32,
    pub note_order: NoteOrder,
    pub shuffle_seed: u32,
    pub probability: f32,
    pub humanize: f32,
    pub velocity_tilt: f32,
    pub muted: Vec<bool>,

    // instrument
    pub instrument: InstrumentKind,
    pub sample_path: Option<String>,
    pub sample_root: i32,
    pub sample_edit: SampleEdit,
    pub brightness: f32,
    pub voice_volume: f32,
    pub max_voices: usize,
    pub pan_mode: PanMode,
    pub stereo_width: f32,

    // envelope
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub note_length: f32,

    // drone
    pub drone_on: bool,
    pub drone_volume: f32,
    pub drone_timbre: DroneTimbre,
    pub drone_chord: DroneChord,
    pub drone_octave: i32,
    pub drone_tone: f32,
    pub drone_motion: f32,
    pub drone_sync_swell: f32,
    pub drone_fade: f32,
    pub drone_unison: u32,
    pub drone_detune: f32,
    pub drone_width: f32,
    pub drone_character: f32,
    pub drone_voicing: DroneVoicing,
    pub drone_progression: DroneProgression,
    pub drone_change: DroneChange,
    pub drone_glide: f32,
    pub drone_filter: FilterType,
    pub drone_resonance: f32,
    pub drone_motion_rate: f32,
    pub drone_lfo_shape: LfoShape,
    pub drone_tremolo: f32,
    pub drone_tremolo_rate: f32,
    pub drone_pan_drift: f32,
    pub drone_pan_rate: f32,
    pub drone_pitch_drift: f32,
    pub drone_sub: f32,
    pub drone_air: f32,
    pub drone_air_tone: f32,
    pub drone_shimmer: f32,
    pub drone_drive: f32,
    pub drone_chorus: f32,
    pub drone_duck: f32,
    pub drone_reverb: f32,
    pub drone_pluck_rate: f32,
    pub drone_sample_path: Option<String>,
    pub drone_sample_root: i32,
    /// Region of the drone file that grains and loops may use (fractions 0..1).
    pub drone_trim_start: f32,
    pub drone_trim_end: f32,
    pub drone_sample_gain: f32,
    pub drone_low_cut: f32,
    pub drone_high_cut: f32,
    pub drone_sample_mode: SampleDroneMode,
    pub drone_sample_pitched: bool,
    pub drone_sample_layer: f32,
    pub drone_grain_size: f32,
    pub drone_grain_density: f32,
    pub drone_grain_position: f32,
    pub drone_grain_scan: f32,
    pub drone_grain_spray: f32,
    pub drone_grain_jitter: f32,
    pub drone_grain_reverse: f32,
    pub drone_loop_start: f32,
    pub drone_loop_length: f32,
    pub drone_loop_xfade: f32,

    // fx
    pub reverb_mix: f32,
    pub reverb_size: f32,
    pub reverb_damp: f32,
    pub reverb_width: f32,
    pub reverb_predelay: f32,
    pub delay_mix: f32,
    pub delay_time: f32,
    pub delay_feedback: f32,
    pub delay_tone: f32,
    pub master_volume: f32,

    // visuals
    pub visual: VisualPreset,
    pub palette: Palette,
    pub trail: f32,
    pub glow: f32,
    pub ball_size: f32,
    pub flash: f32,
    pub rotation: f32,
    pub polygon_sides: u32,
    pub show_guides: bool,
    pub show_hud: bool,
    pub show_labels: bool,
    pub av_offset_ms: f32,

    // visual extras
    pub ball_shape: BallShape,
    pub ball_style: BallStyle,
    pub shape_spin: f32,
    pub trail_style: TrailStyle,
    pub color_mode: ColorMode,
    pub sparkles: f32,
    pub sparkle_life: f32,
    pub sparkle_gravity: f32,
    pub shockwaves: f32,
    pub flares: f32,
    pub unison_burst: bool,
    pub connections: Connections,
    pub connection_amount: f32,
    pub background: Background,
    pub bg_motion: f32,
    pub dust: f32,
    pub vignette: f32,
    pub audio_react: f32,
    pub kaleidoscope: u32,
    pub mirror: bool,
    pub zoom: f32,
    pub breathe: f32,
    pub auto_rotate: f32,
    pub auto_change: AutoChange,
    pub show_intro: bool,
    pub show_watermark: bool,
    pub calm: bool,
    pub ui_scale: f32,

    // streamer mode: change the look on a timer, never the sound
    pub streamer: bool,
    /// Minutes between looks (1..120).
    pub streamer_minutes: f32,
    pub streamer_source: StreamerSource,
    /// Length of the crossfade between looks, in seconds.
    pub streamer_fade: f32,
    /// Hold the change until the pendulums next realign.
    pub streamer_on_unison: bool,
}

impl Default for Params {
    fn default() -> Self {
        Params {
            pendulums: 16,
            base_swings: 24,
            spread: 1,
            tempo: 4.0,
            trigger: TriggerMode::BothWalls,
            amplitude: 0.85,

            scale: ScaleKind::PentatonicMajor,
            root: 2, // D
            octave: 3,
            tuning: Tuning::Equal,
            a4: 440.0,
            note_order: NoteOrder::SlowIsLow,
            shuffle_seed: 7,
            probability: 1.0,
            humanize: 0.25,
            velocity_tilt: 0.35,
            muted: vec![false; MAX_PENDULUMS],

            instrument: InstrumentKind::SineBell,
            sample_path: None,
            sample_root: 60,
            sample_edit: SampleEdit::default(),
            brightness: 0.7,
            voice_volume: 0.7,
            max_voices: 96,
            pan_mode: PanMode::Spread,
            stereo_width: 0.8,

            attack: 0.003,
            decay: 3.5,
            sustain: 0.0,
            release: 1.5,
            note_length: 0.4,

            drone_on: true,
            drone_volume: 0.35,
            drone_timbre: DroneTimbre::Warm,
            drone_chord: DroneChord::Open,
            drone_octave: 2,
            drone_tone: 0.35,
            drone_motion: 0.3,
            drone_sync_swell: 0.6,
            drone_fade: 6.0,
            drone_unison: 2,
            drone_detune: 8.0,
            drone_width: 0.7,
            drone_character: 0.5,
            drone_voicing: DroneVoicing::Close,
            drone_progression: DroneProgression::Static,
            drone_change: DroneChange::EveryCycle,
            drone_glide: 3.0,
            drone_filter: FilterType::Lowpass,
            drone_resonance: 0.2,
            drone_motion_rate: 0.05,
            drone_lfo_shape: LfoShape::Sine,
            drone_tremolo: 0.0,
            drone_tremolo_rate: 0.2,
            drone_pan_drift: 0.3,
            drone_pan_rate: 0.03,
            drone_pitch_drift: 4.0,
            drone_sub: 0.3,
            drone_air: 0.0,
            drone_air_tone: 0.5,
            drone_shimmer: 0.0,
            drone_drive: 0.0,
            drone_chorus: 0.3,
            drone_duck: 0.0,
            drone_reverb: 0.5,
            drone_pluck_rate: 0.8,
            drone_sample_path: None,
            drone_sample_root: 48,
            drone_trim_start: 0.0,
            drone_trim_end: 1.0,
            drone_sample_gain: 0.0,
            drone_low_cut: 20.0,
            drone_high_cut: 20000.0,
            drone_sample_mode: SampleDroneMode::Granular,
            drone_sample_pitched: true,
            drone_sample_layer: 0.0,
            drone_grain_size: 250.0,
            drone_grain_density: 12.0,
            drone_grain_position: 0.3,
            drone_grain_scan: 0.05,
            drone_grain_spray: 0.15,
            drone_grain_jitter: 6.0,
            drone_grain_reverse: 0.2,
            drone_loop_start: 0.1,
            drone_loop_length: 0.5,
            drone_loop_xfade: 0.3,

            reverb_mix: 0.45,
            reverb_size: 0.85,
            reverb_damp: 0.45,
            reverb_width: 1.0,
            reverb_predelay: 30.0,
            delay_mix: 0.18,
            delay_time: 420.0,
            delay_feedback: 0.45,
            delay_tone: 0.55,
            master_volume: 0.8,

            visual: VisualPreset::NestedPendulums,
            palette: Palette::Aurora,
            trail: 0.45,
            glow: 0.6,
            ball_size: 1.0,
            flash: 0.6,
            rotation: 0.0,
            polygon_sides: 5,
            show_guides: true,
            show_hud: false,
            show_labels: false,
            av_offset_ms: 0.0,

            ball_shape: BallShape::Circle,
            ball_style: BallStyle::Glass,
            shape_spin: 0.0,
            trail_style: TrailStyle::Comet,
            color_mode: ColorMode::ByPendulum,
            sparkles: 0.4,
            sparkle_life: 0.5,
            sparkle_gravity: 0.15,
            shockwaves: 0.35,
            flares: 0.25,
            unison_burst: true,
            connections: Connections::None,
            connection_amount: 0.4,
            background: Background::Nebula,
            bg_motion: 0.35,
            dust: 0.35,
            vignette: 0.5,
            audio_react: 0.35,
            kaleidoscope: 1,
            mirror: false,
            zoom: 1.0,
            breathe: 0.3,
            auto_rotate: 0.0,
            auto_change: AutoChange::Off,
            show_intro: true,
            show_watermark: true,
            calm: false,
            streamer: false,
            streamer_minutes: 10.0,
            streamer_source: StreamerSource::Scenes,
            streamer_fade: 8.0,
            streamer_on_unison: false,
            ui_scale: 1.0,
        }
    }
}

impl Params {
    /// Takes everything you see from `from` and nothing you hear: used by streamer mode and
    /// anything else that swaps looks without touching the music.
    pub fn copy_look(&mut self, from: &Params) {
        self.visual = from.visual;
        self.palette = from.palette;
        self.trail = from.trail;
        self.glow = from.glow;
        self.ball_size = from.ball_size;
        self.flash = from.flash;
        self.rotation = from.rotation;
        self.polygon_sides = from.polygon_sides;
        self.show_guides = from.show_guides;
        self.amplitude = from.amplitude; // swing width on screen; the sound doesn't use it
        self.ball_shape = from.ball_shape;
        self.ball_style = from.ball_style;
        self.shape_spin = from.shape_spin;
        self.trail_style = from.trail_style;
        self.color_mode = from.color_mode;
        self.sparkles = from.sparkles;
        self.sparkle_life = from.sparkle_life;
        self.sparkle_gravity = from.sparkle_gravity;
        self.shockwaves = from.shockwaves;
        self.flares = from.flares;
        self.unison_burst = from.unison_burst;
        self.connections = from.connections;
        self.connection_amount = from.connection_amount;
        self.background = from.background;
        self.bg_motion = from.bg_motion;
        self.dust = from.dust;
        self.vignette = from.vignette;
        self.audio_react = from.audio_react;
        self.kaleidoscope = from.kaleidoscope;
        self.mirror = from.mirror;
        self.zoom = from.zoom;
        self.breathe = from.breathe;
        self.auto_rotate = from.auto_rotate;
    }

    /// The streamer settings belong to the user's setup, not to a scene or preset.
    pub fn copy_streamer_settings(&mut self, from: &Params) {
        self.streamer = from.streamer;
        self.streamer_minutes = from.streamer_minutes;
        self.streamer_source = from.streamer_source;
        self.streamer_fade = from.streamer_fade;
        self.streamer_on_unison = from.streamer_on_unison;
    }
}

impl Params {
    /// Clamp everything to sane ranges (used after loading preset files).
    pub fn sanitize(&mut self) {
        self.pendulums = self.pendulums.clamp(1, MAX_PENDULUMS);
        self.base_swings = self.base_swings.clamp(1, 240);
        self.spread = self.spread.clamp(1, 8);
        self.tempo = self.tempo.clamp(0.25, 400.0);
        self.kaleidoscope = self.kaleidoscope.clamp(1, 12);
        self.drone_unison = self.drone_unison.clamp(1, 7);
        self.ui_scale = self.ui_scale.clamp(0.75, 1.6);
        self.streamer_minutes = if self.streamer_minutes.is_finite() { self.streamer_minutes.clamp(1.0, 120.0).round() } else { 10.0 };
        self.streamer_fade = if self.streamer_fade.is_finite() { self.streamer_fade.clamp(0.5, 30.0) } else { 8.0 };
        self.drone_octave = self.drone_octave.clamp(0, 6);
        self.drone_sample_root = self.drone_sample_root.clamp(0, 127);
        self.drone_grain_size = self.drone_grain_size.clamp(10.0, 2000.0);
        self.drone_grain_density = self.drone_grain_density.clamp(0.5, 120.0);
        self.zoom = self.zoom.clamp(0.3, 3.0);
        self.root = self.root.rem_euclid(12);
        self.octave = self.octave.clamp(0, 7);
        self.a4 = self.a4.clamp(400.0, 480.0);
        self.max_voices = self.max_voices.clamp(8, crate::engine::VOICE_CAP);
        self.sample_root = self.sample_root.clamp(0, 127);
        self.sample_edit.sanitize();
        let ok = |v: f32, d: f32| if v.is_finite() { v } else { d };
        self.drone_trim_start = ok(self.drone_trim_start, 0.0).clamp(0.0, 0.99);
        self.drone_trim_end = ok(self.drone_trim_end, 1.0).clamp(self.drone_trim_start + 0.01, 1.0);
        self.drone_sample_gain = ok(self.drone_sample_gain, 0.0).clamp(-36.0, 18.0);
        self.drone_low_cut = ok(self.drone_low_cut, 20.0).clamp(20.0, 4000.0);
        self.drone_high_cut = ok(self.drone_high_cut, 20000.0).clamp(200.0, 20000.0);
        self.polygon_sides = self.polygon_sides.clamp(3, 12);
        if self.muted.len() != MAX_PENDULUMS {
            self.muted.resize(MAX_PENDULUMS, false);
        }
    }

    /// Number of full oscillations pendulum `i` completes per sync cycle.
    #[inline]
    pub fn swings(&self, i: usize) -> f64 {
        (self.base_swings + self.spread * i as u32) as f64
    }

    /// Sync cycles per second (rate of the master clock `u`).
    /// `tempo` = oscillations per minute of the slowest pendulum.
    pub fn cycle_rate(&self) -> f64 {
        (self.tempo as f64 / 60.0) / self.base_swings as f64
    }

    pub fn cycle_seconds(&self) -> f64 {
        1.0 / self.cycle_rate()
    }

    /// Which scale step (0 = lowest) pendulum `i` plays.
    pub fn note_index(&self, i: usize) -> usize {
        let n = self.pendulums.max(1);
        match self.note_order {
            NoteOrder::SlowIsLow => i,
            NoteOrder::SlowIsHigh => n - 1 - i,
            NoteOrder::Zigzag => {
                if i % 2 == 0 {
                    i / 2
                } else {
                    n - 1 - i / 2
                }
            }
            NoteOrder::Shuffled => {
                let perm = shuffled_perm(n, self.shuffle_seed);
                perm[i]
            }
        }
    }

    /// Fractional MIDI-ish note number (for display) of pendulum `i`.
    pub fn midi_note(&self, i: usize) -> i32 {
        let iv = self.scale.intervals();
        let step = self.note_index(i);
        let base = 12 * (self.octave + 1) + self.root;
        base + iv[step % iv.len()] + 12 * (step / iv.len()) as i32
    }

    /// Pitch position 0..1 (lowest..highest) for every pendulum (allocates; cache it).
    pub fn note_positions(&self) -> Vec<f32> {
        let n = self.pendulums.max(1);
        let denom = (n.max(2) - 1) as f32;
        (0..n).map(|i| self.note_index(i) as f32 / denom).collect()
    }

    pub fn note_freq(&self, i: usize) -> f32 {
        let m = self.midi_note(i);
        midi_to_freq_tuned(m, 12 * (self.octave + 1) + self.root, self.a4, self.tuning)
    }
}

pub fn midi_to_freq(m: f32, a4: f32) -> f32 {
    a4 * 2f32.powf((m - 69.0) / 12.0)
}

/// Frequency of `midi` with an optional 5-limit just intonation relative to `tonic`.
pub fn midi_to_freq_tuned(midi: i32, tonic: i32, a4: f32, tuning: Tuning) -> f32 {
    match tuning {
        Tuning::Equal => midi_to_freq(midi as f32, a4),
        Tuning::Just => {
            const JI: [f32; 12] = [
                1.0,
                16.0 / 15.0,
                9.0 / 8.0,
                6.0 / 5.0,
                5.0 / 4.0,
                4.0 / 3.0,
                45.0 / 32.0,
                3.0 / 2.0,
                8.0 / 5.0,
                5.0 / 3.0,
                9.0 / 5.0,
                15.0 / 8.0,
            ];
            let tonic_f = midi_to_freq(tonic as f32, a4);
            let d = midi - tonic;
            let oct = d.div_euclid(12);
            let r = d.rem_euclid(12) as usize;
            tonic_f * 2f32.powi(oct) * JI[r]
        }
    }
}

pub fn note_name(m: i32) -> String {
    const N: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    format!("{}{}", N[m.rem_euclid(12) as usize], m.div_euclid(12) - 1)
}

pub const ROOT_NAMES: [&str; 12] = [
    "C", "C#/Db", "D", "D#/Eb", "E", "F", "F#/Gb", "G", "G#/Ab", "A", "A#/Bb", "B",
];

fn shuffled_perm(n: usize, seed: u32) -> Vec<usize> {
    let mut v: Vec<usize> = (0..n).collect();
    let mut s = seed as u64 ^ 0x9E37_79B9_7F4A_7C15;
    for i in (1..n).rev() {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        let j = (s % (i as u64 + 1)) as usize;
        v.swap(i, j);
    }
    v
}

/// Deterministic hash → [0,1). Used for note probability and velocity humanizing so that
/// the visuals can know exactly which hits sounded and how loud, without any messaging.
#[inline]
pub fn hit_hash(i: usize, k: i64, salt: u64) -> f32 {
    let mut x = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (k as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ salt.wrapping_mul(0x1656_67B1_9E37_79F9);
    x ^= x >> 33;
    x = x.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    x ^= x >> 33;
    x = x.wrapping_mul(0xC4CE_B9FE_1A85_EC53);
    x ^= x >> 33;
    (x >> 40) as f32 / (1u64 << 24) as f32
}

/// Was hit number `k` of pendulum `i` actually played, and at what velocity (0..1)?
/// `pos` is the pendulum's pitch position, 0 = lowest note .. 1 = highest (see `note_positions`).
#[inline]
pub fn hit_velocity(p: &Params, i: usize, k: i64, pos: f32) -> Option<f32> {
    if i >= p.pendulums || p.muted.get(i).copied().unwrap_or(false) {
        return None;
    }
    if p.probability < 1.0 && hit_hash(i, k, 1) >= p.probability {
        return None;
    }
    let tilt = 1.0 - p.velocity_tilt.max(0.0) * pos * 0.6 - (-p.velocity_tilt).max(0.0) * (1.0 - pos) * 0.6;
    let human = 1.0 - p.humanize * 0.7 * hit_hash(i, k, 2);
    Some((tilt * human).clamp(0.05, 1.0))
}
