<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/wordmark-dark.svg">
    <img src="assets/brand/wordmark-light.svg" alt="kinesmith" height="40">
  </picture>
</h1>

**kinesmith turns an account of what happened into finished, professional-looking, reproducible video, from plain
text, without a timeline editor.**

[Manual](https://kinesmith.sharrock.dev/manual/)

## Mission

A **chronicle** records the facts once. Each **storyboard** says how to tell them. From one chronicle come many
prints: a 75-second marketing video, a 4-minute training video, a vertical video, all rebuilt with one command whenever
the facts or the telling change.

Videos of real sessions (a user acceptance test, an agent at work, a terminal session) are slow to make by hand and go
stale as soon as the thing they show changes. kinesmith makes the video a build artefact: re-run the recorder, re-run
`kinesmith render`, and every print is up to date.

What we hold to:

1. **Facts and telling stay separate.** Regenerating a chronicle never breaks its storyboards.
2. **Plain text for people and programs.** Inputs diff, grep and edit like code.
3. **Same inputs, same video.** A video is a pure function of its chronicle, storyboard and assets.
4. **A thin layer over mature tools.** Headless Chrome draws, ffmpeg assembles, asciinema plays terminals.
5. **Build for the next real video.** A new scene or event kind arrives when a video needs it, not before.

kinesmith is not a video editor, a recorder, a media generator or a publisher. See [the mission](design/mission.md).

## Installation

kinesmith is built from source. You need a Rust toolchain and Node.js with npm.

```sh
# The CLI
cargo build
cargo install --path crates/kinesmith

# The player
cd player && npm ci && npm run build
```

Tests run with `cargo test`. The formatting check uses nightly rustfmt: `cargo +nightly fmt --check`.

## Docs

- [Specification](design/kinesmith-spec.md)
- [Mission](design/mission.md)
- [Glossary](design/glossary.md)
- [Context map](design/context-map.md)
- [Chronicle schema](schema/chronicle.md)
- [Storyboard schema](schema/storyboard.md)
- [Watermark JSON](schema/watermark.md)
- [Donations file](schema/donations.md)
- [Examples](examples/README.md)

## Hello world

This is the intended flow. Today `kinesmith check` works on a chronicle; checking a storyboard, `preview` and `render`
are not built yet (`preview` and `render` print "not built yet" and exit with code 2).

A chronicle, `hello.chronicle.jsonl`, is one JSON object per line: a header, then events at chronicle time `t`
(seconds):

```json
{"kinesmith": 1, "title": "Hello", "started": "2026-12-14T09:00:00Z", "actors": {"ana": {"name": "Ana"}, "bo": {"name": "Bo"}}, "conversations": {"chat": {"title": "Chat"}}}
{"t": 0.0, "kind": "marker", "id": "start", "label": "Hello"}
{"t": 0.5, "kind": "message", "id": "hi", "actor": "ana", "text": "Hello, world!"}
{"t": 3.0, "kind": "message", "id": "reply", "actor": "bo", "reply_to": "hi", "text": "Hello, Ana."}
```

A storyboard, `hello.storyboard.toml`, tells it as a title card and a chat on a phone:

```toml
kinesmith = 1
chronicle = "hello.chronicle.jsonl"
layout = "16:9"

[[scene]]
kind = "card"
text = "Hello, world"
seconds = 3

[[scene]]
kind = "chat"
viewer = "ana"
from = "start"
to = "reply"
```

Then:

```sh
kinesmith check hello.chronicle.jsonl
kinesmith check hello.storyboard.toml
kinesmith preview hello.storyboard.toml   # watch it in the player
kinesmith render hello.storyboard.toml    # write the print
```

For full chronicles and storyboards, see [`examples/ua-1-report`](examples/ua-1-report) and
[`examples/ua-5-meeting`](examples/ua-5-meeting).

## Writing chronicles from Rust

A recorder written in Rust can write its chronicle with the SDK, [`crates/sdk`](crates/sdk) (`kinesmith-sdk`). It streams the
header and each event as the recorder makes them, checking every line as `kinesmith check` would. The crate's docs explain fault
policies; [`crates/sdk/examples/hello_chronicle.rs`](crates/sdk/examples/hello_chronicle.rs) is a complete
recorder:

```sh
cargo run -p kinesmith-sdk --example hello_chronicle -- hello.chronicle.jsonl
kinesmith check hello.chronicle.jsonl
```

## Support kinesmith

Every print from a default build carries a small "Created by Kinesmith vNN.nn" watermark. It gives the project
visibility. To build kinesmith without it:

```sh
cargo install --path crates/kinesmith --no-default-features
```

or set `default-features = false` where kinesmith is a dependency. `--watermark` on `preview` and `render` still draws it.

If you remove the watermark, please donate $10 to $100 ($100 recommended) in USDT, USDC, BTC or XMR. About 95% of the
developer's code is free and open source; be kind and donate. The addresses are in [donations.toml](donations.toml).

Not technical? Email kinesmith@sharrock.dev for a watermark-free build in exchange for a donation.

## License

Kinesmith is licensed under the Mozilla Public License 2.0; see [LICENSE](LICENSE). Third-party fonts, JavaScript and
Rust crates are listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). More at https://kinesmith.sharrock.dev.
