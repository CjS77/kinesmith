# The storyboard schema

|               |                                                                                      |
|---------------|--------------------------------------------------------------------------------------|
| **Status**    | Draft 0.1, a first pass, 2026-12-15. Proposed, not agreed                            |
| **Builds on** | `kinesmith-spec.md` §3 and §4, which sketch the two formats. This file is the detail |
| **Version**   | version 1: `kinesmith = 1` in the storyboard                                         |

`<print>.storyboard.toml`.

Every path a storyboard names, like `chronicle`, is relative to the storyboard file.

## 1 The top level

<!-- ANCHOR: top-level -->
| Field       | Type    | Needed                     | Meaning                                                                                                                                                                                                                                                                                          |
|-------------|---------|----------------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `kinesmith` | integer | yes                        | The format's version: `1`                                                                                                                                                                                                                                                                        |
| `chronicle` | path    | yes                        | The chronicle, relative to this file                                                                                                                                                                                                                                                             |
| `layout`    | string  | yes                        | `"16:9"` or `"9:16"`                                                                                                                                                                                                                                                                             |
| `voice`     | string  | if any scene has narration | A voice named in the project's settings                                                                                                                                                                                                                                                          |
| `device`    | string  | no                         | The device `chat` and `mail` scenes are drawn on, unless a scene says otherwise: `"phone"` (the default), `"tablet"` or `"browser"`                                                                                                                                                              |
| `[pace]`    | table   | no                         | `idle_limit_s`: waits longer than this are skipped; none are if left out. `show_skips`: true (the default) draws a chip with the real time that passed. `hold_s`: a length of zero or more, 1.5 if left out, that a scene stays on screen after its last event; only chat and mail scenes use it |
| `[[scene]]` | tables  | yes                        | The scenes, in order. At least one                                                                                                                                                                                                                                                               |
| `[[music]]` | tables  | no                         | `file`; `from` and `to`, each `"start"`, `"end"` or a chapter's name; `direction`, a note in words that kinesmith doesn't read                                                                                                                                                                   |
<!-- ANCHOR_END: top-level -->

## 2 Fields every scene may have

<!-- ANCHOR: scene-fields -->
| Field            | Type       | Meaning                                                                                                                  |
|------------------|------------|--------------------------------------------------------------------------------------------------------------------------|
| `kind`           | string     | Needed. One of the kinds in §3                                                                                           |
| `narration`      | table      | `text`, spoken over the scene and its caption; `offset_s`, seconds after the scene's start that it begins, 0 if left out |
| `chapter`        | string     | Starts a chapter with this name                                                                                          |
| `transition_in`  | transition | How the scene arrives (§4). A cut if left out                                                                            |
| `transition_out` | transition | How the scene leaves. A cut if left out                                                                                  |
| `thumbnail_s`    | number     | Seconds into this scene of the thumbnail and poster frame. On one scene only                                             |
<!-- ANCHOR_END: scene-fields -->

<!-- ANCHOR: scene-length -->
**How long a scene lasts.** A `chat`, `mail` or `terminal` scene lasts as long as its events
do, after pacing. A `chat` scene's length also includes the room made for composing: the wait
before each of the viewer's messages is lengthened to at least the composing window, a fixed
1.5 s (see the glossary). A `chat` or `mail` scene then stays on screen for `hold_s`, and a
`tap`'s touch plays during that hold. A `card`, `still` or `pages` scene lasts its `seconds`.
Any scene lasts at least its narration's `offset_s` plus its clip's length, showing its last
frame until then. A print lasts the sum of its scenes' lengths.
<!-- ANCHOR_END: scene-length -->

## 3 Scene kinds

<!-- ANCHOR: kinds -->
| Kind       | Its own fields                                                                                      |
|------------|-----------------------------------------------------------------------------------------------------|
| `chat`     | `conversation`; `from`, `to`; `viewer`; `device`; `trim`; `tap`                                     |
| `mail`     | `conversation`; `from`, `to`; `viewer`; `device`; `tap`                                             |
| `pages`    | `file` with `pages`, or `images`; `before`; `move`; `callouts`; `seconds`                           |
| `terminal` | `file`, an asciicast                                                                                |
| `card`     | `text`, which may hold `{duration}`, the chronicle's length, and `{length}`, the video's; `seconds` |
| `still`    | `file`, a picture; `label` (optional); `seconds`                                                    |
<!-- ANCHOR_END: kinds -->

<!-- ANCHOR: chat-and-mail -->
**`chat` and `mail`** draw one conversation's events on a device: `chat` as bubbles, `mail`
as a thread of mails with sender, subject and attachments.

- **`conversation`** may be left out when the chronicle has one.
- **`from` and `to`** are each a marker's or an event's id, and both ends are included. A
  marker draws nothing, so `to = "turn-2"` means "up to turn 2".
- **`viewer`** is the actor whose device this is. Their messages sit on the right, and their
  touches are drawn (spec §8). Needed.
- **`trim`** maps a message's id to the text shown in its place:
  `trim = { e7 = "Here is the report." }`. A trimmed message shows that text from the start,
  and its edits aren't drawn.
- **`tap`** is the id of a file or message the viewer touches as the scene ends, to lead
  into the next scene: the PDF's chip, before a `pages` scene opens it.
<!-- ANCHOR_END: chat-and-mail -->

<!-- ANCHOR: pages -->
**`pages`** shows a document.

- **`file`** is a PDF, and `pages` the page numbers to show, all of them if left out. Or **`images`** is a list of pictures, such as a
  deck's slides, shown in order.
- **`before`** is an earlier version of `file`. Each page cross-fades in place from its `before` picture to its new one, all pages
  at once: the old pages show for the first 40% of the scene, the fade takes 1 s, and the new pages show for the rest.
- **`move`** is `"none"` (the default), `"pan"` or `"zoom"`. A `"pan"` draws the pages so that the widest is two-thirds of the
  stage's width; over the scene's length, the view moves in a straight line from the top-left corner of the row of pages (labels
  and margin included) to its bottom-right, eased in and out. Callouts move with their pages.
- **`callouts`** are `{ page, text, at }`. `at` is `[x, y]`, each from 0 to 1 across and down
  the page, where the callout points. Without `at` it sits beside the page.
<!-- ANCHOR_END: pages -->

## 4 Transitions

<!-- ANCHOR: transitions -->
A transition is an inline table with a `kind`.

| Kind    | Fields                                                                                     |
|---------|--------------------------------------------------------------------------------------------|
| `cut`   | None                                                                                       |
| `fade`  | `duration_s`. To black on the way out, from black on the way in                            |
| `slide` | `direction`, one of `"left"`, `"right"`, `"up"`, `"down"`; `duration_s`                    |
| `zoom`  | `factor`, between 0 and 1; `position`; `duration_s`; `overlap_s` (optional, 0 if left out) |
<!-- ANCHOR_END: transitions -->

<!-- ANCHOR: transition-rules -->
- **`zoom` in:** the scene starts at `factor` of its size, at `position`, over the scene
  before it. Both play for `overlap_s`. Then it grows to full size over `duration_s`. **`zoom` out** is the same in reverse, over the scene
  after it.
- **`position`** is `"center"`, a side (`"top"`, `"bottom"`, `"left"`, `"right"`) or a
  corner (`"top-left"`, `"top-right"`, `"bottom-left"`, `"bottom-right"`).
- **Where two scenes meet,** the first scene's `transition_out` plays, then the second's
  `transition_in`. A `zoom` ignores the adjacent scene's transition and prints a warning during verification. If both scenes define a 
  `zoom` only the `transition_out` from the earlier scene will be used.
- **Transitions sit inside a scene's length:** `transition_in` takes the scene's first `duration_s`, and `transition_out` its last.
  During the second scene's `transition_in`, the first scene shows its last frame.
- **A `slide` in pushes:** the scenes move in `direction`. The incoming scene enters from the opposite edge (from the right
  for `"left"`, the left for `"right"`, the bottom for `"up"`, the top for `"down"`), and the first scene's last frame
  leaves by the edge it moves towards, at the same speed, so the two stay edge to edge.
<!-- ANCHOR_END: transition-rules -->

```toml
kinesmith = 1
chronicle = "ua-6.chronicle.jsonl"
layout = "16:9"
voice = "narrator"

[pace]
idle_limit_s = 2.0

[[scene]]
kind = "mail"
conversation = "mail"
viewer = "charlie"
device = "browser"
from = "part-1"
to = "m2"
chapter = "A customer writes"
narration = { text = "Charlie asks for a meeting, and gets an answer within a minute." }

[[scene]]
kind = "chat"
conversation = "hq"
viewer = "owner"
from = "h1"
to = "part-2"
transition_in = { kind = "zoom", factor = 0.3, position = "bottom-right", overlap_s = 5, duration_s = 2 }
narration = { text = "Meanwhile Naomi tells Rita, who changes the time.", offset_s = 1.0 }
thumbnail_s = 4.0
```

---

## 5 Checked against the first videos

The first videos are of the eight user acceptance tests of the project kinesmith came from Naomi's UA tests. kinesmith's code knows
nothing of that project; the tests are here only as the cases the formats must cover.

| Test                       | What a video of it has to show                                                                                                | Covered by                                                                                             |
|----------------------------|-------------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------|
| UA-8, teaching a skill     | A brief sent with a file; questions and answers; a fresh conversation; two quotes; a customer's mail and the reply with a PDF | `file` with `attached_to`; a second conversation; `pages`; `mail`; `poll` for the owner's approval     |
| UA-1, a typst report       | The request; the work; the PDF; the same PDF with pictures added                                                              | `tool_call`; `terminal` if the run was recorded; `pages` with `before`                                 |
| UA-2, a slide deck         | Approvals for each change; the deck's slides                                                                                  | `poll`, `poll_answer`; `pages` with `images`                                                           |
| UA-3, designing a template | Three designs posted as pictures in the chat; the choice; the rework                                                          | `file` with an image `mime`, drawn in the bubble                                                       |
| UA-4, a year of books      | Fourteen stages, hundreds of turns, files in, formal reports out                                                              | A marker and a chapter for each stage; `[pace]`; `pages`; a storyboard for each stage                  |
| UA-5, a meeting's life     | Requests and approvals; a formatted list; what the calendar shows; Google's mails to attendees                                | Markdown `text`; `poll`; `still` of a screenshot; a `mail` conversation for each mailbox               |
| UA-6, email triage         | A customer's mail, the acknowledgement, the post in HQ, the owner's reply to that post, held notices                          | Conversations; `subject`; `reply_to`; `mail` and `chat` side by side through a `zoom` with `overlap_s` |
| UA-7, WhatsApp triage      | Chats from numbers nobody knows; voice notes, photos, documents                                                               | A conversation for each sender; `handle`; `file`                                                       |

**What v1 doesn't draw,** each to be added when a video needs it:

- **The state of an outside system** (a calendar, a mail rule, the bin) has no event kind. It
  is shown by a `still` of a screenshot the recorder saved, or told by a `tool_call`'s
  summary.
- **Something that didn't happen** ("the sender receives nothing") isn't an event. A card or
  the narration says it.
- **A voice note** is a file chip; its sound isn't played. **A forwarded message** and **a
  contact card** are drawn as an ordinary message and file.
- **A mail's recipients** aren't recorded. A mail shows its sender, subject, text and
  attachments.
- **A check's verdict** from a test harness has no event kind.
