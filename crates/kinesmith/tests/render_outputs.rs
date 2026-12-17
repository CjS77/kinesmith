//! Runs a full `kinesmith render` on a one-scene project, with the speech provider faked, and checks that it writes every output. It
//! needs Chrome, ffmpeg and ffprobe on `PATH` and `player/dist` built.

use std::{env, fs, path::PathBuf, process};

use assert_cmd::Command;
use common::fake_provider;

mod common;

const CHRONICLE: &str = r#"{"kinesmith": 1, "title": "One card", "started": "2026-12-14T09:12:03Z", "time_zone": "Europe/Lisbon", "actors": {"owner": {"name": "Rita"}}, "conversations": {"hq": {"title": "HQ"}}}
{"t": 0.0, "kind": "marker", "id": "start", "label": "Start"}
"#;

const STORYBOARD: &str = r#"kinesmith = 1
chronicle = "one-card.chronicle.jsonl"
layout = "16:9"
voice = "narrator"

[[scene]]
kind = "card"
text = "One"
seconds = 2
chapter = "The only one"
thumbnail_s = 1.0
narration = { text = "The only card." }
"#;

/// The print's length: its one scene's `seconds`, as its clip is shorter.
const PRINT_S: f64 = 2.0;

/// One frame at 30 fps.
const FRAME_S: f64 = 1.0 / 30.0;

/// The files a full render writes to `one-card.render/`.
const OUTPUTS: [&str; 10] = [
    "one-card.master.mp4",
    "one-card.web.webm",
    "one-card.web.mp4",
    "one-card.poster.jpg",
    "one-card.thumbnail.png",
    "one-card.chapters.txt",
    "one-card.srt",
    "one-card.vtt",
    "narration.wav",
    "frames",
];

/// A project folder of this test's own, removed when dropped.
struct Project(PathBuf);

impl Project {
    fn new(provider_url: &str) -> Self {
        let folder = env::temp_dir().join(format!("kinesmith-render-outputs-{}", process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("one-card.chronicle.jsonl"), CHRONICLE).unwrap();
        fs::write(folder.join("one-card.storyboard.toml"), STORYBOARD).unwrap();
        let settings = format!("[provider]\nurl = {provider_url:?}\n\n[voices.narrator]\nmodel = \"tts-kokoro\"\nvoice = \"bm_george\"\n");
        fs::write(folder.join("kinesmith.toml"), settings).unwrap();
        Self(folder)
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The length in seconds ffprobe gives `file`'s first stream of `kind`, `v` or `a`.
fn stream_length(file: &PathBuf, kind: &str) -> f64 {
    let probed = process::Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            &format!("{kind}:0"),
            "-show_entries",
            "stream=duration",
            "-of",
            "csv=p=0",
        ])
        .arg(file)
        .output()
        .expect("ffprobe runs");
    String::from_utf8_lossy(&probed.stdout)
        .trim()
        .parse()
        .expect("ffprobe gives a length")
}

#[test]
fn a_full_render_writes_every_output_and_the_masters_sound_is_as_long_as_its_picture() {
    let (url, _) = fake_provider();
    let project = Project::new(&url);
    Command::cargo_bin("kinesmith")
        .unwrap()
        .arg("render")
        .arg(project.0.join("one-card.storyboard.toml"))
        .assert()
        .success();
    let folder = project.0.join("one-card.render");
    OUTPUTS
        .iter()
        .for_each(|name| assert!(folder.join(name).exists(), "{name} is written"));

    let master = folder.join("one-card.master.mp4");
    let (video, audio) = (stream_length(&master, "v"), stream_length(&master, "a"));
    assert!((video - PRINT_S).abs() <= FRAME_S, "the master's video is {video} s");
    assert!((audio - PRINT_S).abs() <= FRAME_S, "the master's audio is {audio} s");
    assert!((video - audio).abs() <= FRAME_S, "video {video} s and audio {audio} s");
}
