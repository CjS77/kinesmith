# Third-party notices

Kinesmith ships or links the third-party works below. Each remains under its own license.

## Fonts shipped in `player/fonts/`

| Font  | License                     | Source                         | License text           |
|-------|-----------------------------|--------------------------------|------------------------|
| Inter | SIL Open Font License 1.1   | https://github.com/rsms/inter  | `player/fonts/OFL.txt` |

## Fonts shipped in `assets/brand/fonts/`

The book and the landing page use these, and Inter from `player/fonts/`.

| Font                | License                   | Source                                                           | License text                                    |
|---------------------|---------------------------|------------------------------------------------------------------|-------------------------------------------------|
| Barlow Condensed    | SIL Open Font License 1.1 | https://github.com/jpt/barlow                                    | `assets/brand/fonts/OFL-BarlowCondensed.txt`    |
| Architects Daughter | SIL Open Font License 1.1 | https://github.com/google/fonts/tree/main/ofl/architectsdaughter | `assets/brand/fonts/OFL-ArchitectsDaughter.txt` |

## JavaScript shipped in `player/`

| Package  | License | Source                            | License text                                   |
|----------|---------|-----------------------------------|------------------------------------------------|
| `marked` | MIT     | https://github.com/markedjs/marked | `player/dist/marked.LICENSE` (copied on build) |

## Rust crates linked into `kinesmith`

Non-dev dependencies from `[workspace.dependencies]` in `Cargo.toml`. Development-only crates
(`assert_cmd`, `predicates`, `png`) are not linked and are not listed.

| Crate           | License            | Repository                                                                     |
|-----------------|--------------------|--------------------------------------------------------------------------------|
| `clap`          | MIT OR Apache-2.0  | https://github.com/clap-rs/clap                                                |
| `data-encoding` | MIT                | https://github.com/ia0/data-encoding                                           |
| `jiff`          | Unlicense OR MIT   | https://github.com/BurntSushi/jiff                                             |
| `lopdf`         | MIT                | https://github.com/J-F-Liu/lopdf                                               |
| `serde`         | MIT OR Apache-2.0  | https://github.com/serde-rs/serde                                              |
| `serde_json`    | MIT OR Apache-2.0  | https://github.com/serde-rs/json                                               |
| `sha2`          | MIT OR Apache-2.0  | https://github.com/RustCrypto/hashes                                           |
| `tiny_http`     | MIT OR Apache-2.0  | https://github.com/tiny-http/tiny-http                                         |
| `toml`          | MIT OR Apache-2.0  | https://github.com/toml-rs/toml                                                |
| `tungstenite`   | MIT OR Apache-2.0  | https://github.com/snapview/tungstenite-rs                                     |

## Installed host programs (not shipped)

`ffmpeg` / `ffprobe`, `pdftoppm` (poppler), `curl`, and Chrome / Chromium are separate programs
installed on the host machine. Kinesmith invokes them as external processes; it never ships them
or links with them (spec §9.1).
