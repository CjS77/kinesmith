# The watermark and donations

kinesmith is free and open source, under the [Mozilla Public License 2.0](../../../LICENSE). You may do as you like
with it. There are no license keys.

*Every command on this page was run on kinesmith 0.1.0, built from commit `89f9d1f`.*

## The watermark

The watermark is the text "Created by Kinesmith vNN.nn", where `NN.nn` is the major and minor version. The player draws
it in the bottom-right of each frame. This is the bottom-right corner of a frame from
[Your first video](../cookbook/first-video.md), rendered with a default build:

![The watermark, "Created by Kinesmith v0.1", in the bottom-right corner of a frame](../images/watermark.png)

## When it's drawn

Whether a print is watermarked depends on the build and on `--watermark`, which `kinesmith preview` and
`kinesmith render` take:

| Build                                    | Without `--watermark` | With `--watermark` |
|------------------------------------------|-----------------------|--------------------|
| Default (`watermark` feature on)         | watermarked           | watermarked        |
| Watermark-free (`watermark` feature off) | not watermarked       | watermarked        |

Every build can draw the watermark. The `watermark` Cargo feature, on by default, only makes it the default.

## Building without the watermark

Turn off the default features:

```console
$ cargo install --path crates/kinesmith --no-default-features
    Finished `release` profile [optimized] target(s) in 13.78s
  Installing ~/.cargo/bin/kinesmith
   Installed package `kinesmith v0.1.0 (crates/kinesmith)` (executable `kinesmith`)
$ kinesmith --version
kinesmith 0.1.0
$ kinesmith render --help
...
      --watermark
          Draw the watermark, whether or not this build draws it by default
...
```

With this build, `kinesmith render hello.storyboard.toml` draws no watermark, and
`kinesmith render --watermark hello.storyboard.toml` draws it.

Where kinesmith is a dependency, set `default-features = false`:

```toml
[dependencies]
kinesmith = { path = "crates/kinesmith", default-features = false }
```

## The metadata notice

Every build writes the metadata notice, "Created by Kinesmith. https://kinesmith.sharrock.dev", into each output's
`comment` tag, with or without the watermark. `ffprobe` shows it. This is the web MP4 rendered by the watermark-free
build above:

```console
$ ffprobe -v error -show_entries format_tags=comment -of default=nw=1 hello.render/hello.web.mp4
TAG:comment=Created by Kinesmith. https://kinesmith.sharrock.dev
```

## The request

Almost everything I write is free and open source. The watermark is how people find kinesmith. If you build without
it, please be kind and donate: $100 is the suggestion, and anything over $10 helps.

The request binds no one. Donations are taken at these addresses:

{{#donation-addresses}}

Donors of $100 or more can be credited in the [donor hall of fame](../donors.md#being-credited); that page says how.

### Not technical?

Email [kinesmith@sharrock.dev](mailto:kinesmith@sharrock.dev) for a watermark-free build, in exchange for a donation.

## Third-party notices

The works kinesmith ships, such as the player's fonts, are listed with their licenses in
[THIRD-PARTY-NOTICES.md](../../../THIRD-PARTY-NOTICES.md). ffmpeg, Chrome and the other host programs kinesmith runs
are installed separately, and are not shipped with it.
