# A conversation on a phone

Draw a chat on one person's phone: their messages on the right, the other side's on the left, a PDF sent in the chat,
and a touch on it that opens the PDF in the next scene.

*Every command on this page was run on kinesmith 0.1.0, built from commit `327219d`.*

## What you'll have at the end

An 11.7-second video, `walk.web.mp4`. On Ana's phone, she asks Bo about Saturday; Bo types, then sends a message with
the plan as a PDF; Ana answers; her finger touches the PDF's chip, and the PDF fills the screen.

## What you need

- kinesmith and its player, built as in [Installation](../installation.md), with Chrome and ffmpeg for `render`.
- `pdftoppm`, from Poppler, to draw the PDF's pages.
- The PDF Bo sends: [`route.pdf`](files/phone-conversation/assets/route.pdf). Save it as `assets/route.pdf`. Its source
  is [`route.typ`](files/phone-conversation/src/route.typ), for [Typst](https://typst.app).
- [Your first video](first-video.md) done, or the same knowledge.

## Steps

### 1. Write the chronicle

Save this beside the `assets/` folder as `walk.chronicle.jsonl`:

```json
{{#include files/phone-conversation/walk.chronicle.jsonl}}
```

- **The ids** name each moment for its place in the session, `plan.ask`, `plan.yes`, so a storyboard keeps working when
  the session is recorded again.
- **`typing`** turns Bo's typing dots on at 2.0 s and off at 6.5 s.
- **The `file`** is `attached_to` Bo's message, so it is drawn as a chip in his bubble. Its `name` is what the chip
  says.

### 2. Write the storyboard

Save this as `walk.storyboard.toml`:

```toml
{{#include files/phone-conversation/walk.storyboard.toml}}
```

- **`viewer = "ana"`** puts the conversation on Ana's phone. Her messages sit on the right, and each is typed into the
  compose bar before it is sent. Bo's sit on the left, with his initial.
- **`idle_limit_s = 2.0`** cuts the 4.5 seconds Bo spends typing to 2 seconds, and a chip says `5 s later`.
- **`tap = "plan.route"`** plays Ana's touch on the PDF's chip as the scene ends, leading into the `pages` scene, which
  shows the PDF for 3 seconds.

### 3. Check it

```sh
kinesmith check walk.storyboard.toml
```

```text
walk.storyboard.toml: ok
```

### 4. Watch it, then render it

```sh
kinesmith preview walk.storyboard.toml
```

```text
Previewing at http://127.0.0.1:44003/?preview
```

Scrub to the end of the chat to see the touch on the chip. Then stop the preview with Ctrl-C, and render:

```sh
kinesmith render walk.storyboard.toml
```

```text
narration: 0 spoken, 0 from the clip store
frame 351 of 351
narration track: making
master: encoding
web WebM: encoding
web MP4: encoding
thumbnail and poster: none, as no scene sets thumbnail_s
walk.render
```

The video is `walk.render/walk.web.mp4`.

### 5. Start mid-conversation

A scene's `from` and `to` are any two ids in the conversation, both included. To start at Bo's answer, leaving Ana's
question out, save a copy as `late.storyboard.toml` with `from` changed:

```toml
from = "plan.yes"
```

```sh
kinesmith check late.storyboard.toml
```

```text
late.storyboard.toml: ok
```

## What can go wrong

- **`scene 1 (chat): tap = "plan.rout" is not an id in walk.chronicle.jsonl`.** `tap` names a file's or message's id,
  exactly; `check` exits with 1.
- **The file doesn't show in the chat.** A file is drawn as a chip in the bubble of the message it is `attached_to`.
  v1.0 doesn't draw a file on its own in a chat.
- **Bo's typing dots stay on.** They show until a `typing` event turns them off; a message doesn't.
- **A wait shows its real length.** Without `[pace]`, every wait takes as long as it really did. Set `idle_limit_s`.

## Reference

- [Storyboard: `chat` and `mail`](../reference/storyboard.md#chat-and-mail): `viewer`, `from`, `to`, `tap`.
- [Storyboard: pace](../reference/storyboard.md#pace): the idle limit, skip chips and the hold.
- [Chronicle: `file`](../reference/chronicle.md#file) and [ids and anchors](../reference/chronicle.md#ids-and-anchors).
- Next: [show a document](show-document.md).
