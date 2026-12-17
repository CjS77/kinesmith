//! The steps of `examples/hello_chronicle.rs`, checked: the chronicle loads and the fault log stays empty.

use std::{fs, fs::File, path::Path};

use kinesmith_chronicle::Chronicle;
use kinesmith_sdk::{Actor, ChronicleStreamer, Header, Marker, Message, Poll, PollAnswer, StreamError};

fn write_chronicle(path: &Path, log: &Path) -> Result<(), StreamError> {
    let header = Header::new("Hello, chronicle", None)
        .time_zone("Europe/Lisbon")
        .actor("rita", Actor::named("Rita"))
        .actor("sam", Actor::named("Sam"));
    let mut streamer = ChronicleStreamer::start(header, File::create(path)?)?.fault_log(File::create(log)?);
    streamer.add_at(0.0, Marker::new("intro").label("Introductions"))?;
    streamer.add_at(1.0, Message::new("rita", "Hi Sam, shall we ship today?").id("turn-1"))?;
    streamer.add_at(
        4.5,
        Message::new("sam", "Let's ask the team.").id("turn-1.reply").reply_to("turn-1"),
    )?;
    streamer.add_at(6.0, Poll::new("ship-poll", "sam", "Ship today?", ["Yes", "No"]))?;
    streamer.add_at(9.0, PollAnswer::new("rita", "ship-poll", "Yes"))?;
    Ok(streamer.finish()?)
}

#[test]
fn hello_chronicle_loads_with_an_empty_fault_log() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("hello_chronicle");
    fs::create_dir_all(&folder).unwrap();
    let (path, log) = (folder.join("hello.chronicle.jsonl"), folder.join("hello.chronicle.faults.jsonl"));
    write_chronicle(&path, &log).unwrap();
    assert!(Chronicle::load(&path).unwrap().is_ok());
    assert_eq!(fs::read_to_string(&log).unwrap(), "");
}
