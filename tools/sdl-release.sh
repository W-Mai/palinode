#!/usr/bin/env bash
# Build the pinned upstream shared runtime on Linux and macOS release runners.
set -euo pipefail
cd "$(dirname "$0")/.."
root="$(pwd)/target/sdl"
mkdir -p "$root"
cd "$root"
curl --fail --location --retry 4 --silent --show-error -o SDL.tar.gz https://github.com/libsdl-org/SDL/releases/download/release-2.32.10/SDL2-2.32.10.tar.gz
echo '5f5993c530f084535c65a6879e9b26ad441169b3e25d789d83287040a9ca5165  SDL.tar.gz' | shasum -a 256 -c -
tar -xzf SDL.tar.gz
cmake -S SDL2-2.32.10 -B build -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$root/install" -DCMAKE_INSTALL_LIBDIR=lib \
    -DSDL_TESTS=OFF -DSDL_TEST=OFF -DSDL_STATIC=OFF -DSDL_SHARED=ON \
    -DCMAKE_POLICY_VERSION_MINIMUM=3.5
cmake --build build --parallel 4 --target install
cp SDL2-2.32.10/LICENSE.txt install/LICENSE.txt
