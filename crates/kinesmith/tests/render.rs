//! Runs `kinesmith render` on the examples in the installed headless Chrome. It needs Chrome on `PATH` and `player/dist` built.

use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
    process,
};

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

/// A span of video time to render, as `--from` and `--to` take it.
type Span = (&'static str, &'static str);

/// The spans of each example the determinism test renders, `--from` and `--to`: between them a card and its fade, chat, pages panned
/// and before-and-after, a slide into mail, and a still.
const SPANS: [(&str, &str, &[Span]); 2] = [
    (
        "ua-1-report",
        "ua-1.storyboard.toml",
        &[("3.5", "4.5"), ("20.7", "21.2"), ("38.6", "39.1")],
    ),
    ("ua-5-meeting", "ua-5.storyboard.toml", &[("16", "17"), ("37.9", "38.4")]),
];

/// Two renders of the same inputs write the same frames, byte for byte. It renders 105 4K frames twice, which takes about a minute, so
/// it runs only when asked for:
///
/// ```sh
/// cargo test -p kinesmith --test render -- --ignored
/// ```
#[test]
#[ignore = "renders 210 4K frames; run with --ignored"]
fn two_renders_of_the_same_spans_write_the_same_frames() {
    let [first, second] = ["first", "second"].map(render_spans);
    SPANS.iter().for_each(|(example, storyboard, _)| {
        let print = storyboard.trim_end_matches(".storyboard.toml");
        let frames_of = |render: &Path| frames(&render.join(example).join(format!("{print}.render/frames")));
        let (a, b) = (frames_of(&first), frames_of(&second));
        assert!(!a.is_empty(), "{example}: the first render wrote no frames");
        assert_eq!(
            a.keys().collect::<Vec<_>>(),
            b.keys().collect::<Vec<_>>(),
            "{example}: the renders wrote different frames"
        );
        a.iter()
            .for_each(|(name, png)| assert!(*png == b[name], "{example}: frame {name} differs between the renders"));
    });
    [first, second].iter().for_each(|render| fs::remove_dir_all(render).unwrap());
}

/// Copies the examples into a fresh folder named for `render` and renders their spans there, returning the folder.
fn render_spans(render: &str) -> PathBuf {
    let root = env::temp_dir().join(format!("kinesmith-render-test-{}-{render}", process::id()));
    let _ = fs::remove_dir_all(&root);
    SPANS.iter().for_each(|(example, storyboard, spans)| {
        copy_folder(&workspace_file(&format!("examples/{example}")), &root.join(example));
        spans.iter().for_each(|(from, to)| {
            Command::cargo_bin("kinesmith")
                .unwrap()
                .args(["render", "--from", from, "--to", to])
                .arg(root.join(example).join(storyboard))
                .assert()
                .success();
        });
    });
    root
}

/// Copies the folder `from` to `to`, leaving out the `.render` folders that other renders write into.
fn copy_folder(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    fs::read_dir(from)
        .unwrap()
        .map(Result::unwrap)
        .filter(|entry| !entry.file_name().to_string_lossy().ends_with(".render"))
        .for_each(|entry| match entry.file_type().unwrap().is_dir() {
            true => copy_folder(&entry.path(), &to.join(entry.file_name())),
            false => {
                fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
            }
        });
}

/// Each frame file in `folder`, by name.
fn frames(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .map(|path| (path.file_name().unwrap().to_string_lossy().into_owned(), fs::read(&path).unwrap()))
        .collect()
}
