//! The chronicle reference's examples, joined in file-name order, are one whole chronicle that `kinesmith check` accepts.

use std::{
    fs,
    path::{Path, PathBuf},
};

use assert_cmd::Command;

fn examples_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../book/src/reference/examples")
}

/// The example lines, from every `.jsonl` file in the folder, in file-name order.
fn joined_examples(folder: &Path) -> String {
    let mut parts: Vec<PathBuf> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ending| ending == "jsonl"))
        .collect();
    parts.sort();
    parts.iter().map(|part| fs::read_to_string(part).unwrap()).collect()
}

/// Writes the joined chronicle into a fresh folder, with a copy of the examples' assets beside it, and returns its path.
fn assembled_chronicle() -> PathBuf {
    let examples = examples_folder();
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("book-chronicle");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("assets")).unwrap();
    fs::read_dir(examples.join("assets")).unwrap().for_each(|entry| {
        let asset = entry.unwrap();
        fs::copy(asset.path(), folder.join("assets").join(asset.file_name())).unwrap();
    });
    let chronicle = folder.join("reference.chronicle.jsonl");
    fs::write(&chronicle, joined_examples(&examples)).unwrap();
    chronicle
}

#[test]
fn reference_examples_form_a_chronicle_that_passes_check() {
    let chronicle = assembled_chronicle();
    Command::cargo_bin("kinesmith")
        .unwrap()
        .args(["check".as_ref(), chronicle.as_os_str()])
        .assert()
        .code(0)
        .stdout(format!("{}: ok\n", chronicle.display()));
}
