# Title cards and chapters

Open a print with a title card and close it with an end card that says how much time it saves, split it into chapters
for a video description, and pick the frame for its thumbnail.

*Every command on this page was run on kinesmith 0.1.0, built from commit `327219d`.*

## What you'll have at the end

A 15.1-second video of a 21-minute chat, with three chapters, a chapters file to paste into a video description, and
a thumbnail and poster showing the moment Bo sends the plan.

## What you need

- kinesmith and its player, built as in [Installation](../installation.md), with Chrome and ffmpeg for `render`.
- The PDF from [A conversation on a phone](phone-conversation.md), saved as
  [`assets/route.pdf`](files/cards-and-chapters/assets/route.pdf).

## Steps

### 1. Write the chronicle

The chat from [A conversation on a phone](phone-conversation.md), but Bo takes 21 minutes to answer. Save it as
`walk.chronicle.jsonl`:

```json
{{#include files/cards-and-chapters/walk.chronicle.jsonl}}
```

### 2. Write the storyboard

Save this as `walk.storyboard.toml`:

```toml
{{#include files/cards-and-chapters/walk.storyboard.toml}}
```

- **A `card`** is text on its own, centred, for its `seconds`. The title card fades in from black; the end card fades
  out to black.
- **`{duration}`** in a card's text is the chronicle's duration, and **`{length}`** the print's, so the end card says
  how much time the print saves.
- **`chapter`** starts a chapter, with that name, where the scene starts.
- **`thumbnail_s`** picks the thumbnail's frame: 7 seconds into the chat scene, once Bo's message with the PDF is on
  screen. Only one scene may set it.
- **`idle_limit_s = 2.0`** cuts Bo's 21 minutes to 2 seconds.

### 3. Check and preview it

```sh
kinesmith check walk.storyboard.toml
kinesmith preview walk.storyboard.toml
```

```text
walk.storyboard.toml: ok
Previewing at http://127.0.0.1:34317/?preview
```

Scrub to the end card to read its text, then stop the preview with Ctrl-C.

### 4. Render it

```sh
kinesmith render walk.storyboard.toml
```

```text
narration: 0 spoken, 0 from the clip store
frame 453 of 453
narration track: making
master: encoding
web WebM: encoding
web MP4: encoding
thumbnail: writing
poster: writing
chapters: writing
walk.render
```

The end card reads **Real chat: 21 min 30 s. Shown in 15 s.**

### 5. Copy the chapters into the video's description

```sh
cat walk.render/walk.chapters.txt
```

```text
0:00 Introduction
0:03 The plan
0:12 The end
```

Each line is a chapter's start, in whole seconds, and its name, as video sites read them in a description. YouTube, for
one, wants the first chapter at `0:00`, so start a chapter on the first scene.

### 6. Find the thumbnail and poster

```sh
ls walk.render
```

```text
frames
narration.wav
walk.chapters.txt
walk.master.mp4
walk.poster.jpg
walk.srt
walk.thumbnail.png
walk.vtt
walk.web.mp4
walk.web.webm
```

```sh
ffprobe -v error -show_entries stream=codec_name,width,height -of compact walk.render/walk.thumbnail.png
ffprobe -v error -show_entries stream=codec_name,width,height -of compact walk.render/walk.poster.jpg
```

```text
stream|codec_name=png|width=3840|height=2160
stream|codec_name=mjpeg|width=1920|height=1080
```

`walk.thumbnail.png` is the frame at full size, to upload as the video's thumbnail. `walk.poster.jpg` is the same frame
at the web video's size, for a web page's `<video poster="…">`.

## What can go wrong

- **``bad.storyboard.toml: `thumbnail_s` is set on one scene only, but these set it: scene 2 (chat), scene 3 (card)``.**
  Keep `thumbnail_s` on one scene; `check` exits with 1.
- **`thumbnail and poster: none, as no scene sets thumbnail_s`.** Without `thumbnail_s` there is no thumbnail and no
  poster, as in [Your first video](first-video.md).
- **No chapters file.** A print with no `chapter` on any scene has none.
- **The end card says the print is longer than the chronicle.** Without an idle limit, or with title cards longer
  than the waits they save, it can be. Set `[pace]`'s `idle_limit_s`.

## Reference

- [Storyboard: `card`](../reference/storyboard.md#card): `text`, `{duration}`, `{length}` and `seconds`.
- [Storyboard: fields every scene may have](../reference/storyboard.md#fields-every-scene-may-have): `chapter` and
  `thumbnail_s`.
- [Storyboard: transitions](../reference/storyboard.md#transitions): `fade`.
- [Outputs](../reference/outputs.md#each-output): the chapters file, the thumbnail and the poster.
