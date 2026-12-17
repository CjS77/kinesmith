//! The chronicle reference's examples, joined in file-name order, are one whole chronicle that `kinesmith check` accepts.
//! Every example is also shown on the chronicle reference page.

use std::{
    fs,
    path::{Path, PathBuf},
};

use assert_cmd::Command;

fn examples_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../book/src/reference/examples")
}

/// Every `.jsonl` file in the folder, in file-name order.
fn example_files(folder: &Path) -> Vec<PathBuf> {
    let mut parts: Vec<PathBuf> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ending| ending == "jsonl"))
        .collect();
    parts.sort();
    parts
}

/// The example lines, from every `.jsonl` file in the folder, in file-name order.
fn joined_examples(folder: &Path) -> String {
    example_files(folder).iter().map(|part| fs::read_to_string(part).unwrap()).collect()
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

#[test]
fn every_example_is_included_on_the_reference_page() {
    let examples = examples_folder();
    let page = fs::read_to_string(examples.join("../chronicle.md")).unwrap();
    let missing: Vec<String> = example_files(&examples)
        .iter()
        .map(|part| part.file_name().unwrap().to_string_lossy().into_owned())
        .filter(|name| !page.contains(&format!("{{{{#include examples/{name}}}}}")))
        .collect();
    assert!(missing.is_empty(), "examples not included on chronicle.md: {missing:?}");
}
