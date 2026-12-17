//! Renders one frame of a one-card project with and without `--watermark`, in a build without the `watermark` feature, so the
//! watermark is drawn only when asked for. It needs Chrome on `PATH` and `player/dist` built.
#![cfg(not(feature = "watermark"))]

use std::{env, fs, path::PathBuf, process};

use assert_cmd::Command;

const CHRONICLE: &str = r#"{"kinesmith": 1, "title": "One card", "started": "2026-12-14T09:12:03Z", "actors": {"owner": {"name": "Rita"}}, "conversations": {"hq": {"title": "HQ"}}}
{"t": 0.0, "kind": "marker", "id": "start", "label": "Start"}
"#;

const STORYBOARD: &str = r#"kinesmith = 1
chronicle = "one-card.chronicle.jsonl"
layout = "16:9"

[[scene]]
kind = "card"
text = "One"
seconds = 2
"#;

/// The watermark's corner of the `1920x1080` stage, `880x160`, in the 4K frame's pixels.
const CORNER: (usize, usize) = (1760, 320);

/// The bottom-right corner of frame 0 of a one-card render, as RGBA rows, rendered with `flags`.
fn rendered_corner(name: &str, flags: &[&str]) -> Vec<Vec<u8>> {
    let folder = env::temp_dir().join(format!("kinesmith-render-watermark-{}-{name}", process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("one-card.chronicle.jsonl"), CHRONICLE).unwrap();
    fs::write(folder.join("one-card.storyboard.toml"), STORYBOARD).unwrap();
    Command::cargo_bin("kinesmith")
        .unwrap()
        .args(["render", "--from", "0", "--to", "0.03"])
        .args(flags)
        .arg(folder.join("one-card.storyboard.toml"))
        .assert()
        .success();
    let corner = corner_of(&folder.join("one-card.render/frames/000000.png"));
    fs::remove_dir_all(&folder).unwrap();
    corner
}

/// The bottom-right `CORNER` of the PNG at `path`, as RGBA rows.
fn corner_of(path: &PathBuf) -> Vec<Vec<u8>> {
    let mut reader = png::Decoder::new(std::io::BufReader::new(fs::File::open(path).unwrap()))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    let bytes_per_pixel = info.line_size / info.width as usize;
    let (width, height) = (info.width as usize, info.height as usize);
    pixels
        .chunks(info.line_size)
        .skip(height - CORNER.1)
        .map(|row| row[(width - CORNER.0) * bytes_per_pixel..].to_vec())
        .collect()
}

#[test]
fn the_watermark_corner_differs_with_and_without_the_watermark_flag() {
    let plain = rendered_corner("plain", &[]);
    let watermarked = rendered_corner("watermarked", &["--watermark"]);
    assert!(plain != watermarked, "--watermark left the bottom-right corner unchanged");
}
