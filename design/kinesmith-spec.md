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
   "owner": {"name": "Rita", "avatar": "assets/rita.png"},
   "naomi": {"name": "Naomi", "avatar": "assets/naomi.png"}
 },
 "conversations": {"hq": {"title": "HQ"}}}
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
- **A chronicle may hold several conversations,** such as a chat with the owner and a
  customer's mail. Each event names its own; with one conversation, as here, it may be left
  out.

Every field is in [the chronicle schema](../schema/chronicle.md).

## 4. Storyboards

`<cut>.storyboard.toml`. A storyboard names its chronicle, its layout and its scenes, in
order.

```toml
kinesmith = 1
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
viewer = "owner"                # whose device this is
from = "turn-1"                 # a marker, or an event id
to = "e8"
narration = { text = "Rita asks for a report on the company's own template." }

[[scene]]
kind = "pages"
file = "assets/turn-1/report.pdf"
pages = [1, 3, 4]
move = "pan"
callouts = [{ page = 1, text = "Your template" }]
narration = { text = "Ten sections, on the house style.", offset_s = 1.0 }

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
  - `chat`: a range of one conversation, drawn as a chat on a device;
  - `mail`: the same, drawn as a thread of mails;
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
- **Trimming** a message for a short cut is done in the storyboard (`trim = { e7 = "…" }`), never by
  editing the chronicle.
- **Transitions** define how the video moves from one scene to the next. A scene can define `transition_in`, `transition_out`, or 
  both. If omitted, `cut` is the default transition.
  - `cut` - a hard cut in- or out. 
  - `fade` - a fade to, or from black. Takes `duration_s` as a parameter, seconds.
  - `zoom` - overlays the two scenes and zooms the scene in or out. Parameters include `factor`, the start (for zoom in) or end zoom (for 
    zoom out) factor -- less than one, `position` is where the zoomed scene is positioned (`bottom-right`, `center` etc), `duration_s` is the 
    time from full to zoom factor, `overlap_s` is how many seconds the 2 scenes overlap. This lets you have a chat start in the bottom-right 
    corner for 5 seconds, for example, while you see the previous slide generation scene complete and then zoom the chat in over 2 seconds 
    as the transition.
  - `slide` a slide-in/out transition, with `direction` and `duration_s` as parameters.

Every field is in [the storyboard schema](../schema/storyboard.md).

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
  writes the outputs; `kinesmith verify` reads a video's license (§9).
- **The player** is HTML, CSS and TypeScript with no framework, and the same page in
  preview and in render. Two stylesheets, 16:9 and 9:16. Fonts are loaded from files kept
  beside it, so a render doesn't depend on what the machine has installed.
- **The frame stepper** opens the page once, sets `t` for each frame at 30 fps, and takes a
  screenshot at 2x over the DevTools protocol.
  - **Guaranteed:** on the same machine with the same Chrome version, two renders of the same
    inputs write the same frames, byte for byte, with no Chrome flags beyond `--headless`.
    Checked on every frame of both examples, rendered twice in Chrome 159, and by
    `cargo test -p kinesmith --test render -- --ignored`, which renders spans covering every
    scene kind drawn so far.
  - **Not tested:** other Chrome versions and other machines.
  - **Speed:** about 0.14 s a frame. A whole UA-1 render, 1518 frames, took 216 s, and UA-5,
    1485 frames, 194 s: a release build on 24 cores, with a load average of 2 to 6 from other
    renders running at the same time.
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
- **Other languages.** Narration is kept as one file per language, so they can be added independently. The narration field will switch to 
  `#id` rather than pure text at that point, with language choice specified in the `render` command. 
- **Upload automation.** kinesmith writes the files, and people upload them.
- A timeline editor, 60 fps, model-made edits, and screen-recording of real applications.

## 8. How a chat is drawn

**A `chat` or `mail` scene is drawn on a device:** a phone, a tablet or a browser window,
named in the storyboard (`device`). The device's screen is live: messages arrive, the view
scrolls, and typing shows.

The device belongs to one actor, the scene's **`viewer`**. Their messages sit on the right.

- **Markdown.** The player renders a text's Markdown with marked, shipped beside it. Raw HTML
  in a text is escaped and drawn as text.
- **Composing.** In a `chat` scene the viewer's own message doesn't simply arrive: it is
  typed into the composer, the device's text field and send button, letter by letter, and
  then sent at its time. The running order makes room for this (storyboard §2). A `mail`
  scene has no composing.
- **Skip chips.** A skip chip is drawn over the device's screen, near its top, from the
  skip's start to the next event. It reads the time that really passed in the span format,
  then `later`, e.g. `41 s later`. It isn't an item in the message list, so it never splits
  a conversation or a working block, and a `mail` scene draws it the same way.
- **Streamed edits.** An `edit` replaces its message's text in place, at the edit's time.
  The old text is deleted and the new text is drawn as any message's is: no "edited" tag and
  nothing struck out. The bubble changes size to fit. A reply that streams in as a run of
  edits so reads as a reply being written.
- **Polls.** A poll is a card in the conversation: its question, then one button for each
  option. When a `poll_answer` arrives, the chosen option fills and the others dim.
- **File chips.** A file with an image `mime` is drawn as a picture in the bubble. Any other
  file is a chip: an icon for its type, and its name. There are three icons: one for a PDF,
  one for a calendar (`text/calendar`), and one for any other type. A file `attached_to` a
  message is drawn inside that message's bubble, or as that mail's attachment.
- **Working blocks.** A run of `tool_call`s by one actor, with no message, poll or file
  between them, is drawn as one working block in the conversation, on that actor's side.
  The block grows a line as each call returns: the `tool`, its `summary`, and a tick, or a
  cross in the failure colour when `ok` is false. `duration_s` isn't drawn, so the block
  shows only results. `typing` doesn't break a run, and neither does a skip, since the skip
  chip sits over the screen.
- **Touches.** A blue ripple is drawn where the viewer touches the screen, lasting 0.6 s.
  Only the viewer's touches are drawn. The send button's touch plays as the viewer's message
  is sent, at the end of its composing. A poll option's touch plays at the viewer's
  `poll_answer`. A `tap`'s touch, on the chip or message the scene names, ends as the scene
  ends. The ripple is the same on every device.

## 9. License

**What is wanted:**

- A "Created by Kinesmith vNN.nn" watermark is overlaid on every video. Creating videos
  without the watermark requires a commercial license.
- "Created by Kinesmith", the license terms and the website go in every video file's
  metadata.
- A commercial render's metadata carries the license, signed by the developer.
- `kinesmith verify <file>` reads it back.

### 9.1 The license terms

The Kinesmith license is based on **the Elastic License 2.0 (ELv2), for one edition of the code.** The watermark is
the thing a license key switches off.

- Kinesmith is not open source. The free edition is called the **community edition**.
- The license forbids three things: 
  1. disabling or getting round the license key, or removing what the key protects; 
  2. removing the licensor's notices;
  3. and offering the software to others as a hosted service. 
  Everything else is allowed, commercial use with the watermark included.
- Commercially licensed versions will produce videos without the watermark, and have a signature for the license in the video metadata.

**What kinesmith builds on:**

- **asciinema-player** is Apache-2.0, and can be shipped inside the player under any of
  these.
- **agg is GPL-3.0.** kinesmith may run it as a separate program, but may not take its code
  in. v1 needs only asciinema-player.
- **ffmpeg** is run as the copy installed on the machine, not shipped with kinesmith: builds that encode H.264 with x264 are GPL.

### 9.2 The license key

- **A license is a small file:** the licensee's name, contact, a license id and the date it runs to,
  signed by the developer. kinesmith carries the public key.
- **`kinesmith render` with a valid license** leaves the watermark off, and writes the license, its signature and the render's date into 
  the file's metadata. Without one, it draws the watermark and writes the community notice.
- **The check is offline.** kinesmith does not call home.
- **A video rendered within the license's dates stays licensed** after the license runs out.

### 9.3 `kinesmith verify <file>`

| It finds                                  | It says                                   |
|-------------------------------------------|-------------------------------------------|
| A license whose signature is the developer's | `Ok, licensed to XYZ until dd mmm YYYY` |
| A license whose signature isn't            | `Invalid license signature`               |
| No license, and the watermark              | `Community edition`                       |
| No license, and no watermark               | `No license and no watermark found`       |

**A missing signature can't mean "community edition" by itself.** Metadata is lost whenever
a file is re-encoded, and video sites re-encode what is uploaded to them. A file with neither
license nor watermark may be a licensed video that lost its metadata, a community video that
was cropped, or not kinesmith's at all.

**Can it check that the watermark is there? Yes, on a file as kinesmith wrote it.** kinesmith
drew the watermark, so it knows the words, the place and the size for each layout. `verify`
decodes a few frames and compares that corner with the watermark drawn afresh.

- It compares only the words "Created by Kinesmith", since the version may be unknown once
  the metadata is gone.
- Cropping, scaling and heavy compression weaken the match. The answer is a hint, not proof.

**What the scheme doesn't do:**

- **The signature proves the license is real, not whose video it is.** A license can be
  copied from one file's metadata into another's. Tying it to the video would need each
  licensee to sign their renders with a key of their own, named in the license. On the roadmap.
- **A changed build can leave the watermark off.** The license forbids it; nothing in the
  code can prevent it.
- **The render's date is the licensee's own clock.**

So the watermark is an advertisement and an honest nudge, and `verify` is for confirming a
customer's file. Neither catches someone set on cheating.

### 9.4 When a violation is found

A violation is a video known to be kinesmith's, with no watermark, from someone with no
license.

1. **Make sure.** Run `verify` on the original file if it can be had. Look the maker up
   among the licensees: a lapsed customer, or an agency rendering for a licensed client, is
   not a violation. Keep the address, the date and a copy.
2. **Write privately, assuming a mistake,** and offer a license that covers the videos
   already made. Most cases should end here, with a customer.
3. **If that fails, and the case is worth it,** send formal notice and take it to a lawyer.
   ELv2 ends a license on a breach, and gives 30 days from the notice to put it right (to
   check against its text).

