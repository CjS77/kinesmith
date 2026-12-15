# Examples

The first two videos kinesmith has to render: a chronicle and a storyboard each, drawn from UA-1 and UA-5
(`schema/storyboard.md` §3). Both are hand-written and kept short. Neither uses avatars, music or a terminal scene.

| Example        | What it shows                                                                    | What it exercises                                                                                                    |
|----------------|----------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------|
| `ua-1-report/` | A request for a report; the work; the PDF; the same PDF with photos added         | `tool_call` (one fails), `typing`, a streamed `edit`, `file` with `attached_to`, `tap`, `pages` with `pan` and `before`, `card` |
| `ua-5-meeting/` | A meeting is set up and then moved, each time after approval; Google's invitations | Markdown lists, `poll` and `poll_answer`, three conversations, `mail` on a `browser`, `still`, `slide` transitions, a skipped wait |

Both storyboards use the voice `narrator`, which the project's settings will have to name.

## Rebuilding the assets

The PDFs and the calendar screenshot are built from `src/` with typst's own fonts:

```sh
cd examples/ua-1-report/src
typst compile --ignore-system-fonts report.typ ../assets/report-v1.pdf
typst compile --ignore-system-fonts --input photos=yes report.typ ../assets/report-v2.pdf

cd ../../ua-5-meeting
typst compile --ignore-system-fonts --format png --ppi 144 src/calendar.typ assets/calendar.png
```

The `.ics` files are written by hand.

The photos in `ua-1-report/src/photos/` were generated with Venice's `flux-2-pro` at 1536x864 and scaled to 1200 px
wide. A model may not give the same picture twice, so keep the files rather than regenerating them.

- `terrace.jpg`, seed 7: "Documentary photograph of a small café terrace on a harbour front on a bright autumn morning:
  a few wooden tables and folding chairs outdoors, people drinking coffee, fishing boats moored in the background, a
  cobbled quay, a Portuguese coastal town. Natural light, realistic, 35mm, no text, no signs, no logos."
- `counter.jpg`, seed 11: "Documentary photograph of the counter of a small harbour café: a wooden counter with an
  espresso machine, pastries in a glass case, and a hand-written chalkboard menu on the wall behind listing a short
  menu of the day's fresh fish. Warm interior light, realistic, 35mm, no logos, no brand names."
