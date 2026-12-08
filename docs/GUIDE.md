# Pendulum Drift user guide

This guide walks through every part of Pendulum Drift, from the first launch to the last knob.
If you only read one section, read [The idea](#the-idea) and [Getting around](#getting-around).

**Contents**

1. [The idea](#the-idea)
2. [Getting around](#getting-around): the canvas, the sidebar, the transport bar, knobs and other controls
3. [Scenes](#scenes): scenes, Surprise me, presets, WAV export
4. [Motion](#motion): pendulums, tempo, collisions, notes, expression, muting
5. [Sound](#sound): instruments, your own sample, tone, envelope, reverb, echo
6. [Drone](#drone): sources, harmony, movement, layers, drone samples
7. [Visuals](#visuals): presets, color, background, balls, trails, effects, camera
8. [Settings](#settings): streamer mode, display, Calm mode, audio, keyboard
9. [Keyboard and mouse](#keyboard-and-mouse)
10. [Files, presets and the command line](#files-presets-and-the-command-line)
11. [Recipes](#recipes)
12. [Troubleshooting](#troubleshooting)

---

## The idea

Picture a row of pendulums hanging side by side. They're released together, so at first they swing as one.
Each pendulum makes a few more swings per cycle than the one before it, so they slowly fall out of step:
first into a travelling wave, then spirals, then what looks like chaos. Because every pendulum makes a
whole number of swings per cycle, they all come back into line at the end of the cycle. That moment is
called **unison**. Then it all starts again.

Every time a pendulum reaches a wall it **plays a note**. Early in the cycle the notes fall together like a
strummed chord. In the middle they scatter into a shimmering, ever-changing pattern. Near unison they gather
back into a single chord. The picture and the sound come from the same clock, so a ball lights up exactly
when you hear it.

Underneath, an optional **drone** holds a soft chord, and it can change chords at each unison.

---

## Getting around

![Main window](screenshot-main.jpg)

The window has three parts:

- **The canvas** fills the whole window and shows the current visual.
- **The sidebar** on the left holds every control, grouped into six tabs.
- **The transport bar** floats at the bottom with playback and volume.

### The sidebar

The narrow rail on the left of the sidebar switches tabs: **Scenes**, **Motion**, **Sound**, **Drone**,
**Visuals** and, at the bottom, **Settings**. Keys `1` to `6` do the same. The little logo at the top of
the rail opens the *About* window.

Each tab is a stack of cards. The most important controls in each card come first. Finer controls sit lower
down or behind a **More** toggle. Scroll the sidebar to see everything.

The **‹** arrow in the tab header (or `H`) hides the sidebar so the visuals fill the window.
Double-clicking the canvas does the same.

### The transport bar

![Transport bar](guide/transport.jpg)

From left to right:

| Control | What it does |
|---|---|
| **Play / pause** (round button) | Starts and stops the pendulums. `Space` does the same. Pausing lets ringing notes fade out naturally. |
| **Restart** | Puts every pendulum back in unison and starts the cycle again. `R` does the same. |
| **Cycle and countdown** | *Cycle N* counts completed cycles; *unison in m:ss* is the time left until the pendulums realign. The colored bar fills as the cycle progresses. |
| **Sync %** | How closely the pendulums line up right now: 100% at unison, low in the scattered middle. |
| **Speaker** | Mutes and unmutes. It remembers your volume. |
| **Volume slider and meters** | Master volume. The two thin meters show the left and right output level. |
| **Dice** | *Surprise me*: picks a new instrument, scale, drone, motion and look at once. |
| **Sparkle** | *Shuffle the look*: changes only the visuals and keeps the sound. `L` does the same. |
| **Eye** | Hides or shows the sidebar (`H`). |
| **Corners** | Fullscreen (`F` or `F11`, `Esc` leaves). |

When the sidebar is hidden and you stop moving the mouse, the transport fades away after a couple of seconds,
leaving only a hairline of progress along the bottom edge. Move the mouse to bring it back. It stays visible
while paused.

Short messages ("Scene: Crystal globe", "Saved preset") appear briefly at the top of the window.

### Knobs, sliders and other controls

- **Knobs:** drag up or right to increase, down or left to decrease. Hold `Shift` while dragging for fine
  steps. **Double-click** a knob to reset it to its default. Hover to see a short explanation.
  Click a knob (or reach it with `Tab`) and the arrow keys adjust it; `Shift`+arrow is finer, and
  `PageUp`/`PageDown` take bigger steps.
- **Sliders:** drag the handle, or click anywhere on the track. The current value is shown on the right.
- **Chips** (rounded labels) pick one option from a group, or switch something on and off.
- **Segmented controls** (a row of joined buttons) pick one of a few options.
- **Switches** turn a feature on or off.
- **Preview tiles** show the real thing, live. Click one to choose it.

Every change is heard and seen immediately, and your settings are remembered the next time you open the app.

---

## Scenes

<img src="guide/scenes.jpg" align="right" width="300" alt="Scenes tab">

### Scenes

Thirty-seven finished combinations of motion, instrument, drone and visuals. Each tile is a live preview.
Click one to load it; it starts from unison so you hear it come apart from the beginning.

A few to start with:

- **Classic pendulum wave:** the famous demonstration: 15 pendulums on a 3D frame, realigning every minute.
- **Stained glass choir**, **Cymatic chimes**, **Northern lights:** slow, spacious and made for watching.
- **Felt piano highway**, **String art harp**, **Torus knot dulcimer:** you can see the pattern of the music as well as hear it.
- **Porch wind chimes**, **Ball bearings on steel**, **Bottle choir**, **PVC pipe band:** found-sound instruments.
- **Synthwave tunnel**, **Ridgeline plucks**, **Neon equalizer:** brighter and more energetic.

Loading a scene keeps your Settings (interface size, Calm mode and so on).

### Chance

- **Surprise me** builds a brand-new combination: instrument, scale, drone, motion and look.
- **Shuffle look** keeps everything you hear and changes only the visuals: visual, palette, color mode, background, balls, trails, effects and kaleidoscope.

### Your presets

- Type a name and press **Save** to store everything you've set up as a preset.
- Your saved presets are listed underneath. Click one to load it.
- **Open file…** loads a preset from anywhere. **Save as…** saves a copy wherever you like.
- The folder where presets are kept is shown at the bottom of the card.

You can also drop a `.json` preset file onto the window.

### Export audio

Renders a WAV file of the current setup, from unison onward, including the drone, reverb and echo.

- **Length** sets how many seconds to render.
- **One cycle** sets the length to exactly one full drift-apart-and-return.
- **Export WAV…** asks where to save it, then shows progress while it renders in the background. The music keeps playing.

<br clear="right">

---

## Motion

<img src="guide/motion.jpg" align="right" width="300" alt="Motion tab">

### Pendulums

| Control | What it does |
|---|---|
| **Pendulums** | How many pendulums, 1 to 64. Each one plays its own note. |
| **Swings per cycle** | How many swings the slowest pendulum makes before everything realigns. More swings means a longer, slower-evolving cycle. |
| **Spread** | How many extra swings each next pendulum makes. 1 is the classic pendulum wave. Higher values make the pattern scatter faster and more intricately. |
| **Tempo** | Swings per minute of the slowest pendulum, from 0.5 to 120. The default is a slow 4. |
| **Swing** | How wide the pendulums swing on screen. This doesn't change the sound. |

Below the knobs, the card tells you how long a full cycle takes ("Full unison every 6:00") and how fast the fastest pendulum swings.

### Collisions

Where a pendulum has to be to play its note:

- **Both walls:** a note at each end of the swing (the default).
- **Left wall** or **Right wall:** one note per full swing, half as busy.
- **Center:** a note each time the pendulum passes the middle.
- **Walls + center:** three notes per swing, the busiest.

<br clear="right">

### Notes

<img src="guide/motion-2.jpg" align="right" width="300" alt="Notes and expression">

| Control | What it does |
|---|---|
| **Scale** | Which notes the pendulums play: 26 scales, from Major and minor modes to pentatonics, Japanese scales (Hirajoshi, In Sen, Iwato, Yo), Pelog, Whole tone, Chromatic, Stacked fifths and Octaves only. Pentatonic scales never clash, which makes them a safe choice. |
| **Root** | The key: C to B. |
| **Octave** | How high or low the lowest note sits, 1 to 6. |
| **Note order** | Which pendulum gets which note. *Slowest = lowest* climbs up the scale; *Slowest = highest* runs down; *Zigzag* alternates; *Shuffled* scatters the notes (press **Reshuffle** for a new order). |
| **Tuning** | *Equal (12-TET)*, like a piano, or *Just intonation*, purer intervals tuned to the root. |

The card shows the range of notes in use, e.g. "Range C3 – A5".

### Expression

| Knob | What it does |
|---|---|
| **Chance** | The chance that a collision actually plays. Lower it to thin out busy patterns. The visuals agree: a silent hit doesn't flash. |
| **Humanize** | Random variation in loudness from note to note. |
| **Tilt** | Balances high and low notes. Positive makes high notes softer; negative makes low notes softer. |
| **A4** | Reference pitch, 415 to 466 Hz (440 is standard; 432 and 415 are popular alternatives). |

### Mute pendulums

One chip per pendulum, labelled with its note. Lit chips play; click a chip to silence that pendulum.
**Unmute all** and **Invert** work on all of them at once. You can also click a ball on the canvas to mute it.

<br clear="right">

---

## Sound

<img src="guide/sound.jpg" align="right" width="300" alt="Sound tab">

### Instrument

The top row of chips picks a family, and the box below lists its instruments:

| Family | Instruments |
|---|---|
| Keys & mallets | felt piano, sine bell, kalimba, marimba, vibraphone, glockenspiel, electric piano, celesta, music box |
| Bells & metal | wind chimes, tubular bell, church bell, gong, gamelan bonang, crotales, tingsha chimes, cowbell, steel pan, handpan, steel tongue drum, singing bowl |
| Glass | crystal glass, bottle tapped with a spoon, ice cubes in a glass, rubbed wine glass |
| Wood & pipes | PVC pipe slap, boomwhacker, bamboo chimes, woodblock, slit log drum |
| Bouncing & rattling | ball bearing on steel, marble in a glass bowl, ping-pong ball, spinning coin, water drop |
| Sung, blown & bowed | choir voices, blown glass bottle, ocarina, pan flute, soft flute, aeolian wind pipe, bowed singing bowl, musical saw, waterphone |
| Strings & twangs | harp, hammered dulcimer, koto, pizzicato, rubber band, ruler twanged on a desk, jaw harp |
| Synth | soft pad, analog pluck, chip pulse, theremin |
| Your sample | any audio file you load (see below) |

The **‹ ›** arrows step through every instrument in turn, and the line beside them shows what's playing.
Each instrument comes with its own natural envelope (how it starts and fades), which is applied when you switch.

<br clear="right">

### Your sample

<img src="guide/sample-editor.jpg" align="right" width="460" alt="Sample editor">

Choose the **Your sample** family to play your own sound. WAV, FLAC, MP3, OGG and AIFF files work.

- **Load sample…** opens a file picker. You can also type a path and press **Load**, or drop a file onto the window.
- When a file loads, silence at the start is trimmed so the attack lands on the collision, and its pitch is detected.
- **Audition** plays the sample once at its root note, with a white playhead moving across the waveform.
- **Reset edits** returns to the whole file with no fades or filter. Loading a different file also resets the edits.

**Trim.** The waveform shows the whole file. The bright part between the two handles is what plays.

- Drag a **handle** to move the start or the end.
- Drag the **middle** of the bright region to slide it along the file while keeping its length.
- **Double-click** the waveform to keep the whole file again.
- Type exact times in the **Start** and **End** boxes underneath. The line beside them shows how much you've kept.
- The white line over the waveform shows the volume shape: the fade in, the hold, and the fade out. A small arrow shows the playing direction.

**Playback.**

| Control | What it does |
|---|---|
| **Reverse** | Plays the region backwards. |
| **Loop** | Repeats the region for as long as a note is held, blending the end smoothly into the start. To hear loops, raise **Sustain** in the envelope, because with no sustain the note fades before it can repeat. |
| **Follow notes** | On: the sample is pitched to each pendulum's note. Off: every hit plays at the sample's own pitch, which suits drums, clicks and textures. |
| **Fade in** | Softens the start of the region (0 ms to 2 s). |
| **Fade out / Crossfade** | Softens the end of the region. With Loop on, it becomes the length of the blend between the loop's end and its start. |
| **Gain** | Makes the sample louder or quieter, from −36 to +18 dB. |
| **Fine** | Fine tuning, ±100 cents (a cent is a hundredth of a semitone). |
| **Root note** | The note the recording sounds at. If it's wrong, the sample plays out of tune with the scale. Next to *Detected…*, **Use** applies the detected note and also sets **Fine** to correct the detected tuning. |

**Filter.** Pick **Low-pass** (keeps the lows, softens the highs), **High-pass** (removes the lows), **Band** (keeps a band around the cutoff) or **Off**.
The curve above the knobs shows what the filter does to the frequencies.

| Knob | What it does |
|---|---|
| **Cutoff** | Where the filter acts, 20 Hz to 20 kHz. |
| **Resonance** | Adds a peak at the cutoff. High settings sing and whistle. |
| **Env amount** | Each note's envelope moves the cutoff: positive values open the filter as the note strikes and close it as it fades (a "pluck"), negative values do the reverse. Measured in octaves. |

Everything in the editor is saved with presets.

<br clear="right">

### Tone

| Control | What it does |
|---|---|
| **Bright** | Overall tone and filter brightness of the instrument. |
| **Level** | Loudness of the pendulum notes, separate from the drone. |
| **Width** | Stereo spread of the notes. |
| **Panning** | *Spread by pendulum* places pendulums across the stereo field; *Follow collision side* plays each note on the side of the wall it hit; *Centered* keeps everything in the middle. |
| **More → Max voices** | How many notes can ring at once. Lower it if your computer struggles. |

### Envelope

<img src="guide/sound-2.jpg" align="right" width="300" alt="Envelope, reverb and echo">

The graph shows the shape of each note over time, and the dashed line marks when the note is let go.

| Knob | What it does |
|---|---|
| **Attack** | How quickly the note reaches full volume. Short for strikes and plucks, long for swells. |
| **Decay** | How long it takes to fall from the peak to the sustain level. |
| **Sustain** | The level held while the note is down. 0% gives struck, ringing sounds; higher values hold. |
| **Release** | How long the note rings after it's let go. |
| **Length** | How long each note is held before it's let go. |

**Reset** restores the current instrument's own envelope.
**Keep envelope when switching** keeps your envelope when you change instruments instead of loading theirs.

### Reverb

The space around the sound: **Mix** (how much reverb), **Size** (room to cathedral), **Damping** (darker reflections),
**Width** (stereo spread of the reverb) and **Pre-delay** (a short gap before the reverb, which keeps the attack clear).

### Echo

A tempo-free delay: **Mix**, **Time** (20 ms to 2 s between repeats), **Feedback** (how many repeats) and **Tone** (darker or brighter repeats).

<br clear="right">

---

## Drone

<img src="guide/drone.jpg" align="right" width="300" alt="Drone tab">

The drone is a sustained chord underneath the pendulums. It has its own source, harmony, movement and effects.

### Drone

- The **switch** in the card header turns the drone on and off. It fades in and out rather than cutting.
- **Choose a drone preset…** offers 19 ready-made drones: Warm analog bed, Cathedral organ, Tanpura (Sa-Pa), Ghost choir, Glass halo, Night wind, Cello section, FM shimmer pad, Supersaw sunrise, String ensemble, Drifting progression, Dark dub, Aurora shimmer, Deep space, Singing bowls, Sunken cathedral, Ocean breath, and two that use your own sample (Granular cloud and Frozen loop).
- **Level** is the drone's volume. **Fade** is how long it takes to fade in or out. **Reverb** sends the drone to the reverb (50% is the same amount as the notes).

### Source

What makes the sound. Choose from **Warm saws**, **Pure sines**, **Organ**, **Shimmer**, **Supersaw pad**,
**Hollow pulse (PWM)**, **Choir (formants)**, **String ensemble**, **Glass harmonics**, **FM bell pad**,
**Whistling wind**, **Tanpura**, **Bowed strings**, or **Your sample (drone)**.

| Control | What it does |
|---|---|
| **Character** | Means something different for each source; the line above the knobs explains it (e.g. vowel for the choir, buzz for the tanpura, bow pressure for strings). |
| **Detune** | Spreads the unison voices apart for a thicker, chorused sound. |
| **Width** | Stereo width. |
| **Pluck rate** | Tanpura only: how often the strings are plucked. |
| **Unison voices** | How many slightly detuned copies of each chord tone, 1 to 7. |

<br clear="right">

### Harmony

<img src="guide/drone-2.jpg" align="right" width="300" alt="Harmony and movement">

| Control | What it does |
|---|---|
| **Chord** | 16 chords: from a single root with a low octave, fifths and octaves, sus chords, triads and 7ths, to quartal stacks and clusters. *Scale triad* and *Scale 7th chord* are built from the current scale. |
| **Voicing** | How the notes are spread: *Close*, *Open*, *Drop* or *Wide* (fanned over three octaves). |
| **Octave** | How low the drone sits, 0 to 5. |
| **Progression** | Lets the chord move: *Static*, *I – IV*, *I – V*, *I – V – vi – IV*, *I – vi – IV – V*, *Stepping down*, *Climbing*, *Pedal*, or *Wander* (random). |
| **Changes** | When the chord changes: every half cycle, every unison, every 2 or every 4 unisons. Changes land exactly on the pendulums' unisons. |
| **Glide** | How slowly the drone slides into a new chord. |

**Sounding** shows the notes the drone is playing right now.

### Tone & motion

| Control | What it does |
|---|---|
| **Filter** | Low-pass, band-pass, high-pass or notch filter on the whole drone. |
| **LFO shape** | The shape of the slow movement applied to the filter: sine, triangle, random drift or random steps. |
| **Cutoff** and **Resonance** | Filter frequency and emphasis. |
| **LFO depth** and **LFO rate** | How much, and how fast, the filter moves. |
| **Sync swell** | Opens the drone up as the pendulums come back into unison, so the climax of each cycle blooms. |

**Tremolo, pan and pitch drift** (click to open) adds **Tremolo** and **Trem rate** (volume pulsing),
**Pan drift** and **Pan rate** (slow movement across the stereo field) and **Pitch drift** (gentle, tape-like wobble).

### Layers & effects

| Knob | What it does |
|---|---|
| **Sub** | A sine an octave below, for weight. |
| **Shimmer** | A bright halo of octaves and fifths above every chord tone. It sits above the filter, so even a dark drone can sparkle. |
| **Air** and **Air tone** | Breathy noise, and how bright it is. Like Shimmer, it sits above the filter. |
| **Drive** | Warm saturation. |
| **Chorus** | Thickens and widens. |
| **Duck** | Dips the drone each time a pendulum note plays, so the notes stand out. |

<br clear="right">

### Your sample (drone)

<img src="guide/drone-3.jpg" align="right" width="300" alt="Drone sample">

Turn any recording into a drone: a sung note, a field recording, rain, an instrument. Files up to 5 minutes long work.

- **Load drone sample…** opens a file picker, or type a path and press **Load**. You can also drop a file on the window after choosing *Drone* under Settings → Audio → *Dropped audio files go to*.
- **Region:** the waveform works like the instrument sample editor. Drag the handles to choose which part of the file the drone uses, drag the middle to slide it, double-click to keep everything. The tinted band shows where grains or the loop are currently playing from.
- **Gain**, **Low cut** (removes rumble and handling noise) and **High cut** (softens hiss) clean up the recording.

Two ways to play it:

- **Granular cloud** sprays many tiny overlapping pieces ("grains") of the sound:
  **Grain** (length of each piece), **Density** (grains per second), **Position** (where in the region they come from),
  **Scan** (moves the position slowly through the file), **Spray** (randomizes the position),
  **Jitter** (random pitch per grain) and **Reverse** (share of grains played backwards).
- **Crossfaded loop** repeats one part of the sound seamlessly: **Start**, **Length** and **Crossfade**.

**Follow the chord** pitches the sample to the drone's chord. Turn it off for unpitched sounds like rain or ocean, which then play at their own pitch.
**Sample root** is the note the recording sounds at; **Use detected** applies the detected note.

If another source is selected, **Layer** blends the sample underneath it, and **Use as the main source** switches the drone to the sample.

<br clear="right">

---

## Visuals

<img src="guide/visuals.jpg" align="right" width="300" alt="Visuals tab">

### Visual

30 ways to show the pendulums. Every tile is a live preview with your current colors. `←` and `→` step through them.

| Visual | What you see |
|---|---|
| Nested pendulums | Pendulums hanging from one pivot, longest outside. |
| Pendulum row (3D) | A real pendulum-wave machine: frame, strings of different lengths, floor and reflections. The camera sways gently. |
| Top-down snake | Looking down on the row; the bobs form a moving snake. |
| Metronomes | A grid of metronomes, each with its weight on a swinging arm. |
| Concentric arcs | Each pendulum swings along its own arc. |
| Orbits, Galaxy, Atom orbits | Pendulums become planets, stars or electrons circling a center. |
| Globe (3D) | Balls orbiting a glass globe. |
| Torus knot (3D) | Each pendulum circles the tube of a glass ring. In unison they form a flat hoop; as they drift, the hoop winds into a knot. |
| Tunnel (3D) | Flying through a tunnel of rings. |
| Lissajous rings, Spirograph, Harmonograph | Pendulums trace looping figures, like the drawing machines. |
| String art | A thread from every peg to its pendulum on the rim. The threads form a star in unison, then bloom into hearts and many-pointed roses. |
| Mandala | Mirrored arms of pendulums with lace between them, perfectly symmetric. *Sides / symmetry* sets the number of sectors. |
| Flower pulse | One petal per pendulum, growing and shrinking with its swing. |
| Sunburst | A sun whose rays stretch and shrink with each pendulum. |
| Ribbon wave | A ribbon threaded through all the balls. |
| Double helix (3D) | Each pendulum is a rung of a twisted ladder. It lies flat in unison and winds tighter as the pendulums drift. |
| Ridgelines | Stacked mountain lines; each pendulum is a peak travelling along its ridge. |
| Aurora curtains | The pendulums lift and lower a curtain of northern lights above a still lake. |
| Cymatics | Every pendulum sends waves into a round pool. The bright lines are where the surface stands still: rings in unison, spirals and mazes in between. |
| Ripples | A pond seen from the bank. Each pendulum is a drop that hops and lands with a ripple. |
| Note highway (3D) | The music written out ahead of time: upcoming notes fly toward you and flash at the line. The next unison arrives as a wall of light. |
| Bouncing balls | Balls bouncing on a glossy floor. |
| Plucked strings | Strings that vibrate when they're hit. |
| Equalizer bars | A spectrum-style bar for each pendulum. |
| Stained glass | A round window where each pane belongs to one pendulum and lights up when it plays. The panes shear and reshape as the pendulums drift. |
| Fireflies | Fireflies over a night meadow that glow when they sing. |

<br clear="right">

### Color

<img src="guide/visuals-2.jpg" align="right" width="300" alt="Color and background">

- **Palette:** 22 color schemes, each shown as a swatch: Aurora, Sunset, Ocean, Neon, Ember, Forest, Pastel, Vaporwave, Rainbow, Moonlight, Gold leaf, Monochrome, Synthwave, Glacier, Candy, Jungle, Cosmic, Sakura, Matrix, Fire & ice, Coral reef and Twilight. `P` steps through them.
- **Color mode** decides how the palette is applied: *By pendulum*, *By pitch*, *By swing phase*, *Shifting with cycle*, *Rainbow drift*, or *Converge at unison* (colors gather to one as the pendulums realign).

### Background

Ten backdrops, each previewed: Gradient, Deep black, Radial glow, Starfield, Nebula, Aurora, Synthwave sun, Bokeh, Contour waves and Polar grid. `B` steps through them.

| Knob | What it does |
|---|---|
| **Motion** | How fast the background drifts and twinkles. |
| **Dust** | Floating specks of light. |
| **Vignette** | Darkens the edges to draw the eye to the middle. |
| **Audio react** | Makes the glows pulse with the music. |

<br clear="right">

### Balls

<img src="guide/visuals-3.jpg" align="right" width="300" alt="Balls and trails">

- **Shape:** ten tiles: circle, ring, star, spark, diamond, square, triangle, hexagon, flower and heart.
- **Style:** *Glow*, *Gradient*, *Glass orb*, *Outline*, *Neon* or *Plasma*.
- **Size**, **Glow** (halo strength), **Flash** (how long a ball lights up after it plays) and **Spin** (shapes rotate with the swing).

### Trails

The path each ball leaves behind: *Line*, *Ribbon*, *Comet*, *Beads*, *Rainbow* or *Smoke*.
**Length** sets how long the trail is (1 = one full swing of the fastest pendulum). **Swing** is the same swing width as on the Motion tab.

<br clear="right">

### Effects

<img src="guide/visuals-4.jpg" align="right" width="300" alt="Effects, camera and display">

| Control | What it does |
|---|---|
| **Sparkles** | A burst of sparks on every note. |
| **Lifetime** | How long sparks last. |
| **Gravity** | Which way sparks drift. Negative values float upward like embers. |
| **Shockwave** | A ring that expands from each hit. |
| **Flares** | Star-shaped lens flares on hits. |
| **Unison burst** | Light gathers as the pendulums converge, then rings and slow light rays break out at unison. |
| **Connections** | Lines between the balls: *Neighbor thread*, *Closed loop*, *Constellation*, *Spokes to center*, or *Sync web* (appears as the pendulums line up). **Strength** sets how visible they are. |

### Camera

| Control | What it does |
|---|---|
| **Zoom** | Moves closer or further away. |
| **Breathe** | Eases the camera closer as the pendulums align. |
| **Rotate** | Turns the whole picture. |
| **Spin** | Keeps the picture turning slowly. Off in Calm mode. |
| **Kaleidoscope** | Repeats the picture around the center, 2 to 12 times. **Mirror alternate copies** flips every other copy for a true kaleidoscope. |
| **Sides / symmetry** | For *Mandala* only: the number of mirrored sectors. |

### Display

- **At each unison** can change something automatically every time the pendulums realign: *Next visual*, *Random visual*, *Shuffle whole look* or *Next palette*. Leave it *Off* to keep the look.
- **Guides** shows the arcs, walls, frames and tracks behind the balls.
- **Note labels** writes each pendulum's note next to it.

<br clear="right">

---

## Settings

<img src="guide/settings.jpg" align="right" width="300" alt="Streamer mode">

### Streamer mode

For long sessions, streams and installations: the look changes by itself every few minutes with a slow
crossfade, while the music carries on untouched. Only visual settings change (visual, palette, background,
balls, trails, effects and camera). The instrument, drone, scale, tempo and effects stay exactly as they are,
so what you hear never jumps.

| Control | What it does |
|---|---|
| **Switch** (card header) | Turns streamer mode on and off. The countdown starts fresh when you switch it on. |
| **Change every** | Time between looks, from 1 minute to 2 hours. The chips jump to common values. The timer only runs while the music plays. |
| **Next look from** | *Scene looks, in order* steps through the factory scenes' looks. *Scene looks, shuffled* plays them in a new random order each round with no repeats. *Your presets' looks* steps through your saved presets (or the factory scenes if you have none). *Next visual only* keeps your colors and effects and moves to the next visual. *Random looks* shuffles a fresh look every time. |
| **Crossfade** | How long one look takes to melt into the next, from half a second to 30 seconds. |
| **Wait for the next unison** | Holds each change until the pendulums realign, so the new look arrives on the musical high point. This can add up to one cycle to the wait. |
| **Next look now** | Crossfades to the next look right away. `N` does the same, also when streamer mode is off. |

While streamer mode is on, the transport bar shows *next look in m:ss* next to the unison countdown.
For a clean picture, press `H`: the controls fade away, and in clean view the mouse pointer hides as well once the mouse rests.

<br clear="right">

<img src="guide/settings-2.jpg" align="right" width="300" alt="Display and audio">

### Display

| Control | What it does |
|---|---|
| **Interface size** | 90%, 100%, 115% or 130%. Useful on large or high-resolution screens. |
| **Calm mode** | Softer hit flashes, no full-screen flash at unison, no light rays, and no camera spin, sway or breathing. Recommended if you're sensitive to flashing light. |
| **Launch intro** | The short logo animation when the app starts. |
| **Logo in clean view** | A faint logo in the corner while the controls are hidden. |
| **Stats overlay** | Frame rate, active voices and audio latency in the corner. |

### Audio

- Shows your output device, sample rate and latency. Latency is measured and compensated automatically so the picture matches the sound.
- If no audio device is available, a warning explains what to check. The visuals keep running.
- **Picture offset** nudges the visuals earlier or later by up to 200 ms, if they still look early or late on your system (for example with Bluetooth headphones).
- **Dropped audio files go to** decides whether a file dropped on the window becomes the **Instrument** sample or the **Drone** sample.
- **Silence all notes** stops every ringing note immediately.

<br clear="right">

<img src="guide/settings-3.jpg" align="right" width="300" alt="Keyboard and About">

### Keyboard

A reference card of every shortcut (also listed [below](#keyboard-and-mouse)).

### About

The app version and a link to the project page. Clicking the logo at the top of the rail opens the same information.

<br clear="right">

---

## Keyboard and mouse

| Key | Action |
|---|---|
| `Space` | Play / pause |
| `R` | Restart in sync |
| `H` | Hide / show the controls |
| `F` or `F11` | Fullscreen (`Esc` leaves fullscreen, or brings back hidden controls) |
| `1` – `6` | Scenes, Motion, Sound, Drone, Visuals, Settings |
| `←` / `→` | Previous / next visual |
| `P` | Next palette |
| `B` | Next background |
| `L` | Shuffle the look |
| `N` | Next look (crossfades like streamer mode) |
| `Tab` | Move between controls |
| Arrow keys on a focused knob | Adjust it (`Shift` for fine steps, `PageUp`/`PageDown` for big steps) |

Shortcuts are paused while a text box or another control has keyboard focus. Click the canvas to hand the keys back to the shortcuts.

| Mouse | Action |
|---|---|
| Click a ball | Mute or unmute that pendulum |
| Double-click the canvas | Hide / show the controls |
| Double-click a knob | Reset it to its default |
| Drop an audio file on the window | Load it as the instrument or drone sample |
| Drop a `.json` file on the window | Load it as a preset |

---

## Files, presets and the command line

**Where things are kept**

| | Linux | Windows |
|---|---|---|
| Presets | `~/.config/pendulum-drift/presets` | `%APPDATA%\pendulum-drift\presets` |
| Last session | `~/.config/pendulum-drift/session_v2.json` | `%APPDATA%\pendulum-drift\session_v2.json` |

The app saves your current setup a couple of seconds after each change and restores it on the next launch.
Presets are plain JSON files, so you can share them. A preset that uses your own sample stores the file's path,
so share the audio file along with it.

**Command line**

```
pendulum-drift [--preset FILE.json | --scene NAME]
pendulum-drift --render OUT.wav [--seconds N] [--preset FILE.json | --scene NAME]
               [--instrument NAME] [--sample FILE] [--drone-preset NAME] [--drone-sample FILE]
pendulum-drift --export-samples DIR
pendulum-drift --list-instruments
```

- `--scene "crystal globe"` or `--preset file.json` starts the app with that setup.
- `--render out.wav` renders audio without opening a window. Add `--seconds`, a scene or preset, an instrument, a sample, a drone preset or a drone sample as needed.
- `--export-samples DIR` writes one dry WAV per built-in instrument.
- `--list-instruments` prints the instrument names to use with `--instrument`.

---

## Recipes

**A calm piece to fall asleep to.** Load *Temple bowls* or *Aurora strings*. On Motion, set Tempo to 2 and
Collisions to *Left wall*. On Sound, raise Reverb Mix. Turn on **Calm mode** in Settings, hide the controls (`H`) and go fullscreen (`F`).

**The classic demonstration.** Load *Classic pendulum wave*: 15 pendulums, 51 swings per cycle, realigning every minute, shown on a 3D frame.

**Your voice as an instrument.** Record yourself singing one note. On Sound choose *Your sample* and load it. Trim off the breath at the start, set a short Fade in,
turn on **Loop** with a 150 ms Crossfade, and raise **Sustain** to about 60% in the envelope. Pick a pentatonic scale.

**Drums from a recording.** Load a short hit (a knock, a clap, a pot lid). Turn **Follow notes** off so every hit has the same pitch,
and set Collisions to *Left wall*. Use Note order *Shuffled* and lower **Chance** for a looser groove.

**Rain under the music.** On Drone, load a rain recording, choose **Granular cloud**, turn **Follow the chord** off,
set **Low cut** around 120 Hz, and raise **Spray** and **Density**.

**Always something new.** On Visuals → Display, set *At each unison* to *Shuffle whole look*. Every cycle gets a fresh look while the music carries on.

**An all-night stream.** Pick a scene you like the sound of. In Settings, turn on **Streamer mode**, set **Change every** to 15 minutes and **Next look from** to *Scene looks, shuffled*, and turn on **Wait for the next unison**. Press `F` for fullscreen and `H` for clean view. The music stays the same all night while the picture keeps changing.

**Share an excerpt.** On Scenes → Export audio, press **One cycle**, then **Export WAV…**.

---

## Troubleshooting

- **No sound.** Make sure an output device exists and is selected in your system. On Arch Linux, install `pipewire-alsa` (or `pulseaudio-alsa`). The Settings → Audio card shows what the app found.
- **The visuals look early or late compared to the sound.** Adjust **Picture offset** in Settings → Audio. Bluetooth headphones usually need a positive offset.
- **A sample sounds out of tune.** Check **Root note** in the sample editor, or press **Use** next to the detected note.
- **A looped sample doesn't loop.** Raise **Sustain** in the envelope; with 0% sustain the note fades away before the loop repeats.
- **Clicks at the start or end of a sample.** Raise **Fade in** or **Fade out** a little.
- **File dialogs don't open on Linux.** Install `xdg-desktop-portal` plus `xdg-desktop-portal-gtk` or `-kde`. You can always type a path or drop the file on the window instead.
- **Everything is too small or too big.** Change **Interface size** in Settings.
- **The app runs slowly.** Reduce the number of pendulums, Kaleidoscope copies, trail length or sparkles, and lower **Max voices** under Sound → Tone → More.
- **Force X11 on Wayland:** `WAYLAND_DISPLAY= pendulum-drift`.

Still stuck? [Open an issue](https://github.com/d3isui/pendulum-drift/issues).
