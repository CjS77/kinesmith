#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Renders every print in the gallery from its storyboard, with the build's default watermark, and copies its web videos,
# poster and, when it has narration, captions into site/gallery/assets/. Each render folder is removed afterwards, even
# when a step fails.
#
#   site/gallery/render.sh                          # with kinesmith on PATH
#   KINESMITH=target/release/kinesmith site/gallery/render.sh
#
# Needs the player built (npm ci && npm run build in player/), Chrome and ffmpeg.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
assets="$root/site/gallery/assets"
kinesmith="${KINESMITH:-kinesmith}"

# Each print: its storyboard, and the second to take a poster from when no scene sets thumbnail_s.
prints=(
    "examples/ua-5-meeting/ua-5.storyboard.toml -"
    "examples/ua-1-report/ua-1.storyboard.toml -"
    "book/src/cookbook/files/first-video/hello.storyboard.toml 8.2"
    "book/src/cookbook/files/second-print/training.storyboard.toml 18"
    "book/src/cookbook/files/second-print/short.storyboard.toml 2.5"
)

mkdir -p "$assets"
# The render folder being worked on, removed on exit too, so a failed render or copy leaves none behind.
render=""
trap 'rm -rf "$render"' EXIT
for entry in "${prints[@]}"; do
    read -r storyboard poster_s <<< "$entry"
    name="$(basename "$storyboard" .storyboard.toml)"
    render="$root/$(dirname "$storyboard")/$name.render"
    "$kinesmith" render "$root/$storyboard"
    cp "$render/$name.web.webm" "$render/$name.web.mp4" "$assets/"
    # A print without narration still gets a .vtt, holding only its header; its .srt is empty, so that is the test.
    if [ -s "$render/$name.srt" ]; then cp "$render/$name.vtt" "$assets/"; fi
    if [ -f "$render/$name.poster.jpg" ]; then
        cp "$render/$name.poster.jpg" "$assets/"
    else
        ffmpeg -v error -y -ss "$poster_s" -i "$render/$name.web.mp4" -frames:v 1 -q:v 2 "$assets/$name.poster.jpg"
    fi
    rm -rf "$render"
done
ls -l "$assets"
