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
header, or [build the chronicle from logs](#building-from-logs) instead.

## Building from logs

A recorder that replays logs has a different problem from one watching live. Its events come from several sources on
their own clocks, so they arrive out of time order, and it learns who the actors are only as it reads. A
`ChronicleBuilder` takes that bookkeeping over:

```rust,ignore
let mut builder = ChronicleBuilder::new(Header::new("Support chat", started)).fault_log(log);
builder.add_at(4.5, Message::new("sam", "Let's ask the team.").reply_to("turn-1"));
builder.add_at(1.0, Message::new("rita", "Shall we ship today?").id("turn-1"));
builder.actor("rita", Actor::named("Rita"));
builder.actor("sam", Actor::named("Sam"));
builder.finish(File::create("chat.chronicle.jsonl")?)?;
```

- **It holds everything in memory.** The header and every event stay in memory until `finish`, so the builder is for
  logs, not for a long live capture: use the streamer for that.
- **Actors and conversations can come late.** `actor(id, ..)` and `conversation(id, title)` add to the header at any
  time before `finish`. Naming an id again replaces its value where it stands, so calling `actor` for every line from
  the same sender is harmless, and the header never repeats an id.
- **Events can come in any order.** `add_at(t, event)` only stores the event; it can't fail. At `finish` the builder
  sorts the events by `t` and writes them through a streamer, with the same checks. Events at equal `t` keep the order
  they were added in.
- **Faults are found at `finish`, in time order.** The fault policy and fault log, set with `.fault_policy(..)` and
  `.fault_log(..)` as on the streamer, apply as they would to the sorted events. Under `Abort`, `finish` stops at the
  first faulty event in time order and returns its faults; the file holds the header and every line before it. Line
  numbers in faults, placeholders and fault log entries are lines of the written file, and the fault log is written in
  time order. A faulty header, such as one with a negative `duration_s`, fails `finish` and writes nothing,
  whatever the policy.
- **Source keys resolve in time order.** A reference by [source key](#source-keys) resolves when its target sorts
  before it, whatever order the two were added in. A refusal, such as a key used twice, stops `finish` at the event
  refused, and `finish` returns it after flushing the lines before it.
- **You can see the loose ends before `finish`.** `unknown_source_keys()` returns a map from each source key that
  is unknown to at least one held event to those events, each with its `t`, in the order they were added. It follows
  the order `finish` writes in, so it lists the references `finish` would find unknown. `.unknown_source_key_policy(..)`
  sets [what happens to them](#unknown-source-keys), as on the streamer, and is applied at `finish`, after the sort:

  ```rust,ignore
  for (key, events) in builder.unknown_source_keys() {
      eprintln!("{key} is named by {} events but no event before them has it", events.len());
  }
  let builder = builder.unknown_source_key_policy(UnknownSourceKeyPolicy::Drop);
  ```

  The map counts a held event's key as known even when `finish` will leave that event out, as a fault policy or `Drop`
  may.
- **There is no `add` or `next_id`.** `add` stamps the time now, which means nothing when replaying. `next_id` numbers
  under the latest marker written, but which marker an event falls under is known only after the sort, and can change
  when another log's events are added later. A recorder that wants numbered ids keeps its own counter.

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
redaction, a reply, a poll answer or a reaction must name its target by chronicle id. Instead of keeping its own map, the recorder
can give an event a **source key** and name it by that key later:

```rust,ignore
streamer.add_at(1.0, Message::new("rita", "Helo").id("turn-1").source("$a1:matrix.org"))?;
streamer.add_at(2.0, Edit::of_source("$a1:matrix.org", "Hello"))?; // written with "replaces":"turn-1"
```

- `.source(key)` on a message, file, poll or reaction gives it a key. The streamer remembers the key with the event's id
  once the event is written, so a refused event's key is never remembered. Give a message, file or reaction an id too:
  one with a key but no id can't be named, and is refused with `StreamError::SourceKeyWithoutId`.
- `Edit::of_source(key, text)`, `Redaction::of_source(key)`, `Message::reply_to_source(key)` and
  `Reaction::of_source(actor, key, emoji)` name their target by key, and the streamer writes the target's id.
- `Poll::new_keyed(id, actor, question, [(key, label), ..])` gives each option a key. A poll that gives two options the
  same key is refused with `StreamError::OptionKeyReused`.
  `PollAnswer::of_source(actor, poll_key, option_key)` names the poll by its source key and the option by its key, and
  is written with the poll's id and the option's label. A vote for several options is one answer per option.

A chat app's reaction that is later taken back, such as an agent's 👀 swapped for ✅ once it is done, is a keyed
reaction and a redaction by the same key:

```rust,ignore
streamer.add_at(3.0, Reaction::of_source("naomi", "$a1:matrix.org", "👀").id("turn-1.seen").source("$r1:matrix.org"))?;
streamer.add_at(9.0, Redaction::of_source("$r1:matrix.org"))?; // written with "redacts":"turn-1.seen"
streamer.add_at(9.0, Reaction::of_source("naomi", "$a1:matrix.org", "✅"))?;
```

A source key is never written to the chronicle, so the rule that ids aren't copied from the source system still holds
([chronicle §1.4](chronicle.md#ids-and-anchors)). A key no written event has is a fault, handled by the fault policy like
any other. It is the only fault reported for that reference, and the rest of the event is checked as usual. Under `Keep`
the event is written with that reference empty (for a poll answer, both `poll` and `option`), so the line never loads. A
key used twice is refused with `StreamError::SourceKeyReused`. Each refusal happens whatever the fault policy, and the
refused event is not written.

### Unknown source keys

A recorder replaying a log meets references it can't resolve: to an event from before the recording began, to one it
doesn't record, or to a poll option the poll doesn't have. A key is **unknown** when no event written before the
reference has it; an option key is unknown when its poll lacks it. What the streamer does with such a reference is its
unknown-source-key policy, set with `.unknown_source_key_policy(..)`:

| Policy            | A reference to an unknown key                                                                                        |
|-------------------|----------------------------------------------------------------------------------------------------------------------|
| `Fault` (default) | is a fault, handled by the fault policy as described above                                                           |
| `Drop`            | is left out: an edit, redaction, reaction or poll answer is not written, and a message is written without `reply_to` |

```rust,ignore
let mut streamer = ChronicleStreamer::start(header, out)?
    .fault_policy(FaultPolicy::Abort)
    .unknown_source_key_policy(UnknownSourceKeyPolicy::Drop);
streamer.add_at(1.0, Redaction::of_source("$before-the-recording:matrix.org"))?; // left out; streaming carries on
```

`Drop` leaves out exactly the references `Fault` would report, no more and no fewer. A message whose `reply_to` it
clears is otherwise checked as usual, so its other faults still go to the fault policy. Each reference dropped gets a
fault log entry with action `dropped`. The refusals above still apply under `Drop`.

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
