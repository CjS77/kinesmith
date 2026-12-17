//! The streamer writing into a `Vec<u8>`, its output loaded back with `Chronicle::load`.

use std::{
    fs,
    path::PathBuf,
    time::{Duration, SystemTime},
};

use kinesmith_chronicle::{Chronicle, ChronicleFault};
use kinesmith_sdk::{Actor, ChronicleStreamer, Header, Marker, Message, StreamError};

fn header() -> Header {
    Header::new("A meeting", Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000))).actor("rita", Actor::named("Rita"))
}

/// Streams `events` with `add_at` and finishes, returning the text written.
fn streamed(events: Vec<(f64, Message)>) -> String {
    let mut out = Vec::new();
    let mut streamer = ChronicleStreamer::start(header(), &mut out).unwrap();
    events.into_iter().for_each(|(t, event)| streamer.add_at(t, event).unwrap());
    streamer.finish().unwrap();
    String::from_utf8(out).unwrap()
}

/// Loads `text` from a file named `name` under the test's temporary folder.
fn load(name: &str, text: &str) -> Result<Chronicle, Vec<ChronicleFault>> {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.jsonl"));
    fs::write(&path, text).unwrap();
    Chronicle::load(&path).unwrap()
}

/// The lines of the faults `error` holds.
fn fault_lines(error: StreamError) -> Vec<usize> {
    match error {
        StreamError::Faults(faults) => lines(&faults),
        StreamError::Io(error) => panic!("expected faults, got {error}"),
    }
}

fn lines(faults: &[ChronicleFault]) -> Vec<usize> {
    faults.iter().map(|fault| fault.line).collect()
}

#[test]
fn a_streamed_chronicle_loads_with_its_events() {
    let text = streamed(vec![
        (0.0, Message::new("rita", "Hello").id("hello")),
        (1.5, Message::new("rita", "Anyone?")),
        (1.5, Message::new("rita", "Hello?").reply_to("hello")),
    ]);
    let chronicle = load("loads", &text).unwrap();
    let times: Vec<_> = chronicle.events().iter().map(|(line, event)| (*line, event.t.seconds())).collect();
    assert_eq!(times, [(2, 0.0), (3, 1.5), (4, 1.5)]);
    assert_eq!(chronicle.header().title(), "A meeting");
}

#[test]
fn a_faulty_header_fails_start_and_writes_nothing() {
    let mut out = Vec::new();
    let error = ChronicleStreamer::start(header().duration_s(-1.0), &mut out).err().unwrap();
    assert_eq!(fault_lines(error), [1]);
    assert!(out.is_empty());
}

#[test]
fn a_start_time_a_chronicle_cannot_hold_fails_start() {
    let far_future = SystemTime::UNIX_EPOCH + Duration::from_secs(400_000_000_000);
    let mut out = Vec::new();
    let error = ChronicleStreamer::start(Header::new("Later", Some(far_future)), &mut out)
        .err()
        .unwrap();
    assert_eq!(fault_lines(error), [1]);
    assert!(out.is_empty());
}

#[test]
fn add_stamps_times_that_never_go_backwards() {
    let mut out = Vec::new();
    let mut streamer = ChronicleStreamer::start(Header::new("Now", None), &mut out).unwrap();
    (0..50).for_each(|i| streamer.add(Marker::new(format!("m{i}"))).unwrap());
    streamer.finish().unwrap();
    let chronicle = load("monotonic", &String::from_utf8(out).unwrap()).unwrap();
    let times: Vec<f64> = chronicle.events().iter().map(|(_, event)| event.t.seconds()).collect();
    assert_eq!(times.len(), 50);
    assert!(times.windows(2).all(|pair| pair[0] <= pair[1]), "{times:?}");
}

#[test]
fn under_keep_an_unknown_actor_is_written_and_reported_on_its_line() {
    let text = streamed(vec![(0.0, Message::new("rita", "Hi")), (1.0, Message::new("ghost", "Boo"))]);
    assert!(text.lines().nth(2).unwrap().contains(r#""actor":"ghost""#), "{text}");
    let faults = load("unknown-actor", &text).unwrap_err();
    assert_eq!(lines(&faults), [3]);
    assert!(faults[0].message.contains("ghost"), "{faults:?}");
}

#[test]
fn under_keep_a_negative_time_is_written_as_submitted() {
    let text = streamed(vec![(-0.5, Message::new("rita", "Early"))]);
    assert!(text.lines().nth(1).unwrap().starts_with(r#"{"t":-0.5,"#), "{text}");
    assert_eq!(lines(&load("negative-t", &text).unwrap_err()), [2]);
}

#[test]
fn finish_leaves_every_event_in_the_output() {
    let events = (0..2000)
        .map(|i| (f64::from(i), Message::new("rita", format!("message {i}"))))
        .collect();
    assert_eq!(streamed(events).lines().count(), 2001);
}
