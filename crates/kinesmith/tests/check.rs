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
    check("notes.txt").code(2).stderr(contains(".chronicle.jsonl"));
}

#[test]
fn unreadable_file_is_an_error() {
    check("missing.chronicle.jsonl")
        .code(2)
        .stderr(contains("missing.chronicle.jsonl: "));
}
