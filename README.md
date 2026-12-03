<p align="center">
  <img src="assets/branding/banner.png" alt="Pendulum Drift — a generative ambient music machine" width="100%">
</p>

<p align="center">
  <a href="https://github.com/d3isui/pendulum-drift/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/d3isui/pendulum-drift?style=flat-square&color=46b4ff&labelColor=0e1830"></a>
  <a href="https://github.com/d3isui/pendulum-drift/actions/workflows/build.yml"><img alt="Build" src="https://img.shields.io/github/actions/workflow/status/d3isui/pendulum-drift/build.yml?style=flat-square&labelColor=0e1830"></a>
  <img alt="Linux | Windows" src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows-3df5c8?style=flat-square&labelColor=0e1830">
  <img alt="Rust" src="https://img.shields.io/badge/made%20with-Rust-a77bff?style=flat-square&labelColor=0e1830">
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-c9d6ea?style=flat-square&labelColor=0e1830"></a>
</p>

**Pendulum Drift** is a standalone generative music machine built on the pendulum wave.
A row of pendulums starts swinging together. Each swings a little faster than the one before, so they
drift apart into waves, spirals and apparent chaos, then slowly fall back into perfect unison. Every
time a pendulum reaches a wall it plays a note. The result is music that phases in and out of order,
with visuals locked to the sound down to the sample.

It runs natively on **Linux** and **Windows**. It's a single binary with no
runtime, plugins or web view.

<p align="center">
  <img src="docs/hero-synthwave.png" width="49%" alt="Synthwave tunnel scene">
  <img src="docs/hero-arcs.png" width="49%" alt="Lucid arcs scene">
</p>

## Highlights

- **Sound and image from one clock.** The audio engine computes every collision to the exact sample. The visuals evaluate the same formula, so a ball lights up the moment its note sounds. Output latency is measured and compensated automatically.
- **53 synthesized instruments.** Bells, mallets, glass, wood, pipes, bouncing ball bearings, spinning coins, blown bottles, bowed saws, plucked strings and more. Most are built with modal synthesis (a bank of tuned resonators struck, bounced, rubbed or blown). You can also load your own sample and edit it in place: trim it on the waveform, fade, reverse, loop, tune and filter it.
- **A full drone engine.** 14 sources (choir formants, tanpura, bowed strings, wind, FM, organ…), chords and progressions that change on each unison, filter and LFOs, layers and effects. It can also make **granular clouds or seamless loops from any audio file**.
- **28 visual presets × 22 palettes**, from a 3D pendulum-wave machine to aurora curtains, ridgelines and a harmonograph, with sparkles, shockwaves, comet trails, 10 ball shapes, starfields, nebulae, synthwave suns, kaleidoscope and camera motion.
- **A calm, full-screen interface.** The visuals fill the window; controls live in a glass sidebar with live previews of every scene, visual, palette and background, and a floating transport that fades away when you stop moving the mouse.
- **32 factory scenes**, a *Surprise me* randomizer, presets, offline WAV export, and an exportable sample pack.

## Download

Grab the latest build from **[Releases](https://github.com/d3isui/pendulum-drift/releases/latest)**:

| Platform | File | Notes |
|---|---|---|
| Linux x86_64 | `pendulum-drift-…-linux-x86_64.tar.gz` | Extract and run `./pendulum-drift`. Optional: `./install-local.sh` adds a menu entry. Needs `alsa-lib` (route it through PipeWire with `pipewire-alsa`). |
| Windows x86_64 | `pendulum-drift-…-windows-x86_64.zip` | Extract and run `pendulum-drift.exe`. No installer or dependencies. |
| Sample pack | `pendulum-drift-samples.zip` | All 53 instruments as dry 24-bit one-shot WAVs. |
| Demos | `instrument-tour.mp3`, `drone-tour.mp3`, `classic-pendulum-wave.mp3` | Have a listen before installing. |

### Arch Linux package

```bash
git clone https://github.com/d3isui/pendulum-drift && cd pendulum-drift/packaging/arch
./make-tarball.sh && makepkg -si
```

### Build from source

```bash
# Arch
sudo pacman -S --needed rust alsa-lib pkgconf
# Debian / Ubuntu
sudo apt install cargo libasound2-dev pkg-config

cargo build --release
./target/release/pendulum-drift
```

On Windows, install Rust from <https://rustup.rs> and run `cargo build --release`.

## Getting started

1. Pick a scene from the **Scenes** tab on the left. Every tile is a live preview. *Classic pendulum wave*, *Crystal globe* and *Porch wind chimes* are good first stops.
2. Watch the bar at the bottom. It counts down to the next **unison**, when every pendulum realigns.
3. Work down the tabs: **Motion** (pendulums, tempo, scale), **Sound** (instrument, envelope, reverb), **Drone**, then **Visuals**.
4. Press **H** (or double-click the canvas) to hide the controls and **F** for fullscreen. Then leave it running.

Sensitive to flashing light? Turn on **Calm mode** in Settings: it softens hit flashes and removes the full-screen flash and camera motion. Settings also has an interface-size option.

Default tempo is slow on purpose: 4 swings per minute, with a full drift-apart-and-return about every six minutes.

### Keyboard

| Key | Action | Key | Action |
|---|---|---|---|
| `Space` | play / pause | `←` `→` | previous / next visual |
| `R` | restart in sync | `P` | next palette |
| `H` | hide / show controls | `B` | next background |
| `F` / `F11` | fullscreen (`Esc` leaves) | `L` | shuffle the look |
| `1`–`6` | switch sidebar tab | `Tab` | move between controls |

Knobs: drag up or right to increase. Hold `Shift` for fine control, and double-click to reset. A focused knob also follows the arrow keys and `PageUp`/`PageDown`.
Click a ball on the canvas to mute that pendulum.
Drop an audio file on the window to use it as the instrument or drone. Drop a `.json` file to load a preset.

![Main window](docs/screenshot-main.png)

## Features in depth

<details>
<summary><b>Motion &amp; timing</b></summary>

- 1–64 pendulums. Set the swings per cycle for the slowest one, and a *spread* (how many more each next pendulum makes; 1 is the classic wave).
- Tempo from 0.5 to 120 swings per minute. The app shows the length of a full cycle.
- Collision modes: both walls, left wall, right wall, center crossing, or walls + center.
- Note probability, velocity humanize and velocity tilt. These are deterministic, so the visuals know which hits sound and how loudly.
- Mute any pendulum by clicking its ball.
</details>

<details>
<summary><b>Instruments (53)</b></summary>

| Family | Instruments |
|---|---|
| Keys &amp; mallets | sine bell, kalimba, marimba, vibraphone, glockenspiel, electric piano, celesta, toy piano, music box |
| Bells &amp; metal | wind chimes, tubular bell, church bell, gong, gamelan bonang, crotales, cowbell, tin can, steel pan, handpan, steel tongue drum, singing bowl |
| Glass | crystal glass, bottle tapped with a spoon, ice cubes in a glass, rubbed wine glass |
| Wood &amp; pipes | PVC pipe slap, boomwhacker, bamboo chimes, woodblock, slit log drum, guiro |
| Bouncing &amp; rattling | ball bearing on steel, marble in a glass bowl, ping-pong ball, spinning coin, water drop |
| Blown &amp; bowed | blown glass bottle, ocarina, pan flute, soft flute, aeolian wind pipe, bowed singing bowl, musical saw, waterphone |
| Plucked &amp; twangy | harp, koto, pizzicato, rubber band, ruler twanged on a desk, jaw harp |
| Synth | soft pad, chip pulse, theremin |

Most of these use **modal synthesis**: up to 12 resonators tuned to an object's vibration modes, set ringing by a
mallet, a bouncing impulse train, a random cluster of strikes, or continuous breath or friction noise. Higher notes ring
shorter, like real objects, and harder hits sound brighter.

Each note has a full ADSR envelope, note length, brightness, stereo width and panning (spread, follow the collision side, or centered),
plus 26 scales, 12-TET or just intonation, and an adjustable A4 reference.

**Your own sample:** WAV, FLAC, MP3, OGG or AIFF. Leading silence is trimmed so the attack lands on the collision, and the pitch is auto-detected. The built-in editor lets you:
- **Trim** by dragging the start and end handles on the waveform (or type exact times), and slide the kept region around.
- **Shape** it with fade in and fade out, **reverse** it, or **loop** the region with a smooth crossfade while notes are held.
- Set **gain** and **fine tune**, or turn off **Follow notes** so every hit plays at the sample's own pitch (good for drums and textures).
- **Filter** it with a low-pass, high-pass or band-pass filter with resonance, plus an envelope amount that sweeps the cutoff with each note. A response curve shows what the filter does.
- **Audition** the result with a playhead running across the waveform.

![Sample editor](docs/sample-editor.png)
</details>

<details>
<summary><b>Drone</b></summary>

- **Sources:** warm saws, pure sines, organ drawbars, shimmer, supersaw, hollow PWM pulse, formant choir (vowel morph), string ensemble, glass harmonics, FM bell pad, whistling wind, tanpura (with jawari buzz), bowed strings, or **your sample**. A *Character* knob takes on a meaning that suits each source.
- **Samples as drones:** a **granular cloud** (grain size, density, position, scan, spray, pitch jitter, reverse) or a **crossfaded loop** (start, length, crossfade). Pitched material follows the chord, and unpitched textures (rain, ocean) can stay at their own pitch. A sample can also be layered under any synth source. Drone samples get the same waveform trim, plus gain, low cut and high cut for cleaning up field recordings.
- **Harmony:** 16 chords, 4 voicings, and 9 progressions that change exactly at the pendulums' unisons, with adjustable glide.
- **Movement:** multimode filter with resonance, an LFO (sine, triangle, random drift, random steps), sync swell, tremolo, auto-pan and tape-style pitch drift.
- **Layers &amp; FX:** sub, shimmer octaves, air noise, drive, chorus, ducking under the notes, and a separate reverb send.
- 17 drone presets.
</details>

<details>
<summary><b>Visuals</b></summary>

![Visual presets](docs/visual-presets.jpg)

- **28 presets:** nested pendulums, pendulum row (3D, with frame, floor and reflections), top-down snake, concentric arcs, orbits, galaxy, bouncing balls, note rain, ripples, flower, Lissajous rings, double helix, polygon paths, metronomes, ribbon wave, mandala, clockwork, spirograph, plucked strings, tunnel flight, globe, equalizer, sunburst, fireflies, atom orbits, harmonograph, ridgelines, aurora curtains.
- **Balls:** 10 shapes × 6 styles (glow, gradient, glass orb, outline, neon, plasma).
- **Trails:** line, ribbon, comet, beads, rainbow, smoke.
- **Hit effects:** sparkle bursts with gravity, shockwave rings, star flares. Light gathers as the pendulums converge, and every unison breaks into rings and slow light rays.
- **Connections:** neighbor thread, loop, constellation, spokes, and a sync web that appears as the pendulums converge.
- **Backgrounds:** starfield, nebula, aurora, synthwave sun, bokeh, contour waves, polar grid, plus dust, vignette and audio-reactive glow.
- **Camera:** zoom, breathe, rotate, auto-rotate, and a 1–12× kaleidoscope with mirroring.
- Optionally change the visual, the palette or the whole look at every unison.

![Showcase scenes](docs/showcase-scenes.jpg)
</details>

## Command line

```bash
pendulum-drift --scene "crystal globe"                   # start with a factory scene
pendulum-drift --preset my-scene.json                    # start with a saved preset
pendulum-drift --render out.wav --seconds 360            # render audio without a window
pendulum-drift --render out.wav --instrument "wind chimes" --drone-preset "ghost choir"
pendulum-drift --render out.wav --drone-preset granular --drone-sample field-recording.wav
pendulum-drift --export-samples ./samples                # one dry WAV per instrument
```

Presets live in `~/.config/pendulum-drift/presets` (Linux) and `%APPDATA%\pendulum-drift\presets` (Windows).

## How it works

There is one master clock `u`, measured in sync cycles. Pendulum *i* completes `swings + spread·i` whole
oscillations per cycle, so its phase is `p = (swings + spread·i) · u`. Because every pendulum makes a whole number of
swings per cycle, they all realign whenever `u` is a whole number, and in between they drift apart.

A collision happens whenever `p` crosses a wall (or the center). The engine finds each crossing to the exact
sample inside the audio buffer. The renderer evaluates the same `p` for the frame on screen, using the audio
thread's clock and the moment that buffer reaches your speakers. Hit probability and velocity come from a hash of
(pendulum, hit number), so even the random parts agree between what you hear and what you see. Sparkles,
shockwaves and ripples are pure functions of "time since hit". Nothing is simulated frame to frame, so it
never drifts out of sync.

## Troubleshooting

- **No sound:** make sure an output device exists. On Arch, install `pipewire-alsa` (or `pulseaudio-alsa`).
- **File dialogs don't open on Linux:** install `xdg-desktop-portal` plus `-gtk` or `-kde`. You can also type a path or drag and drop files instead.
- **Visuals feel early or late:** use *Visual → atmosphere & camera → A/V offset*.
- **Force X11 on Wayland:** `WAYLAND_DISPLAY= pendulum-drift`.

## Project layout

```
src/
  main.rs         entry point and command line
  app.rs          app state, presets, file dialogs, drawing clock
  shell.rs        window layout: canvas, sidebar, transport, overlays
  tabs.rs         the six sidebar tabs
  theme.rs        design tokens: colors, type, spacing, widget styles
  ui_kit.rs       cards, knobs, switches, chips, segmented controls
  icons.rs        vector icon set
  engine.rs       pendulum clock, sample-accurate triggers, voices, FX chain
  instruments.rs  instrument recipes, modal resonator bank, polyphonic voice
  drone.rs        drone engine (oscillators, resonators, strings, granular)
  dsp.rs          oscillators, envelopes, filters, reverb, delay, limiter
  visuals.rs      visual presets, palettes, effects, backgrounds
  gfx.rs          batched anti-aliased mesh renderer with additive glow
  brand.rs        the logo, drawn as vectors
  params.rs       every parameter, scale and the shared trigger math
  scenes.rs       factory scenes, drone presets, randomizers
  sample.rs       audio file decoding and pitch detection
tools/brand.py         regenerates the logo, icons and README art
tools/render-demos.sh  renders the sample pack and demo MP3s for releases
packaging/        Arch PKGBUILD, desktop entry, local installer
```

## Releasing

Bump `version` in `Cargo.toml`, add a section to `CHANGELOG.md` (and optionally `docs/release-notes/vX.Y.Z.md`), and push to `main`.
The release workflow notices the new version, builds Linux and Windows, renders the sample pack and demo audio
(`tools/render-demos.sh`), and publishes a tagged release.

## Contributing

Issues and pull requests are welcome. `cargo test --release` runs the sync, instrument, drone and frame-time tests.
To change the logo, edit `tools/brand.py` (the geometry is mirrored in `src/brand.rs`) and run `python3 tools/brand.py`.

## License

MIT. See [LICENSE](LICENSE).
The wordmark is set in Ubuntu Light (Ubuntu Font Licence), the typeface egui ships with.
Built with [egui/eframe](https://github.com/emilk/egui), [cpal](https://github.com/RustAudio/cpal),
[symphonia](https://github.com/pdeljanov/Symphonia), [rfd](https://github.com/PolyMeilex/rfd) and [hound](https://github.com/ruuda/hound).
