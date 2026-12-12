#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
pkg="${CARGO_TARGET_DIR:-target}/web"
# Keep absolute developer paths out of panic messages and shipped WebAssembly.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/builder"
cargo build --locked --release --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir "$pkg" "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/palinode.wasm"
python3 tools/bundle.py "$pkg"
python3 tools/offline.py dist/site "$pkg/check.html"
cmp dist/Palinode-Offline.html "$pkg/check.html"
