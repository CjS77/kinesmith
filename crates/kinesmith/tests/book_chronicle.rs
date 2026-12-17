//! The reference pages' examples are checked by kinesmith. The chronicle reference's examples, joined in file-name order, are one whole
//! chronicle that `kinesmith check` accepts. Each folder under `examples/storyboards/` holds one storyboard over that chronicle in
//! fragments, joined the same way: the 16:9 one checks, and the 9:16 one is refused only for what v1.0 doesn't draw yet. Every example
//! is also shown on its reference page. Each cookbook recipe's chronicles and storyboards, under `cookbook/files/<recipe>/`, check.

use std::{
    fs,
    path::{Path, PathBuf},
};

use assert_cmd::{Command, assert::Assert};

/// What `kinesmith check` says of each thing a storyboard uses that v1.0 parses but doesn't draw.
const NOT_DRAWN: &str = "not drawn yet in this version";

fn cookbook_files() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../book/src/cookbook/files")
}

fn examples_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../book/src/reference/examples")
}

/// Every file in `folder` with the file ending `ending`, in file-name order.
fn files_ending(folder: &Path, ending: &str) -> Vec<PathBuf> {
    let mut parts: Vec<PathBuf> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == ending))
        .collect();
    parts.sort();
    parts
}

/// The contents of `parts`, joined in order.
fn joined(parts: &[PathBuf]) -> String {
    parts.iter().map(|part| fs::read_to_string(part).unwrap()).collect()
}

/// Each storyboard's folder of fragments, in file-name order.
fn storyboard_folders() -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = fs::read_dir(examples_folder().join("storyboards"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    folders.sort();
    folders
}

/// Writes the joined chronicle, as `sales.chronicle.jsonl`, and each joined storyboard, as `<folder>.storyboard.toml`, into a fresh
/// folder named `name`, with a copy of the examples' assets beside them, and returns the folder.
fn assembled_examples(name: &str) -> PathBuf {
    let examples = examples_folder();
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("assets")).unwrap();
    fs::read_dir(examples.join("assets")).unwrap().for_each(|entry| {
        let asset = entry.unwrap();
        fs::copy(asset.path(), folder.join("assets").join(asset.file_name())).unwrap();
    });
    fs::write(folder.join("sales.chronicle.jsonl"), joined(&files_ending(&examples, "jsonl"))).unwrap();
    storyboard_folders().iter().for_each(|fragments| {
        let storyboard = format!("{}.storyboard.toml", fragments.file_name().unwrap().to_string_lossy());
        fs::write(folder.join(storyboard), joined(&files_ending(fragments, "toml"))).unwrap();
    });
    folder
}

fn check(file: &Path) -> Assert {
    Command::cargo_bin("kinesmith")
        .unwrap()
        .args(["check".as_ref(), file.as_os_str()])
        .assert()
}

/// The files of `files`, named relative to `folder`, that `page` has no `{{#include}}` of.
fn not_included(page: &str, folder: &Path, files: &[PathBuf]) -> Vec<String> {
    files
        .iter()
        .map(|file| file.strip_prefix(folder).unwrap().to_string_lossy().into_owned())
        .filter(|name| !page.contains(&format!("{{{{#include examples/{name}}}}}")))
        .collect()
}

#[test]
fn reference_examples_form_a_chronicle_that_passes_check() {
    let chronicle = assembled_examples("book-chronicle").join("sales.chronicle.jsonl");
    check(&chronicle).code(0).stdout(format!("{}: ok\n", chronicle.display()));
}

#[test]
fn the_landscape_storyboard_passes_check() {
    let storyboard = assembled_examples("book-landscape").join("sales.storyboard.toml");
    check(&storyboard).code(0).stdout(format!("{}: ok\n", storyboard.display()));
}

#[test]
fn the_vertical_storyboard_is_refused_only_for_what_is_not_drawn_yet() {
    let storyboard = assembled_examples("book-vertical").join("sales-vertical.storyboard.toml");
    let faults = String::from_utf8(check(&storyboard).code(1).get_output().stderr.clone()).unwrap();
    let others: Vec<&str> = faults.lines().filter(|fault| !fault.ends_with(NOT_DRAWN)).collect();
    assert!(others.is_empty(), "faults other than \"{NOT_DRAWN}\": {others:?}");
}

#[test]
fn every_chronicle_example_is_included_on_the_chronicle_page() {
    let examples = examples_folder();
    let page = fs::read_to_string(examples.join("../chronicle.md")).unwrap();
    let missing = not_included(&page, &examples, &files_ending(&examples, "jsonl"));
    assert!(missing.is_empty(), "examples not included on chronicle.md: {missing:?}");
}

#[test]
fn every_storyboard_fragment_is_included_on_the_storyboard_page() {
    let examples = examples_folder();
    let page = fs::read_to_string(examples.join("../storyboard.md")).unwrap();
    let fragments: Vec<PathBuf> = storyboard_folders()
        .iter()
        .flat_map(|folder| files_ending(folder, "toml"))
        .collect();
    let missing = not_included(&page, &examples, &fragments);
    assert!(missing.is_empty(), "fragments not included on storyboard.md: {missing:?}");
}

#[test]
fn every_recipe_file_passes_check() {
    let recipes: Vec<PathBuf> = fs::read_dir(cookbook_files()).unwrap().map(|entry| entry.unwrap().path()).collect();
    let files: Vec<PathBuf> = recipes
        .iter()
        .flat_map(|recipe| [files_ending(recipe, "jsonl"), files_ending(recipe, "toml")])
        .flatten()
        .filter(|file| file.file_name().unwrap() != "kinesmith.toml")
        .collect();
    assert!(!files.is_empty(), "no recipe files under {}", cookbook_files().display());
    files.iter().for_each(|file| {
        check(file).code(0).stdout(format!("{}: ok\n", file.display()));
    });
}
