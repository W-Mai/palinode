#!/bin/bash
# Local arm64 bundle. The machine used to build it has Homebrew sdl2-compat.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release
app="dist/食言.app"
root="$app/Contents"
mkdir -p "$root/MacOS" "$root/Resources" "$root/Frameworks"
cp tools/Info.plist "$root/"
bin="$root/MacOS/Palinode"
cp target/release/palinode "$bin"
"$bin" --icon
iconutil -c icns .local/palinode.iconset -o "$root/Resources/Palinode.icns"
linked=$(otool -L "$bin" | awk '/libSDL2-.*dylib/ {print $1; exit}')
test -f "$linked"
sdl3="$(brew --prefix sdl3)"
cp -L "$linked" "$root/Frameworks/libSDL2.dylib"
cp -L "$sdl3/lib/libSDL3.0.dylib" "$root/Frameworks/libSDL3.dylib"
cp "$(dirname "$(dirname "$linked")")/LICENSE.txt" "$root/Resources/SDL2-LICENSE.txt"
cp "$sdl3/LICENSE.txt" "$root/Resources/SDL3-LICENSE.txt"
chmod u+w "$root/Frameworks/"*.dylib
install_name_tool -change "$linked" "@executable_path/../Frameworks/libSDL2.dylib" "$bin"
for lib in libSDL2.dylib libSDL3.dylib; do
    install_name_tool -id "@rpath/$lib" "$root/Frameworks/$lib"
    codesign --force --sign - "$root/Frameworks/$lib"
done
codesign --force --sign - "$app"
plutil -lint "$root/Info.plist"
codesign --verify --deep --strict --verbose=2 "$app"
ditto -c -k --keepParent "$app" "dist/Palinode-macOS-$(uname -m).zip"
