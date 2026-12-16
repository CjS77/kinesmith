//! Runs `kinesmith check` as a person or a recorder's test suite would.

use assert_cmd::Command;
use predicates::str::contains;

fn check(path: &str) -> assert_cmd::assert::Assert {
    Command::cargo_bin("kinesmith").unwrap().args(["check", path]).assert()
}

fn workspace_file(relative: &str) -> String {
    format!("{}/../../{relative}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn example_chronicles_pass() {
    [
        "examples/ua-1-report/ua-1.chronicle.jsonl",
        "examples/ua-5-meeting/ua-5.chronicle.jsonl",
    ]
    .iter()
    .for_each(|example| {
        let path = workspace_file(example);
        check(&path).code(0).stdout(format!("{path}: ok\n"));
    });
}

#[test]
fn broken_chronicle_reports_faults_by_line() {
    let path = format!("{}/tests/fixtures/broken.chronicle.jsonl", env!("CARGO_MANIFEST_DIR"));
    check(&path)
        .code(1)
        .stdout("")
        .stderr(contains(format!("{path}:3: ")))
        .stderr(contains(format!("{path}:4: ")));
}

#[test]
fn unknown_ending_is_refused() {
    check("notes.txt")
        .code(2)
        .stderr(contains(".chronicle.jsonl"))
        .stderr(contains(".storyboard.toml"));
}

#[test]
fn unreadable_file_is_an_error() {
    check("missing.chronicle.jsonl")
        .code(2)
        .stderr(contains("missing.chronicle.jsonl: "));
}

fn fixture(name: &str) -> String {
    format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn example_storyboards_pass() {
    [
        "examples/ua-1-report/ua-1.storyboard.toml",
        "examples/ua-5-meeting/ua-5.storyboard.toml",
    ]
    .iter()
    .for_each(|example| {
        let path = workspace_file(example);
        check(&path).code(0).stdout(format!("{path}: ok\n"));
    });
}

#[test]
fn storyboard_with_missing_chronicle_names_its_path() {
    check(&fixture("missing-chronicle.storyboard.toml"))
        .failure()
        .stderr(contains(format!("{}: ", fixture("nowhere.chronicle.jsonl"))));
}

#[test]
fn storyboard_with_bad_scene_field_names_scene_and_field() {
    let path = fixture("bad-scene.storyboard.toml");
    check(&path).code(1).stderr(contains(format!("{path}: scene 2 (card): `seconds`")));
}

#[test]
fn storyboard_over_broken_chronicle_reports_its_faults() {
    let chronicle = fixture("broken.chronicle.jsonl");
    check(&fixture("broken-chronicle.storyboard.toml"))
        .code(1)
        .stderr(contains(format!("{chronicle}:3: ")))
        .stderr(contains(format!("{chronicle}:4: ")));
}

#[test]
fn storyboard_naming_a_missing_file_names_scene_field_and_path() {
    let path = fixture("missing-still.storyboard.toml");
    check(&path).code(1).stderr(contains(format!(
        "{path}: scene 1 (still): `file`: no file at {}",
        fixture("nowhere.png")
    )));
}

#[test]
fn storyboard_with_lost_anchor_names_scene_field_and_id() {
    let path = fixture("bad-anchor.storyboard.toml");
    check(&path).code(1).stderr(format!(
        "{path}: scene 2 (chat): to = \"turn-1.pdff\" is not an id in ua-1.chronicle.jsonl\n"
    ));
}
