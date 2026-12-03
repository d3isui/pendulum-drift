# Changelog

## v0.7.0 — sample editor

- **Sample editor** for your own instrument samples: a waveform with draggable trim handles (and exact start/end times), fade in and fade out, reverse, loop with crossfade, gain, fine tune, and *Follow notes* on/off.
- **Sample filter:** low-pass, high-pass or band-pass with resonance and an envelope amount, shown as a live response curve.
- **Audition** button plays the edited sample with a playhead across the waveform.
- **Drone samples:** trim the region grains and loops play from on the waveform, see where they play, and set gain, low cut and high cut.
- Loading a different file resets the edits; presets save every edit.

## v0.6.0 — the visual release

- **New interface.** The visuals fill the window. Controls moved into a glass sidebar with six tabs (Scenes, Motion, Sound, Drone, Visuals, Settings) and a floating transport with cycle progress, countdown to unison, sync meter and level meters. It fades out when the mouse rests.
- **Live previews everywhere:** scene and visual-preset tiles render the real thing, plus palette swatches, background previews, ball-shape tiles and an envelope graph.
- **Design system:** Inter typography, consistent vector icons, cards with clear hierarchy, keyboard focus rings, knobs that follow the arrow keys, `1`–`6` to switch tabs.
- **Accessibility:** Calm mode (softer flashes, no full-screen flash or camera motion), interface size 90–130%.
- **Three new visuals:** Harmonograph, Ridgelines and Aurora curtains (28 in total).
- **Reworked visuals:** Pendulum row (3D) is now a real pendulum-wave machine with varying string lengths, frame, floor grid, light pools and reflections. Metronomes have bodies and scales and never cross. Flower has real petals. Tunnel is a flight with depth fog and warp streaks. Fireflies glow and twinkle. Ripples spread in three wavefronts.
- **Cinematic unison:** light gathers as the pendulums converge, then rings and slow light rays at the moment of unison.
- Fixed: the audio device name showed raw debug text in Settings.

## v0.5.0 — first public release

- **Pendulum engine:** 1–64 pendulums on one shared clock, sample-accurate collisions in five trigger modes, unison every cycle.
- **53 instruments**, most built on a new modal-synthesis engine: struck, bounced, clustered, blown and bowed objects, plus your own samples with automatic pitch detection.
- **Drone engine:** 14 sources (choir, tanpura, bowed strings, wind, FM…), granular and looped drones from any audio file, chords and progressions that change on each unison, filter, LFOs, layers and effects. Includes 17 drone presets.
- **25 visual presets** and 22 palettes, with sparkles, shockwaves, flares, 6 trail styles, 10 ball shapes, 10 backgrounds, connections, kaleidoscope and camera motion.
- **32 factory scenes**, Surprise me / Shuffle look, JSON presets, offline WAV export, `--export-samples` sample pack.
- **Branding:** logo, app icon, a quiet launch intro, an About window and an optional watermark.
- Packaging for Arch (PKGBUILD), a Linux desktop entry and icons, and a Windows executable with its icon embedded.
