# Skip the long waits

Turn a 43-minute chat into a 14-second print by skipping its long waits, show how much time each skip saved, and then
hide those skip chips for a print that doesn't need them.

*Every command on this page was run on kinesmith 0.1.0, built from commit `8f5041a`.*

## What you'll have at the end

Two 14.1-second prints of the same chat. In `report`, a skip chip says `4 min 45 s later` and `38 min 15 s later`
where the long waits were, and `4 s later` and `6 s later` at two short ones. In `quiet`, the waits are cut the same,
without the chips.

## What you need

- kinesmith and its player, built as in [Installation](../installation.md), with Chrome for `render`.
- [Your first video](first-video.md) done, or the same knowledge.

## Steps

### 1. Write the chronicle

Ana asks Bo for a report. He answers almost 5 minutes later, and sends it 38 minutes after that. Save this as
`report.chronicle.jsonl`:

```json
{{#include files/skip-waits/report.chronicle.jsonl}}
```

### 2. Set an idle limit

Save this as `report.storyboard.toml`:

```toml
{{#include files/skip-waits/report.storyboard.toml}}
```

- **`idle_limit_s = 2.0`** cuts every wait longer than 2 seconds, between two of a `chat` or `mail` scene's events,
  down to 2 seconds. Without it, every wait takes as long as it really did, and this chat would last 43 minutes on
  screen.
- **`show_skips`** is left out, so it is on: a skip chip, near the top of the phone's screen, says how much time
  really passed, until the next event.
- **The end card** shows the chronicle's duration and the print's length.

### 3. Hide the skip chips

Save a copy as `quiet.storyboard.toml`, with `show_skips` turned off:

```toml
{{#include files/skip-waits/quiet.storyboard.toml:1:7}}
```

### 4. Check both, and render their frames

```sh
kinesmith check report.storyboard.toml
kinesmith check quiet.storyboard.toml
```

```text
report.storyboard.toml: ok
quiet.storyboard.toml: ok
```

A range render writes only frames, which is enough to compare the two. A `--to` past the print's end stops at its end:

```sh
kinesmith render report.storyboard.toml --from 0 --to 60
kinesmith render quiet.storyboard.toml --from 0 --to 60
```

```text
narration: 0 spoken, 0 from the clip store
frame 423 of 423
outputs: skipped for a range render
report.render
narration: 0 spoken, 0 from the clip store
frame 423 of 423
outputs: skipped for a range render
quiet.render
```

Both prints are 423 frames, 14.1 seconds at 30 frames a second: `show_skips` changes what is drawn, not how long it
takes. In `report.render/frames/`, `000060.png` has the chip `4 min 45 s later` near the top of the phone's screen,
and `000120.png` has `38 min 15 s later`. The same frames in `quiet.render/frames/` have none. The end card
reads `Real chat: 43 min 10 s. Shown in 14 s.`

## What can go wrong

- **A chip on a short wait.** Every wait longer than the limit is a skip: the 3.5 seconds Bo spends typing and the 6.4
  seconds before Ana's thanks are each cut to 2, and get a `4 s later` and a `6 s later` chip. Raise `idle_limit_s` to
  keep short waits as they were.
- **A wait between scenes isn't cut.** Pacing works inside a `chat` or `mail` scene, between its events. Two scenes
  don't wait for each other: the second starts when the first ends.
- **The last message goes by too fast.** That is `hold_s`, not the idle limit: how long a `chat` or `mail` scene stays
  on screen after its last event, 1.5 seconds if left out.

## Reference

- [Storyboard: pace](../reference/storyboard.md#pace): `idle_limit_s`, `show_skips` and `hold_s`.
- [Storyboard: how long a scene lasts](../reference/storyboard.md#how-long-a-scene-lasts).
- [CLI: `kinesmith render`](../reference/cli.md#kinesmith-render): `--from` and `--to`.
- Next: [mail in a browser, and several conversations](mail-and-conversations.md).
