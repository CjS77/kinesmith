//! Runs `kinesmith preview` and asks its server for pages as a browser would. The tests read only what preview builds or serves
//! from the source tree, so they pass whether or not `player/dist` is built.

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    process::{Child, Command, Stdio},
};

use predicates::str::contains;

/// A running `kinesmith preview`, stopped when dropped.
struct Preview {
    child: Child,
    address: String,
}

impl Preview {
    fn start(storyboard: &str) -> Self {
        Self::start_with(storyboard, &[])
    }

    /// Starts `kinesmith preview` on `storyboard` with the options in `options`.
    fn start_with(storyboard: &str, options: &[&str]) -> Self {
        Self::spawn(
            Command::new(env!("CARGO_BIN_EXE_kinesmith"))
                .args(["preview", storyboard])
                .args(options),
        )
    }

    /// Starts `kinesmith preview` on `storyboard`, a path relative to `folder`, run from `folder`.
    fn start_in(folder: &str, storyboard: &str) -> Self {
        Self::spawn(
            Command::new(env!("CARGO_BIN_EXE_kinesmith"))
                .current_dir(folder)
                .args(["preview", storyboard]),
        )
    }

    fn spawn(command: &mut Command) -> Self {
        let mut child = command
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("preview starts");
        let mut line = String::new();
        BufReader::new(child.stdout.take().expect("stdout is piped"))
            .read_line(&mut line)
            .expect("preview prints its URL");
        assert!(
            line.trim_end().ends_with("/?preview"),
            "the URL shows the preview controls: {line:?}"
        );
        let address = line
            .split("http://")
            .nth(1)
            .and_then(|rest| rest.split('/').next())
            .unwrap_or_else(|| panic!("no URL in {line:?}"))
            .to_owned();
        Self { child, address }
    }

    /// The status code and body of a GET for `path`, sent as it is, without normalising `..`. It asks in HTTP/1.0, so a large body comes
    /// whole, not in chunks.
    fn get(&self, path: &str) -> (u16, Vec<u8>) {
        let mut stream = TcpStream::connect(&self.address).expect("the server accepts a connection");
        write!(stream, "GET {path} HTTP/1.0\r\nHost: {}\r\nConnection: close\r\n\r\n", self.address).expect("the request is sent");
        let mut response = Vec::new();
        stream.read_to_end(&mut response).expect("the response is read");
        let split = response
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .expect("a response has a head and a body");
        let status_line = String::from_utf8_lossy(&response[..split]).into_owned();
        let status = status_line
            .split(' ')
            .nth(1)
            .and_then(|code| code.parse().ok())
            .expect("a status line");
        (status, response[split + 4..].to_vec())
    }
}

impl Drop for Preview {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn workspace_file(relative: &str) -> String {
    format!("{}/../../{relative}", env!("CARGO_MANIFEST_DIR"))
}

fn json(preview: &Preview, path: &str) -> serde_json::Value {
    let (status, body) = preview.get(path);
    assert_eq!(status, 200, "{path}");
    serde_json::from_slice(&body).unwrap_or_else(|e| panic!("{path} is not JSON: {e}"))
}

#[test]
fn storyboard_with_faults_exits_without_serving() {
    let path = format!("{}/tests/fixtures/bad-scene.storyboard.toml", env!("CARGO_MANIFEST_DIR"));
    assert_cmd::Command::cargo_bin("kinesmith")
        .unwrap()
        .args(["preview", &path])
        .assert()
        .code(1)
        .stdout("")
        .stderr(contains(format!("{path}: scene 2 (card): `seconds`")));
}

#[test]
fn examples_answer_with_their_documents() {
    [
        ("examples/ua-1-report/ua-1.storyboard.toml", 6),
        ("examples/ua-5-meeting/ua-5.storyboard.toml", 8),
    ]
    .iter()
    .for_each(|(example, scenes)| {
        let preview = Preview::start(&workspace_file(example));
        let running_order = json(&preview, "/running-order.json");
        let storyboard = json(&preview, "/storyboard.json");
        [&running_order, &storyboard].iter().for_each(|document| {
            assert_eq!(document["kinesmith"], 1, "{example}");
            assert_eq!(document["scenes"].as_array().map(Vec::len), Some(*scenes), "{example}");
        });
    });
}

#[test]
fn serves_the_chronicle_and_its_assets() {
    let preview = Preview::start(&workspace_file("examples/ua-1-report/ua-1.storyboard.toml"));
    let chronicle = std::fs::read(workspace_file("examples/ua-1-report/ua-1.chronicle.jsonl")).unwrap();
    assert_eq!(preview.get("/chronicle.jsonl"), (200, chronicle));
    assert_eq!(preview.get("/assets/report-v1.pdf").0, 200);
}

#[test]
fn a_path_outside_the_served_folders_is_not_found() {
    let preview = Preview::start(&workspace_file("examples/ua-1-report/ua-1.storyboard.toml"));
    [
        "/ua-1.storyboard.toml",
        "/assets/../ua-1.storyboard.toml",
        "/fonts/../../Cargo.toml",
        "/dist/../package.json",
        "/assets//etc/hostname",
        "/storyboard/../../../Cargo.toml",
    ]
    .iter()
    .for_each(|path| assert_eq!(preview.get(path).0, 404, "{path}"));
}

#[test]
fn serves_the_page_pictures_and_the_storyboards_files() {
    let report = Preview::start(&workspace_file("examples/ua-1-report/ua-1.storyboard.toml"));
    let (status, picture) = report.get("/page-pictures/assets/report-v1.pdf/1.png");
    assert_eq!(status, 200);
    assert!(picture.starts_with(b"\x89PNG"), "a page picture is a PNG");
    assert_eq!(report.get("/page-pictures/assets/report-v1.pdf/3.png").0, 404);

    let meeting = Preview::start(&workspace_file("examples/ua-5-meeting/ua-5.storyboard.toml"));
    let calendar = std::fs::read(workspace_file("examples/ua-5-meeting/assets/calendar.png")).unwrap();
    assert_eq!(meeting.get("/storyboard/assets/calendar.png"), (200, calendar));
}

#[test]
fn a_storyboard_named_by_its_bare_file_name_serves_its_files() {
    let meeting = Preview::start_in(&workspace_file("examples/ua-5-meeting"), "ua-5.storyboard.toml");
    let calendar = std::fs::read(workspace_file("examples/ua-5-meeting/assets/calendar.png")).unwrap();
    assert_eq!(meeting.get("/storyboard/assets/calendar.png"), (200, calendar));
}

/// The watermark JSON preview serves of ua-1 with the options in `options`.
fn watermark_json(options: &[&str]) -> serde_json::Value {
    let preview = Preview::start_with(&workspace_file("examples/ua-1-report/ua-1.storyboard.toml"), options);
    json(&preview, "/watermark.json")
}

fn watermarked() -> serde_json::Value {
    serde_json::json!({"kinesmith": 1, "watermark": format!("Created by Kinesmith v{}", major_minor())})
}

fn major_minor() -> String {
    env!("CARGO_PKG_VERSION").splitn(3, '.').take(2).collect::<Vec<_>>().join(".")
}

#[test]
fn watermark_asks_for_the_watermark_in_any_build() {
    assert_eq!(watermark_json(&["--watermark"]), watermarked());
}

#[cfg(feature = "watermark")]
#[test]
fn a_default_build_watermarks_without_the_flag() {
    assert_eq!(watermark_json(&[]), watermarked());
}

#[cfg(not(feature = "watermark"))]
#[test]
fn a_watermark_free_build_does_not_watermark_without_the_flag() {
    assert_eq!(watermark_json(&[]), serde_json::json!({"kinesmith": 1}));
}
