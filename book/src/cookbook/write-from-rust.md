# Write a chronicle from Rust

Stream a chronicle from a Rust program with `kinesmith-sdk`, check it, and preview it with a two-scene storyboard.

*Every command on this page was run on kinesmith 0.1.0, built from commit `0423466`.*

## What you'll have at the end

`hello.chronicle.jsonl`, written by the SDK's hello-chronicle example: Rita asks Sam whether to ship, Sam shares the
release notes and asks the team in a poll, and Rita votes. Beside it, `hello.storyboard.toml`: a title card, then the chat on Rita's phone.

## What you need

- A Rust toolchain, and a checkout of the kinesmith repository.
- kinesmith and its player, built as in [Installation](../installation.md).
- A browser, for `preview`.

## Steps

### 1. Add the crate

The crate isn't published yet, so a recorder depends on it by path. In the recorder's `Cargo.toml`:

```toml
[dependencies]
kinesmith-sdk = { path = "../kinesmith/crates/sdk" }
```

The rest of this page runs the crate's own example instead of a new program.

### 2. Stream the chronicle

The example builds the header first, naming both actors, then adds each event at the time it gives. Sam's release notes
go through `Assets`, which puts them in the `assets/` folder beside the chronicle and returns the path the `file` event
writes. `add` copies a file from disk the same way; `add_bytes` writes bytes the recorder holds:

```rust
{{#include ../../../crates/sdk/examples/hello_chronicle.rs}}
```

Run it from the repository, with the chronicle's path:

```sh
cargo run -p kinesmith-sdk --example hello_chronicle -- hello.chronicle.jsonl
```

It prints nothing when it works, and writes three files: the chronicle; its fault log,
`hello.chronicle.faults.jsonl`, which is empty because no event was faulty; and `assets/release-notes.txt`. The
chronicle:

```json
{{#include files/write-from-rust/hello.chronicle.jsonl}}
```

The header names no conversation, so it got one, `main`, and `started` is the moment the streamer started.

### 3. Write the storyboard

Save this beside the chronicle as `hello.storyboard.toml`:

```toml
{{#include files/write-from-rust/hello.storyboard.toml}}
```

The first scene is a title card for 3 seconds. The second draws the chat on Rita's phone, from the marker `intro` to
Sam's poll.

### 4. Check them

```sh
kinesmith check hello.chronicle.jsonl
kinesmith check hello.storyboard.toml
```

```text
hello.chronicle.jsonl: ok
hello.storyboard.toml: ok
```

### 5. Preview it

```sh
kinesmith preview hello.storyboard.toml
```

```text
Previewing at http://127.0.0.1:45927/?preview
```

Open the address in a browser to watch it in the player. The port differs on each run. Stop it with Ctrl-C.

## What can go wrong

- **The fault log isn't empty.** Each line is an event the streamer found faulty, and what it did with it. Under the
  default policy, `Keep`, the event is in the chronicle anyway, and `kinesmith check` reports the same fault. See
  [SDK: the fault log](../reference/sdk.md#the-fault-log).
- **The chronicle's last line is cut short.** The program stopped before `finish`. Events are buffered, so call
  `finish` at the end.
- **A second run writes `assets/release-notes-2.txt`.** `Assets` never overwrites a file: a name already taken in
  `assets/` gets a suffix. Delete `assets/` before running again.
- **`` `actor` `x` is not one of the header's actors ``.** Every actor and conversation must be in the header before
  the first event. A recorder that learns of actors as it reads a log can use a `ChronicleBuilder`, which takes them
  until `finish`: see [SDK: building from logs](../reference/sdk.md#building-from-logs).
- **`` `redacts` names a source key no event was written with ``.** A reference by source key names an event the
  recorder never wrote, such as one from before the recording began. Before `finish`, a `ChronicleBuilder`'s
  `unknown_source_keys()` lists each such key with the events that name it. To leave those references out instead of
  faulting, set `.unknown_source_key_policy(UnknownSourceKeyPolicy::Drop)` on the streamer or builder; each one dropped
  gets a fault log entry with action `dropped`. See [SDK: unknown source keys](../reference/sdk.md#unknown-source-keys).

## Reference

- [SDK](../reference/sdk.md): the two phases, fault policies and the fault log.
- [API docs](/sdk/).
- [Chronicle](../reference/chronicle.md).
