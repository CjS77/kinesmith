# Mail in a browser, and several conversations

Tell a session that happened in two places: a chat between friends, and the mail one of them sent to book a table.
Draw the mail in a browser, show a screenshot of the booking page, and switch between the conversations from scene to
scene.

*Every command on this page was run on kinesmith 0.1.0, built from commit `8f5041a`.*

## What you'll have at the end

A 19-second video, `lunch.web.mp4`, of 22 minutes: Ana asks Bo to book lunch, on her phone; Bo's mail to the café and
its reply, in his browser; the café's booking page; and Bo telling Ana it's booked.

## What you need

- kinesmith and its player, built as in [Installation](../installation.md), with Chrome and ffmpeg for `render`.
- The screenshot: [`booking.png`](files/mail-and-conversations/assets/booking.png), saved as `assets/booking.png`. It
  comes from a [Typst](https://typst.app) source, [`booking.typ`](files/mail-and-conversations/src/booking.typ).
- [A conversation on a phone](phone-conversation.md) done, or the same knowledge.

## Steps

### 1. Write the chronicle

Save this beside the `assets/` folder as `lunch.chronicle.jsonl`:

```json
{{#include files/mail-and-conversations/lunch.chronicle.jsonl}}
```

- **Two conversations** in the header: `walk`, the friends' chat, and `bo-mail`, Bo's inbox. With more than one,
  every message names its `conversation`.
- **A mail is a `message` with a `subject`.** Its sender is its `actor`, shown with the actor's `handle`.
- **The markers** `ask`, `mail` and `done` belong to no conversation, so any scene can start or end on one.

### 2. Write the storyboard

Save this as `lunch.storyboard.toml`:

```toml
{{#include files/mail-and-conversations/lunch.storyboard.toml}}
```

- **Each `chat` or `mail` scene names its `conversation`.** The print switches from the friends' chat to Bo's inbox
  and back at the scenes' edges.
- **The `mail` scene** draws Bo's inbox as a thread of mails, each with its subject, its sender and its text.
  **`device = "browser"`** draws it in a browser window, not on a phone.
- **The `still`** shows the screenshot the recorder saved, fitted to the stage, with its `label` under it, for its
  `seconds`. A still names its file in the storyboard; it is no event in the chronicle.
- **The last scene** goes back to the chat, from the marker `done`. A scene shows only its own events, so it starts
  with an empty chat.

`examples/ua-5-meeting`, in kinesmith's repository, does the same at more length: a chat, two people's inboxes and a
still of a calendar.

### 3. Check it

```sh
kinesmith check lunch.storyboard.toml
```

```text
lunch.storyboard.toml: ok
```

### 4. Render it

```sh
kinesmith render lunch.storyboard.toml
```

```text
narration: 0 spoken, 0 from the clip store
frame 570 of 570
narration track: making
master: encoding
web WebM: encoding
web MP4: encoding
thumbnail and poster: none, as no scene sets thumbnail_s
lunch.render
```

```sh
ffprobe -v error -show_entries format=duration -of compact lunch.render/lunch.web.mp4
```

```text
format|duration=19.000000
```

The café's reply came 20 minutes after Bo's mail. The idle limit cuts that to 2 seconds, and a skip chip in the
browser says `20 min later`.

## What can go wrong

- **``scene 2 (mail): conversation is left out, but lunch.chronicle.jsonl has 2 conversations; name one``.** With
  more than one conversation, a `chat` or `mail` scene names its `conversation`.
- **``scene 2 (mail): to = "done.booked" is not in conversation "bo-mail"``.** A scene's `from` and `to` are its own
  conversation's events or markers. `done.booked` is in the chat.
- **``scene 3 (still): `file`: no file at ./assets/booking.jpg``.** A still's `file` is relative to the storyboard,
  and must be there when you check.
- **A mail's recipients don't show.** The chronicle doesn't record them. A mail shows its sender, subject, text and
  attachments.

Each of the first three makes `check` exit with 1.

## Reference

- [Storyboard: `chat` and `mail`](../reference/storyboard.md#chat-and-mail): `conversation`, `viewer` and `device`.
- [Storyboard: `still`](../reference/storyboard.md#still).
- [Chronicle: the header](../reference/chronicle.md#the-header): conversations, and actors' `handle`.
- [Chronicle: `message`](../reference/chronicle.md#message): `subject`.
- Next: [fades and slides](transitions.md).
