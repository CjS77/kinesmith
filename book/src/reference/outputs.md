# Outputs

A whole `kinesmith render` turns one storyboard into one print, and writes the print's outputs to a render folder. This
page says what each output is, what it is called, how it is encoded, and what it needs.

## The render folder

Render writes everything to `<print>.render/` beside the storyboard, where `<print>` is the storyboard's file name
without `.storyboard.toml`. For `examples/ua-1-report/ua-1.storyboard.toml`, the whole render shown on the
[CLI page](cli.md#kinesmith-render) wrote:

```console
$ ls examples/ua-1-report/ua-1.render
frames
narration.wav
ua-1.chapters.txt
ua-1.master.mp4
ua-1.poster.jpg
ua-1.srt
ua-1.thumbnail.png
ua-1.vtt
ua-1.web.mp4
ua-1.web.webm
```

A render with `--from` or `--to` writes only its frames and the captions. A whole render empties `frames/` first, then
writes in this order: frames, captions, the narration track, master, web WebM, web MP4, thumbnail, poster, chapters.

## Each output

| Output    | File                                       | Format and settings                                                                                       |
|-----------|--------------------------------------------|-----------------------------------------------------------------------------------------------------------|
| Master    | `<print>.master.mp4`                       | 3840x2160 at 30 fps. H.264 High, CRF 16, 4:2:0, BT.709. AAC at 48 kHz, 192 kb/s. Index at the front        |
| Web       | `<print>.web.webm`                         | 1920x1080 at 30 fps, scaled with Lanczos. AV1 by SVT-AV1, CRF 32, preset 6, BT.709. Opus at 48 kHz, 128 kb/s |
| Web       | `<print>.web.mp4`                          | The WebM's fallback. 1920x1080 at 30 fps. H.264 High, CRF 20, BT.709. AAC at 48 kHz, 160 kb/s. Index at the front |
| Poster    | `<print>.poster.jpg`                       | The thumbnail's frame scaled to 1920x1080 with Lanczos, as a JPEG of quality 2, for the web video's `poster` |
| Thumbnail | `<print>.thumbnail.png`                    | The thumbnail's frame as it was drawn: a 3840x2160 PNG                                                     |
| Captions  | `<print>.srt`, `<print>.vtt`               | The narration as SubRip and WebVTT cues, each at most two lines of at most 42 characters                    |
| Chapters  | `<print>.chapters.txt`                     | One line a chapter: its start, then its name, for a video description                                     |

- **The master** is the print at full size, to keep or to edit further. "Index at the front" means it starts playing
  before it has fully downloaded.
- **The web files** are both made from the frames, not from the master, so the picture is compressed only once. Offer
  the WebM first and the MP4 for players without AV1.
- **The thumbnail and poster** show the frame at the `thumbnail_s` a scene of the [storyboard](storyboard.md) sets. When
  no scene sets it, the print has neither, and render says
  `thumbnail and poster: none, as no scene sets thumbnail_s`.
- **The captions** hold the whole print's narration, whatever span a render wrote, timed to the clips.
- **The chapters file** has a line for each chapter a scene starts, with its start in whole seconds as `M:SS`, or
  `H:MM:SS` from an hour on, as video sites read them. A print without chapters has no chapters file.

Some of the first example's outputs, read in its render folder:

```console
$ ffprobe -v error -show_entries stream=codec_name,width,height,sample_rate -of compact ua-1.master.mp4
stream|codec_name=h264|width=3840|height=2160
stream|codec_name=aac|sample_rate=48000
```

```console
$ cat ua-1.chapters.txt
0:04 The request
0:26 Adding pictures
```

```console
$ head -4 ua-1.vtt
WEBVTT

00:00:04.000 --> 00:00:08.925
Rita asks Naomi for a report on the
```

**Not yet built:**

- **The vertical output,** 1080x1920 from a 9:16 storyboard with the captions burned in. `kinesmith check` refuses a
  `layout = "9:16"` storyboard as not drawn yet.
- **Music,** and ducking it under the voice. Every output's sound is the narration track alone.
- **The metadata notice,** "Created by Kinesmith" in each output's `comment` tag (spec §9), isn't written yet.

## What render keeps beside the outputs

- **`frames/`** holds every frame as a numbered PNG, `000000.png` onwards, 3840x2160: the player drawn at 1920x1080
  and captured at twice the size. The outputs are made from these.
- **`narration.wav`** is the narration track: each clip placed at its scene's narration start, silence elsewhere, as
  long as the print, normalised to -16 LUFS with ffmpeg's `loudnorm`. It is 48 kHz, 16-bit stereo. A print without
  narration gets a silent track, so its videos still have sound.

## The clip store

The clip store is the `clips/` folder beside the storyboard. It holds each narration clip spoken so far as
`<clip key>.wav`. The clip key is a SHA-256 of the provider's kind, the voice's model, name and style (when it has
one), and the narration's text, so a clip is found again only when all of them are the same.

```console
$ ls examples/ua-1-report/clips
573a8b285a1a9abe13d71b37e3096cd01e803114edf6f10d5e9359302cdffc5c.wav
9e898d31e32bfc0dab2ed5243e0dfabb1c7171e85e069daccc913a086edf1420.wav
c9b0df2e12111b079de70253973a1fceddd0a177193626026003c119349c1c84.wav
e03bf00543babe90addd18e2d52252dcbf7284fb73e8f6a1ecf49959521944ab.wav
```

Clips are kept because speaking is the one step that needs the provider and the network:

- **Only a changed line is spoken again.** Re-rendering after an edit speaks just the lines that changed.
- **A render with every clip in the store needs no provider at all.** Commit `clips/` with the storyboard and anyone can
  render it, as the examples do.
- **The timing holds still.** A clip's length times its scene, so the same clip gives the same print.

`kinesmith render` speaks each missing clip and keeps it, and says how many it spoke. `kinesmith preview` never
speaks: it times a missing clip by the stand-in estimate. How the provider is reached is not part of the key, so moving
to a proxy keeps every clip. See [Project settings](settings.md).

## What each output needs

kinesmith runs programs installed on the machine rather than shipping them; [Installation](../installation.md) says how
to get them.

| Program               | Needed for                                                                                    |
|-----------------------|-----------------------------------------------------------------------------------------------|
| Chrome or Chromium    | The frames, so every output. Found as `google-chrome`, `google-chrome-stable`, `chromium` or `chromium-browser` |
| ffmpeg, with `libx264` and `aac` | The master and the web MP4. Also the narration track and the poster                  |
| ffmpeg, with `libsvtav1` and `libopus` | The web WebM                                                                   |
| `pdftoppm`            | Page pictures, when a `pages` scene shows a PDF                                               |
| `curl`                | Speaking a narration whose clip isn't in the clip store                                       |

A whole render asks ffmpeg for its encoders before it speaks or draws anything. When one is missing, render stops with
`2` and names the encoder and the output that needs it, such as:

```text
the installed ffmpeg has no libsvtav1 encoder, which the web WebM output needs
```
