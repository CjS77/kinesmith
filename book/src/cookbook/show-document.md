# Show a document

Show a PDF on screen, fade from its first version to its revision page by page, point at what changed, and pan across
it.

*Every command on this page was run on kinesmith 0.1.0, built from commit `327219d`.*

## What you'll have at the end

Eleven seconds of frames: a café's lunch menu cross-fading from its first version to its revision, with callouts on
the price that went up and the dish that came back, then the revision panned across, close up.

## What you need

- kinesmith and its player, built as in [Installation](../installation.md), with Chrome for `render`.
- `pdftoppm`, from Poppler, to draw the pages.
- The two versions of the menu: [`menu-v1.pdf`](files/show-document/assets/menu-v1.pdf) and
  [`menu-v2.pdf`](files/show-document/assets/menu-v2.pdf), saved in `assets/`. Both come from one
  [Typst](https://typst.app) source, [`menu.typ`](files/show-document/src/menu.typ):
  `typst compile --input version=1 menu.typ menu-v1.pdf`.

## Steps

### 1. Write the chronicle

Every storyboard tells a chronicle, even one that only shows a document. Here Rui sends the menu, then its revision ten
minutes later. Save it as `menu.chronicle.jsonl`:

```json
{{#include files/show-document/menu.chronicle.jsonl}}
```

### 2. Write the storyboard

Save this as `menu.storyboard.toml`:

```toml
{{#include files/show-document/menu.storyboard.toml}}
```

- **`file`** is the PDF to show, relative to the storyboard. Without `pages`, every page is shown.
- **`before`** is the earlier version. For the first 40% of the scene the old page shows, then it cross-fades in place
  to the new one over 1 second.
- **`callouts`** each point at a spot on a page. `at = [x, y]` runs from 0 to 1 across and down the page; the
  callout's text sits beside the page, with a line to that spot.
- **`move = "pan"`** draws the page larger and moves the view from its top-left corner to its bottom-right over the
  scene. The callout moves with the page.

To find a callout's `at`, measure the spot on a picture of the page: the sardines' price here is 85% of the way across
and 29% of the way down.

### 3. Check it

```sh
kinesmith check menu.storyboard.toml
```

```text
menu.storyboard.toml: ok
```

### 4. Watch it

```sh
kinesmith preview menu.storyboard.toml
```

```text
Previewing at http://127.0.0.1:46145/?preview
```

Scrub across the first scene to see the fade, and check that each callout's line ends where you meant.

### 5. Render the frames

Rendering only frames, with `--from` and `--to`, is the quick way to look at exact frames without encoding videos:

```sh
kinesmith render menu.storyboard.toml --from 0 --to 11
```

```text
narration: 0 spoken, 0 from the clip store
frame 330 of 330
outputs: skipped for a range render
menu.render
```

The frames are in `menu.render/frames/`, `000000.png` to `000329.png`. Frame 150, 5 seconds in, shows the revision with
both callouts; drop `--from` and `--to` to render the video as well.

## What can go wrong

- **`scene 2 (pages): callouts: not drawn yet in this version`.** A callout without `at` is refused in v1.0. Give
  every callout an `at`.
- **`scene 2 (pages): move: not drawn yet in this version`.** `move = "zoom"` is refused in v1.0; use `"pan"` or
  `"none"`.

  ```text
  bad.storyboard.toml: scene 2 (pages): move: not drawn yet in this version
  bad.storyboard.toml: scene 2 (pages): callouts: not drawn yet in this version
  ```

- **`preview` or `render` fails with pdftoppm missing.** Install Poppler (`poppler-utils` on Debian and Ubuntu).
- **A callout points at the wrong line.** `at` is a fraction of the page, not of the stage, and `y` is measured down
  from the top.

## Reference

- [Storyboard: `pages`](../reference/storyboard.md#pages): `file`, `pages`, `before`, `move` and `callouts`.
- [Storyboard: not drawn in v1.0](../reference/storyboard.md#not-drawn-in-v10).
- [CLI: `kinesmith render`](../reference/cli.md#kinesmith-render): range renders.
- Next: [narrate it, with captions](narration.md).
