#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Assembles the public website in _site/: the landing page with the donation addresses filled in from donations.toml,
# the gallery with its videos and the examples' chronicles and storyboards it links to, the brand assets they use,
# LICENSE and the third-party notices, and (when they have been built) the manual under _site/manual/ and the SDK's API
# docs under _site/sdk/.
#
#   site/build.sh                                       # landing page
#   mdbook build book && site/build.sh                  # and the manual
#   cargo doc --no-deps -p kinesmith-sdk && site/build.sh   # and the API docs
#
# Preview locally with:  python3 -m http.server -d _site 8000
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
out="$root/_site"

rm -rf "$out"
mkdir -p "$out/assets"

# The addresses come from donations.toml through the book's donations module, never typed into the page.
addresses="$(python3 "$root/book/preprocessors/donations.py")"
page="$(<"$root/site/index.html")"
marker='<!-- donation-addresses: site/build.sh fills this in from donations.toml -->'
printf '%s\n' "${page/"$marker"/"$addresses"}" > "$out/index.html"
! grep -qF "$marker" "$out/index.html" || { echo "error: the donation-addresses marker is still in index.html" >&2; exit 1; }

cp "$root/site/site.css" "$out/"
# GitHub Pages serves the site at the custom domain named here, the address every video's metadata notice gives.
cp "$root/site/CNAME" "$out/"
cp -R "$root/site/frames" "$out/"
# The gallery's videos come from site/gallery/render.sh. Its cookbook prints link to the manual's copies of their files.
cp "$root/site/gallery.html" "$out/"
mkdir -p "$out/gallery"
cp -R "$root/site/gallery/assets" "$out/gallery/"
for example in ua-1-report ua-5-meeting; do
    mkdir -p "$out/examples/$example"
    cp "$root/examples/$example"/*.chronicle.jsonl "$root/examples/$example"/*.storyboard.toml "$out/examples/$example/"
done
for f in tokens.css lockup-dark.svg favicon.svg favicon-32.png favicon-180.png social.png; do
    cp "$root/assets/brand/$f" "$out/assets/"
done
# The fonts folder links to the player's Inter; copy the files, not the links.
cp -RL "$root/assets/brand/fonts" "$out/assets/"

# Served as plain text, so a browser shows them instead of downloading them.
cp "$root/LICENSE" "$out/LICENSE.txt"
cp "$root/THIRD-PARTY-NOTICES.md" "$out/THIRD-PARTY-NOTICES.txt"

# mdbook writes to book/book/html when more than one renderer is configured (html + linkcheck2).
manual="$root/book/book/html"
if [ -d "$manual" ]; then
    cp -R "$manual" "$out/manual"
else
    echo "note: $manual not found; run 'mdbook build book' first to include the manual" >&2
fi

# The SDK's API docs, from `cargo doc --no-deps -p kinesmith-sdk`. Rustdoc merges every documented crate's search index
# and trait lists into shared files, so the folder is copied whole.
api="${CARGO_TARGET_DIR:-$root/target}/doc"
if [ -d "$api/kinesmith_sdk" ]; then
    cp -R "$api" "$out/sdk"
    printf '%s\n' '<!DOCTYPE html>' '<meta charset="utf-8">' '<meta http-equiv="refresh" content="0; url=kinesmith_sdk/">' \
        '<title>kinesmith-sdk API docs</title>' '<p><a href="kinesmith_sdk/">kinesmith-sdk API docs</a></p>' > "$out/sdk/index.html"
else
    echo "note: $api/kinesmith_sdk not found; run 'cargo doc --no-deps -p kinesmith-sdk' first to include the API docs" >&2
fi

echo "site assembled in $out"
