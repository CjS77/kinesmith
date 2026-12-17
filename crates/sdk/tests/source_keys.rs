//! References by source key, resolved by the streamer to the ids it wrote.

use std::{
    fs,
    path::PathBuf,
    time::{Duration, SystemTime},
};

use kinesmith_chronicle::{Chronicle, ChronicleFault};
use kinesmith_sdk::{Actor, ChronicleStreamer, Edit, Event, FaultPolicy, Header, Message, Poll, PollAnswer, Redaction, StreamError};

const KEY: &str = "$hello:matrix.example";

fn header() -> Header {
    Header::new("A meeting", Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000)))
        .actor("rita", Actor::named("Rita"))
        .actor("sam", Actor::named("Sam"))
}

/// Streams `events` under `policy`, one second apart, and finishes, returning the text written. Panics if any is refused.
fn streamed(policy: FaultPolicy, events: Vec<Event>) -> String {
    let mut out = Vec::new();
    let mut streamer = ChronicleStreamer::start(header(), &mut out).unwrap().fault_policy(policy);
    events
        .into_iter()
        .zip(0..)
        .for_each(|(event, t)| streamer.add_at(f64::from(t), event).unwrap());
    streamer.finish().unwrap();
    String::from_utf8(out).unwrap()
}

/// The `n`th event line of `text`, the header being line 0.
fn event_line(text: &str, n: usize) -> &str {
    text.lines().nth(n).unwrap()
}

fn load(name: &str, text: &str) -> Result<Chronicle, Vec<ChronicleFault>> {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("source-keys-{name}.jsonl"));
    fs::write(&path, text).unwrap();
    Chronicle::load(&path).unwrap()
}

fn hello() -> Event {
    Message::new("rita", "Hello").id("hello").source(KEY).into()
}

fn keyed_poll() -> Event {
    Poll::new_keyed("ship", "sam", "Ship today?", [("opt-a", "Yes"), ("opt-b", "No")])
        .source("$poll:matrix.example")
        .into()
}

#[test]
fn an_edit_by_source_key_replaces_the_messages_id() {
    let text = streamed(FaultPolicy::Keep, vec![hello(), Edit::of_source(KEY, "Hello!").into()]);
    assert!(event_line(&text, 2).contains(r#""replaces":"hello""#), "{text}");
    load("edit", &text).unwrap();
}

#[test]
fn a_redaction_by_source_key_redacts_the_messages_id() {
    let text = streamed(FaultPolicy::Keep, vec![hello(), Redaction::of_source(KEY).into()]);
    assert!(event_line(&text, 2).contains(r#""redacts":"hello""#), "{text}");
    load("redaction", &text).unwrap();
}

#[test]
fn a_reply_by_source_key_replies_to_the_messages_id() {
    let text = streamed(
        FaultPolicy::Keep,
        vec![hello(), Message::new("sam", "Hi").reply_to_source(KEY).into()],
    );
    assert!(event_line(&text, 2).contains(r#""reply_to":"hello""#), "{text}");
    load("reply", &text).unwrap();
}

#[test]
fn a_poll_answer_by_source_keys_names_the_poll_by_id_and_the_option_by_label() {
    let answer = PollAnswer::of_source("rita", "$poll:matrix.example", "opt-b");
    let text = streamed(FaultPolicy::Keep, vec![keyed_poll(), answer.into()]);
    assert!(event_line(&text, 2).contains(r#""poll":"ship","option":"No""#), "{text}");
    load("poll-answer", &text).unwrap();
}

#[test]
fn a_source_key_is_never_written() {
    let text = streamed(FaultPolicy::Keep, vec![hello(), keyed_poll()]);
    assert!(!text.contains("matrix.example") && !text.contains("opt-a"), "{text}");
}

#[test]
fn under_keep_an_unknown_key_is_written_without_the_key_and_reported() {
    let text = streamed(FaultPolicy::Keep, vec![Edit::of_source(KEY, "Hello!").into()]);
    assert!(event_line(&text, 1).contains(r#""replaces":"""#), "{text}");
    assert!(!text.contains("matrix.example"), "{text}");
    assert!(load("unknown-keep", &text).is_err());
}

#[test]
fn under_replace_an_unknown_key_becomes_a_placeholder() {
    let text = streamed(FaultPolicy::Replace, vec![Redaction::of_source(KEY).into()]);
    let line = event_line(&text, 1);
    assert!(line.contains(r#""id":"fault-2""#) && line.contains("source key"), "{text}");
    assert!(!text.contains("matrix.example"), "{text}");
    load("unknown-replace", &text).unwrap();
}

#[test]
fn under_abort_an_unknown_key_is_refused_with_its_fault() {
    let mut out = Vec::new();
    let mut streamer = ChronicleStreamer::start(header(), &mut out)
        .unwrap()
        .fault_policy(FaultPolicy::Abort);
    let Err(StreamError::Faults(faults)) = streamer.add_at(0.0, Message::new("sam", "Hi").reply_to_source(KEY)) else {
        panic!("expected faults")
    };
    assert!(faults[0].message.contains("`reply_to` names a source key"), "{faults:?}");
    streamer.finish().unwrap();
    assert_eq!(String::from_utf8(out).unwrap().lines().count(), 1);
}

#[test]
fn an_unknown_option_key_is_a_fault() {
    let mut out = Vec::new();
    let mut streamer = ChronicleStreamer::start(header(), &mut out)
        .unwrap()
        .fault_policy(FaultPolicy::Abort);
    streamer.add_at(0.0, keyed_poll()).unwrap();
    let Err(StreamError::Faults(faults)) = streamer.add_at(1.0, PollAnswer::of_source("rita", "$poll:matrix.example", "opt-z")) else {
        panic!("expected faults")
    };
    assert!(faults[0].message.contains("option key"), "{faults:?}");
}

#[test]
fn a_refused_events_key_is_never_remembered() {
    let refused = Message::new("ghost", "Boo").id("boo").source(KEY);
    let text = streamed(
        FaultPolicy::Replace,
        vec![
            refused.into(),
            Edit::of_source(KEY, "Boo!").into(),
            hello(),
            Edit::of_source(KEY, "Hello!").into(),
        ],
    );
    assert!(event_line(&text, 2).contains(r#""id":"fault-3""#), "{text}");
    assert!(event_line(&text, 4).contains(r#""replaces":"hello""#), "{text}");
}

#[test]
fn a_key_used_twice_is_refused_and_not_written() {
    let mut out = Vec::new();
    let mut streamer = ChronicleStreamer::start(header(), &mut out).unwrap();
    streamer.add_at(0.0, hello()).unwrap();
    let again = streamer.add_at(1.0, Message::new("sam", "Hi").id("hi").source(KEY));
    assert!(matches!(again, Err(StreamError::SourceKeyReused(key)) if key == KEY));
    streamer.add_at(2.0, Edit::of_source(KEY, "Hello!")).unwrap();
    streamer.finish().unwrap();
    let text = String::from_utf8(out).unwrap();
    assert_eq!(text.lines().count(), 3, "{text}");
    assert!(event_line(&text, 2).contains(r#""replaces":"hello""#), "{text}");
}
