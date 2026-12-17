# Narrate it, with captions

Give a print a spoken narration, with captions to match: name a voice, write narration on each scene, render, and get
the `.srt` and `.vtt` captions. Then change one scene's narration and see that only its clip is spoken again.

*Every command on this page was run on kinesmith 0.1.0, built from commit `327219d`.*

## What you'll have at the end

The [first video](first-video.md)'s chat, with a title card and an end card, and narration on three scenes in Venice's
`bm_george` voice: a 10.6-second `hello.web.mp4` with sound, its captions as `hello.srt` and `hello.vtt`, and the three
spoken clips kept in `clips/`.

## What you need

- kinesmith and its player, built as in [Installation](../installation.md), with Chrome, ffmpeg and `curl` for
  `render`.
- A way to reach [Venice](https://venice.ai)'s speech API, either:
  - a local proxy that holds your Venice key and listens on a Unix socket, such as Iron Vault; or
  - a Venice API key, in an environment variable.
- The chronicle from [Your first video](first-video.md), `hello.chronicle.jsonl`.

## Steps

### 1. Name a voice in `kinesmith.toml`

A storyboard names its voice; the project settings, `kinesmith.toml`, say what that name stands for and how to reach
the provider. Save this beside the storyboard:

```toml
{{#include files/narration/kinesmith.toml}}
```

- **`[voices.narrator]`** is the voice the storyboard calls `narrator`: Venice's `tts-kokoro` model, speaking as
  `bm_george`.
- **`[provider]`** reaches Venice through the proxy's Unix socket. curl connects to `socket` instead of the network,
  and the proxy adds the key, so kinesmith never sees it. `url` is where the proxy serves Venice's API.

**Or, with the key in the environment,** leave `socket` and `url` out, and name the variable that holds the key:

```toml
[provider]
key_env = "VENICE_API_KEY"

[voices.narrator]
model = "tts-kokoro"
voice = "bm_george"
```

kinesmith sends the variable's value to Venice's own address as the bearer key. The key is never written in a settings
file.

A project can commit its `[voices]` and leave `[provider]` to each machine's `~/.config/kinesmith.toml`; see
[Project settings](../reference/settings.md).

### 2. Write narration on the scenes

Save this as `hello.storyboard.toml`, beside the chronicle:

```toml
{{#include files/narration/hello.storyboard.toml}}
```

- **`voice = "narrator"`** names the voice from `kinesmith.toml`. A storyboard with narration needs one.
- **`narration`** on a scene is spoken over it, and becomes its caption. `offset_s` is how many seconds after the
  scene starts it begins: 0.5 s into the title card, 1 s into the chat, at once on the end card.

### 3. Check it, and preview it

```sh
kinesmith check hello.storyboard.toml
kinesmith preview hello.storyboard.toml
```

```text
hello.storyboard.toml: ok
narration: 3 timed by the stand-in estimate
Previewing at http://127.0.0.1:35093/?preview
```

`check` never reads the settings. `preview` never speaks: until a narration has been spoken, it times it by an estimate,
and says how many it did. Stop it with Ctrl-C.

### 4. Render it

```sh
kinesmith render hello.storyboard.toml
```

```text
narration: 3 spoken, 0 from the clip store
frame 319 of 319
narration track: making
master: encoding
web WebM: encoding
web MP4: encoding
thumbnail and poster: none, as no scene sets thumbnail_s
hello.render
```

Render spoke each narration once and kept the clips in the clip store, `clips/` beside the storyboard:

```sh
ls clips
```

```text
668298086f871dfb9ce1c2a05e6022bd6fcbe7f8c74973a983b9947559b45beb.wav
828d0f390355e41e92392c257e05642ad61c482d03dab470de37d2b07387660f.wav
d3cb34cbabd6c1e2554fb578da6e71fac181cf63a41ebb4558b96088fd28cd90.wav
```

Each clip's name is its clip key: a hash of the provider's kind, the voice's model, name and style, and the narration's text.

### 5. Read the captions

```sh
cat hello.render/hello.srt
```

```text
1
00:00:00,500 --> 00:00:03,125
Two friends say hello.

2
00:00:04,125 --> 00:00:07,350
Ana writes first, and Bo answers.

3
00:00:08,625 --> 00:00:10,125
That's all.
```

```sh
cat hello.render/hello.vtt
```

```text
WEBVTT

00:00:00.500 --> 00:00:03.125
Two friends say hello.

00:00:04.125 --> 00:00:07.350
Ana writes first, and Bo answers.

00:00:08.625 --> 00:00:10.125
That's all.
```

Each cue runs while its clip plays: the first starts 0.5 s into the title card, the second 1 s into the chat, which
starts at 3 s. Upload either file with the video, as a video site asks.

### 6. Change one narration

Reword the end card's narration:

```toml
narration = { text = "And that is all it takes." }
```

Render again. A range render is enough to see what is spoken; it still writes the whole print's captions:

```sh
kinesmith render hello.storyboard.toml --from 0 --to 1
```

```text
narration: 1 spoken, 2 from the clip store
frame 30 of 30
outputs: skipped for a range render
hello.render
```

Only the changed narration was spoken. `clips/` now holds four clips, the old narration's among them, and the captions
have the new narration, timed to its clip:

```text
00:00:08.625 --> 00:00:11.075
And that is all it takes.
```

The new clip is longer than the end card's 2 seconds, so the card lasts until it ends.

## What can go wrong

- **`hello.storyboard.toml: can't reach the speech provider through /run/no-such-proxy.sock; is the proxy running and
  unlocked?`** Nothing answers on `socket`. Start or unlock the proxy, and check the path. `render` stops with 2 before
  speaking anything.
- **`hello.storyboard.toml: the speech provider's key is not set: $VENICE_API_KEY is not in the environment`.** The
  variable `key_env` names isn't set. Export it in the shell that runs `render`.
- **``hello.storyboard.toml: voice `narrator` is not in the settings; looked in …/kinesmith.toml``.** No `[voices]`
  table names the storyboard's `voice`. A nearer file's `[voices]` hides every voice of a farther one. `check` doesn't
  read the settings, so only `preview` and `render` report it.
- **Every narration is spoken again.** Changing the voice's model or name, or the provider's kind, changes every clip's
  key. Moving from `key_env` to a socket doesn't.
- **A render with every clip in the store doesn't need the provider at all.** Commit `clips/` with the storyboard, and
  anyone can render it without a key.

## Reference

- [Project settings](../reference/settings.md): `[provider]`, `socket`, `key_env` and `[voices]`.
- [Storyboard: fields every scene may have](../reference/storyboard.md#fields-every-scene-may-have): `narration` and
  `offset_s`.
- [Outputs: the clip store](../reference/outputs.md#the-clip-store), and [captions](../reference/outputs.md#each-output).
- Next: [title cards and chapters](cards-and-chapters.md).
