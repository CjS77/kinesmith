//! Runs `kinesmith render` on a small project whose settings point the speech provider at a fake that answers every request with
//! the same WAV, to see that each narration is spoken once and then taken from the clip store. It needs Chrome on `PATH` and
//! `player/dist` built.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process,
    sync::atomic::Ordering,
};

use assert_cmd::Command;
use common::fake_provider;
use predicates::str::contains;

mod common;

const CHRONICLE: &str = r#"{"kinesmith": 1, "title": "Two cards", "started": "2026-12-14T09:12:03Z", "time_zone": "Europe/Lisbon", "actors": {"owner": {"name": "Rita"}}, "conversations": {"hq": {"title": "HQ"}}}
{"t": 0.0, "kind": "marker", "id": "start", "label": "Start"}
"#;

/// A storyboard of three cards, the first two narrated with `first` and `second`.
fn storyboard(first: &str, second: &str) -> String {
    format!(
        r#"kinesmith = 1
chronicle = "two-cards.chronicle.jsonl"
layout = "16:9"
voice = "narrator"

[[scene]]
kind = "card"
text = "One"
seconds = 2
narration = {{ text = {first:?} }}

[[scene]]
kind = "card"
text = "Two"
seconds = 2
narration = {{ text = {second:?} }}

[[scene]]
kind = "card"
text = "Three"
seconds = 2
"#
    )
}

/// A project folder of this test's own, removed when dropped.
struct Project(PathBuf);

impl Project {
    fn new(provider_url: &str) -> Self {
        let folder = env::temp_dir().join(format!("kinesmith-render-narration-{}", process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("two-cards.chronicle.jsonl"), CHRONICLE).unwrap();
        let settings = format!("[provider]\nurl = {provider_url:?}\n\n[voices.narrator]\nmodel = \"tts-kokoro\"\nvoice = \"bm_george\"\n");
        fs::write(folder.join("kinesmith.toml"), settings).unwrap();
        Self(folder)
    }

    fn storyboard(&self) -> PathBuf {
        self.0.join("two-cards.storyboard.toml")
    }

    fn write_storyboard(&self, first: &str, second: &str) {
        fs::write(self.storyboard(), storyboard(first, second)).unwrap();
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Renders the first tenth of a second of `storyboard`, and checks it says how many narrations it spoke and took from the store.
fn render(storyboard: &Path, spoken: usize, stored: usize) {
    Command::cargo_bin("kinesmith")
        .unwrap()
        .args(["render", "--from", "0", "--to", "0.1"])
        .arg(storyboard)
        .assert()
        .success()
        .stdout(contains(format!("narration: {spoken} spoken, {stored} from the clip store")));
}

#[test]
fn each_narration_is_spoken_once_and_again_only_when_it_changes() {
    let (url, requests) = fake_provider();
    let project = Project::new(&url);
    project.write_storyboard("The first card.", "The second card.");

    render(&project.storyboard(), 2, 0);
    assert_eq!(requests.load(Ordering::SeqCst), 2, "the first run speaks every narration");
    assert_eq!(fs::read_dir(project.0.join("clips")).unwrap().count(), 2);

    render(&project.storyboard(), 0, 2);
    assert_eq!(requests.load(Ordering::SeqCst), 2, "the second run speaks none");

    project.write_storyboard("The first card, changed.", "The second card.");
    render(&project.storyboard(), 1, 1);
    assert_eq!(requests.load(Ordering::SeqCst), 3, "a changed narration is spoken again");
}
