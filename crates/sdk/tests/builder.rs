//! The builder writing into a `Vec<u8>`, its output loaded back with `Chronicle::load`.

use std::{
    fs,
    path::PathBuf,
    time::{Duration, SystemTime},
};

use kinesmith_chronicle::{Chronicle, ChronicleFault};
use kinesmith_sdk::{
    Actor, ChronicleBuilder, ChronicleStreamer, Edit, Event, FaultPolicy, Header, Message, Poll, PollAnswer, Reaction, Redaction,
    StreamError, UnknownSourceKeyPolicy,
};

const KEY: &str = "$hello:matrix.example";
const OTHER_KEY: &str = "$other:matrix.example";

/// A header with a fixed start time that names no actors.
fn bare_header() -> Header {
    Header::new("A meeting", Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000)))
}

/// A builder over `header` that has been handed `events` in the order given.
fn builder_with(header: Header, events: Vec<(f64, Message)>) -> ChronicleBuilder {
    let mut builder = ChronicleBuilder::new(header);
    events.into_iter().for_each(|(t, event)| builder.add_at(t, event));
    builder
}

/// What `builder` writes at `finish`, which must succeed.
fn built(builder: ChronicleBuilder) -> String {
    let mut out = Vec::new();
    builder.finish(&mut out).unwrap();
    String::from_utf8(out).unwrap()
}

fn load(name: &str, text: &str) -> Result<Chronicle, Vec<ChronicleFault>> {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("builder-{name}.jsonl"));
    fs::write(&path, text).unwrap();
    Chronicle::load(&path).unwrap()
}

/// The lines of the faults `error` holds.
fn fault_lines(error: StreamError) -> Vec<usize> {
    match error {
        StreamError::Faults(faults) => faults.iter().map(|fault| fault.line).collect(),
        other => panic!("expected faults, got {other}"),
    }
}

fn said(t: f64, text: &str) -> (f64, Message) {
    (t, Message::new("rita", text))
}

#[test]
fn events_added_in_any_order_are_written_as_a_streamer_writes_them_sorted() {
    let header = || bare_header().actor("rita", Actor::named("Rita"));
    let shuffled = vec![said(1.0, "b"), said(2.0, "e"), said(1.0, "c"), said(0.0, "a"), said(1.0, "d")];
    let sorted = vec![said(0.0, "a"), said(1.0, "b"), said(1.0, "c"), said(1.0, "d"), said(2.0, "e")];
    let mut expected = Vec::new();
    let mut streamer = ChronicleStreamer::start(header(), &mut expected).unwrap();
    sorted.into_iter().for_each(|(t, event)| streamer.add_at(t, event).unwrap());
    streamer.finish().unwrap();
    assert_eq!(built(builder_with(header(), shuffled)), String::from_utf8(expected).unwrap());
}

#[test]
fn actors_named_after_their_events_are_in_the_header() {
    let mut builder = builder_with(
        bare_header(),
        vec![(0.0, Message::new("rita", "Hi Sam")), (1.0, Message::new("sam", "Hi Rita"))],
    );
    builder.actor("rita", Actor::named("Rita"));
    builder.actor("sam", Actor::named("Sam"));
    load("late-actors", &built(builder)).unwrap();
}

#[test]
fn conversations_named_after_their_events_are_in_the_header() {
    let mut builder = builder_with(bare_header(), vec![(0.0, Message::new("rita", "Hi").conversation("hq"))]);
    builder.actor("rita", Actor::named("Rita"));
    builder.conversation("hq", "HQ");
    load("late-conversations", &built(builder)).unwrap();
}

#[test]
fn an_actor_named_twice_keeps_its_place_and_takes_the_later_value() {
    let mut builder = ChronicleBuilder::new(bare_header());
    builder.actor("rita", Actor::named("Rita"));
    builder.actor("sam", Actor::named("Sam"));
    builder.actor("rita", Actor::named("Rita B."));
    let text = built(builder);
    let header = text.lines().next().unwrap();
    assert_eq!(header.matches(r#""rita":"#).count(), 1, "{header}");
    assert!(header.contains(r#""rita":{"name":"Rita B."}"#), "{header}");
    assert!(header.find("rita") < header.find("sam"), "{header}");
}

#[test]
fn abort_stops_at_the_first_faulty_event_in_time_order() {
    let builder = builder_with(
        bare_header().actor("rita", Actor::named("Rita")),
        vec![(1.0, Message::new("ghost", "Boo")), said(0.0, "Hi")],
    )
    .fault_policy(FaultPolicy::Abort);
    let mut out = Vec::new();
    let error = builder.finish(&mut out).unwrap_err();
    assert_eq!(fault_lines(error), [3]);
    assert_eq!(String::from_utf8(out).unwrap().lines().count(), 2);
}

#[test]
fn a_faulty_header_fails_finish_and_writes_nothing() {
    let builder = builder_with(
        bare_header().actor("rita", Actor::named("Rita")).duration_s(-1.0),
        vec![said(0.0, "Hi")],
    );
    let mut out = Vec::new();
    assert_eq!(fault_lines(builder.finish(&mut out).unwrap_err()), [1]);
    assert!(out.is_empty());
}

#[test]
fn a_reference_by_source_key_resolves_to_a_target_that_sorts_before_it() {
    let mut builder = ChronicleBuilder::new(bare_header().actor("rita", Actor::named("Rita")));
    builder.add_at(2.0, Edit::of_source(KEY, "Hello!"));
    builder.add_at(1.0, Message::new("rita", "Hello").id("hello").source(KEY));
    let text = built(builder);
    assert!(text.lines().nth(2).unwrap().contains(r#""replaces":"hello""#), "{text}");
    load("source-keys", &text).unwrap();
}

#[test]
fn under_drop_a_reference_is_left_out_when_its_target_sorts_after_it() {
    let mut builder = ChronicleBuilder::new(bare_header().actor("rita", Actor::named("Rita")))
        .fault_policy(FaultPolicy::Abort)
        .unknown_source_key_policy(UnknownSourceKeyPolicy::Drop);
    builder.add_at(1.0, Message::new("rita", "Hello").id("hello").source(KEY));
    builder.add_at(0.0, Redaction::of_source(KEY));
    let text = built(builder);
    assert_eq!(text.lines().count(), 2, "{text}");
    assert!(!text.contains("redaction"), "{text}");
}

/// A builder that has been handed `events` in the order given.
fn holding(events: Vec<(f64, Event)>) -> ChronicleBuilder {
    let mut builder = ChronicleBuilder::new(bare_header());
    events.into_iter().for_each(|(t, event)| builder.add_at(t, event));
    builder
}

/// The keys `builder` lists as unknown, each with the `t` of the events listed under it.
fn unknown_at(builder: &ChronicleBuilder) -> Vec<(&str, Vec<f64>)> {
    builder
        .unknown_source_keys()
        .iter()
        .map(|(key, events)| (key.as_str(), events.iter().map(|(t, _)| *t).collect()))
        .collect()
}

fn hello(t: f64) -> (f64, Event) {
    (t, Message::new("rita", "Hello").id("hello").source(KEY).into())
}

fn redacting(t: f64) -> (f64, Event) {
    (t, Redaction::of_source(KEY).into())
}

#[test]
fn unknown_source_keys_lists_each_key_named_and_never_had_with_its_events_in_the_order_added() {
    let reply = Message::new("sam", "Hi").reply_to_source(KEY);
    let edit = Edit::of_source(OTHER_KEY, "Hello!");
    let answer = PollAnswer::of_source("rita", "$poll", "opt-a");
    let builder = holding(vec![
        redacting(3.0),
        (1.0, reply.clone().into()),
        (2.0, edit.clone().into()),
        (0.5, answer.clone().into()),
    ]);
    let listed: Vec<_> = builder
        .unknown_source_keys()
        .iter()
        .map(|(key, events)| (key.as_str(), events.clone()))
        .collect();
    assert_eq!(
        listed,
        [
            (KEY, vec![redacting(3.0), (1.0, reply.into())]),
            (OTHER_KEY, vec![(2.0, edit.into())]),
            ("$poll", vec![(0.5, answer.into())]),
        ]
    );
}

#[test]
fn unknown_source_keys_lists_a_reactions_key_until_an_event_with_it_sorts_before_the_reaction() {
    let seen: (f64, Event) = (2.0, Reaction::of_source("sam", KEY, "👀").into());
    let mut builder = holding(vec![seen.clone()]);
    let listed: Vec<_> = builder.unknown_source_keys().iter().collect();
    assert_eq!(listed, [(&KEY.to_owned(), &vec![seen])]);
    let (t, message) = hello(1.0);
    builder.add_at(t, message);
    assert!(builder.unknown_source_keys().is_empty());
}

#[test]
fn unknown_source_keys_does_not_list_an_option_key_its_poll_lacks() {
    let poll = Poll::new_keyed("ship", "sam", "Ship today?", [("opt-a", "Yes")]).source("$poll");
    let answer = PollAnswer::of_source("rita", "$poll", "opt-z");
    let builder = holding(vec![(0.0, poll.into()), (1.0, answer.into())]);
    assert!(builder.unknown_source_keys().is_empty());
}

#[test]
fn unknown_source_keys_drops_a_reference_once_its_key_sorts_before_it_in_either_order_of_adding() {
    assert!(holding(vec![hello(1.0), redacting(2.0)]).unknown_source_keys().is_empty());
    assert!(holding(vec![redacting(2.0), hello(1.0)]).unknown_source_keys().is_empty());
}

#[test]
fn unknown_source_keys_keeps_a_reference_whose_key_sorts_after_it_in_either_order_of_adding() {
    assert_eq!(unknown_at(&holding(vec![hello(2.0), redacting(1.0)])), [(KEY, vec![1.0])]);
    assert_eq!(unknown_at(&holding(vec![redacting(1.0), hello(2.0)])), [(KEY, vec![1.0])]);
}

#[test]
fn unknown_source_keys_at_equal_t_lists_a_reference_only_when_added_before_its_key() {
    assert_eq!(unknown_at(&holding(vec![redacting(1.0), hello(1.0)])), [(KEY, vec![1.0])]);
    assert!(holding(vec![hello(1.0), redacting(1.0)]).unknown_source_keys().is_empty());
}

#[test]
fn unknown_source_keys_keeps_the_references_that_sort_before_a_key_added_between_them() {
    let builder = holding(vec![redacting(3.0), redacting(1.0), hello(2.0)]);
    assert_eq!(unknown_at(&builder), [(KEY, vec![1.0])]);
}

#[test]
fn unknown_source_keys_lists_what_finish_drops() {
    let reply = Message::new("sam", "Hi").reply_to_source(OTHER_KEY);
    let mut builder = holding(vec![redacting(3.0), redacting(1.0), hello(2.0), (4.0, reply.into())])
        .unknown_source_key_policy(UnknownSourceKeyPolicy::Drop);
    builder.actor("rita", Actor::named("Rita"));
    builder.actor("sam", Actor::named("Sam"));
    assert_eq!(unknown_at(&builder), [(KEY, vec![1.0]), (OTHER_KEY, vec![4.0])]);
    let text = built(builder);
    assert_eq!(text.matches("redaction").count(), 1, "{text}");
    assert!(!text.contains("reply_to"), "{text}");
    load("unknown-source-keys", &text).unwrap();
}
