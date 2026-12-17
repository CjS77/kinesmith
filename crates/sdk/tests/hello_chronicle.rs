//! `examples/hello_chronicle.rs`, checked: the chronicle loads and the fault log stays empty.

use std::{fs, path::Path};

use kinesmith_chronicle::Chronicle;

#[path = "../examples/hello_chronicle.rs"]
#[allow(dead_code)]
mod hello_chronicle;

#[test]
fn hello_chronicle_loads_with_an_empty_fault_log() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("hello_chronicle");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let (path, log) = (folder.join("hello.chronicle.jsonl"), folder.join("hello.chronicle.faults.jsonl"));
    hello_chronicle::write_chronicle(&path).unwrap();
    Chronicle::load(&path).unwrap().expect("hello chronicle has no faults");
    assert_eq!(fs::read_to_string(&log).unwrap(), "");
}
