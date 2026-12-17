# The kinesmith brand

kinesmith looks like a film studio, not a toy: the dark of a screening room, marquee amber under tungsten light, the
hard edges of a slate and a film frame, and condensed capitals like a title card. It stays calm enough to read a long
reference page in. The book's theme (`book/kinesmith.css`) and the landing page take every colour and face from
`tokens.css` here.

## Files

| File | What it is |
|------|------------|
| `mark.svg` | The mark, in marquee amber, for dark grounds and one-colour use |
| `favicon.svg` | The mark on a screen-black tile: the favicon, and the mark on light grounds |
| `favicon-32.png`, `favicon-180.png` | The favicon rendered at 32 px, and at 180 px for `apple-touch-icon` |
| `wordmark-light.svg`, `wordmark-dark.svg` | The wordmark, for light grounds (ink) and dark grounds (silver) |
| `lockup-light.svg`, `lockup-dark.svg` | The mark and the wordmark together, for light and dark grounds |
| `social.svg`, `social.png` | The 1280x640 Open Graph image, and its source |
| `tokens.css` | The palette and type as CSS custom properties, with the `@font-face` rules |
| `fonts/` | The display face, its licence, and links to the player's Inter and its licence |
| `contrast.py` | Checks every text and background pair in the palette against WCAG AA |

Every SVG is written by hand: plain paths, no embedded raster, no `<text>`. None of the art here was made with a
model. The social image's film grain is an SVG noise filter (`feTurbulence`), not a picture.

## The mark

A single frame of film, four sprocket holes above and below, with a smith's anvil in the picture window: the film is
what kinesmith makes, the anvil is how (it forges a video from plain text). It is drawn on a 64-unit grid as one path,
so it works in one colour.

- **On dark grounds,** use `mark.svg`: marquee amber, with the ground showing through the holes and the window.
- **On light grounds,** use the mark on its screen-black tile (`favicon.svg`). Amber straight on paper is too faint
  (1.9:1) to hold the mark's shape.
- **Clear space:** a quarter of the mark's height on every side (16 units of the 64), kept free of text and edges.
- **Smallest size:** 16 px, the favicon. Below 24 px, use the tile, so the holes stay readable.

## The wordmark and the lockup

The wordmark is "KINESMITH" in Barlow Condensed SemiBold, in capitals, tracked out by 0.12 of the cap height, and
drawn as outlines so it needs no font. In the lockup its cap height equals the mark's picture window (40 of 64 units)
and lines up with it, as if the name ran along the strip; the gap between them is 16 units. Write the name in running
text as "kinesmith", lower case.

## Palette

Each token is `--ks-<name>` in `tokens.css`.

| Token | Hex | Role |
|-------|-----|------|
| `screen` | `#0E0C0A` | The dark ground: the screening room. The menu bar in both themes; the favicon's tile |
| `house` | `#1A1612` | Dark surfaces: the sidebar in the dark theme, code panels in both |
| `aisle` | `#2A231C` | Raised on dark: inline code and table heads |
| `seam` | `#3D342A` | Lines on dark. Never text |
| `paper` | `#F7F2E8` | The light ground, a warm film-leader white |
| `card` | `#FFFCF6` | Light surfaces: the sidebar, the search bar |
| `chalk` | `#EDE4D3` | Raised on light: inline code and table heads |
| `rule` | `#DCD0BC` | Lines on light. Never text |
| `ink` | `#1E1A16` | Text on light; the wordmark on light |
| `ink-muted` | `#5F5446` | Secondary text on light |
| `silver` | `#EDE6DA` | Text on dark; the wordmark on dark |
| `ash` | `#A79B8B` | Secondary text on dark; code comments |
| `marquee` | `#F2A93B` | The signal colour: the mark, links and accents on dark |
| `marquee-deep` | `#8C5000` | Links and accents on light |
| `marquee-wash` | `#F6DDB2` | A highlight behind ink text, such as a search hit |
| `marquee-dusk` | `#5A3A0F` | A highlight behind silver text |
| `gel-green` | `#A6C98A` | Code strings, on `house` |
| `gel-rose` | `#EE9D84` | Code numbers, literals and types, on `house` |
| `gel-blue` | `#93B7DB` | Code names and variables, on `house` |

The gels are named for the coloured filters put over stage lights; they only appear in code.

### Contrast

Every text and background pair the book uses is body text, so each must reach WCAG AA, 4.5:1. `contrast.py` reads the
colours from `tokens.css` and fails if any pair falls short:

```sh
python3 assets/brand/contrast.py
```

```text
pass  15.50:1           ink on paper         body text, light
pass  16.88:1           ink on card          sidebar, search and popups, light
pass  13.70:1           ink on chalk         inline code, table heads and popup hover, light
pass  13.09:1           ink on marquee-wash  search hits, light
pass   6.62:1     ink-muted on paper         secondary text, light
pass   7.21:1     ink-muted on card          sidebar labels, light
pass   5.85:1     ink-muted on chalk         secondary text in table heads, light
pass   5.77:1  marquee-deep on paper         links and reel numbers, light
pass   6.29:1  marquee-deep on card          the active sidebar link, light
pass   5.10:1  marquee-deep on chalk         links in table heads, light
pass  15.74:1        silver on screen        body text, dark; the menu bar
pass  14.50:1        silver on house         sidebar, code and popups, dark
pass  12.49:1        silver on aisle         inline code, table heads and popup hover, dark; the copy button on hover
pass   8.27:1        silver on marquee-dusk  search hits, dark
pass   7.16:1           ash on screen        secondary text, dark; menu bar icons
pass   6.60:1           ash on house         sidebar labels; code comments; the copy button
pass   5.68:1           ash on aisle         secondary text in table heads, dark
pass   9.77:1       marquee on screen        links and reel numbers, dark; the menu bar
pass   9.01:1       marquee on house         the active sidebar link; code keywords
pass   7.76:1       marquee on aisle         links in table heads, dark
pass   9.72:1     gel-green on house         code strings
pass   8.39:1      gel-rose on house         code numbers and literals
pass   8.60:1      gel-blue on house         code names
pass   9.77:1        screen on marquee       text on an amber button

24 of 24 pairs reach AA (4.5:1).
```

A new pair of colours used for text goes into `PAIRS` in `contrast.py` before it goes into a stylesheet.

## Typefaces

All are free-licensed and served from this repository; nothing is fetched from a font service.

| Use | Typeface | Files | Licence |
|-----|----------|-------|---------|
| Display: the wordmark, the book's headings, labels and buttons, in capitals | Barlow Condensed SemiBold 600, v1.408 | `fonts/BarlowCondensed-SemiBold.woff2` | SIL Open Font License 1.1, `fonts/OFL-BarlowCondensed.txt` |
| Headings: the landing page's h1 to h4, in mixed case | Architects Daughter 400 | `fonts/ArchitectsDaughter-Regular.woff2` | SIL Open Font License 1.1, `fonts/OFL-ArchitectsDaughter.txt` |
| Body: running text and UI | Inter 4.1, variable, roman and italic | `fonts/InterVariable*.woff2`, links to `player/fonts/` | SIL Open Font License 1.1, `fonts/OFL-Inter.txt`, a link to `player/fonts/OFL.txt` |
| Code | The reader's system monospace (`ui-monospace`, SF Mono, Cascadia Mono, Menlo, Consolas) | none | not shipped |

Barlow Condensed is from [google/fonts](https://github.com/google/fonts/tree/main/ofl/barlowcondensed) at commit
`89f5431f`, `BarlowCondensed-SemiBold.ttf` (SHA-256 `7b619d14bc2327509a9ef32b0890f709626f7ecc9ff61191c2a4314c5499d2d9`),
converted to WOFF2 with fontTools without other changes. Architects Daughter is from
[google/fonts](https://github.com/google/fonts/tree/main/ofl/architectsdaughter) at commit `2a0c94b3`,
`ArchitectsDaughter-Regular.ttf` (SHA-256 `6159718a08898e34bc1cb7354086141a5f9a70b73e54dbec27ead0d59a697359`),
converted to WOFF2 with fontTools without other changes. Inter is the player's copy (see `player/fonts/README.md`), so
there is one Inter in the repository.

## In the book

- The menu bar is the screening room, dark in both themes, with the lockup linking to the landing page.
- Page titles and section headings are condensed capitals. Each `##` section is a numbered reel: `01`, `02`, ...
- Code sits on dark `house` panels in both themes, coloured with marquee and the gels.
- Light and Dark are the two themes; mdBook's others map onto them.

## Do

- Keep the mark's clear space, and use the tile on light grounds.
- Use marquee for one thing per view that matters: the mark, links, the reel numbers. Let the rest be ink and paper.
- Set display type in capitals and track it out (`--ks-display-tracking`). The exception is the landing page's
  headings (h1 to h4), set in Architects Daughter (`--ks-font-heading`) in mixed case, untracked, so they read at a glance. Set running text in Inter, in sentence case.
- Keep corners hard: `--ks-radius` (3 px) at most.

## Don't

- Recolour, stretch, rotate, outline or add effects to the mark or the wordmark.
- Put amber text on paper: use `marquee-deep`. Put `marquee-deep` on dark grounds: use `marquee`.
- Set the wordmark in live text, or in another face.
- Use the condensed face for paragraphs, or below 14 px.
- Add colours for text without adding their pairs to `contrast.py`.

## Rebuilding the PNGs

The PNGs are rendered from their SVGs with headless Chrome, through a page that shows one image at its size:

```sh
cd assets/brand
page=$(mktemp --suffix=.html)
cat > "$page" <<'HTML'
<html><body style="margin:0"><img id="i" style="display:block"></body>
<script>const q = new URLSearchParams(location.search), i = document.getElementById('i');
i.src = q.get('src'); i.width = q.get('w'); i.height = q.get('h');</script></html>
HTML
render() {
    google-chrome --headless --hide-scrollbars --force-device-scale-factor=1 --default-background-color=00000000 \
        --window-size="$2,$3" --screenshot="$4" "file://$page?src=file://$PWD/$1&w=$2&h=$3"
}
render favicon.svg 32 32 favicon-32.png
render favicon.svg 180 180 favicon-180.png
render social.svg 1280 640 social.png
```
