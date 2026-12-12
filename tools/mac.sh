#!/bin/sh
# Build a self-contained macOS bundle with upstream SDL2 or Homebrew SDL2-compat.
set -eu
cd "$(dirname "$0")/.."
sdl2="${SDL2_HOME:-/opt/homebrew/opt/sdl2}"
sdl3="${SDL3_HOME:-/opt/homebrew/opt/sdl3}"
export LIBRARY_PATH="$sdl2/lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
cargo build --locked --release --bin palinode
target_dir="${CARGO_TARGET_DIR:-target}"
tmp=$(mktemp -d "$target_dir/palinode-bundle.XXXXXX")
# Only remove our own temporary staging directory.
trap 'rm -rf "$tmp"' EXIT
name="食言.app"
app="$tmp/$name"
contents="$app/Contents"
bin="$contents/MacOS/Palinode"
libs="$contents/Frameworks"
res="$contents/Resources"
icons=".local/palinode.iconset"
mkdir -p "$contents/MacOS" "$libs" "$res" "$icons" dist
cp "$target_dir/release/palinode" "$bin"
cp -L "$sdl2/lib/libSDL2-2.0.0.dylib" "$libs/libSDL2-2.0.0.dylib"
if [ "${UPSTREAM_SDL:-0}" = 0 ]; then
    cp -L "$sdl3/lib/libSDL3.dylib" "$libs/libSDL3.dylib"
    cp "$sdl3/LICENSE.txt" "$res/SDL3-LICENSE.txt"
fi
cp "$sdl2/LICENSE.txt" "$res/SDL2-LICENSE.txt"
cp docs/PLAY.txt "$res/"
cp assets/Mirui-LICENSE.txt assets/OFL.txt "$res/"
# SDL2-compat opens libSDL3.dylib next to its own binary.
original=$(otool -L "$bin" | awk '/libSDL2-2.0.0.dylib/ {print $1; exit}')
test -n "$original"
install_name_tool -change "$original" "@executable_path/../Frameworks/libSDL2-2.0.0.dylib" "$bin"
DYLD_LIBRARY_PATH="$sdl2/lib" "$target_dir/release/palinode" --icon
iconutil -c icns "$icons" -o "$res/Palinode.icns"
cp tools/Info.plist "$contents/"
plutil -lint "$contents/Info.plist"
for file in "$libs/"*.dylib; do
    codesign --force --sign - --timestamp=none "$file"
done
codesign --force --sign - --timestamp=none "$app"
codesign --verify --strict --deep "$app"
arch=$(uname -m)
if [ "$arch" = x86_64 ]; then arch=x64; fi
ditto -c -k --keepParent "$app" "dist/Palinode-macOS-$arch.zip"
