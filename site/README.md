# The website

The landing page and the gallery, served at <https://kinesmith.sharrock.dev/>.

```sh
mdbook-mermaid install book && mdbook build book   # the manual, under manual/
cargo doc --no-deps -p kinesmith-sdk               # the SDK's API docs, under sdk/
site/build.sh                                      # assembles _site/
python3 -m http.server -d _site 8000               # preview it
```

## Rebuilding the gallery's videos

```sh
site/gallery/render.sh
```

renders every print in the gallery from its storyboard with a default build, so the watermark shows, and copies its web
videos, poster and captions into `site/gallery/assets/`, which is committed. Set `KINESMITH` to use a kinesmith that
isn't on `PATH`. It needs the player built (`npm ci && npm run build` in `player/`), Chrome and ffmpeg. The prints are
listed in the script; the lengths on `gallery.html` are written by hand.
