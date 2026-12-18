# kinesmith: The chronicle schema

|               |                                                                                      |
|---------------|--------------------------------------------------------------------------------------|
| **Status**    | Draft 0.1, a first pass, 2026-12-15. Proposed, not agreed                              |
| **Builds on** | `kinesmith-spec.md` §3 and §4, which sketch the two formats. This file is the detail   |
| **Version**   | version 1: `kinesmith = 1` in the chronicle's header |

Every field is listed here. A field or kind that isn't listed is refused at load, with its line number.

A chronicle may hold several **conversations**: a chat with the owner, a customer's mail, a second customer's chat. Every event but a 
marker belongs to one.

`<name>.chronicle.jsonl`: one JSON object per line. Line 1 is the header; every further line is one event.

### 1.1 The header

<!-- ANCHOR: header -->
| Field           | Type                  | Needed | Meaning                                                        |
|-----------------|-----------------------|--------|----------------------------------------------------------------|
| `kinesmith`     | integer               | yes    | The format's version: `1`                                      |
| `title`         | string                | yes    | What the chronicle is an account of                            |
| `started`       | RFC 3339 time, in UTC | yes    | The moment of `t = 0`                                          |
| `time_zone`     | IANA zone name        | no     | The zone clock times are shown in. UTC if left out             |
| `duration_s`    | number                | no     | The length of the account. The last event's `t` if left out    |
| `actors`        | map of id to actor    | yes    | Everyone who does anything                                     |
| `conversations` | map of id to conversation | yes | Where things are said. At least one                            |
<!-- ANCHOR_END: header -->

**An actor:**

<!-- ANCHOR: actor -->
| Field    | Type   | Needed | Meaning                                                             |
|----------|--------|--------|---------------------------------------------------------------------|
| `name`   | string | yes    | The name shown                                                      |
| `avatar` | path   | no     | A picture in `assets/`. Initials are drawn if left out              |
| `handle` | string | no     | An address or number shown with the name, such as `+351 912 345 678` |
<!-- ANCHOR_END: actor -->

**A conversation:**

<!-- ANCHOR: conversation -->
| Field   | Type   | Needed | Meaning                                    |
|---------|--------|--------|--------------------------------------------|
| `title` | string | yes    | The name shown in the device's title bar   |
<!-- ANCHOR_END: conversation -->

A conversation doesn't say whether it is chat or mail. The scene that draws it does (`storyboard.md` §3).

```json
{
  "kinesmith": 1, 
  "title": "A meeting, the whole way round",
  "started": "2026-12-14T09:12:03Z", "time_zone": "Europe/Lisbon",
  "actors": {
     "owner":   {"name": "Rita", "avatar": "assets/rita.png"},
     "naomi":   {"name": "Naomi", "avatar": "assets/naomi.png"},
     "charlie": {"name": "Charlie Reis", "handle": "charlie@example.com"}
 },
 "conversations": {
   "hq":   {"title": "HQ"},
   "mail": {"title": "Meeting today?"}
 }
}
```

### 1.2 Fields every event has

<!-- ANCHOR: event-fields -->
| Field          | Type   | Needed | Meaning                                                                 |
|----------------|--------|--------|-------------------------------------------------------------------------|
| `t`            | number | yes    | Seconds from `started`. Never less than the line before                  |
| `kind`         | string | yes    | One of the kinds in §1.3                                                 |
| `id`           | string | varies | Unique in the file. Letters, digits, `.`, `-` and `_`                    |
| `actor`        | actor id | varies | Who did it                                                             |
| `conversation` | conversation id | varies | Where. May be left out when the header has one conversation    |

- **An id is needed** on a marker, a poll, and anything another line or a storyboard refers to.
- **A reference** (`replaces`, `redacts`, `poll`, `reacts_to`, `reply_to`, `attached_to`) names the id of an earlier line.
- **Lines are in time order,** so a chronicle can be written while the session happens, and a misplaced line is caught.
<!-- ANCHOR_END: event-fields -->

### 1.3 Event kinds

<!-- ANCHOR: kinds -->
"All" in the table means `actor` and `conversation` are both needed.

| Kind          | Who and where | Its own fields                                                                     |
|---------------|---------------|------------------------------------------------------------------------------------|
| `marker`      | neither       | `id`; `label` (optional), a chapter's default title                                 |
| `message`     | all           | `text`; `subject` (optional), a mail's subject; `reply_to` (optional), a message's id |
| `edit`        | neither       | `replaces`, a message's id; `text`, the message's whole new text                    |
| `redaction`   | neither       | `redacts`, the id of a message, file, poll or reaction, which is removed             |
| `typing`      | all           | `on`, true or false                                                                |
| `poll`        | all           | `id`; `question`; `options`, two or more different strings                          |
| `poll_answer` | `actor` only  | `poll`, a poll's id; `option`, one of that poll's options, word for word             |
| `reaction`    | `actor` only  | `reacts_to`, the id of a message, file or poll; `emoji`, the reaction as shown       |
| `file`        | all           | `path`, in `assets/`; `mime`; `name` (optional), the name shown; `attached_to` (optional), a message's id |
| `tool_call`   | all           | `tool`; `summary`, one line; `ok`, true or false; `duration_s` (optional)            |
| `terminal`    | all           | `path`, an asciicast in `assets/`                                                   |

- **`text` is Markdown:** paragraphs, emphasis, code, lists, links and tables. HTML in it is shown as text, not obeyed.
- **An `edit` always names the first message,** never an earlier edit of it.
- **A `tool_call`'s `t` is when it returned,** so the line is written once `ok` is known and the file stays in time order. `duration_s` 
  says how long it ran.
- **A `terminal`'s `t` is when its session began.**
- **A `file` with `attached_to`** belongs to that message: a mail's attachment, or a picture sent with a caption. Without it, the file 
  stands alone.
- **A `reaction` is in the conversation of what it `reacts_to`,** as a `poll_answer` is in its poll's. Its `emoji` is a string: usually
  one emoji, but any short text, as Matrix allows. Give it an `id` when a `redaction` removes it.
<!-- ANCHOR_END: kinds -->

```json
{"t": 0.0,  "kind": "marker", "id": "part-1", "label": "A meeting, the whole way round"}
{"t": 0.5,  "kind": "message", "id": "m1", "actor": "charlie", "conversation": "mail", "subject": "Meeting today?", "text": "Could we meet today at 4?"}
{"t": 61.2, "kind": "message", "id": "m2", "actor": "naomi", "conversation": "mail", "reply_to": "m1", "text": "Thank you for your message. …"}
{"t": 63.0, "kind": "message", "id": "h1", "actor": "naomi", "conversation": "hq", "text": "**Charlie Reis** wants a meeting today at 16:00."}
{"t": 80.4, "kind": "message", "id": "h2", "actor": "owner", "conversation": "hq", "reply_to": "h1", "text": "Yes, that's fine, but make it 4:30 instead."}
{"t": 95.0, "kind": "poll", "id": "p1", "actor": "naomi", "conversation": "hq", "question": "Send this email to Charlie Reis?", "options": ["Approve", "Deny"]}
{"t": 99.1, "kind": "poll_answer", "actor": "owner", "poll": "p1", "option": "Approve"}
{"t": 99.4, "kind": "reaction", "id": "h2.seen", "actor": "naomi", "reacts_to": "h2", "emoji": "👀"}
```

### 1.4 Ids that survive a new recording

<!-- ANCHOR: ids -->
A storyboard keeps working over a regenerated chronicle only if the same moment gets the same id each time. So a recorder names ids for 
their place in the session (`turn-2`, `turn-2.reply`), never by copying the source system's own ids, and a storyboard anchors on markers 
where it can. The number of events between two markers may then change freely.
<!-- ANCHOR_END: ids -->

### 1.5 Placeholders

A `marker` whose id is `fault-<line>` stands on that line where a streamer refused an event (`design/glossary.md`, SDK). Its
`label` is the fault's message. A recorder should not start its own ids with `fault-`.

```json
{"t": 99.1, "kind": "marker", "id": "fault-9", "label": "`actor` `bob` is not one of the header's actors"}
```
