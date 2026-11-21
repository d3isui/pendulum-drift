#!/usr/bin/env bash
# Installs Pendulum Drift for the current user (no root needed).
# Works from a release tarball (files next to this script) or from the source tree.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." 2>/dev/null && pwd || echo "$here")"
bin="${1:-}"
for cand in "$bin" "$here/pendulum-drift" "$root/target/release/pendulum-drift"; do
  if [ -n "$cand" ] && [ -x "$cand" ]; then bin="$cand"; break; fi
done
[ -x "$bin" ] || { echo "No binary found. Build first (cargo build --release) or pass its path."; exit 1; }
desktop="$here/pendulum-drift.desktop"; [ -f "$desktop" ] || desktop="$root/packaging/linux/pendulum-drift.desktop"
icon="$here/pendulum-drift.svg";        [ -f "$icon" ]    || icon="$root/packaging/linux/pendulum-drift.svg"
install -Dm755 "$bin" "$HOME/.local/bin/pendulum-drift"
install -Dm644 "$desktop" "$HOME/.local/share/applications/pendulum-drift.desktop"
install -Dm644 "$icon" "$HOME/.local/share/icons/hicolor/scalable/apps/pendulum-drift.svg"
command -v update-desktop-database >/dev/null && update-desktop-database "$HOME/.local/share/applications" || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q "$HOME/.local/share/icons/hicolor" || true
echo "Installed to ~/.local/bin/pendulum-drift (make sure ~/.local/bin is on your PATH)."
