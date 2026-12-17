# Your first video

Write a chronicle of two chat messages and a storyboard that tells it, check them, watch them in the player, and render
them into a video that plays.

*Every command on this page was run on kinesmith 0.1.0, built from commit `327219d`.*

## What you'll have at the end

An 8.5-second video, `hello.web.mp4`: a title card, then a chat on a phone where Ana says hello and Bo answers.

## What you need

- kinesmith and its player, built as in [Installation](../installation.md).
- Chrome or Chromium, and ffmpeg with the `libx264`, `libsvtav1`, `libopus` and `aac` encoders, for `render`.
- A browser, for `preview`.
- About 10 minutes.

## Steps

### 1. Write the chronicle

The chronicle records what happened. Save this as `hello.chronicle.jsonl` in an empty folder:

```json
{{#include files/first-video/hello.chronicle.jsonl}}
```

Line 1 is the header: the title, when `t = 0` was, who is in it and where they talk. Each line after it is one event, at
`t` seconds. The marker `start` draws nothing; it is an anchor a storyboard can name.

### 2. Write the storyboard

The storyboard says how to tell it. Save this beside the chronicle as `hello.storyboard.toml`:

```toml
{{#include files/first-video/hello.storyboard.toml}}
```

The first scene is a title card for 3 seconds. The second draws the chat on Ana's phone, from the marker `start` to
Bo's reply. Ana is the `viewer`, so her message sits on the right.

### 3. Check them

```sh
kinesmith check hello.chronicle.jsonl
kinesmith check hello.storyboard.toml
```

```text
hello.chronicle.jsonl: ok
hello.storyboard.toml: ok
```

Checking the storyboard checks its chronicle too.

### 4. Watch it in the player

```sh
kinesmith preview hello.storyboard.toml
```

```text
Previewing at http://127.0.0.1:45609/?preview
```

Open the address in a browser. The player plays the print, with a time slider to scrub through it. Stop the preview
with Ctrl-C.

### 5. Render it

```sh
kinesmith render hello.storyboard.toml
```

```text
narration: 0 spoken, 0 from the clip store
frame 255 of 255
narration track: making
master: encoding
web WebM: encoding
web MP4: encoding
thumbnail and poster: none, as no scene sets thumbnail_s
hello.render
```

The frame count rewrites one line as it goes. The last line is the render folder. This render took 45 seconds.

### 6. Find the outputs

```sh
ls hello.render
```

```text
frames
hello.master.mp4
hello.srt
hello.vtt
hello.web.mp4
hello.web.webm
narration.wav
```

- `hello.web.webm` and `hello.web.mp4` are the video for the web, at 1920x1080. Open either in a video player.
- `hello.master.mp4` is the same at 3840x2160, to keep.
- `hello.srt` and `hello.vtt` are the captions. This print has no narration, so they hold no cues.
- `narration.wav` is the sound track, silent here, and `frames/` holds the 255 frames the videos were made from.

```sh
ffprobe -v error -show_entries format=duration -show_entries stream=codec_name,width,height -of compact hello.render/hello.web.mp4
```

```text
stream|codec_name=h264|width=1920|height=1080
stream|codec_name=aac
format|duration=8.500000
```

That is 3 seconds of card, then the chat: Ana's message, typed into the compose bar first, Bo's reply, and the last
frame held for 1.5 seconds.

## What can go wrong

- **`scene 2 (chat): viewer = "Ana" is not an actor in hello.chronicle.jsonl`.** A storyboard names actors and events by
  their ids, not their names: `ana`, not `Ana`. `check` exits with 1 and lists every such fault, each with its scene:

  ```text
  bad.storyboard.toml: scene 2 (chat): viewer = "Ana" is not an actor in hello.chronicle.jsonl
  bad.storyboard.toml: scene 2 (chat): to = "replay" is not an id in hello.chronicle.jsonl
  ```

- **``…/player/dist: the player is not built; run `npm run build` in …/player``.** Build the player, as in
  [Installation](../installation.md). `render` stops with 2; `preview` says so and serves anyway.
- **`can't find ffmpeg: it is not on PATH`,** or an encoder ffmpeg lacks. A whole render checks for these before it
  draws anything; see [What each output needs](../reference/outputs.md#what-each-output-needs).
- **No thumbnail or poster.** Only a scene's `thumbnail_s` picks one; see
  [Title cards and chapters](cards-and-chapters.md).

## Reference

- [Chronicle](../reference/chronicle.md): the header and every event kind.
- [Storyboard](../reference/storyboard.md): scenes, transitions and pace.
- [CLI](../reference/cli.md): `check`, `preview`, `render` and their exit codes.
- [Outputs](../reference/outputs.md): each file in the render folder.
- Next: [a conversation on a phone](phone-conversation.md).
