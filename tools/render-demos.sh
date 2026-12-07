#!/usr/bin/env bash
# Renders the release extras with a built binary: the sample pack and three demo MP3s.
#   tools/render-demos.sh ./target/release/pendulum-drift ./dist
# Needs ffmpeg and zip.
set -euo pipefail
bin="$(realpath "$1")"; out="$(mkdir -p "$2" && realpath "$2")"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT

echo "• sample pack"
"$bin" --export-samples "$tmp/pendulum-drift-samples" >/dev/null
{
  count=$(ls "$tmp/pendulum-drift-samples"/*.wav | wc -l)
  echo "Pendulum Drift sample pack — $count one-shots, 48 kHz / 24-bit mono WAV, dry, normalised to -1 dBFS."
  echo "The note each sample was rendered at is in its file name (s = sharp)."
  echo "Regenerate with: pendulum-drift --export-samples DIR"
} > "$tmp/pendulum-drift-samples/README.txt"
(cd "$tmp" && zip -qr "$out/pendulum-drift-samples.zip" pendulum-drift-samples)

echo "• classic pendulum wave (one full cycle)"
cat > "$tmp/classic.json" <<'JSON'
{"pendulums":15,"base_swings":51,"tempo":51,"instrument":"Vibraphone","attack":0.002,"decay":5.0,"sustain":0.0,
 "release":1.5,"note_length":0.5,"scale":"PentatonicMajor","root":0,"octave":3,"pan_mode":"CollisionSide"}
JSON
"$bin" --render "$tmp/classic.wav" --seconds 64 --preset "$tmp/classic.json" >/dev/null
ffmpeg -loglevel error -y -i "$tmp/classic.wav" -b:a 192k "$out/classic-pendulum-wave.mp3"

echo "• instrument tour"
: > "$tmp/tour.txt"
i=0
while IFS=$'\t' read -r kind midi label; do
  octave=$(( midi / 12 - 2 ))
  slow=$(case "$kind" in ChurchBell|Gong|TubularBell|BowedBowl|Waterphone|WineGlass|SoftPad|Theremin|MusicalSaw|AeolianPipe|Choir|Tingsha) echo 1;; *) echo 0;; esac)
  pend=$([ "$slow" = 1 ] && echo 5 || echo 8); tempo=$([ "$slow" = 1 ] && echo 30 || echo 50)
  printf '{"pendulums":%s,"base_swings":6,"tempo":%s,"drone_on":false,"reverb_mix":0.32,"reverb_size":0.8,"delay_mix":0.08,"scale":"PentatonicMajor","root":2,"octave":%s,"humanize":0.2}' \
    "$pend" "$tempo" "$octave" > "$tmp/t$i.json"
  "$bin" --render "$tmp/t$(printf %02d $i).wav" --seconds 6 --preset "$tmp/t$i.json" --instrument "$kind" >/dev/null
  echo "file '$tmp/t$(printf %02d $i).wav'" >> "$tmp/tour.txt"
  i=$((i + 1))
done < <("$bin" --list-instruments)
ffmpeg -loglevel error -y -f concat -safe 0 -i "$tmp/tour.txt" -af "loudnorm=I=-18:TP=-1.5" -b:a 192k "$out/instrument-tour.mp3"

echo "• drone tour"
cat > "$tmp/base.json" <<'JSON'
{"pendulums":10,"base_swings":12,"tempo":40,"voice_volume":0.45,"instrument":"Kalimba","attack":0.001,"decay":2.4,"sustain":0,
 "release":0.7,"note_length":0.3,"scale":"PentatonicMajor","root":2,"octave":4,"reverb_mix":0.4,"delay_mix":0.1,"drone_volume":0.55,"drone_fade":0.5}
JSON
sed 's/"tempo":40/"tempo":60/' "$tmp/base.json" > "$tmp/prog.json"
: > "$tmp/drone.txt"; j=0
for preset in "Warm analog" "Cathedral" "Tanpura" "Ghost choir" "Glass halo" "Night wind" "Cello" "FM shimmer" \
              "Supersaw" "String ensemble" "Dark dub" "Aurora shimmer" "Deep space" "Singing bowls" \
              "Sunken cathedral" "Ocean breath"; do
  "$bin" --render "$tmp/d$j.wav" --seconds 11 --preset "$tmp/base.json" --drone-preset "$preset" >/dev/null
  echo "file '$tmp/d$j.wav'" >> "$tmp/drone.txt"; j=$((j + 1))
done
"$bin" --render "$tmp/dprog.wav" --seconds 40 --preset "$tmp/prog.json" --drone-preset "Drifting" >/dev/null
"$bin" --render "$tmp/dgran.wav" --seconds 14 --preset "$tmp/base.json" --drone-preset "Granular cloud" --drone-sample "$tmp/classic.wav" >/dev/null
bowl=$(ls "$tmp"/pendulum-drift-samples/*bowed-singing-bowl*.wav | head -1)
"$bin" --render "$tmp/dloop.wav" --seconds 14 --preset "$tmp/base.json" --drone-preset "Frozen loop" --drone-sample "$bowl" >/dev/null
printf "file '%s'\n" "$tmp/dprog.wav" "$tmp/dgran.wav" "$tmp/dloop.wav" >> "$tmp/drone.txt"
ffmpeg -loglevel error -y -f concat -safe 0 -i "$tmp/drone.txt" -af "loudnorm=I=-18:TP=-1.5" -b:a 192k "$out/drone-tour.mp3"

ls -la "$out"
