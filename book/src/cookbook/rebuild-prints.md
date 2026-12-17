# Rebuild every print with one command

After a session is recorded again, render every print made from it with one command: check every storyboard in the
folder first, then render each one, and stop at the first that fails.

*Every command on this page was run on kinesmith 0.1.0, built from commit `8f5041a`.*

## What you'll have at the end

A script, `rebuild.sh`, that rebuilds the two prints from [A second print](second-print.md) in two and a half minutes, and
renders nothing at all when a storyboard doesn't check.

## What you need

- kinesmith and its player, built as in [Installation](../installation.md), with Chrome and ffmpeg for `render`.
- A POSIX shell, such as `sh` or `bash`.
- A folder of storyboards and their chronicle: the one from [A second print](second-print.md), with
  `printer.chronicle.jsonl`, `training.storyboard.toml` and `short.storyboard.toml`.

## Steps

### 1. Write the script

Save this in the folder as [`rebuild.sh`](files/rebuild-prints/rebuild.sh), and make it runnable with
`chmod +x rebuild.sh`:

```sh
{{#include files/rebuild-prints/rebuild.sh}}
```

- **The first loop checks every storyboard** before anything is rendered, so a storyboard the new recording broke
  stops the script in seconds, not after the other prints' renders.
- **`set -e`** stops the script at the first command that fails. `kinesmith` exits with 1 for a fault and 2 for
  anything else, so the script does too.

### 2. Run it

```sh
time ./rebuild.sh
```

```text
short.storyboard.toml: ok
training.storyboard.toml: ok
narration: 0 spoken, 0 from the clip store
frame 105 of 105
narration track: making
master: encoding
web WebM: encoding
web MP4: encoding
thumbnail and poster: none, as no scene sets thumbnail_s
short.render
narration: 0 spoken, 0 from the clip store
frame 798 of 798
narration track: making
master: encoding
web WebM: encoding
web MP4: encoding
thumbnail and poster: none, as no scene sets thumbnail_s
chapters: writing
training.render

real	2m25.877s
```

Each print is in its own render folder, `short.render` and `training.render`.

### 3. Run it after a recording that breaks a storyboard

Suppose the new recording lost the id `add.ok`, which the short print ends on:

```sh
./rebuild.sh
```

```text
short.storyboard.toml: scene 1 (chat): to = "add.ok" is not an id in printer.chronicle.jsonl
```

The script stops with 1, and nothing is rendered: the long print, which doesn't use `add.ok`, waits too. Fix the
recorder or the storyboard, and run the script again.

## What can go wrong

- **`./rebuild.sh: 4: kinesmith: not found`.** The script runs `kinesmith` from your `PATH`. Put it there, or write
  its full path in the script.
- **The prints take turns.** The script renders one print at a time, so the whole takes as long as the renders added
  up.
- **A storyboard in a sub-folder is left out.** `*.storyboard.toml` names only the folder's own storyboards. Run the
  script in each folder.

## Reference

- [CLI: exit codes](../reference/cli.md#exit-codes).
- [CLI: `kinesmith render`](../reference/cli.md#kinesmith-render).
- [Re-record a session without breaking its storyboards](re-record.md): why a new recording usually needs no change.
