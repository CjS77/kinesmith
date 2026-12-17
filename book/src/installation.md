# Installation

kinesmith is built from source.

## What you need

To build it:

- **A Rust toolchain,** from [rustup](https://rustup.rs). kinesmith uses the 2024 edition, so Rust 1.85 or later.
- **Node.js and npm,** to build the player.
- **git,** to fetch the source.

kinesmith runs these programs, which you install yourself. It looks for them on your `PATH`.

| Program                 | Used for                                                                                     |
|-------------------------|----------------------------------------------------------------------------------------------|
| Chrome or Chromium      | Drawing the frames in `kinesmith render`. Any of `google-chrome`, `google-chrome-stable`, `chromium` or `chromium-browser`. |
| `ffmpeg` and `ffprobe`  | ffmpeg encodes the outputs, and needs the `libx264`, `libsvtav1`, `libopus` and `aac` encoders. ffprobe comes with it; kinesmith's tests use it to read the outputs back. |
| `pdftoppm`              | Turning the pages of a PDF into pictures, for `pages` scenes. It comes with Poppler (`poppler-utils` on Debian and Ubuntu). |
| `curl`                  | Sending narration to the speech provider.                                                    |

`kinesmith check` needs none of them. `kinesmith preview` needs `pdftoppm` when a storyboard shows a PDF.

## Build the CLI and the player

```sh
git clone https://github.com/CjS77/kinesmith
cd kinesmith

# The CLI
cargo build
cargo install --path crates/kinesmith

# The player
cd player && npm ci && npm run build
```

`kinesmith preview` and `kinesmith render` serve the player from the source folder `kinesmith` was built from, so keep
that folder, and rebuild the player there after you update it. When the player is not built, both say so and name the
command to run.

## Check that it works

```sh
kinesmith --version
```

```text
kinesmith 0.1.0
```

Then check one of the examples, from the repository root:

```sh
kinesmith check examples/ua-1-report/ua-1.chronicle.jsonl
kinesmith check examples/ua-1-report/ua-1.storyboard.toml
```

```text
examples/ua-1-report/ua-1.chronicle.jsonl: ok
examples/ua-1-report/ua-1.storyboard.toml: ok
```

`kinesmith check` exits with 0 when the file checks out, 1 when it has faults, and 2 when it cannot be checked at all.

Next, make [your first video](cookbook/first-video.md).
