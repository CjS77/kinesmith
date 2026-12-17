//! Runs `kinesmith render` on UA-1 in the installed headless Chrome. It needs Chrome on `PATH` and `player/dist` built.

use std::{fs, path::PathBuf};

use assert_cmd::Command;

fn workspace_file(relative: &str) -> PathBuf {
    PathBuf::from(format!("{}/../../{relative}", env!("CARGO_MANIFEST_DIR")))
}

/// A PNG's width and height, from its header chunk.
fn png_size(bytes: &[u8]) -> (u32, u32) {
    let number = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
    assert_eq!(&bytes[12..16], b"IHDR", "a PNG starts with its header chunk");
    (number(16), number(20))
}

#[test]
fn the_first_second_of_ua_1_is_written_as_30_numbered_4k_pngs() {
    let frames = workspace_file("examples/ua-1-report/ua-1.render/frames");
    let _ = fs::remove_dir_all(&frames);
    Command::cargo_bin("kinesmith")
        .unwrap()
        .args(["render", "--from", "0", "--to", "1"])
        .arg(workspace_file("examples/ua-1-report/ua-1.storyboard.toml"))
        .assert()
        .success();
    let mut written: Vec<String> = fs::read_dir(&frames)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    written.sort();
    let expected: Vec<String> = (0..30).map(|n| format!("{n:06}.png")).collect();
    assert_eq!(written, expected);
    written
        .iter()
        .for_each(|name| assert_eq!(png_size(&fs::read(frames.join(name)).unwrap()), (3840, 2160), "{name}"));
}
