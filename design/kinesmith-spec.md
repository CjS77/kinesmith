# kinesmith: high-level spec

|            |                                                                                                    |
|------------|----------------------------------------------------------------------------------------------------|
| **Status** | Draft 0.1, the high-level shape agreed on 2026-12-15. Formats are sketched, not fixed              |
| **Name**   | kinesmith (*kine-*, motion; *-smith*, maker). Fallback: découpage                                  |
| **Origin** | Naomi's research on demo videos from UA tests. kinesmith is its own project and knows nothing of Naomi |

kinesmith turns a **chronicle**, an account of what happened, into videos. A
**storyboard** says how to show it. One chronicle leads to many storyboards, and each
storyboard to one video: a 75-second marketing cut and a 4-minute training cut are two
storyboards over the same chronicle.

A chronicle can be recorded by a program (a test harness, a chat logger, a terminal
recorder), written by hand, or both: a recorded chronicle tidied by hand, or a scene that
never happened written from scratch. kinesmith doesn't care which.

---

## 1. Principles

- **Facts and telling are separate files.** The chronicle says what happened; storyboards
  say how to show it. Regenerating a chronicle, by re-running whatever recorded it, leaves
  its storyboards working, because they refer to markers and event ids, not to words.
- **Plain text, made for people and programs.** JSON lines for the chronicle, TOML for
  storyboards. Both diff and grep well, and both can be written in an editor.
- **A video is a pure function of its inputs.** The player draws time `t` from the
  chronicle, the storyboard and the assets, with no timers and no wall clock. Frames are
  captured one by one, so any render of the same inputs is the same video.
- **Mature tools underneath.** Headless Chrome draws, ffmpeg assembles. kinesmith is the
  thin layer between them.
- **Build for the next real video, not for every video.** A new scene kind or event kind
  enters the spec when a video needs it.

## 2. Prior art it builds on

- **asciinema.** Its asciicast format is a header line followed by one JSON event per line.
  It can be written while the session happens, it streams, and it diffs and greps well. The
  chronicle copies that shape.
  - **Timing is data,** compressed when played, not edited out: asciicast's
    `idle_time_limit` is kinesmith's time-skip.
  - **Markers** (`m` events) become chapters and the storyboard's anchors.
  - **The split into recorder, player and converter** (`asciinema rec`, asciinema-player and
    agg; Rust CLIs, a JavaScript player) is kinesmith's split too.
- **asciinema-player and agg, directly.** A *terminal* scene plays an asciicast inside the
  frame through asciinema-player. A terminal session needs no new rendering code.
- **VHS (charmbracelet).** A declarative `.tape` goes in, a GIF or MP4 comes out. The model
  for a storyboard that is a script, not a timeline in an editor.
- **Headless Chrome, frame by frame.** The technique Remotion and HyperFrames use. kinesmith
  starts with its own small stepper; because the player is plain HTML driven by `t`, moving
  to either later is cheap.

## 3. The chronicle

`<name>.chronicle.jsonl`, with an `assets/` folder beside it.

**Line 1, the header:**

```json
{"kinesmith": 1, "title": "Report on our standard template",
 "started": "2026-12-14T09:12:03Z", "time_zone": "Europe/Lisbon", "duration_s": 512.4,
 "actors": {
   "owner": {"name": "Rita", "avatar": "assets/rita.png", "side": "right"},
   "naomi": {"name": "Naomi", "avatar": "assets/naomi.png", "side": "left"}
 }}
```

**Every further line is one event,** with its time in seconds from the start, `t`:

```json
{"t": 0.0,   "kind": "marker", "id": "turn-1", "label": "The first request"}
{"t": 0.4,   "kind": "message", "id": "e1", "actor": "owner", "text": "Write a report using our standard template …"}
{"t": 3.1,   "kind": "typing", "actor": "naomi", "on": true}
{"t": 41.0,  "kind": "tool_call", "actor": "naomi", "tool": "shell", "summary": "typst compile report.typ", "ok": true}
{"t": 182.6, "kind": "message", "id": "e7", "actor": "naomi", "text": "Here is the report: …"}
{"t": 182.9, "kind": "file", "id": "e8", "actor": "naomi", "path": "assets/turn-1/report.pdf", "mime": "application/pdf"}
{"t": 190.0, "kind": "edit", "id": "e9", "replaces": "e7", "text": "Here is the report, with sources: …"}
```

- **Event kinds in v1:** `marker`, `message`, `edit`, `redaction`, `typing`, `poll`
  (question and options), `poll_answer`, `file`, `tool_call` and `terminal` (an asciicast in
  `assets/`).
- **Ids are optional,** but anything a storyboard refers to needs one. Markers always have
  one.
- **Hand-written times** may be rough. A storyboard's pacing decides what the viewer sees.
- **Files are paths into `assets/`.** The chronicle never holds bytes.
- **Unknown kinds and fields are refused at load,** with the line number, so a mistake
  isn't silently dropped.

## 4. Storyboards

`<cut>.storyboard.toml`. A storyboard names its chronicle, its layout and its scenes, in
order.

```toml
chronicle = "ua-1.chronicle.jsonl"
layout = "16:9"                 # or "9:16" for a vertical cut, from the same chronicle
voice = "narrator"              # a voice named in the project's settings

[pace]
idle_limit_s = 2.0              # waits longer than this are skipped …
show_skips = true               # … with a chip that shows the real time that passed

[[scene]]
kind = "card"
text = "A finished report, from one message."
seconds = 5

[[scene]]
kind = "chat"
from = "turn-1"                 # a marker, or an event id
to = "e8"
narration = "Rita asks for a report on the company's own template."

[[scene]]
kind = "pages"
file = "assets/turn-1/report.pdf"
pages = [1, 3, 4]
move = "pan"
callouts = [{ page = 1, text = "Your template" }]
narration = "Ten sections, on the house style."

[[scene]]
kind = "card"
text = "Real session: {duration}. Shown in {length}."
seconds = 6

[[music]]
file = "assets/bed.mp3"
from = "start"
to = "end"
direction = "in the background, for mood; never drowns out speech"
```

- **Scene kinds in v1:**
  - `chat`: a range of the chronicle, drawn as a conversation;
  - `pages`: a PDF's pages or images, with pan, zoom and before/after;
  - `terminal`: an asciicast, through asciinema-player;
  - `card`: title and end cards, which may show `{duration}` from the chronicle and
    `{length}` of the video;
  - `still`: a screenshot, with an optional label.
- **Narration** is a line per scene, spoken by the storyboard's voice. Captions are made
  from the same lines.
- **Music cues** carry a director's note in words, saying how the track should sit in the
  mix. The music itself is made elsewhere; kinesmith mixes it.
- **Chapters** come from scenes that have a `chapter = "…"`.
- **Trimming** a message for a short cut is done in the storyboard (`trim = "…"`), never by
  editing the chronicle.

## 5. The pipeline

```
chronicle + assets ──┐
                     ├─> player (HTML/CSS/TS, a pure function of t) ─> frame stepper (headless Chrome, 2x)
storyboard ──────────┘                                                    │ PNG frames
narration lines ─> speech ─> clips + caption timings ──────────┐          │
music cues ────────────────────────────────────────────────────┴─> ffmpeg ─> outputs
```

- **`kinesmith` is a Rust CLI:** `kinesmith check` validates a chronicle and its
  storyboards; `kinesmith preview` serves the player with a time slider; `kinesmith render`
  writes the outputs.
- **The player** is HTML, CSS and TypeScript with no framework, and the same page in
  preview and in render. Two stylesheets, 16:9 and 9:16. Fonts are loaded from files kept
  beside it, so a render doesn't depend on what the machine has installed.
- **The frame stepper** opens the page once, sets `t` for each frame at 30 fps, and takes a
  screenshot at 2x over the DevTools protocol.
- **Speech:** the narration's provider is configured. Clips are kept by a hash of their line,
  so only changed lines are spoken again.
- **ffmpeg** assembles the frames and clips, ducks the music under the voice
  (`sidechaincompress`), normalises loudness (`loudnorm`) and encodes.

## 6. Outputs

| Output     | Spec                                                                                   |
|------------|----------------------------------------------------------------------------------------|
| Master     | 3840x2160, 30 fps, H.264 High, CRF about 16, BT.709; AAC 48 kHz                         |
| Web        | 1080p: WebM (AV1, Opus) first, MP4 (H.264, AAC) as the fallback; a poster frame         |
| Vertical   | 1080x1920 from the 9:16 storyboard, re-rendered rather than cropped; captions burned in |
| Captions   | `.srt` and `.vtt` from the narration lines                                              |
| Chapters   | A text file for a video description                                                     |
| Thumbnail  | A named frame, 3840x2160 PNG                                                            |

## 7. Not in v1

- **Lip-synced avatars** (a portrait that speaks the narration). They are wanted later.
  When they come they are most likely a scene that places a clip made by a separate
  generation step. The spec only needs room for new scene kinds.
- **Other languages.** Narration is kept as one file per language, so they can be added.
- **Upload automation.** kinesmith writes the files, and people upload them.
- A timeline editor, 60 fps, model-made edits, and screen-recording of real applications.

## 8. Open

- The exact chronicle and storyboard schemas, versioned by the header's `kinesmith` field.
- How a `chat` scene draws streamed edits, polls and file chips.
- The speech provider (its licence for commercial use decides it), and the voice.
- The repository, licence and the first video to build against.
