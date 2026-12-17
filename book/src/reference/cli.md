# CLI

`kinesmith` has three commands: `check` a chronicle or storyboard, `preview` a storyboard in the player, and `render`
it into a print's outputs.

```console
$ kinesmith --help
Turns a chronicle into a video using a storyboard

Usage: kinesmith <COMMAND>

Commands:
  check    Check a chronicle or storyboard, printing each warning and fault
  preview  Preview a storyboard in the player
  render   Render a storyboard's frames and captions, and with no `--from` or `--to` the whole print's outputs
  help     Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version
```

`kinesmith help <command>` and `kinesmith <command> --help` print a command's own help.

## Exit codes

Every command exits with one of three codes.

| Code | Meaning                                                                                                         |
|------|-----------------------------------------------------------------------------------------------------------------|
| `0`  | The file checks out, or `render` finished                                                                       |
| `1`  | The chronicle or storyboard has faults: each is printed on stderr, prefixed with the file's path                |
| `2`  | The file can't be checked, served or rendered at all: it can't be read or has the wrong ending, the settings or the speech provider fail, or a program kinesmith runs fails |

Warnings are printed on stderr, prefixed with the file's path and `warning:`, and don't change the code.

## `kinesmith check`

```text
kinesmith check <PATH>
```

| Argument | Default | Meaning                                                               |
|----------|---------|-----------------------------------------------------------------------|
| `PATH`   | none    | The file to check, ending in `.chronicle.jsonl` or `.storyboard.toml` |

Checks a [chronicle](chronicle.md), or a [storyboard](storyboard.md) together with the chronicle it names and the files
its scenes show. It prints `<path>: ok` on stdout when the file checks out, and each fault and warning on stderr
otherwise. It never reads the [project settings](settings.md) or calls the speech provider.

A storyboard that checks out:

```console
$ kinesmith check examples/ua-1-report/ua-1.storyboard.toml
examples/ua-1-report/ua-1.storyboard.toml: ok
```

A storyboard whose scene names an event its chronicle doesn't have, which exits with `1`:

```console
$ kinesmith check ua-1-report/ua-1.storyboard.toml
ua-1-report/ua-1.storyboard.toml: scene 2 (chat): to = "turn-9" is not an id in ua-1.chronicle.jsonl
```

A file with neither ending, which exits with `2`:

```console
$ kinesmith check examples/README.md
examples/README.md: cannot check this file; accepted endings: .chronicle.jsonl, .storyboard.toml
```

## `kinesmith preview`

```text
kinesmith preview [OPTIONS] <STORYBOARD>
```

| Argument or option | Default | Meaning                                                                 |
|--------------------|---------|-------------------------------------------------------------------------|
| `STORYBOARD`       | none    | The storyboard to preview, ending in `.storyboard.toml`                 |
| `--watermark`      | off     | Draw the watermark, whether or not this build draws it by default       |

Checks the storyboard as `check` does, then serves the player, with a time slider, on a free port of `127.0.0.1` until
you stop it with Ctrl-C. Open the address it prints in a browser. It exits with `1` or `2` only when it can't start.

Preview never calls the speech provider. A narration whose clip isn't in the [clip store](outputs.md#the-clip-store)
is timed by the stand-in estimate, and preview says on stderr how many were. A `render` speaks them, and the timing
settles on the clips' real lengths.

The player's scripts must be built first, with `npm ci && npm run build` in `player/`. When they aren't, preview says
so on stderr and serves anyway.

```console
$ kinesmith preview examples/ua-1-report/ua-1.storyboard.toml
Previewing at http://127.0.0.1:40011/?preview
```

The same storyboard with one narration line reworded, so its clip isn't in the store yet:

```console
$ kinesmith preview ua-1-report/ua-1.storyboard.toml
narration: 1 timed by the stand-in estimate
Previewing at http://127.0.0.1:32783/?preview
```

## `kinesmith render`

```text
kinesmith render [OPTIONS] <STORYBOARD>
```

| Argument or option | Default          | Meaning                                                  |
|--------------------|------------------|----------------------------------------------------------|
| `STORYBOARD`       | none             | The storyboard to render, ending in `.storyboard.toml`   |
| `--from <FROM>`    | the print's start | The video time, in seconds, of the first frame to write |
| `--to <TO>`        | the print's end  | The video time, in seconds, the frames stop before       |
| `--watermark`      | off              | Draw the watermark, whether or not this build draws it by default |

Checks the storyboard as `check` does and times the print, then writes into `<print>.render/` beside the storyboard,
where `<print>` is the storyboard's file name without `.storyboard.toml`:

1. **Narration.** Each narration's clip comes from the [clip store](outputs.md#the-clip-store), or is spoken by the
   provider in the [project settings](settings.md) and kept there. Render prints how many of each on stdout.
2. **Frames.** It opens the player in headless Chrome and writes each frame whose video time falls in
   `[--from, --to)` to `frames/` as a PNG, counting them on stderr.
3. **Captions.** The whole print's captions, whatever the span.
4. **Outputs.** With neither `--from` nor `--to`, it first empties `frames/` and writes every frame, then encodes the
   print's other [outputs](outputs.md) with ffmpeg. With either, it stops after the captions.

It prints the render folder's path on stdout when done.

A whole render checks that ffmpeg has every encoder the outputs need before anything else, so a missing one fails at
once rather than after the frames. A render needs Chrome, ffmpeg, and, when a clip must be spoken, curl;
[Outputs](outputs.md#what-each-output-needs) says which output needs what.

One second of frames, from 10 s to 11 s:

```console
$ kinesmith render examples/ua-1-report/ua-1.storyboard.toml --from 10 --to 11
narration: 0 spoken, 4 from the clip store
frame 30 of 30
outputs: skipped for a range render
examples/ua-1-report/ua-1.render
```

The frame count rewrites one line as it goes, so a terminal shows only its last value.

The whole print, with its outputs:

```console
$ kinesmith render examples/ua-1-report/ua-1.storyboard.toml
narration: 0 spoken, 4 from the clip store
frame 1518 of 1518
narration track: making
master: encoding
web WebM: encoding
web MP4: encoding
thumbnail: writing
poster: writing
chapters: writing
examples/ua-1-report/ua-1.render
```

Without ffmpeg on `PATH`, a whole render stops at once, with `2`:

```console
$ kinesmith render ua-5-meeting/ua-5.storyboard.toml
can't find ffmpeg: it is not on PATH
```
