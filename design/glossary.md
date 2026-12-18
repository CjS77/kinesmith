# kinesmith: glossary

|            |                                                                                     |
|------------|-------------------------------------------------------------------------------------|
| **Status** | Draft 0.1, 2026-12-15. Drawn from the spec, the mission, the two schemas, the context map and the epics |

This file names things for kinesmith, in docs and in code alike. A new concept enters here before it enters the code.

**How to read it.**

- Each entry gives the term as it is spelled in files and code, its meaning, and where it is defined.
- Entries are grouped by the bounded context that owns them, and are alphabetical within each group.
- "not: ..." lists words the sources also use for the same concept. Don't use them.
- A term marked *(proposed)* is not yet in the spec or the schemas.
- Where one word has two meanings, the entry names the meaning in brackets, e.g. `title` (chronicle).

**Sources**, as cited in the "Defined in" column:

| Cited as         | File                                                                                    |
|------------------|-----------------------------------------------------------------------------------------|
| spec §n          | `design/kinesmith-spec.md`                                                              |
| mission          | `design/mission.md`                                                                     |
| chronicle §n     | `schema/chronicle.md`                                                                   |
| storyboard §n    | `schema/storyboard.md`                                                                  |
| context map §n   | `design/context-map.md`                                                                 |
| fault log        | `schema/fault-log.md`                                                                   |
| EP-n             | The epic of that number on the board                                                    |

**Two clocks, two words.** kinesmith keeps two clocks apart. **Chronicle time** is the time of what happened; a span of it is a
**duration**. **Video time** is the time of the video; a span of it is a **length**. "Duration" never means a span of video, and
"length" never means a span of what happened.

---

## Chronicle

The account of what happened, and the published language between a recorder and kinesmith.

| Term | Meaning | Defined in |
|------|---------|------------|
| actor: `actor`, `actors` / `Actor`, `ActorId` | Anyone who does anything in the chronicle. The header's `actors` maps an actor id to the actor; an event's `actor` names who did it. | chronicle §1.1, §1.2 |
| anchor / `Anchor` | A marker id or event id that a storyboard names (in `from`, `to`, `tap` or `trim`). A storyboard should anchor on markers where it can, so it survives a new recording. | chronicle §1.4; spec §1 |
| asciicast | asciinema's recording format: a header line, then one JSON event per line. A `terminal` event and a `terminal` scene each point at one in `assets/`. | spec §2 |
| asset: `assets/` / `Asset` | A file the chronicle refers to by path, kept in the `assets/` folder beside it. The chronicle holds paths, never bytes. | spec §3; chronicle §1.3 |
| `attached_to` | A `file` event's optional reference to a message: the file belongs to that message, as a mail's attachment or a picture sent with a message's text. Without it the file stands alone. | chronicle §1.3 |
| `avatar` | An actor's optional picture, a path in `assets/`. Initials are drawn when it is left out. | chronicle §1.1 |
| check: `kinesmith check` | The command that loads a chronicle or a storyboard and reports every fault with its line number, or the scene and field. Not: verification. | spec §5; EP-2, EP-3 |
| chronicle: `<name>.chronicle.jsonl` / `Chronicle` | The account of what happened: a header line, then one event per line, in time order. Recorded by a program, written by hand, or both. | spec §3; chronicle §1; mission |
| chronicle context (lines read) / `ChronicleContext` *(proposed)* | What the rules that span lines need to remember of the lines already read, so that one more event can be checked: the header, the `t` of the line before, and each id with its line, its kind and, for a poll, its options. Not the Chronicle bounded context of the context map. | chronicle §1.2; context map §3 |
| chronicle fault / `ChronicleFault` *(proposed)* | A fault in a chronicle, placed by its line number. The Chronicle bounded context's own fault type, shared with no other context. | context map §3.1; EP-2 |
| chronicle time: `t` / `ChronicleTime` | Seconds from the header's `started`. Every event has one, and it never goes backwards. Not to be confused with video time. | chronicle §1.2 |
| conversation: `conversation`, `conversations` / `Conversation`, `ConversationId` | A place where things are said, such as a chat or a mailbox. The header's `conversations` maps an id to a conversation; an event's `conversation` names where it happened, and may be left out when there is only one. Whether it is drawn as chat or mail is the scene's choice. | chronicle §1.1, §1.2 |
| duration: `duration_s` (chronicle) | The chronicle's span in chronicle time. The last event's `t` if left out. A card shows it as `{duration}`. | chronicle §1.1 |
| `duration_s` (tool call) | How long a `tool_call` ran, in chronicle time, ending at its `t`. Optional. | chronicle §1.3 |
| `edit` / `Edit` | An event kind: a new whole text for a message, given in `text`. It always names the first message in `replaces`, never an earlier edit. Drawn as a streamed edit. | chronicle §1.3; spec §8 |
| `emoji` | A `reaction`'s reaction as shown: usually one emoji, but any short text, as Matrix allows. | chronicle §1.3 |
| event / `Event` | Every line of a chronicle after the header: something that happened at a chronicle time `t`. Not: line (a line is a place in the file, used in fault reports). | chronicle §1, §1.2 |
| event kind: `kind` / `EventKind` | What sort of event a line is. One of eleven: `marker`, `message`, `edit`, `redaction`, `typing`, `poll`, `poll_answer`, `reaction`, `file`, `tool_call`, `terminal`. Any other kind is refused at load. | chronicle §1.3; spec §3 |
| fault *(proposed)* | A problem a check finds in a chronicle, a storyboard or a running order, plus where it was found. A check reports every fault it finds. Each context that checks has its own fault type: a chronicle fault, a storyboard fault or a running order fault, which share the word and nothing else. A fault is not an error: an error is kinesmith failing to run, such as Chrome not being found or ffmpeg missing an encoder. | context map §3.1; EP-2, EP-3 |
| `file` / `File` | An event kind: a file put into a conversation. Fields: `path`, `mime`, `name` (optional) and `attached_to` (optional). | chronicle §1.3 |
| `handle` | An actor's optional address or number, shown with the name, such as `+351 912 345 678`. | chronicle §1.1 |
| header / `Header` | Line 1 of a chronicle: its format version, `title`, `started`, `time_zone`, `duration_s`, `actors` and `conversations`. | chronicle §1.1; spec §3 |
| id: `id` / `EventId` | An event's name, unique in the file: letters, digits, `.`, `-` and `_`. Needed on a marker, a poll and anything referred to. A recorder names ids for their place in the session (`turn-2.reply`), never by copying a source system's own ids. | chronicle §1.2, §1.4 |
| `kinesmith` (chronicle) | The header field giving the chronicle format's version: `1`. | chronicle §1.1 |
| `label` (marker) | A marker's optional title, the default title of a chapter that starts there. | chronicle §1.3 |
| marker: `marker` / `Marker` | An event kind that marks a point in the chronicle and draws nothing. It always has an id, belongs to no conversation, and is what storyboards anchor on. It comes from asciinema's `m` events; see [Clashes](#clashes-and-proposals) for how it differs. | chronicle §1.3, §1.4; spec §2 |
| `message` / `Message` | An event kind: something an actor says in a conversation. Fields: `text`, `subject` (optional) and `reply_to` (optional). | chronicle §1.3 |
| `mime` | A `file` event's media type. An image type is drawn as a picture in the bubble; any other as a file chip. | chronicle §1.3; spec §8 |
| `name` (actor) | The name shown for an actor. | chronicle §1.1 |
| `name` (file) | The name shown on a file's chip. The path's file name if left out. | chronicle §1.3 |
| `ok` | Whether a `tool_call` worked: true or false. | chronicle §1.3 |
| `on` | Whether a `typing` event starts (true) or stops (false) the actor typing. | chronicle §1.3 |
| `option` | A `poll_answer`'s chosen option, word for word one of its poll's `options`. | chronicle §1.3 |
| `options` | A `poll`'s answers to choose from: two or more different strings. | chronicle §1.3 |
| `path` | Where a `file` or `terminal` event's file is, inside `assets/`. | chronicle §1.3 |
| `poll` (event kind) / `Poll` | An event kind: a question put to a conversation, with `question` and `options`. Always has an id. Not: approval (an approval is one use of a poll). | chronicle §1.3; spec §8 |
| `poll` (field) | A `poll_answer`'s reference to its poll's id. | chronicle §1.3 |
| `poll_answer` / `PollAnswer` | An event kind: an actor's answer to a poll, naming `poll` and `option`. Has an `actor` but no `conversation`; it is in its poll's. | chronicle §1.3 |
| `question` | A `poll`'s question. | chronicle §1.3 |
| reaction: `reaction` / `Reaction` | An event kind: an actor's `emoji` on a message, file or poll, named in `reacts_to`, as chat apps allow. Has an `actor` but no `conversation`; it is in its target's. A redaction takes it away. | chronicle §1.3 |
| `reacts_to` | A `reaction`'s reference to the message, file or poll it reacts to. | chronicle §1.3 |
| recorder | A program outside kinesmith that writes a chronicle, such as a test harness or a chat logger. The other party to the chronicle format, the published language between recorders and kinesmith. kinesmith is not a recorder. A recorder written in Rust can be built with the SDK. | spec intro; mission; context map §3 |
| `redaction` / `Redaction` | An event kind: removes a message, file, poll or reaction, named in `redacts`. | chronicle §1.3 |
| `redacts` | A `redaction`'s reference to the message, file, poll or reaction it removes. | chronicle §1.3 |
| reference | A field whose value is the id of an earlier event: `replaces`, `redacts`, `poll`, `reacts_to`, `reply_to`, `attached_to`. | chronicle §1.2 |
| `replaces` | An `edit`'s reference to the first message it replaces. | chronicle §1.3 |
| `reply_to` | A `message`'s optional reference to the message it answers. | chronicle §1.3 |
| `started` | The header's RFC 3339 time, in UTC, of chronicle time 0. | chronicle §1.1 |
| `subject` | A message's optional subject line, used when it is drawn as a mail. | chronicle §1.3 |
| `summary` | A `tool_call`'s one-line account of what was run. | chronicle §1.3 |
| `terminal` (event kind) / `Terminal` | An event kind: a terminal session, recorded as an asciicast at `path`. Its `t` is when the session began. | chronicle §1.3 |
| `text` (message) | A `message`'s or an `edit`'s text, in Markdown: paragraphs, emphasis, code, lists, links and tables. HTML in it is shown as text, not obeyed. | chronicle §1.3 |
| `time_zone` | The header's IANA zone that clock times are shown in. UTC if left out. | chronicle §1.1 |
| `title` (chronicle) | What the chronicle is an account of. | chronicle §1.1 |
| `title` (conversation) | The name shown in the device's title bar. | chronicle §1.1 |
| `tool` | The name of the tool a `tool_call` ran, such as `shell`. | chronicle §1.3 |
| `tool_call` / `ToolCall` | An event kind: a tool run by an actor, with `tool`, `summary`, `ok` and an optional `duration_s`. Its `t` is when it returned. | chronicle §1.3 |
| `typing` / `Typing` | An event kind: an actor starts or stops typing, given by `on`. | chronicle §1.3 |

## Storyboard

How one print tells a chronicle: its layout, its scenes in order, and their narration.

| Term | Meaning | Defined in |
|------|---------|------------|
| `before` | A `pages` scene's earlier version of `file`. Each page cross-fades in place from its `before` picture to its new one, all pages at once: the old pages for the first 40% of the scene, a 1 s fade, then the new pages for the rest. | storyboard §3 |
| callout: `callouts` / `Callout` | A note on a `pages` scene: `{ page, text, at }`. `at` is `[x, y]`, each 0 to 1 across and down the page, where it points; without `at` it sits beside the page. | storyboard §3 |
| `card` / `Card` | A scene kind: text on its own, for title and end cards, lasting `seconds`. Its `text` may hold `{duration}` and `{length}`. | storyboard §3; spec §4 |
| chapter: `chapter` / `Chapter` | A named part of the print. A scene with `chapter = "..."` starts one. Chapters are listed in the chapters file and may bound a music cue. | storyboard §2; spec §4 |
| `chat` / `Chat` | A scene kind: a range of one conversation drawn as bubbles on a device. Fields: `conversation`, `from`, `to`, `viewer`, `device`, `trim`, `tap`. | storyboard §3; spec §4, §8 |
| `chronicle` (field) | The storyboard's path to its chronicle, relative to the storyboard. | storyboard §1 |
| `conversation` (scene) | The conversation a `chat` or `mail` scene draws. May be left out when the chronicle has one; the scene then draws that one (`left_out_conversation`). | storyboard §3 |
| `cut` (transition) | A transition kind: a hard change, with no fields. The default when a scene gives no transition. Only this meaning of "cut" is used; see [Clashes](#clashes-and-proposals). | storyboard §4; spec §4 |
| device: `device` / `Device` | What a `chat` or `mail` scene is drawn on: `"phone"` (the default), `"tablet"` or `"browser"`. It belongs to the scene's viewer. Set for the storyboard, and per scene. | storyboard §1, §3; spec §8 |
| `direction` (music) | A music cue's note in words on how the track sits in the mix. kinesmith doesn't read it. Not: director's note. | storyboard §1; spec §4 |
| `direction` (slide) / `SlideDirection` | Which way a `slide` moves: `"left"`, `"right"`, `"up"` or `"down"`. | storyboard §4 |
| `{duration}` | A placeholder in a card's `text`, filled with the chronicle's duration. | storyboard §3; spec §4 |
| `duration_s` (transition) / `PositiveLength` | How long a `fade`, `slide` or `zoom` plays: a length of more than zero, so a span of video time; see [Clashes](#clashes-and-proposals). | storyboard §4 |
| `factor` / `ZoomFactor` | A `zoom`'s scale at its small end, between 0 and 1. | storyboard §4 |
| `fade` / `Fade` | A transition kind: from black on the way in, to black on the way out, over `duration_s`. | storyboard §4 |
| files on disk / `FilesOnDisk` *(proposed)* | What the disk holds of the files a storyboard names: which exist, and how many pages each `pages` scene's PDF has. Gathered before a storyboard check, so the check itself reads no files; preview reuses it for the storyboard JSON. | EP-3 |
| `file` (music) | A music cue's sound file. | storyboard §1 |
| `file` (scene) | The file a scene shows: a PDF for `pages`, an asciicast for `terminal`, a picture for `still`. | storyboard §3 |
| `from`, `to` (music) | Where a music cue starts and ends: `"start"`, `"end"` or a chapter's name. | storyboard §1 |
| `from`, `to` (scene) | The range a `chat` or `mail` scene draws: each a marker's or event's id, both ends included. | storyboard §3 |
| hold: `hold_s` | In `[pace]`: how long a `chat` or `mail` scene stays on screen after its last event, a length of zero or more, 1.5 if left out. A `tap`'s touch plays during it. Other scene kinds ignore it. | storyboard §1, §2 |
| idle limit: `idle_limit_s` | In `[pace]`: waits longer than this many seconds of chronicle time are skipped. None are if left out. From asciicast's `idle_time_limit`. | storyboard §1; spec §2, §4 |
| `images` | A `pages` scene's list of pictures, such as a deck's slides, shown in order in place of a PDF. | storyboard §3 |
| `kinesmith` (storyboard) | The storyboard field giving the storyboard format's version: `1`. | storyboard §1 |
| `label` (still) | A `still` scene's optional text, drawn with the picture. | storyboard §3 |
| layout: `layout` / `Layout` | The print's shape: `"16:9"` or `"9:16"`. Each has its own stylesheet; a 9:16 print is rendered, not cropped from a 16:9 one. | storyboard §1; spec §5, §6 |
| length / `Length` | A span of video time, zero or more: a scene's, a transition's, or the whole print's. A card shows the print's as `{length}`. Not: duration. | storyboard §3; EP-4 |
| `{length}` | A placeholder in a card's `text`, filled with the print's length. | storyboard §3; spec §4 |
| `mail` / `Mail` | A scene kind: a range of one conversation drawn as a thread of mails with sender, subject and attachments. Fields as `chat`, without `trim`. | storyboard §3; spec §4 |
| `move` / `Move` | How a `pages` scene moves over its pages: `"none"` (the default), `"pan"` or `"zoom"`. A pan draws the widest page at two-thirds of the stage's width and moves the view in a straight line, eased in and out over the scene's length, from the top-left to the bottom-right corner of the row of pages (labels and margin included); callouts move with their pages. Not a transition. | storyboard §3 |
| music cue: `[[music]]` / `MusicCue` | A sound file mixed under the print, with `file`, `from`, `to` and `direction`. The music itself is made elsewhere. | storyboard §1; spec §4 |
| narration: `narration` / `Narration` | The text spoken over a scene in the storyboard's voice; captions are made from it. A table: `text`, and an optional narration offset. Not: narration line, line. | storyboard §2; spec §4 |
| narration offset: `offset_s` | How many seconds after its scene's start a narration begins. 0 if left out. | storyboard §2 |
| `overlap_s` | How long a `zoom` plays its two scenes on stage together before growing or shrinking. 0 if left out. | storyboard §4 |
| pace: `[pace]` / `Pace` | The storyboard's table of pacing settings: `idle_limit_s`, `show_skips` and `hold_s`. | storyboard §1; spec §4 |
| `pages` (field) | The page numbers of a PDF a `pages` scene shows. All of them if left out. | storyboard §3 |
| `pages` (scene kind) / `Pages` | A scene kind: a document's pages, from a PDF or `images`, with `before`, `move`, `callouts`, lasting `seconds`. | storyboard §3; spec §4 |
| `position` / `ZoomPosition` | Where a `zoom`'s small scene sits: `"center"`, a side, or a corner such as `"bottom-right"`. | storyboard §4 |
| print / `Print` *(proposed)* | One video made from a chronicle by one storyboard, such as a 75-second marketing print or a vertical print. Not: cut, clip, version. | mission (as "cut"); spec intro |
| scene: `[[scene]]` / `Scene` | One part of a storyboard, shown in order. Every scene has a `kind` and may have `narration`, `chapter`, `transition_in`, `transition_out` and `thumbnail_s`. | storyboard §2 |
| scene kind: `kind` / `SceneKind` | What a scene shows. One of six: `chat`, `mail`, `pages`, `terminal`, `card`, `still`. | storyboard §3; spec §4 |
| `seconds` | How long a `card`, `still` or `pages` scene lasts, in video time. | storyboard §2, §3 |
| `show_skips` | In `[pace]`: whether a skip chip is drawn at each skip. True if left out. | storyboard §1 |
| `slide` / `Slide` | A transition kind: the scene moves in or out in `direction` over `duration_s`. A slide in is a push: the incoming scene enters from the edge opposite `direction` while the previous scene, held at its last frame, leaves in `direction` at the same speed, edge to edge with it. Each is offset by the eased progress: the incoming scene by one less it of the stage's width (or height), the held scene by it. | storyboard §4 |
| `still` / `Still` | A scene kind: one picture, such as a screenshot, with an optional `label`, lasting `seconds`. | storyboard §3 |
| storyboard: `<print>.storyboard.toml` / `Storyboard` | How to tell a chronicle: one TOML file naming its chronicle, layout, voice, pace, scenes and music cues. Each storyboard makes one print. | storyboard §1; spec §4 |
| storyboard fault / `StoryboardFault` *(proposed)* | A fault in a storyboard, placed by its scene and field. The storyboard context's own fault type, shared with no other context. | context map §3.1; EP-3 |
| storyboard JSON *(proposed)* | The checked storyboard's drawable content, such as cards' text, viewers, devices and callouts, written by the storyboard crate as a small versioned JSON document. The player reads it beside the chronicle and the running order JSON. | context map §3 |
| storyboard report / `Report` *(proposed)* | What checking a storyboard against its chronicle finds: its storyboard faults and its warnings. Any fault fails the check; warnings don't. | EP-3 |
| tap: `tap` | The id of a file or message the viewer touches as a `chat` or `mail` scene ends, leading into the next scene. Drawn as a touch. | storyboard §3; spec §8 |
| `terminal` (scene kind) / `Terminal` | A scene kind: an asciicast `file`, played through asciinema-player. | storyboard §3; spec §2, §4 |
| `text` (card) | A card's text. May hold `{duration}` and `{length}`. | storyboard §3 |
| `thumbnail_s` | Seconds into its scene of the thumbnail frame. On one scene only. | storyboard §2 |
| transition: `transition_in`, `transition_out` / `Transition` | How a scene arrives (in) or leaves (out): an inline table whose `kind` is `cut`, `fade`, `slide` or `zoom`. A cut if left out. Where two scenes meet, the first's out plays, then the second's in. | storyboard §2, §4; spec §4 |
| trim: `trim` | In a `chat` scene, a map from a message's id to the text shown in its place, from the start; its edits aren't drawn. The chronicle is never edited for a short print. Not: trimming. | storyboard §3; spec §4 |
| viewer: `viewer` | The actor whose device a `chat` or `mail` scene is drawn on. Their messages sit on the right and only their touches are drawn. Needed. | storyboard §3; spec §8 |
| voice: `voice` | The name of a voice in the project settings that speaks the storyboard's narration. Needed when any scene has narration. | storyboard §1; spec §4 |
| warning | A finding of a storyboard check that is worth telling but does not fail it, such as a `zoom` too small to read. Printed with a `warning:` prefix. Not: fault. | storyboard §4; EP-3 |
| `zoom` (transition) / `Zoom` | A transition kind: the scene starts (in) or ends (out) at `factor` of its size at `position`, over the scene next to it, for `overlap_s`, then grows or shrinks over `duration_s`. It overrides the neighbouring scene's transition. | storyboard §4; spec §4 |

## Running order

Pure timing: how a checked chronicle and storyboard, with each clip's length, become the times of the video.

| Term | Meaning | Defined in |
|------|---------|------------|
| pacing | Applying a storyboard's `[pace]` to a scene's events: cutting each wait longer than the idle limit down to it. | spec §2, §4; EP-4 |
| composing window | The room the running order makes for composing before each of the viewer's messages in a `chat` scene: a fixed composing length of 1.5 s. The wait before such a message, from the previous event or the scene's start, is lengthened to at least that, moving the message and everything after it later. Applied after pacing, so skips are unchanged. A `mail` scene has none. Its start is the event's `composing_start_s`. | spec §8; storyboard §2; `schema/running-order.md` §3.1 |
| paced timeline / `PacedTimeline` | The result of pacing a run of events: each event's offset from the first event in video time, and the skips. | EP-4 |
| running order / `RunningOrder` *(proposed)* | The timing of one print. For every scene: its start and end in video time, how chronicle time maps to video time inside it, and where its skips fall; also when transitions, chapters and the thumbnail happen. Written as a small versioned JSON document, the contract between the Rust side and the player. | EP-4 |
| running order JSON *(proposed)* | The running order written as a small versioned JSON document, the published language between the Rust side and the player. It is pure timing; events are named by id, else by chronicle line. | `schema/running-order.md`; context map §3 |
| running order fault / `RunningOrderFault` *(proposed)* | A fault in a running order, placed by its scene as a storyboard fault is: a scene whose transitions don't fit inside it. They fit when its `transition_in` and `transition_out` together last no longer than its scene length; a cut lasts 0. Found here, not by the storyboard check, because a `chat` or `mail` scene's length is known only after pacing. The running order context's own fault type, shared with no other context. | storyboard §4; context map §3.1; EP-4 |
| scene's events | What a `chat` or `mail` scene shows: every event in its conversation from `from` to `to`, both included, in line order, with `from` and `to` themselves when they are markers. A marker inside the range is left out. | storyboard §3; EP-4 |
| scene length | How long a scene lasts. A `chat`, `mail` or `terminal` scene lasts as long as its events after pacing, plus, for `chat`, the room made for composing (the composing window) before each of the viewer's messages, plus the hold for `chat` and `mail`; a `card`, `still` or `pages` scene lasts its `seconds`. Any scene lasts at least its narration offset plus its clip's length, showing its last frame until then. Transitions sit inside it: `transition_in` takes its first `duration_s`, `transition_out` its last. A print's length is the sum of its scene lengths. | storyboard §2, §4; EP-4 |
| scene timing / `SceneTiming` *(proposed)* | One scene's part of the running order: its start and end in video time, the video time of each of a `chat` or `mail` scene's events and skips, its narration's start (the scene's start plus the narration offset), and the transition windows of its `transition_in` and `transition_out`. | EP-4 |
| skip / `Skip` | A wait in chronicle time longer than the idle limit, cut down to it in video time. Each skip keeps the duration that really passed, for the skip chip. Not: time-skip. | storyboard §1; spec §2; EP-4 |
| timed chapter / `TimedChapter` *(proposed)* | A chapter in the running order: its name and the video time it starts, which is the start of the scene that starts it. | EP-4 |
| timed event / `TimedEvent` *(proposed)* | One of a `chat` or `mail` scene's events in the running order: its line in the chronicle, its id where it has one, its video time, and, for the viewer's message in a `chat` scene, the video time composing starts. | EP-4; `schema/running-order.md` §3.1 |
| timed skip / `TimedSkip` *(proposed)* | One of a `chat` or `mail` scene's skips in the running order: the video time where the shortened wait starts, and the chronicle time that really passed, for the skip chip. | EP-4 |
| transition window / `TransitionWindow` *(proposed)* | When one of a scene's transitions plays, inside the scene: a `transition_in` from the scene's start for its `duration_s`, a `transition_out` over the scene's last `duration_s`. It carries the transition, for its kind and a slide's direction. A cut has none. | storyboard §4; EP-4 |
| video time: `t` / `VideoTime` | Seconds from the start of the print. The player draws the frame for a video time. Not to be confused with chronicle time. | spec §1, §5; EP-4 |

## Page pictures

Turns a PDF's pages into pictures before the player runs.

| Term | Meaning | Defined in |
|------|---------|------------|
| page picture *(proposed)* | One page of a PDF as a PNG, made before the player runs. The player draws only page pictures, never PDFs. | context map §1, §3 |

## Player

The HTML page that draws the frame for any video time.

| Term | Meaning | Defined in |
|------|---------|------------|
| bubble *(proposed)* | How a message is drawn in the message list, holding its latest text and, under it, the file chips of its arrived files: the viewer's on the right in `--colour-bubble-viewer`; anyone else's on the left in `--colour-bubble-other`, under their `name` and beside an avatar of their initials. The list is anchored to the composer, so earlier bubbles move up as new ones arrive; a new bubble grows into the list over 0.25 s after it arrives. Each bubble shows its message's clock time, small and muted, in its bottom corner. | spec §8; EP-6 |
| chat state *(proposed)* | What a `chat` scene shows at one video time: its items, the arrived messages, polls and working blocks in the order they arrived, each with the video time it arrived, a message with its latest text and the chronicle time it was sent (`chronicle_t`) and its arrived files, those whose `attached_to` names it, a poll with its chosen option once its `poll_answer` has arrived, and a working block with its calls returned so far; the reactions on each arrived message, file and poll, by `emoji`, those taken away by a redaction left out; who is typing; the composer's text; and the skip chip, if one is showing. | EP-6 |
| clock time | The wall-clock time a message was sent, beside its bubble: the header's `started` plus the message's chronicle time, shown in `time_zone` (UTC if left out) as `HH:MM` on a 24-hour clock. | chronicle §1.1; EP-6 |
| composer | The device's text field and send button in a `chat` scene. | spec §8 |
| composing | The viewer's text appearing in the composer, letter by letter, until the message is sent at its video time. | spec §8 |
| easing / `eased` *(proposed)* | How far a transition has moved, given how far through its transition window it is, both from 0 to 1. One curve, cubic ease-in-out, a pure function of that progress, with 0 at 0 and 1 at 1. A `fade` in shows its scene at the eased progress over black; a `fade` out at one less it. | EP-10 |
| file chip | How a non-image file is drawn: an icon for its type and its name. There are three icons: PDF, calendar (`text/calendar`), and one for any other type. A file `attached_to` a message is drawn inside that message's bubble, or as that mail's attachment. | spec §8 |
| filled-in card text *(proposed)* | A card's `text` as drawn: `{duration}` and `{length}` replaced by the running order's `duration_s` and `length_s` in the span format. | EP-5 |
| house look *(proposed)* | The colours, type scale, spacing, corner radii and shadows every scene draws with, set in Inter from the fonts shipped beside the player. Kept as CSS custom properties in `player/src/look.css`; `player/look.html` shows them. | EP-5 |
| mail state *(proposed)* | What a `mail` scene shows at one video time: its arrived mails, oldest first, each a message of the scene's range with its sender, `subject`, text, the video time it arrived and its arrived files, those whose `attached_to` names it; and the skip chip, if one is showing. | EP-6 |
| mail thread *(proposed)* | How a `mail` scene's mails are drawn in the browser's view: each shows its sender's `name` and `handle`, its `subject`, its text, and its attachments as file chips. The oldest sits at the top; once the thread is taller than the view, the newest stays in view. A new mail grows in as a bubble does. | spec §8; EP-8 |
| phone *(proposed)* | How a `chat` scene on the `"phone"` device is drawn: a phone frame centred on the stage, holding a title bar with the conversation's `title`, the message list, and the composer (a text field and a send button). | EP-6 |
| player | HTML, CSS and TypeScript with no framework, which draws the frame for a video time `t` from the chronicle, the storyboard JSON, the running order and the assets, with no timers, and no wall clock in how a frame looks (play, in the preview controls, uses it only to choose `t`). The same page serves preview and render. | spec §1, §5; EP-5 |
| poll panel *(proposed)* | How a poll is drawn: its question, then one button per option. When its `poll_answer` arrives, the chosen option fills and the others dim. Not: poll card (a card is a scene kind). | spec §8 |
| preview: `kinesmith preview` | The command that serves the player with a time slider, to look at a print without rendering it. | spec §5; EP-5 |
| preview controls *(proposed)* | What the page shows beside the stage, never on it, when its URL has `?preview`: a slider over the print's length in steps of one frame (1/30 s), play and pause, the video time as `m:ss.ff` (minutes, seconds, hundredths), and the current scene's number (counting from 1), kind and chapter. The current scene is the front scene on stage; its chapter is the last one started by then. Play is the player's one use of the wall clock: it chooses which `t` to draw, never how a frame looks. | EP-5 |
| reaction chip *(proposed)* | How a `chat` scene draws one `emoji` on a message, file or poll: a small chip under the bubble, file chip or poll panel it names, as chat apps draw reactions. The same emoji from several actors is one chip with their count. A `mail` scene draws no reactions. | spec §8 |
| scene drawer / `SceneDrawer` *(proposed)* | What draws one scene kind on the stage, from the storyboard JSON's scene, the scene on stage and the three documents. A kind with no drawer yet shows an empty stage with its name in a corner. | EP-5 |
| scene on stage / `SceneOnStage` *(proposed)* | A scene the player draws at a video time, picked from the running order: its index, its scene-local time (the video time less its `start_s`), and the transition window the time is in, if any, with how far through it is, from 0 to 1. One scene, or two during a `slide` `transition_in`, when the previous scene is held at its last frame behind it; a `fade` in comes up from black, with nothing behind it. Before 0 it is the first scene at 0; at or past the print's length, the last scene at its end. | EP-5 |
| span format / `spanText` *(proposed)* | How a card or skip chip writes a duration or length: whole seconds, rounded; `45 s` under a minute, `5 min 13 s` from a minute, `2 min` on an exact minute. | EP-5 |
| skip chip | A chip drawn over the device's screen, near its top, from a skip's `at_s` to the next event's, when `show_skips` is on. It reads the duration that really passed in the span format, then `later`, e.g. `41 s later`. It isn't an item in the message list, so it never splits a conversation or a working block; a `mail` scene draws it the same way. | storyboard §1; spec §4, §8 |
| streamed edit | How an `edit` is drawn: the message's text is replaced in place at the edit's time, with no "edited" tag and nothing struck out; the bubble resizes. A run of edits reads as a reply being written. | spec §8 |
| touch / `Touch` | A blue ripple, lasting 0.6 s, drawn where the viewer touches the screen: the send button as their message is sent, at the end of its composing; the option at their `poll_answer`; and the chip or message named in `tap`, its touch ending as the scene ends. Nobody else's touches are drawn. Not: hotspot, ripple. | spec §8 |
| working block | How a run of `tool_call`s by one actor, with no message, poll or file between them, is drawn: one block in the conversation, on that actor's side. It grows a line as each call returns: the `tool`, its `summary`, and a tick, or a cross in the failure colour when `ok` is false. `duration_s` isn't drawn. Neither `typing` nor a skip breaks a run. Not: tool card. | spec §8 |

## Frame stepper

Turns the player into pictures, one frame at a time.

| Term | Meaning | Defined in |
|------|---------|------------|
| frame | One picture of the print: a 2x screenshot of the player at one video time, 30 to a second. Frames are numbered from 0 at the print's start: frame `n` shows video time `n / 30`, and a print of length `L` has `ceil(L × 30)` frames, with `L × 30` rounded to 1e-6 first, so 8.0 s has 240 frames, not 241. | spec §5; EP-11 |
| frame stepper | Opens the player once in headless Chrome, sets `t` for each frame at 30 fps, and takes a 2x screenshot over the DevTools protocol. | spec §5; EP-11 |

## Speech

Turns narration into sound and captions.

| Term | Meaning | Defined in |
|------|---------|------------|
| caption / `Caption` | A scene's narration shown as text in step with its clip, written as `.srt` and `.vtt` and burned into the vertical output. | spec §4, §6; EP-12 |
| clip / `Clip` | The sound of one scene's narration in the storyboard's voice. Kept by a hash of its text, voice and settings, so only changed narration is spoken again. Its length feeds the running order. Used only for sound, never for a print. | spec §5; EP-12 |
| clip key / `ClipKey` *(proposed)* | The hex SHA-256 of the provider kind, model, voice, narration text and, when the voice has one, its style, each prefixed by its length so no two inputs run together. A voice with no style keeps the key it had before styles existed. How the provider is reached (URL, socket, key) isn't part of the key, because it doesn't change the clip. | EP-12 |
| clip store / `ClipStore` *(proposed)* | The `clips/` folder beside a storyboard. It holds the storyboard's clips as `<clip key>.wav` and is committed with the storyboard. | EP-12 |
| cue / `Cue` *(proposed)* | One timed piece of a caption: at most two lines of at most 42 characters each. A caption's cues run back to back, each getting a share of its clip's length in proportion to its characters. | spec §6; EP-12 |
| project settings / `Settings` | The `[provider]` and `[voices]` tables, read from `kinesmith.toml` files. Each comes from the nearest file that has it: first the files walking up from the storyboard's folder, then `~/.config/kinesmith.toml`. A voice in `[voices]` names a model, the provider's own voice and optionally a style: what `voice = "narrator"` stands for. | `schema/settings.md`; storyboard §1; EP-12 |
| speech provider / `Provider` | The configured outside service that speaks narration into clips. kinesmith doesn't make speech itself. The `[provider]` table gives its kind (only `venice` so far), the URL it is reached at, and optionally a Unix socket to reach it through and the environment variable holding its key. | spec §5; mission; `schema/settings.md` |
| style *(proposed)* | A voice's direction, in plain words, for how its narration is delivered. Sent to the provider as its style prompt; a model that doesn't take one ignores it. | `schema/settings.md` |

## Assembly

Joins frames and clips with ffmpeg into the finished files.

| Term | Meaning | Defined in |
|------|---------|------------|
| captions file | Output: the print's captions as `.srt` and `.vtt`. | spec §6 |
| chapters file | Output: a text file of chapter names and times, for a video description. | spec §6 |
| encoder *(proposed)* | An ffmpeg encoder an output needs, by ffmpeg's own name, such as `libx264` or `libopus`. Before anything is encoded, render checks that the installed ffmpeg has every encoder its outputs need. | spec §9.1; EP-13 |
| master | Output: 3840x2160, 30 fps, H.264 High, CRF about 16, BT.709; AAC 48 kHz. | spec §6 |
| narration track *(proposed)* | The print's sound: a WAV file as long as the print, with each clip placed at its scene's narration start in the running order and silence elsewhere, normalised with `loudnorm`. Made once per render and shared by every video output. | spec §5; EP-13 |
| output / `Output` | One of the finished files a render writes for a print: master, web, vertical, captions file, chapters file, thumbnail. A full render writes them to `<print>.render/` as `<print>.master.mp4`, `<print>.web.webm` and `<print>.web.mp4`, `<print>.poster.jpg`, `<print>.thumbnail.png`, `<print>.chapters.txt`, and `<print>.srt` and `<print>.vtt`; `frames/` and `narration.wav` beside them are working files, not outputs. | spec §6; EP-13 |
| poster | The thumbnail frame, as shipped with the web output. | spec §6; storyboard §2 |
| render: `kinesmith render` | The command that turns a storyboard into its outputs. Speech makes the clips, the running order takes their lengths, the frame stepper captures the frames and speech makes the captions, then assembly joins them. | spec §5; context map §3 |
| thumbnail | Output: the frame at a scene's `thumbnail_s`, as a 3840x2160 PNG. | spec §6; storyboard §2 |
| vertical | Output: 1080x1920 from a 9:16 storyboard, re-rendered rather than cropped, with captions burned in. | spec §6 |
| web | Output: 1080p, WebM (AV1, Opus) first and MP4 (H.264, AAC) as the fallback, with a poster. | spec §6 |

## Watermark

The watermark, the build feature that makes it the default, and the donations asked of those who remove it.

| Term | Meaning | Defined in |
|------|---------|------------|
| donation | Money given, in USDT, USDC, BTC or XMR, by someone who removes the watermark: $10 to $100, $100 recommended. Asked for, never required. | spec §9.3 |
| donor hall of fame | The public list of donors, by name, drawn from `donations.toml`'s `[donors]`. It shows neither emails nor values. | spec §9.3; `schema/donations.md` |
| metadata notice | "Created by Kinesmith. https://kinesmith.sharrock.dev", written by every build into each output's `comment` tag. | spec §9 |
| watermark | "Created by Kinesmith vNN.nn", drawn by the player in a known place and size for each layout, on every print from a default build, and on any print with `--watermark`. `NN.nn` is the `major.minor` of the package version. | spec §9, §9.2 |
| watermark feature: `watermark` | The Cargo feature of `crates/kinesmith`, on by default, that makes the watermark the default. That is its only effect: the code that draws the watermark is always built. | spec §9.2 |
| watermark-free build | kinesmith built without the watermark feature (`--no-default-features`, or `default-features = false`). Its prints carry the watermark only with `--watermark`. | spec §9.2 |
| watermark JSON *(proposed)* | The small versioned JSON document the application layer serves the player at `/watermark.json`: the watermark text when the print is watermarked, nothing more when it isn't. | `schema/watermark.md` |

## SDK

Lets a recorder written in Rust stream a chronicle, or build one from logs, checking each event as it is written.

| Term | Meaning | Defined in |
|------|---------|------------|
| builder / `ChronicleBuilder` *(proposed)* | Holds a chronicle's header and events in memory, takes events in any order and actors and conversations until the end, and at `finish` writes them sorted by `t` (equal times in the order added) through a streamer, with its checks, fault policy and fault log. For a recorder replaying logs, not live capture. | context map §1 |
| fault log *(proposed)* | An optional JSONL file with one line per faulty event: its line, the action taken, the faults and the event as submitted. | fault log; context map §1 |
| fault policy / `FaultPolicy` *(proposed)* | What the streamer does with a faulty event. `Keep`, the default, writes it as submitted and carries on. `Replace` writes a placeholder in its place and carries on. `Abort` writes nothing and closes the streamer. | context map §1 |
| placeholder *(proposed)* | The `marker` a streamer writes in place of a faulty event under `Replace`: id `fault-<line>`, `label` the fault's message. It draws nothing unless a storyboard names it. | chronicle §1.5 |
| SDK: `kinesmith-sdk` *(proposed)* | The Rust library a recorder is built with. It writes chronicles; it does not record. | context map §1 |
| source key *(proposed)* | The recorder's name for an event in the source system, such as a Matrix event id, given with `.source(key)` on a draft message, file, poll or reaction. The streamer remembers it with the event's id once the event is written, and resolves a reference by source key to that id. A poll's options can have keys too, resolved to their labels. A source key stays inside the streamer: it is never written to the chronicle (chronicle §1.4). | EP-18; chronicle §1.4 |
| streamer / `ChronicleStreamer` *(proposed)* | Writes a chronicle to a writer, the header first and then each event as the recorder adds it, checking each one against its chronicle context. It does not flush after each event, so a crash can lose the events still buffered. | context map §1 |
| unknown source key *(proposed)* | A source key named by a reference (`reply_to_source`, `replaces_source`, `redacts_source`, `reacts_to_source` or a poll answer's poll key) that no event written before it has. Its reference is a fault, as is a poll answer's option key that its poll lacks (an option key is its poll's, not a source key); the unknown-source-key policy handles both. | EP-18; CHANGELOG v1.1.0 |
| unknown-source-key policy / `UnknownSourceKeyPolicy` *(proposed)* | What the streamer, or a builder at `finish`, does with a reference to an unknown source key. `Fault`, the default, reports the fault to the fault policy. `Drop` leaves out the edit, redaction, reaction or poll answer, or writes the message without `reply_to`, and logs each with action `dropped`. | EP-18; context map §1 |

---

## Clashes and proposals

Where the sources use one word for two things, or two words for one thing. Each needs the spec or a schema changed to match; none is
changed by this file.

| # | Clash | Proposal |
|---|-------|----------|
| 1 | **"cut"** is a transition kind in the storyboard schema, and also a version of the video in the mission ("many cuts") and the spec ("a 75-second marketing cut", "a vertical cut", and once the storyboard file name). | Keep `cut` for the transition only. Call one storyboard's video a **print**, and name storyboard files `<print>.storyboard.toml`. |
| 2 | **Marker.** asciinema's `m` events carry only a label, have no id, and are used to jump to or pause at a point. | Ours is the event kind `marker`: it always has an id, its `label` is optional, it belongs to no conversation, and it is what storyboards anchor on (`from`, `to`). It draws nothing. |
| 3 | **Duration vs length.** `{duration}` is the chronicle's span and `{length}` the video's, but the storyboard's transition field is also called `duration_s` though it is a span of video time. The schemas also call the chronicle's span its "length": chronicle §1.1 (`duration_s`, "The length of the account") and storyboard §3 (`card`, "the chronicle's length"). | "Duration" for chronicle time only, "length" for video time only. Rename the transition field to `length_s` when the storyboard schema is next changed, and say "duration" for the chronicle's span in both schema texts. |
| 4 | **"chronical"** was a misspelling in the chronicle schema's file name. | Always "chronicle". Resolved: renamed to `schema/chronicle.md` by K-3. |
| 5 | **`t`** is chronicle time in the chronicle, and video time in the player and frame stepper. | Name the two **chronicle time** and **video time**, in code too (`ChronicleTime`, `VideoTime`). The running order maps one to the other. Plain `t` is fine inside a context, never across one. |
| 6 | **"clip"** is the sound of a narration in the spec's pipeline, and a video in the mission ("a vertical clip"). | "Clip" means sound only. The mission's vertical clip is a print. |
| 7 | **"line"** means a line of a file (fault reports, "an earlier line"), and a narration ("only changed lines are spoken again", "narration lines"). | "Line" for a line of a file only. Say **event** for a chronicle's line after the header, and **narration** for what is spoken. |
| 8 | **"verification"**: the storyboard schema (§4) says a `zoom` warning prints "during verification", but checking inputs is `kinesmith check`. | Say **check** for validating inputs. |
| 9 | **"card"** is a scene kind, and also how the spec (§8) describes a drawn poll ("a poll is a card in the conversation"). | `card` is the scene kind only. Call the drawn poll a **poll panel** *(proposed)*. |
| 10 | **"time-skip"** (spec §2) and "skipped" (storyboard §1) name one thing. | **skip**. Not: time-skip. |
| 11 | **"touch"**, "hotspot ripple" and "ripple" (spec §8) name one thing. | **touch** for what the viewer does and what is drawn; `tap` is the storyboard field naming one touch. |
| 12 | **"license"** and "license key" once named a signed file that switched the watermark off. | Resolved: there are no license files or keys. "License" means only the MPL-2.0 that kinesmith ships under. |
| 13 | **`direction`** is a slide's way of moving and also a music cue's note in words; spec §4 calls the latter a "director's note". | Two fields, one word each: refer to them as `direction` (slide) and `direction` (music). Consider renaming the music field to `note` when the storyboard schema is next changed. |
| 14 | **`label`** is a marker's title (chronicle) and a still's caption text (storyboard). | Two concepts. Refer to them as marker label and still label; never "caption" for the still's, which belongs to narration. |
| 15 | **"chapter"**: spec §2 says markers become chapters, and a marker's `label` is "a chapter's default title", but chapters start only at scenes with `chapter = "..."`, whose name is needed. The default title is never used. | A chapter is a storyboard concept, started by a scene. A marker's `label` is its own title. Whether a scene's chapter may take its `from` marker's label by default is for the storyboard schema to decide. |
