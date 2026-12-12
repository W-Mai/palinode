#!/usr/bin/env bash
# Package compiled SDL alongside Palinode, so the launcher works from any directory.
set -euo pipefail
cd "$(dirname "$0")/.."
arch=${1:-$(uname -m)}
case "$arch" in x86_64) arch=x64;; aarch64) arch=arm64;; esac
sdl=${SDL2_HOME:?Pass the SDL2 install prefix as SDL2_HOME}
export LIBRARY_PATH="$sdl/lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
cargo build --locked --release --bin palinode
name="Palinode-Linux-$arch"
base="${CARGO_TARGET_DIR:-target}"
dest="$base/portable/$name"
mkdir -p "$dest"/{lib,licenses} dist
cp "$base/release/palinode" "$dest/"
cp -L "$sdl/lib/libSDL2-2.0.so.0" "$dest/lib/"
cp assets/Mirui-LICENSE.txt assets/OFL.txt "$dest/licenses/"
cp "$sdl/LICENSE.txt" "$dest/licenses/SDL2.txt"
cp docs/PLAY.txt "$dest/"
cat >"$dest/Play.sh" <<'LAUNCH'
#!/bin/sh
set -eu
dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
export LD_LIBRARY_PATH="$dir/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec "$dir/palinode" "$@"
LAUNCH
chmod +x "$dest/Play.sh"
tar -czf "dist/$name.tar.gz" -C "$base/portable" "$name"
