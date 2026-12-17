//! The streamer writing into a `Vec<u8>`, its output loaded back with `Chronicle::load`.

use std::{
    fs,
    path::PathBuf,
    time::{Duration, SystemTime},
};

use kinesmith_chronicle::{Chronicle, ChronicleFault, EventKind};
use kinesmith_sdk::{Actor, ChronicleStreamer, FaultPolicy, Header, Marker, Message, StreamError};

fn header() -> Header {
    Header::new("A meeting", Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000))).actor("rita", Actor::named("Rita"))
}

/// Streams `events` with `add_at` and finishes, returning the text written.
fn streamed(events: Vec<(f64, Message)>) -> String {
    streamed_under(FaultPolicy::Keep, events)
}

/// Streams `events` with `add_at` under `policy` and finishes, returning the text written.
fn streamed_under(policy: FaultPolicy, events: Vec<(f64, Message)>) -> String {
    let mut out = Vec::new();
    let mut streamer = ChronicleStreamer::start(header(), &mut out).unwrap().fault_policy(policy);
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
        StreamError::Closed => panic!("expected faults, got `Closed`"),
        StreamError::SourceKeyReused(key) => panic!("expected faults, got `SourceKeyReused({key})`"),
    }
}

fn lines(faults: &[ChronicleFault]) -> Vec<usize> {
    faults.iter().map(|fault| fault.line).collect()
}

/// Each marker in `chronicle` as its line, `t`, id and label.
fn markers(chronicle: &Chronicle) -> Vec<(usize, f64, String, Option<String>)> {
    chronicle
        .events()
        .iter()
        .filter_map(|(line, event)| match &event.kind {
            EventKind::Marker(marker) => Some((*line, event.t.seconds(), marker.id.as_str().to_owned(), marker.label.clone())),
            _ => None,
        })
        .collect()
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

#[test]
fn under_replace_an_unknown_actor_becomes_a_placeholder_labelled_with_its_fault() {
    let events = || vec![(0.0, Message::new("rita", "Hi")), (1.0, Message::new("ghost", "Boo"))];
    let fault = load("replace-unknown-actor-keep", &streamed(events())).unwrap_err().remove(0);
    let chronicle = load("replace-unknown-actor", &streamed_under(FaultPolicy::Replace, events())).unwrap();
    assert_eq!(markers(&chronicle), [(3, 1.0, "fault-3".to_owned(), Some(fault.message))]);
}

#[test]
fn under_replace_a_reference_to_a_replaced_event_is_replaced_too() {
    let text = streamed_under(
        FaultPolicy::Replace,
        vec![
            (0.0, Message::new("ghost", "Boo").id("boo")),
            (1.0, Message::new("rita", "Eek").reply_to("boo")),
        ],
    );
    let ids: Vec<_> = markers(&load("replace-reference", &text).unwrap())
        .into_iter()
        .map(|(_, _, id, _)| id)
        .collect();
    assert_eq!(ids, ["fault-2", "fault-3"]);
}

#[test]
fn under_replace_an_event_earlier_than_the_line_before_is_placed_at_its_time() {
    let text = streamed_under(
        FaultPolicy::Replace,
        vec![(5.0, Message::new("rita", "Late")), (3.0, Message::new("rita", "Early"))],
    );
    let placeholders = markers(&load("replace-time-order", &text).unwrap());
    assert_eq!(placeholders.iter().map(|(line, t, ..)| (*line, *t)).collect::<Vec<_>>(), [(3, 5.0)]);
}

#[test]
fn under_replace_the_replaced_events_id_is_free_for_a_later_event() {
    let text = streamed_under(
        FaultPolicy::Replace,
        vec![
            (0.0, Message::new("ghost", "Boo").id("boo")),
            (1.0, Message::new("rita", "Hi").id("boo")),
        ],
    );
    let chronicle = load("replace-free-id", &text).unwrap();
    assert_eq!(chronicle.events().len(), 2);
    assert_eq!(markers(&chronicle).len(), 1);
}

#[test]
fn under_abort_a_faulty_event_closes_the_streamer() {
    let mut out = Vec::new();
    let mut streamer = ChronicleStreamer::start(header(), &mut out)
        .unwrap()
        .fault_policy(FaultPolicy::Abort);
    streamer.add_at(0.0, Message::new("rita", "Hi")).unwrap();
    assert_eq!(fault_lines(streamer.add_at(1.0, Message::new("ghost", "Boo")).unwrap_err()), [3]);
    assert!(matches!(
        streamer.add_at(2.0, Message::new("rita", "Still here?")),
        Err(StreamError::Closed)
    ));
    assert!(matches!(streamer.add(Message::new("rita", "Hello?")), Err(StreamError::Closed)));
    streamer.finish().unwrap();
    let text = String::from_utf8(out).unwrap();
    assert_eq!(text.lines().count(), 2, "{text}");
    assert_eq!(load("abort", &text).unwrap().events().len(), 1);
}

#[test]
fn next_id_numbers_alone_before_the_first_marker() {
    let mut streamer = ChronicleStreamer::start(header(), Vec::new()).unwrap();
    assert_eq!([streamer.next_id(), streamer.next_id()], ["1", "2"]);
}

#[test]
fn next_id_restarts_its_numbers_after_each_marker() {
    let mut streamer = ChronicleStreamer::start(header(), Vec::new()).unwrap();
    streamer.next_id();
    streamer.add_at(0.0, Marker::new("turn-1")).unwrap();
    assert_eq!([streamer.next_id(), streamer.next_id()], ["turn-1.1", "turn-1.2"]);
    streamer.add_at(1.0, Marker::new("turn-2")).unwrap();
    assert_eq!(streamer.next_id(), "turn-2.1");
}

#[test]
fn next_id_is_not_restarted_by_a_placeholder() {
    let mut streamer = ChronicleStreamer::start(header(), Vec::new())
        .unwrap()
        .fault_policy(FaultPolicy::Replace);
    streamer.add_at(0.0, Marker::new("turn-1")).unwrap();
    let id = streamer.next_id();
    streamer.add_at(1.0, Message::new("ghost", "Boo").id(id)).unwrap();
    assert_eq!(streamer.next_id(), "turn-1.2");
}
