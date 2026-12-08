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

<p align="center">
  <a href="https://github.com/d3isui/pendulum-drift/releases/latest"><b>Download</b></a> ·
  <a href="docs/GUIDE.md"><b>User guide</b></a> ·
  <a href="CHANGELOG.md"><b>What's new</b></a>
</p>

**Pendulum Drift** is a generative music machine built on the pendulum wave.
A row of pendulums starts swinging together. Each swings a little faster than the one before, so they
drift apart into waves, spirals and apparent chaos, then slowly fall back into perfect unison. Every
time a pendulum reaches a wall it plays a note. The result is music that phases in and out of order,
with visuals locked to the sound down to the sample.

It runs natively on **Linux** and **Windows**. It's a single binary with no runtime, plugins or web view.

<p align="center">
  <img src="docs/hero-glass.jpg" width="49%" alt="Stained glass choir">
  <img src="docs/hero-highway.jpg" width="49%" alt="Felt piano highway">
</p>

## Highlights

- **Sound and image from one clock.** Every collision is computed to the exact audio sample, and the visuals evaluate the same formula, so a ball lights up the moment its note sounds.
- **55 instruments, or your own sound.** Felt piano, choir voices, hammered dulcimer, bells, glass, wind chimes, blown bottles, ball bearings on steel, bowed saws and more. Load your own sample and trim, loop, tune and filter it on the waveform.
- **A full drone engine.** 14 sources and 19 presets, from singing bowls to deep space, with chords that change at every unison and granular clouds or seamless loops made from any audio file.
- **30 visuals × 22 palettes.** Living stained glass, a cymatics pool, a 3D note highway, string art, a torus knot, a pendulum-wave machine, aurora curtains and more, with sparkles, trails, kaleidoscope and camera motion.
- **Made for watching.** The visuals fill the window, controls live in a sidebar with live previews, and everything fades away when you stop moving the mouse. Calm mode is there for anyone sensitive to flashing light.
- **Streamer mode.** A new look every 1 to 120 minutes with a slow crossfade, while the music carries on untouched.
- **37 ready-made scenes**, a *Surprise me* button, presets, and WAV export.

![Pendulum Drift main window](docs/screenshot-main.jpg)

## Download

Get the latest build from **[Releases](https://github.com/d3isui/pendulum-drift/releases/latest)**:

| Platform | File | Notes |
|---|---|---|
| Linux x86_64 | `pendulum-drift-…-linux-x86_64.tar.gz` | Extract and run `./pendulum-drift`. `./install-local.sh` adds a menu entry. Needs `alsa-lib` (`pipewire-alsa` recommended). |
| Windows x86_64 | `pendulum-drift-…-windows-x86_64.zip` | Extract and run `pendulum-drift.exe`. No installer needed. |
| Sample pack | `pendulum-drift-samples.zip` | All 55 instruments as dry 24-bit one-shot WAVs. |
| Demos | `instrument-tour.mp3`, `drone-tour.mp3`, `classic-pendulum-wave.mp3` | Listen before you install. |

<details>
<summary><b>Arch package or build from source</b></summary>

```bash
# Arch package
git clone https://github.com/d3isui/pendulum-drift && cd pendulum-drift/packaging/arch
./make-tarball.sh && makepkg -si

# From source (Arch / Debian-Ubuntu dependencies)
sudo pacman -S --needed rust alsa-lib pkgconf
sudo apt install cargo libasound2-dev pkg-config
cargo build --release && ./target/release/pendulum-drift
```

On Windows, install Rust from <https://rustup.rs> and run `cargo build --release`.
</details>

## Quick start

1. Open the **Scenes** tab and click a tile. *Stained glass choir*, *Felt piano highway* and *Classic pendulum wave* are good first stops.
2. Watch the bar at the bottom: it counts down to the next **unison**, when every pendulum realigns.
3. Explore the tabs on the left: **Motion**, **Sound**, **Drone**, **Visuals**, **Settings**.
4. Press **H** to hide the controls and **F** for fullscreen. Then let it run.

The default tempo is slow on purpose: 4 swings per minute, with a full drift-apart-and-return about every six minutes.

| Key | Action | Key | Action |
|---|---|---|---|
| `Space` | play / pause | `←` `→` | previous / next visual |
| `R` | restart in sync | `P` / `B` | next palette / background |
| `H` | hide / show controls | `L` | shuffle the look |
| `F` / `F11` | fullscreen | `1`–`6` | switch tab |
| `N` | next look (streamer mode) | | |

**[Read the user guide →](docs/GUIDE.md)** It walks through every control, tab by tab.

## Scenes

![Scene showcase](docs/showcase-scenes.jpg)

<details>
<summary><b>All 30 visual presets</b></summary>

![Visual presets](docs/visual-presets.jpg)
</details>

## Command line

```bash
pendulum-drift --scene "crystal globe"                   # start with a factory scene
pendulum-drift --preset my-scene.json                    # start with a saved preset
pendulum-drift --render out.wav --seconds 360            # render audio without a window
pendulum-drift --render out.wav --instrument "wind chimes" --drone-preset "ghost choir"
pendulum-drift --export-samples ./samples                # one dry WAV per instrument
pendulum-drift --list-instruments
```

## How it works

There is one master clock `u`, measured in sync cycles. Pendulum *i* completes `swings + spread·i` whole
oscillations per cycle, so its phase is `p = (swings + spread·i) · u`. Because every pendulum makes a whole number of
swings per cycle, they all realign whenever `u` is a whole number, and drift apart in between.

A collision happens whenever `p` crosses a wall (or the center). The engine finds each crossing to the exact
sample inside the audio buffer. The renderer evaluates the same `p` for the frame on screen, using the audio
clock and the moment that buffer reaches your speakers. Hit probability and velocity come from a hash of
(pendulum, hit number), so even the random parts agree between what you hear and what you see. Nothing is
simulated frame to frame, so picture and sound never drift apart.

## Development

<details>
<summary><b>Project layout, releasing and contributing</b></summary>

```
src/
  main.rs         entry point and command line
  app.rs          app state, presets, file dialogs, drawing clock
  shell.rs        window layout: canvas, sidebar, transport, overlays
  tabs.rs         the six sidebar tabs
  theme.rs        design tokens: colors, type, spacing, widget styles
  ui_kit.rs       cards, knobs, switches, chips, waveform editor
  icons.rs        vector icon set
  engine.rs       pendulum clock, sample-accurate triggers, voices, FX chain
  instruments.rs  instrument recipes, modal resonator bank, sample playback
  drone.rs        drone engine (oscillators, resonators, strings, granular)
  dsp.rs          oscillators, envelopes, filters, reverb, delay, limiter
  visuals.rs      visual presets, palettes, effects, backgrounds
  gfx.rs          batched anti-aliased mesh renderer with additive glow
  brand.rs        the logo, drawn as vectors
  params.rs       every parameter, scale and the shared trigger math
  scenes.rs       factory scenes, drone presets, randomizers
  sample.rs       audio file decoding, waveform overview, pitch detection
tools/            logo generator, demo and sample-pack renderer
packaging/        Arch PKGBUILD, desktop entry, local installer
```

**Releasing:** bump `version` in `Cargo.toml`, add a `CHANGELOG.md` section (and optionally `docs/release-notes/vX.Y.Z.md`), and push to `main`. The release workflow builds Linux and Windows, renders the sample pack and demos, and publishes a tagged release.

**Contributing:** issues and pull requests are welcome. `cargo test --release` runs the sync, instrument, drone, sample and frame-time tests. To review the visuals, `PENDULUM_DRIFT_GALLERY=dir pendulum-drift` saves a screenshot of every visual (add `PENDULUM_DRIFT_GALLERY_SCENES=1` for every scene, and `PENDULUM_DRIFT_GALLERY_U=0.06,0.31,0.98` to pick points in the cycle).
</details>

## License

MIT. See [LICENSE](LICENSE). The interface uses Inter (SIL Open Font License); the wordmark is set in Ubuntu Light (Ubuntu Font Licence).
Built with [egui/eframe](https://github.com/emilk/egui), [cpal](https://github.com/RustAudio/cpal),
[symphonia](https://github.com/pdeljanov/Symphonia), [rfd](https://github.com/PolyMeilex/rfd) and [hound](https://github.com/ruuda/hound).
