#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p media .local
cargo build --locked --release
target/release/palinode --rehearse |
    ffmpeg -v error -y -f rawvideo -pix_fmt rgba -s 1080x720 -r 25 -i pipe:0 \
    -an -c:v libx264 -preset veryfast -crf 15 -pix_fmt yuv420p .local/silent.mp4
ffmpeg -v error -y -i .local/silent.mp4 -f s16le -ar 48000 -ac 1 -i .local/melody.pcm \
    -map 0:v -map 1:a -c:v copy -af volume=4dB -c:a aac -b:a 144k -movflags +faststart media/palinode.mp4
