# Changelog

## v0.9.0 — streamer mode

- **Streamer mode** (Settings): the look changes by itself every 1 to 120 minutes with a slow crossfade, and the sound never changes. Choose where the next look comes from (factory scene looks in order or shuffled, your presets' looks, the next visual, or random looks), how long the crossfade lasts, and whether to wait for the next unison.
- **Next look now** button and the `N` key crossfade to the next look at any time.
- The transport bar shows *next look in m:ss* while streamer mode is on.
- In clean view the mouse pointer now hides once the mouse rests.
- New test: swapping looks leaves the audio bit-for-bit identical.

## v0.8.0 — the review release

Everything was reviewed: the weakest pieces were cut, the rest polished, and new ones added.

**Visuals (30)**
- **New:** Torus knot (3D), Cymatics, Stained glass, Note highway (3D) and String art.
- **Cut:** Note rain, Clockwork hands and Polygon paths. Presets that used them open with Bouncing balls, Metronomes and Orbits.
- **Reworked:** Pendulum row (3D) has a proper camera that sways gently. Double helix is now a real twisting ladder. Mandala is truly symmetric, with lace between its arms. Ripples is a pond seen from the bank. Sunburst has a sun. Fireflies fly over a meadow. Ridgelines, Metronomes and Bouncing balls were cleaned up.
- The Visual list is regrouped so related visuals sit together.

**Instruments (55)**
- **New:** Felt piano, Choir voices, Hammered dulcimer, Analog pluck and Tingsha chimes.
- **Cut:** Toy piano, Tin can and Guiro. Presets that used them open with Music box, Cowbell and Woodblock.
- **Polished:** Blown bottle and Pan flute hold their pitch properly. Harp rings longer; Koto is brighter with a pressed-in bend; Pizzicato is rounder. Kalimba, Marimba, Celesta, Music box and Steel pan have truer overtones.
- **Loudness balanced:** sustained instruments (flutes, bowls, theremin, jaw harp) no longer overpower struck ones.

**Drone (19 presets)**
- **New:** Aurora shimmer, Deep space, Singing bowls, Sunken cathedral and Ocean breath.
- **Cut:** Pulsing tremolo, Hollow PWM and Pad + sample layer.
- Shimmer and Air now sit above the filter, so a dark drone can still have a bright halo. Shimmer gained fifths and a higher octave. Tanpura is louder; Cello section sits an octave higher.

**Scenes (37)**
- **New:** Felt piano highway, Cymatic chimes, Stained glass choir, Torus knot dulcimer, String art harp, Ridgeline plucks, Northern lights and Tidal harmonograph.
- **Cut:** Chip polygons, Snake bells and Metronome flutes.
- Several scenes now use a matching drone preset.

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
