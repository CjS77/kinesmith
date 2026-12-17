//! Streams a small chronicle to the path given on the command line, with its fault log beside it.
//!
//! ```sh
//! cargo run -p kinesmith-sdk --example hello_chronicle -- hello.chronicle.jsonl
//! ```

use std::{env, fs::File, path::Path, process::ExitCode};

use kinesmith_sdk::{Actor, ChronicleStreamer, Header, Marker, Message, Poll, PollAnswer, StreamError};

fn main() -> ExitCode {
    let Some(path) = env::args().nth(1) else {
        eprintln!("usage: hello_chronicle <path>.chronicle.jsonl");
        return ExitCode::from(2);
    };
    match write_chronicle(Path::new(&path)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{path}: {e:?}");
            ExitCode::FAILURE
        }
    }
}

/// Writes the hello chronicle to `path` and its fault log beside it, `hello.chronicle.jsonl` beside `hello.chronicle.faults.jsonl`.
pub fn write_chronicle(path: &Path) -> Result<(), StreamError> {
    let header = Header::new("Hello, chronicle", None)
        .time_zone("Europe/Lisbon")
        .actor("rita", Actor::named("Rita"))
        .actor("sam", Actor::named("Sam"));
    let log = File::create(path.with_extension("faults.jsonl"))?;
    let mut streamer = ChronicleStreamer::start(header, File::create(path)?)?.fault_log(log);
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
