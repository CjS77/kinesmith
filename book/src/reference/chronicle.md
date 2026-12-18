# Chronicle

A chronicle records what happened in a session: who took part, what each of them did, and when. It holds facts only.
How to tell them, in what order and at what pace, belongs to a [storyboard](storyboard.md).

This page is the reference for the format. Its tables come from the
[chronicle schema](../../../schema/chronicle.md), which defines every field once. A field or kind that isn't listed is
refused.

## The file

A chronicle is a file named `<name>.chronicle.jsonl`, such as `sales.chronicle.jsonl`. kinesmith knows a chronicle by
that ending.

It is JSON lines: one JSON object per line, with no line breaks inside an object.

- **Line 1 is the header:** the format's version, the title, when the session started, the actors and the
  conversations.
- **Every further line is one event,** in time order.

Files the events refer to, such as an attachment or a terminal recording, sit in an `assets/` folder beside the
chronicle (see [Assets](#assets)).

The examples on this page are the lines of one whole chronicle, grouped by event kind. Put in `t` order, a header and
then every event, they form the chronicle; the example files are numbered in that order. An agent, Naomi, is asked by
Rita for last week's sales, gets Rita's approval, and mails the figures to Charlie. A test runs `kinesmith check` on it,
so every example here is a line kinesmith accepts.

## The header

{{#include ../../../schema/chronicle.md:header}}

**An actor** is anyone who does anything: a person, an agent, a system that sends mail. The header's `actors` maps
each actor's id to the actor. Events name the actor by that id.

{{#include ../../../schema/chronicle.md:actor}}

**A conversation** is a place where things are said: a chat, a mailbox. The header's `conversations` maps each
conversation's id to the conversation. A conversation doesn't say whether it is chat or mail; the storyboard's scene
that draws it does.

{{#include ../../../schema/chronicle.md:conversation}}

The example's header has three actors and two conversations: the `hq` chat between Rita and Naomi, and Charlie's mail.

```json
{{#include examples/01-header.jsonl}}
```

## Fields every event has

{{#include ../../../schema/chronicle.md:event-fields}}

**Chronicle time** is `t`: seconds since the header's `started`, as a number such as `0`, `2.5` or `310.0`. It is the
time of what happened, not of the video. A storyboard decides how long each part takes on screen.

- **Two lines may share a `t`.** In the example, the mail and its attachment both arrive at `25.3`.
- **A line earlier than the line before is a fault.** A recorder writes lines as things happen, so they come out in
  order.
- **Clock times are shown in `time_zone`.** `t = 0` is `started`, which is always in UTC.

## Event kinds

There are eleven kinds. Each line names its kind in `kind`.

{{#include ../../../schema/chronicle.md:kinds}}

### `marker`

A point in the session, such as the start of a part. A marker draws nothing. It is what a storyboard should anchor its
scenes on, and its `label` is the default title of a chapter that starts there. A marker belongs to no conversation and
has no actor.

```json
{{#include examples/02-marker.jsonl}}
```

A later marker starts the session's second part.

```json
{{#include examples/12-marker.jsonl}}
```

### `message`

Something an actor says in a conversation. `text` is Markdown.

```json
{{#include examples/03-message.jsonl}}
```

Give a mail its `subject`. It is shown when the conversation is drawn as mail.

```json
{{#include examples/13-mail.jsonl}}
```

`reply_to` names the message being answered.

```json
{{#include examples/15-reply.jsonl}}
```

### `edit`

A message's text changed after it was sent. `text` is the whole new text, not the change. `replaces` always names the
first message, even when it has been edited before.

```json
{{#include examples/05-edit.jsonl}}
```

### `redaction`

A message, file, poll or reaction taken back. The thing named in `redacts` is removed. Use it when the source system deleted
something, as Rita does here with a message sent to the wrong chat.

```json
{{#include examples/16-redaction.jsonl}}
```

### `typing`

An actor starts (`"on": true`) or stops (`"on": false`) typing in a conversation.

```json
{{#include examples/06-typing.jsonl}}
```

### `poll`

A question put to a conversation, with fixed answers. Use it for an approval: an agent asks, a person chooses. A poll
always has an id, so its answers can name it.

```json
{{#include examples/09-poll.jsonl}}
```

### `poll_answer`

An actor's answer to a poll. `option` must be one of the poll's `options`, word for word. An answer has no
`conversation`; it is in its poll's.

```json
{{#include examples/11-poll-answer.jsonl}}
```

### `reaction`

An actor's emoji on a message, file or poll, as chat apps allow. `reacts_to` names what it is on, and `emoji` is the
reaction as shown: usually one emoji, but any short text. A reaction has no `conversation`; it is in the conversation
of what it reacts to. Naomi marks Rita's message with 👀 as she takes it on:

```json
{{#include examples/04-reaction.jsonl}}
```

A reaction that is taken back is removed by a `redaction`, so give it an `id`. When Naomi has asked for approval, she
swaps the 👀 for ✅:

```json
{{#include examples/10-reaction-swap.jsonl}}
```

A `chat` scene draws reactions under the message, file or poll they are on, one chip for each emoji, with a count
when several actors chose it. A `mail` scene doesn't draw them.

![The chat scene: Rita's message with Naomi's 👀 under it, and Naomi's sales.query chip](images/reaction.jpg)

### `file`

A file put into a conversation. `path` points into `assets/` and `mime` is its media type: an image is drawn as a
picture, anything else as a file chip showing `name`. Give it `attached_to` when it belongs to a message, such as a
mail's attachment; leave that out for a file sent on its own.

```json
{{#include examples/14-file.jsonl}}
```

### `tool_call`

A tool an actor ran, such as a search or a database query, told in one line. Write the line when the tool returns, with
`ok` set and `duration_s` saying how long it ran. Its `t` is when it returned, so a long call never puts a line out of
order.

```json
{{#include examples/07-tool-call.jsonl}}
```

### `terminal`

A terminal session, recorded by asciinema as an asciicast in `assets/`. Its `t` is when the session began.

```json
{{#include examples/08-terminal.jsonl}}
```

## Assets

A chronicle holds paths, never file contents. The files sit in an `assets/` folder beside the chronicle:

```text
sales.chronicle.jsonl
assets/
    export.cast
    sales.csv
```

A `file` or `terminal` event names its file by a `path` relative to the chronicle's folder: it starts with `assets/`
and has no `..` in it. An actor's `avatar` is a path into `assets/` in the same way. `kinesmith check` refuses a
`file` or `terminal` path that is shaped any other way, or that names a file that isn't there.

## Ids and anchors

{{#include ../../../schema/chronicle.md:ids}}

A storyboard names the chronicle's events only by their ids. An id a storyboard names is an **anchor**: a scene runs
`from` one and `to` another. A chronicle is regenerated whenever its session is recorded again, so the ids are the
only thing that ties the two files together.

**Why ids are named for their place in the session.** The source system's own ids, such as a chat service's message
ids, are new on every recording. A storyboard written against one recording would name ids that the next recording
doesn't have. An id such as `part-1.ask`, "the ask in part 1", names the same moment every time the session is run.

Here is the example recorded a second time. Naomi needed two queries this time, and everything took longer.

| Id               | `t`, first recording | `t`, second recording |
|------------------|----------------------|-----------------------|
| `part-1`         | 0.0                  | 0.0                   |
| `part-1.ask`     | 0.4                  | 0.6                   |
| `part-1.approve` | 20.0                 | 41.7                  |
| `part-2`         | 25.0                 | 48.2                  |
| `part-2.mail`    | 25.3                 | 48.5                  |

The second recording has one more `tool_call` line, and every `t` has moved. A scene that runs `from = "part-1"`
`to = "part-1.approve"` still finds both ends, and still checks and renders. Had the recorder copied the chat
service's message ids, the storyboard would name ids the new chronicle doesn't have, and `kinesmith check` would refuse
it.

- **Anchor on markers where you can.** A recorder writes its markers at the same points every run, however many events
  come between them.
- **Give an id to anything a storyboard or another line names,** and to every marker and poll.
- **Don't start an id with `fault-`.** Those ids are kept for the placeholders the [SDK](sdk.md) writes.

## What `kinesmith check` reports

`kinesmith check` reads the whole chronicle and reports every fault it finds, each with its line number. It prints
`<file>: ok` and exits with 0 when there are none, and exits with 1 when there are.

```sh
kinesmith check sales.chronicle.jsonl
```

Two common faults are an actor id that the header doesn't list, often a person's name typed in place of their id, and
a line out of time order. Here line 3 says `"actor": "rita"`, but Rita's id is `owner`, and line 5's `t` is 4 after a
line at 7.4:

```text
sales.chronicle.jsonl:3: `actor` `rita` is not one of the header's actors
sales.chronicle.jsonl:5: `t` is 4, but the line before is at 7.4: lines must be in time order
```

Fix each line it names and check again.
