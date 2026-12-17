# Introduction

**kinesmith turns an account of what happened into finished, professional-looking, reproducible video, from plain
text, without a timeline editor.**

Videos of real sessions, such as a user acceptance test, an agent at work or a terminal session, are slow to make by
hand. They go stale as soon as the thing they show changes, and re-cutting them in an editor means doing the work
again. kinesmith makes the video a build artefact: re-run the recorder, re-run `kinesmith render`, and every print is
up to date.

## What it is not

- **Not a video editor.** There is no timeline to drag; the storyboard is the script.
- **Not a recorder.** Recording belongs to other programs; kinesmith reads what they write.
- **Not a media generator.** Speech comes from a configured provider and music is made elsewhere; kinesmith places and
  mixes them.
- **Not tied to any one source.** kinesmith knows nothing of the systems that feed it.
- **Not a publisher.** It writes the files; people upload them.

## The chronicle and the storyboard

kinesmith reads two plain text files.

- A **chronicle** records the facts once: who took part, and what happened when. It is JSON lines, a header and then one
  event per line, each at its chronicle time `t`, in seconds from the start.
- A **storyboard** says how to tell them: the layout, the scenes in order, what each scene shows, the narration and the
  pacing. It is TOML, and names its chronicle.

One storyboard makes one video, a **print**. One chronicle can have many storyboards, so one session can become a
75-second marketing print, a 4-minute training print and a vertical print, each rebuilt with one command.

They are kept apart so that each can change without the other. A storyboard names the chronicle's events only by their
ids. When a session is recorded again, with new times and new events in between, the storyboards still check and
render. When the telling changes, the chronicle is not touched: a shorter print trims a message in its storyboard, never
in the chronicle.

The [gallery](https://kinesmith.sharrock.dev/gallery.html) shows prints kinesmith has made, each beside the chronicle
and storyboard it was made from.

kinesmith holds to five things:

1. **Facts and telling stay separate.** Regenerating a chronicle never breaks its storyboards.
2. **Plain text for people and programs.** Inputs diff, grep and edit like code.
3. **Same inputs, same video.** A video is a pure function of its chronicle, storyboard and assets: no timers, no wall
   clock, no machine-dependent fonts.
4. **A thin layer over mature tools.** Headless Chrome draws, ffmpeg assembles, asciinema plays terminals. kinesmith
   joins them; it does not replace them.
5. **Build for the next real video.** A new scene or event kind arrives when a video needs it, not before.

The [mission](../../design/mission.md) says more.

## How a video is made

```mermaid
flowchart LR
    chronicle["chronicle + assets"] --> player
    storyboard --> player
    player["player<br/>(HTML, CSS, TypeScript;<br/>a pure function of t)"] --> stepper["frame stepper<br/>(headless Chrome, 2x)"]
    stepper -- PNG frames --> ffmpeg
    narration["narration lines"] --> speech
    speech -- "clips + caption timings" --> ffmpeg
    music["music cues"] --> ffmpeg
    ffmpeg --> outputs
```

- **`kinesmith`** is a command-line program. `kinesmith check` checks a chronicle or a storyboard; `kinesmith preview`
  serves the player with a time slider; `kinesmith render` writes the print.
- **The player** is a web page that draws the frame for any video time. It is the same page in preview and in render,
  and it loads its fonts from files kept beside it.
- **The frame stepper** opens the player once in headless Chrome, sets the time for each frame at 30 frames a second,
  and takes a screenshot at twice the size.
- **Speech** turns each narration line into a clip through a configured provider. Clips are kept by a hash of their
  line, so only changed lines are spoken again.
- **ffmpeg** assembles the frames and clips, mixes in the music, normalises loudness and encodes the outputs.

## Who it is for

- **People who make the videos,** writing and tidying chronicles and storyboards in an editor.
- **Programs that record what happened,** such as test harnesses, chat loggers and terminal recorders, writing
  chronicles directly. A recorder written in Rust can use the [SDK](reference/sdk.md).

## What is built today

kinesmith is not finished. Today:

- `kinesmith check` checks a chronicle, and a storyboard against its chronicle.
- `kinesmith preview` serves a storyboard in the player.
- `kinesmith render` speaks each scene's narration, keeping the clips in the clip store, and writes the print's frames
  as 4K PNGs. It does not yet encode the video or write captions.
- The player draws `chat`, `mail`, `pages`, `card` and `still` scenes, and `cut`, `fade` and `slide` transitions.

Not built yet, and refused by the check so that no video comes out silently wrong: the vertical (9:16) layout, music
cues, `terminal` scenes, `zoom` transitions, trimming messages, and a few `pages` options. The
[Not yet available](cookbook/roadmap/index.md) pages list what is planned.

## A first taste

A chronicle, `hello.chronicle.jsonl`, is a header and then one event per line:

```json
{"kinesmith": 1, "title": "Hello", "started": "2026-12-14T09:00:00Z", "actors": {"ana": {"name": "Ana"}, "bo": {"name": "Bo"}}, "conversations": {"chat": {"title": "Chat"}}}
{"t": 0.0, "kind": "marker", "id": "start", "label": "Hello"}
{"t": 0.5, "kind": "message", "id": "hi", "actor": "ana", "text": "Hello, world!"}
{"t": 3.0, "kind": "message", "id": "reply", "actor": "bo", "reply_to": "hi", "text": "Hello, Ana."}
```

A storyboard, `hello.storyboard.toml`, tells it as a title card and then a chat on Ana's phone:

```toml
kinesmith = 1
chronicle = "hello.chronicle.jsonl"
layout = "16:9"

[[scene]]
kind = "card"
text = "Hello, world"
seconds = 3

[[scene]]
kind = "chat"
viewer = "ana"
from = "start"
to = "reply"
```

[Your first video](cookbook/first-video.md) takes this pair from `kinesmith check` to a finished print.
