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
| `Abort`          | is not written; `add` returns its faults, and the streamer writes nothing more                   |

A **placeholder** is a `marker` with id `fault-<line>` on the line where the event would have been, its `label` the
faults' messages ([chronicle §1.5](chronicle.md)). It draws nothing unless a storyboard names it. A recorder's own ids
shouldn't start with `fault-`: that prefix is the streamer's, and an id of yours could collide with a placeholder's.

Name ids for their place in the session (`turn-2`, `turn-2.reply`), not after the source system's ids, so a
storyboard keeps working over a new recording.

## The fault log

`.fault_log(writer)` gives the streamer a second writer, which gets one JSONL line per faulty event, in the order the
events were submitted:

{{#include ../../../schema/fault-log.md:fields}}

Each string in `faults` is the message alone, without the `line N:` that `kinesmith check` puts before it.

```json
{"line": 9, "action": "replaced", "faults": ["`actor` `bob` is not one of the header's actors"], "event": {"t": 99.1, "kind": "message", "actor": "bob", "conversation": "hq", "text": "On my way."}}
```

Under `Keep`, the log says what `kinesmith check` would say of the chronicle, apart from assets that don't exist: the
streamer doesn't look at `assets/`, so only `kinesmith check` tests those.

## Call `finish`

Events are buffered, not flushed one by one. If the recorder crashes, the chronicle can lose its last few kilobytes and
its last line can be cut short; the fault log can lose its last entries the same way. `finish` writes out the rest of
both and reports whether that worked, a failure that dropping the streamer would hide.

## Reference

- [API docs](/sdk/), from the crate's rustdoc.
- [Chronicle](chronicle.md): the format the streamer writes.
- [Write a chronicle from Rust](../cookbook/write-from-rust.md).
