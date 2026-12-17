//! The streamer's fault log, written into a shared buffer and read back as JSON.

use std::{
    io::{self, Write},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};

use kinesmith_sdk::{Actor, ChronicleStreamer, FaultPolicy, Header, Message};
use serde_json::{Value, json};

/// A writer whose bytes the test can still read after the streamer has taken it.
#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Vec<u8>>>);

impl Write for Shared {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn header() -> Header {
    Header::new("A meeting", Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000))).actor("rita", Actor::named("Rita"))
}

/// Streams `events` under `policy`, with a fault log when `logged`, returning the chronicle and the log's entries.
fn streamed(policy: FaultPolicy, logged: bool, events: Vec<(f64, Message)>) -> (String, Vec<Value>) {
    let (mut out, log) = (Vec::new(), Shared::default());
    let streamer = ChronicleStreamer::start(header(), &mut out).unwrap().fault_policy(policy);
    let mut streamer = if logged { streamer.fault_log(log.clone()) } else { streamer };
    events.into_iter().for_each(|(t, event)| _ = streamer.add_at(t, event));
    streamer.finish().unwrap();
    let entries = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
    (
        String::from_utf8(out).unwrap(),
        entries.lines().map(|entry| serde_json::from_str(entry).unwrap()).collect(),
    )
}

fn with_ghost() -> Vec<(f64, Message)> {
    vec![(0.0, Message::new("rita", "Hi")), (1.5, Message::new("ghost", "Boo"))]
}

fn expected(action: &str) -> Value {
    json!({
        "line": 3,
        "action": action,
        "faults": ["`actor` `ghost` is not one of the header's actors"],
        "event": {"t": 1.5, "kind": "message", "actor": "ghost", "text": "Boo"},
    })
}

#[test]
fn under_each_policy_a_faulty_event_gives_one_log_line() {
    [
        (FaultPolicy::Keep, "kept"),
        (FaultPolicy::Replace, "replaced"),
        (FaultPolicy::Abort, "aborted"),
    ]
    .into_iter()
    .for_each(|(policy, action)| assert_eq!(streamed(policy, true, with_ghost()).1, [expected(action)], "{action}"));
}

#[test]
fn an_event_with_no_fault_gives_no_log_line() {
    assert!(
        streamed(FaultPolicy::Keep, true, vec![(0.0, Message::new("rita", "Hi"))])
            .1
            .is_empty()
    );
}

#[test]
fn under_replace_the_log_line_is_the_placeholders_line() {
    let (chronicle, log) = streamed(FaultPolicy::Replace, true, with_ghost());
    let line = log[0]["line"].as_u64().unwrap();
    let placeholder: Value = serde_json::from_str(chronicle.lines().nth(line as usize - 1).unwrap()).unwrap();
    assert_eq!(placeholder["id"], format!("fault-{line}"));
}

#[test]
fn the_chronicle_is_the_same_with_or_without_a_fault_log() {
    [FaultPolicy::Keep, FaultPolicy::Replace, FaultPolicy::Abort]
        .into_iter()
        .for_each(|policy| assert_eq!(streamed(policy, true, with_ghost()).0, streamed(policy, false, with_ghost()).0));
}
