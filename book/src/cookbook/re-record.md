# Re-record a session without breaking its storyboards

Record a session, write a storyboard for it, then record the session again: the times change, and new events appear
between the markers. The storyboard still checks and renders, unchanged, because its anchors are named for their place
in the session.

*Every command on this page was run on kinesmith 0.1.0, built from commit `8f5041a`.*

## What you'll have at the end

One storyboard, `booking.storyboard.toml`, rendered twice: a 13.2-second video of the first recording, and a
17.9-second video of the second, which has a question and answer the first didn't.

## What you need

- kinesmith and its player, built as in [Installation](../installation.md), with Chrome and ffmpeg for `render`.
- [A conversation on a phone](phone-conversation.md) done, or the same knowledge.

## Steps

### 1. Write the first recording

A test harness has Ana book a table with a café's booking desk, in two turns. Save this as
`booking.chronicle.jsonl`:

```json
{{#include files/re-record/booking.chronicle.jsonl}}
```

The harness names every id for its place in the session: `turn-1` is the marker that starts the first turn,
`turn-1.ask` is what Ana asks in it, and `turn-1.reply` is the desk's answer. It never copies the chat service's own
message ids, which are new on every run.

### 2. Write the storyboard

Save this as `booking.storyboard.toml`:

```toml
{{#include files/re-record/booking.storyboard.toml}}
```

Each scene runs from one marker to the next. It names no message at all, so it shows whatever the turn holds.

### 3. Check and render it

```sh
kinesmith check booking.storyboard.toml
kinesmith render booking.storyboard.toml
```

```text
booking.storyboard.toml: ok
narration: 0 spoken, 0 from the clip store
frame 396 of 396
narration track: making
master: encoding
web WebM: encoding
web MP4: encoding
thumbnail and poster: none, as no scene sets thumbnail_s
chapters: writing
booking.render
```

```sh
ffprobe -v error -show_entries format=duration -of compact booking.render/booking.web.mp4
cat booking.render/booking.chapters.txt
```

```text
format|duration=13.200000
0:00 Asking for a table
0:07 Booking it
```

### 4. Record it again

The next day the harness runs again. This time the desk asks whether Ana wants to sit inside or on the terrace before
it answers, and every time is different. Save the new recording over `booking.chronicle.jsonl`:

```json
{{#include files/re-record/booking-2.chronicle.jsonl}}
```

The two new messages sit between `turn-1` and `turn-2`, named `turn-1.check` and `turn-1.check.answer` for their
place. Every id the first recording had is still here, for the same moment.

### 5. Check and render the same storyboard

```sh
kinesmith check booking.storyboard.toml
kinesmith render booking.storyboard.toml
```

```text
booking.storyboard.toml: ok
narration: 0 spoken, 0 from the clip store
frame 537 of 537
narration track: making
master: encoding
web WebM: encoding
web MP4: encoding
thumbnail and poster: none, as no scene sets thumbnail_s
chapters: writing
booking.render
```

```sh
ffprobe -v error -show_entries format=duration -of compact booking.render/booking.web.mp4
cat booking.render/booking.chapters.txt
```

```text
format|duration=17.900000
0:00 Asking for a table
0:12 Booking it
```

The first scene now shows the desk's question and Ana's answer too, so it is longer, and the second chapter starts
later. Nothing in the storyboard changed.

## What can go wrong

- **``scene 1 (chat): to = "msg-48213" is not an id in booking.chronicle.jsonl``.** The recorder copied the chat
  service's own message id, and the new recording has a different one. `check` exits with 1. Have the recorder name
  ids for their place in the session, and anchor scenes on markers where you can.
- **A new turn doesn't show.** A storyboard shows only the ranges its scenes name. If the new recording has a
  `turn-3`, add a scene for it.
- **A scene shows the wrong moment.** The recorder named the same id for a different moment, such as numbering
  messages across the whole session (`message-4`) rather than within their turn. Every message after a new one then
  moves up a number.

## Reference

- [Chronicle: ids and anchors](../reference/chronicle.md#ids-and-anchors): how a recorder names ids.
- [Chronicle: `marker`](../reference/chronicle.md#marker).
- [Storyboard: `chat` and `mail`](../reference/storyboard.md#chat-and-mail): `from` and `to`.
- Next: [skip the long waits](skip-waits.md).
