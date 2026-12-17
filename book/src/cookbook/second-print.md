# A second print from the same chronicle

Make two prints of one chronicle: a long one that trains a new starter, every step with its own chapter, and a short
one that shows only the step that matters. The chronicle doesn't change; only the storyboard does.

*Every command on this page was run on kinesmith 0.1.0, built from commit `8f5041a`.*

## What you'll have at the end

Two videos of one minute of chat. `training.web.mp4` is 26.6 seconds long, with a title card, three chapters and an
end card. `short.web.mp4` is 3.5 seconds long, and shows only the printer being added. The second took 19 seconds to
render.

## What you need

- kinesmith and its player, built as in [Installation](../installation.md), with Chrome and ffmpeg for `render`.
- [Title cards and chapters](cards-and-chapters.md) done, or the same knowledge.

## Steps

### 1. Write the chronicle

Ana asks Bo how to add the office printer. Save this as `printer.chronicle.jsonl`:

```json
{{#include files/second-print/printer.chronicle.jsonl}}
```

Three markers, `ask`, `add` and `test`, split the session into its steps. Every event a storyboard may name has an id
that says where it is: `add.steps`, `add.ok`.

### 2. Write the long print

Save this as `training.storyboard.toml`:

```toml
{{#include files/second-print/training.storyboard.toml}}
```

- **One chat scene per step,** from its marker to its last message, each starting a chapter.
- **`idle_limit_s = 3.0`** cuts the 41 seconds Ana spends adding the printer to 3, and keeps the short waits as they
  were.

### 3. Write the short print

Save this beside it as `short.storyboard.toml`:

```toml
{{#include files/second-print/short.storyboard.toml}}
```

It names the same chronicle, and chooses less of it:

- **One scene,** with no cards and no chapters.
- **`from = "add.steps"`** starts at Bo's instructions, past the marker and the question. `to = "add.ok"` stops before
  the test page.
- **A faster pace:** `idle_limit_s = 1.0` cuts every wait longer than a second, and `hold_s = 1.0` leaves the last
  message on screen for one second, not the default 1.5.

### 4. Check both

```sh
kinesmith check training.storyboard.toml
kinesmith check short.storyboard.toml
```

```text
training.storyboard.toml: ok
short.storyboard.toml: ok
```

### 5. Render the long print

```sh
kinesmith render training.storyboard.toml
```

```text
narration: 0 spoken, 0 from the clip store
frame 798 of 798
narration track: making
master: encoding
web WebM: encoding
web MP4: encoding
thumbnail and poster: none, as no scene sets thumbnail_s
chapters: writing
training.render
```

That took 2 minutes. Its chapters:

```sh
cat training.render/training.chapters.txt
```

```text
0:00 Introduction
0:03 The question
0:11 Adding it
0:19 The test page
```

The end card reads `Real session: 1 min 2 s. Shown in 27 s.`

### 6. Render the short print

```sh
time kinesmith render short.storyboard.toml
```

```text
narration: 0 spoken, 0 from the clip store
frame 105 of 105
narration track: making
master: encoding
web WebM: encoding
web MP4: encoding
thumbnail and poster: none, as no scene sets thumbnail_s
short.render

real	0m19.108s
```

The second print took 19 seconds. Each print has its own render folder, named for its
storyboard, so the two don't overwrite each other:

```sh
ffprobe -v error -show_entries format=duration -of compact training.render/training.web.mp4
ffprobe -v error -show_entries format=duration -of compact short.render/short.web.mp4
```

```text
format|duration=26.600000
format|duration=3.500000
```

## What can go wrong

- **A skip chip for every short wait.** With `idle_limit_s = 1.0`, the 2.5 seconds before Bo's last answer are cut to
  1 second too, and its chip reads `3 s later`. Raise the limit, or turn the chips off with `show_skips = false`; see
  [Skip the long waits](skip-waits.md).
- **``scene 1 (chat): from = "add.ok" (line 10) comes after to = "add.steps" (line 8)``.** `from` and `to` are
  taken in the chronicle's order; swap them. `check` exits with 1.
- **A storyboard stops checking after the session is recorded again.** Name anchors for their place in the session,
  as here, and it keeps working; see [Re-record a session](re-record.md).

## Reference

- [Storyboard: `chat` and `mail`](../reference/storyboard.md#chat-and-mail): `from` and `to`.
- [Storyboard: pace](../reference/storyboard.md#pace): `idle_limit_s`, `show_skips` and `hold_s`.
- [Outputs: the render folder](../reference/outputs.md#the-render-folder).
- Next: [re-record a session without breaking its storyboards](re-record.md).
