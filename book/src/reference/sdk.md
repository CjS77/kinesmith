# SDK

`kinesmith-sdk` is the Rust library a [recorder](../glossary.md) is built with: a test harness, a chat logger, any
program that writes a chronicle. It writes what the recorder hands it, and checks each event as `kinesmith check` would,
so the recorder learns of a fault while it can still do something about it. It does not record: watching a chat,
a terminal or a mailbox is the recorder's job.

The [API docs](/sdk/) list every type and method. [Write a chronicle from Rust](../cookbook/write-from-rust.md) walks
through a whole run.

## Two phases: the header, then events

A chronicle's header names every actor and conversation before any event refers to them, so the streamer needs the
whole header first:

1. **Build a `Header`** with its title and start time (`None` means "when the streamer starts"), then each actor with
   `.actor(id, Actor::named(..))` and each conversation with `.conversation(id, title)`. A header that names no
   conversation gets one, `main`, titled with the chronicle's title.
2. **Start a `ChronicleStreamer`** with the header and a writer. It writes the header as line 1, and fails, writing
   nothing, if the header is faulty.
3. **Add events one at a time**, in the order they happened:
   - `add(event)` stamps the event with the chronicle time now, for a recorder watching live;
   - `add_at(t, event)` takes the time `t`, in seconds, from the recorder, as when replaying a log.
4. **Call `finish`.**

An actor or conversation can't be added once streaming has begun, so name everyone a session could involve in the
header.

## Fault policies

What the streamer does with a faulty event is its fault policy, set with `.fault_policy(..)`:

| Policy           | The faulty event                                                                                 |
|------------------|--------------------------------------------------------------------------------------------------|
| `Keep` (default) | is written as submitted, as `kinesmith check` would treat it in a file, and streaming carries on |
| `Replace`        | is replaced by a placeholder, and streaming carries on                                           |
| `Abort`          | is not written; `add` or `add_at` returns its faults, and the streamer writes nothing more       |

A **placeholder** is a `marker` with id `fault-<line>` on the line where the event would have been, its `label` the
faults' messages ([chronicle §1.5](chronicle.md)). It draws nothing unless a storyboard names it. A recorder's own ids
shouldn't start with `fault-`: that prefix is the streamer's, and an id of yours could collide with a placeholder's.

How to name ids so a storyboard survives a new recording is in [Chronicle: ids and anchors](chronicle.md#ids-and-anchors).

## Source keys

A recorder replaying a log knows each event by the source system's own id, such as a Matrix event id, but an edit, a
redaction, a reply or a poll answer must name its target by chronicle id. Instead of keeping its own map, the recorder
can give an event a **source key** and name it by that key later:

```rust,ignore
streamer.add_at(1.0, Message::new("rita", "Helo").id("turn-1").source("$a1:matrix.org"))?;
streamer.add_at(2.0, Edit::of_source("$a1:matrix.org", "Hello"))?; // written with "replaces":"turn-1"
```

- `.source(key)` on a message, file or poll gives it a key. The streamer remembers the key with the event's id once the
  event is written, so a refused event's key is never remembered. Give a message or file an id too: one with a key but
  no id can't be named, and is refused with `StreamError::SourceKeyWithoutId`.
- `Edit::of_source(key, text)`, `Redaction::of_source(key)` and `Message::reply_to_source(key)` name their target by
  key, and the streamer writes the target's id.
- `Poll::new_keyed(id, actor, question, [(key, label), ..])` gives each option a key. A poll that gives two options the
  same key is refused with `StreamError::OptionKeyReused`.
  `PollAnswer::of_source(actor, poll_key, option_key)` names the poll by its source key and the option by its key, and
  is written with the poll's id and the option's label. A vote for several options is one answer per option.

A source key is never written to the chronicle, so the rule that ids aren't copied from the source system still holds
([chronicle §1.4](chronicle.md#ids-and-anchors)). A key no written event has is a fault, handled by the fault policy like
any other. It is the only fault reported for that reference, and the rest of the event is checked as usual. Under `Keep`
the event is written with that reference empty (for a poll answer, both `poll` and `option`), so the line never loads. A
key used twice is refused with `StreamError::SourceKeyReused`. Each refusal happens whatever the fault policy, and the
refused event is not written.

## The fault log

`.fault_log(writer)` gives the streamer a second writer, which gets one JSONL line per faulty event, in the order the
events were submitted:

{{#include ../../../schema/fault-log.md:fields}}

## Call `finish`

Events are buffered, not flushed one by one. If the recorder crashes, the chronicle can lose its last few kilobytes and
its last line can be cut short; the fault log can lose its last entries the same way. `finish` writes out the rest of
both and reports whether that worked, a failure that dropping the streamer would hide.

## Reference

- [API docs](/sdk/), from the crate's rustdoc.
- [Chronicle](chronicle.md): the format the streamer writes.
- [Write a chronicle from Rust](../cookbook/write-from-rust.md).
