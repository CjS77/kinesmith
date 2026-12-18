# Storyboard

A storyboard says how to tell a [chronicle](chronicle.md): the video's shape, its scenes in order, how long the waits
take, what is said over each scene, and how one scene gives way to the next. The chronicle holds what happened; the
storyboard holds every choice about showing it.

**A print** is the video one storyboard makes. One chronicle can have many storyboards, so many prints: a full
walkthrough, a 30-second clip of one moment, a vertical print for a phone. Each tells the same facts, and recording the
session again breaks none of them, since a storyboard names the chronicle's events only by their
[ids](chronicle.md#ids-and-anchors).

This page is the reference for the format. Its tables come from the
[storyboard schema](../../../schema/storyboard.md), which defines every field once.

## The file

A storyboard is a TOML file named `<print>.storyboard.toml`, such as `sales.storyboard.toml` or
`sales-vertical.storyboard.toml`. kinesmith knows a storyboard by that ending.

**Every path a storyboard names is relative to the storyboard file:** its `chronicle`, a `pages` scene's PDF, a
`still`'s picture, a music cue's file. Keep the storyboard beside its chronicle and the paths stay short:

```text
sales.chronicle.jsonl
sales.storyboard.toml
sales-vertical.storyboard.toml
assets/
    sales-chart.png
    sales-week-50.pdf
```

The examples on this page are pieces of two whole storyboards over the
[chronicle reference's example](chronicle.md): Naomi is asked by Rita for last week's sales, gets Rita's approval, and
mails the figures to Charlie. Put together in order, the pieces form `sales.storyboard.toml`, a 16:9 print, and
`sales-vertical.storyboard.toml`, a 9:16 one. A test runs `kinesmith check` on both. The 16:9 storyboard checks. The
9:16 one uses things v1.0 reads but doesn't draw yet, and the check refuses it for those alone (see
[Not drawn in v1.0](#not-drawn-in-v10)).

The pictures on this page are frames of the 16:9 print, taken from `kinesmith preview`.

## The top level

{{#include ../../../schema/storyboard.md:top-level}}

- **`layout`** is the print's shape: `"16:9"` for a screen, `"9:16"` for a phone held upright. Each layout is drawn for
  its own shape, not cropped from the other.
- **`voice`** speaks every scene's narration. It names a voice in the [project settings](settings.md), which say which
  speech model and which of its voices to use.
- **`device`** is what `chat` and `mail` scenes are drawn on: a phone in the middle of the stage, or a browser window
  filling most of it. A scene's own `device` wins over this one.
- **`[pace]`** sets how long the session's waits take on screen. See [Pace](#pace).
- **`[[music]]`** lays a sound file under the print, from the start or a chapter to the end or another chapter. Music
  is not mixed in v1.0; see [Music cues and ducking](../cookbook/roadmap/music.md).

The 16:9 example starts like this:

```toml
{{#include examples/storyboards/sales/01-top.toml}}
```

## How long a scene lasts

{{#include ../../../schema/storyboard.md:scene-length}}

**A worked example.** The 16:9 example's `chat` scene runs `from = "part-1"` `to = "part-2"` in the `hq`
conversation, with Rita as the viewer, an idle limit of 2.0 s and a hold of 1.5 s. Its events span 25.0 s of
chronicle time:

| Wait                                    | Chronicle time | After pacing |
|-----------------------------------------|---------------:|-------------:|
| `part-1` to Rita's message              |          0.4 s |        0.4 s |
| Rita's message to her edit              |          1.7 s |        1.7 s |
| The edit to Naomi starting to type      |          0.4 s |        0.4 s |
| Naomi typing                            |          1.5 s |        1.5 s |
| Naomi stops typing to the `sales.query` |          3.4 s |    **2.0 s** |
| The query to the terminal recording     |          0.6 s |        0.6 s |
| The terminal recording to the poll      |         12.0 s |    **2.0 s** |
| The poll to Rita's answer               |          4.2 s |    **2.0 s** |
| Rita's answer to `part-2`               |          0.8 s |        0.8 s |
| **The events**                          |     **25.0 s** |   **11.4 s** |

1. **Pacing** cuts the three waits longer than 2.0 s down to 2.0 s: the events now last 11.4 s.
2. **The composing window:** Rita's message comes 0.4 s after the scene starts, so that wait is lengthened to 1.5 s,
   and everything after it moves 1.1 s later: 12.5 s.
3. **The hold** keeps the last frame on screen for 1.5 s more: **14.0 s**.

Its narration, 13 words, takes about 5 s to speak, well inside the 14.0 s, so the scene lasts 14.0 s.

## Fields every scene may have

{{#include ../../../schema/storyboard.md:scene-fields}}

- **`narration`** is spoken in the storyboard's `voice`, starting `offset_s` after the scene starts, and its text
  becomes the print's captions. `render` speaks each narration once and keeps the clip, so rendering again doesn't
  speak it again. `preview` never speaks: until a clip exists, it times one at 2.5 words a second. A scene too short
  for its narration is lengthened to fit it, holding its last frame. The example's `mail` scene has 3.8 s of events and
  hold, but its narration starts at 0.5 s and takes about 4.4 s, so the scene lasts 4.9 s.
- **`chapter`** starts a chapter, with this name, at the scene's start. Chapters are listed in the print's chapters
  file (see [Outputs](outputs.md)), and a music cue may start or end at one. A marker's `label` is a good name for a
  chapter that starts there.
- **`transition_in` and `transition_out`** are how the scene arrives and leaves. See [Transitions](#transitions).
- **`thumbnail_s`** picks the frame for the print's thumbnail and poster: that many seconds into this scene. Only one
  scene may have it.

The 16:9 example's `mail` scene has all of them but `transition_out`:

```toml
{{#include examples/storyboards/sales/05-mail.toml}}
```

## Scene kinds

{{#include ../../../schema/storyboard.md:kinds}}

### `chat` and `mail`

{{#include ../../../schema/storyboard.md:chat-and-mail}}

**`chat`** draws the conversation as a messaging app on the device. The viewer's messages are on the right, everyone
else's on the left with their initials. Who is typing is shown; an edit changes a bubble's text in place; a tool call
is a one-line chip; a poll is a card with its options, and the viewer's answer is drawn as a touch; reactions sit
under what they react to. Each of the viewer's own messages is typed into the compose bar before it is sent.

```toml
{{#include examples/storyboards/sales/04-chat.toml}}
```

![The chat scene: Rita's message with Naomi's ✅ under it, Naomi's sales.query chip and the poll, with Rita's touch on Send](images/chat.jpg)

**`mail`** draws the conversation as a mail thread: each mail with its sender, subject, text and attachments, the
newest at the bottom. Here the viewer is Charlie, on a browser, and the `tap` on the spreadsheet's chip leads into the
`pages` scene after it.

```toml
{{#include examples/storyboards/sales/05-mail.toml}}
```

![The mail scene: Naomi's mail with its attachment, and the skip chip saying 4 min 45 s later](images/mail.jpg)

`trim` is not drawn in v1.0, so it appears only in the 9:16 example:

```toml
{{#include examples/storyboards/sales-vertical/02-chat.toml}}
```

### `pages`

{{#include ../../../schema/storyboard.md:pages}}

The pages are drawn as paper on the stage, with each callout's text beside the page and a line to the point it marks.
In v1.0, `images`, `move = "zoom"` and a callout without `at` are not drawn yet.

```toml
{{#include examples/storyboards/sales/06-pages.toml}}
```

![The pages scene: the sales report, panning, with the callout on the week's total](images/pages.jpg)

### `card`

A card is text on its own, centred on the stage, for a title or an end card. It lasts its `seconds`. In its `text`,
`{duration}` is replaced with the chronicle's duration and `{length}` with the print's length, so an end card can say
how much time the print saves.

```toml
{{#include examples/storyboards/sales/03-card.toml}}
```

```toml
{{#include examples/storyboards/sales/08-card.toml}}
```

![The title card](images/card.jpg)

### `still`

A still is one picture, such as a screenshot the recorder saved, fitted inside the stage and keeping its shape, with its
`label` under it. It lasts its `seconds`.

```toml
{{#include examples/storyboards/sales/07-still.toml}}
```

![The still: the shop's dashboard, with its label](images/still.jpg)

### `terminal`

A terminal scene plays an asciicast, a terminal session recorded by asciinema, such as the one a chronicle's
`terminal` event names. **It is not drawn in v1.0:** the player that draws asciicasts isn't shipped yet, and
`kinesmith check` refuses a `terminal` scene. See [Terminal scenes](../cookbook/roadmap/terminal.md).

```toml
{{#include examples/storyboards/sales-vertical/03-terminal.toml}}
```

## Transitions

{{#include ../../../schema/storyboard.md:transitions}}

{{#include ../../../schema/storyboard.md:transition-rules}}

- **`cut`** changes from one scene to the next between two frames. It takes no time, and is what a scene without a
  transition gets.
- **`fade`** darkens the scene to black over its last `duration_s` on the way out, and brings it up from black over its
  first `duration_s` on the way in. The example's title card fades in over 0.5 s and out over 0.5 s, then the chat
  scene starts with a cut.
- **`slide`** pushes one scene out as the next comes in. In the example, the `mail` scene slides in to the left over
  its first 0.6 s, and the chat scene's last frame leaves by the left edge.
- **`zoom`** is not drawn in v1.0, and `kinesmith check` refuses it. The 9:16 example's `terminal` scene zooms in from
  the bottom-right corner, over the scene before it for its first second.

A scene's transitions must fit inside it: its `transition_in` and `transition_out` together may last no longer than
the scene. A `chat` or `mail` scene's length is known only after pacing, so `preview` and `render` report a scene they
don't fit, not `check`.

## Pace

A session has long waits: a query that takes minutes, a reply that comes an hour later. `[pace]` makes them short on
screen.

- **`idle_limit_s`** is the longest a wait may take. Every wait between two of a `chat` or `mail` scene's events that
  is longer is cut down to it. Without it, every wait takes as long as it really did.
- **`show_skips`** draws a **skip chip** where a wait was cut, saying how much time really passed, such as
  `4 min 45 s later`. Set it to `false` to cut waits without saying so.
- **`hold_s`** keeps a `chat` or `mail` scene's last frame on screen after its last event, so it can be read.

```toml
{{#include examples/storyboards/sales/02-pace.toml}}
```

Before and after: the 16:9 example without `idle_limit_s`, and with it set to 2.0.

| Scene               | No idle limit             | `idle_limit_s = 2.0` |
|---------------------|---------------------------|----------------------|
| `chat`, in `hq`     | 27.6 s                    | 14.0 s               |
| `mail`, Charlie's   | 286.5 s                   | 4.9 s                |
| **The whole print** | **332.1 s (5 min 32 s)**  | **36.9 s**           |

Charlie's reply came 284.7 s after Naomi's mail. With the idle limit, that wait takes 2.0 s, and the skip chip says
`4 min 45 s later` (see the [mail scene's picture](#chat-and-mail)).

## Not drawn in v1.0

kinesmith v1.0 reads every field on this page, but doesn't draw all of them yet. So that nobody renders a video that
is silently wrong, `kinesmith check` refuses each of these with `not drawn yet in this version`:

- `layout = "9:16"`;
- `[[music]]` cues;
- a `terminal` scene;
- a `zoom` transition;
- `trim` in a `chat` scene;
- a `pages` scene's `images`, `move = "zoom"`, and a callout without `at`;
- `device = "tablet"`.

See [Not yet available](../cookbook/roadmap/index.md) for what is planned. The 9:16 example uses several of them. Its
top level, and the music cue it ends with:

```toml
{{#include examples/storyboards/sales-vertical/01-top.toml}}
```

```toml
{{#include examples/storyboards/sales-vertical/04-music.toml}}
```

`kinesmith check` reports exactly what v1.0 can't draw:

```text
sales-vertical.storyboard.toml: layout: "9:16": not drawn yet in this version
sales-vertical.storyboard.toml: music cue 1: not drawn yet in this version
sales-vertical.storyboard.toml: scene 1 (chat): trim: not drawn yet in this version
sales-vertical.storyboard.toml: scene 2 (terminal): kind: not drawn yet in this version
sales-vertical.storyboard.toml: scene 2 (terminal): transition_in: not drawn yet in this version
```

## What `kinesmith check` reports

`kinesmith check` reads the storyboard and its chronicle and reports every fault it finds, each with the scene's number
and kind. It prints `<file>: ok` and exits with 0 when there are none, and exits with 1 when there are. When the
chronicle itself has faults, it reports those, as on the [chronicle page](chronicle.md#what-kinesmith-check-reports),
and checks the storyboard once they are fixed.

```sh
kinesmith check sales.storyboard.toml
```

Two common faults are a person's name typed in place of their actor id, and an anchor that isn't in the chronicle,
often a typo. Here the chat scene says `viewer = "rita"`, but Rita's id is `owner`, and `to = "part-1.aprove"`:

```text
sales.storyboard.toml: scene 2 (chat): viewer = "rita" is not an actor in sales.chronicle.jsonl
sales.storyboard.toml: scene 2 (chat): to = "part-1.aprove" is not an id in sales.chronicle.jsonl
```

Fix each scene it names and check again.
