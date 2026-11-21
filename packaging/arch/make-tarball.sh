#!/usr/bin/env bash
# Creates pendulum-drift-<version>.tar.gz next to this script from the project sources.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
ver="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)"
tmp="$(mktemp -d)"
mkdir -p "$tmp/pendulum-drift-$ver"
(cd "$root" && tar --exclude=./target --exclude=./dist --exclude='*.tar.gz' --exclude='./packaging/arch/src' --exclude='./packaging/arch/pkg' -cf - .) | tar -xf - -C "$tmp/pendulum-drift-$ver"
tar -czf "$here/pendulum-drift-$ver.tar.gz" -C "$tmp" "pendulum-drift-$ver"
rm -rf "$tmp"
echo "Wrote $here/pendulum-drift-$ver.tar.gz — now run: cd $here && makepkg -si"
