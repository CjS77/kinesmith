//! References by source key, resolved by the streamer to the ids it wrote.

use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};

use kinesmith_chronicle::{Chronicle, ChronicleFault};
use kinesmith_sdk::{
    Actor, ChronicleStreamer, Edit, Event, FaultPolicy, File, Header, Message, Poll, PollAnswer, Reaction, Redaction, StreamError,
    UnknownSourceKeyPolicy,
};
use serde_json::Value;

const KEY: &str = "$hello:matrix.example";
const POLL_KEY: &str = "$poll:matrix.example";
const UNKNOWN_REPLY: &str = "`reply_to` names a source key no event was written with";
const POLICIES: [FaultPolicy; 3] = [FaultPolicy::Keep, FaultPolicy::Replace, FaultPolicy::Abort];

/// A fault log the test can still read after the streamer has taken it.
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

/// What streaming some events wrote and returned: the chronicle, the fault log's entries, and each `add_at`'s result.
struct Run {
    text: String,
    log: Vec<Value>,
    results: Vec<Result<(), StreamError>>,
}

impl Run {
    /// Streams `events` under `policy`, one second apart, with a fault log, and finishes.
    fn of(policy: FaultPolicy, events: Vec<Event>) -> Self {
        Self::with(policy, UnknownSourceKeyPolicy::Fault, events)
    }

    /// Streams `events` under `policy` and `unknown_key_policy`, one second apart, with a fault log, and finishes.
    fn with(policy: FaultPolicy, unknown_key_policy: UnknownSourceKeyPolicy, events: Vec<Event>) -> Self {
        let (mut out, log) = (Vec::new(), Shared::default());
        let mut streamer = ChronicleStreamer::start(header(), &mut out)
            .unwrap()
            .fault_policy(policy)
            .unknown_source_key_policy(unknown_key_policy)
            .fault_log(log.clone());
        let results = events
            .into_iter()
            .zip(0..)
            .map(|(event, t)| streamer.add_at(f64::from(t), event))
            .collect();
        streamer.finish().unwrap();
        let entries = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
        Self {
            text: String::from_utf8(out).unwrap(),
            log: entries.lines().map(|entry| serde_json::from_str(entry).unwrap()).collect(),
            results,
        }
    }

    /// The fault messages of the fault log's only entry, after checking its line and action.
    fn logged(&self, line: usize, action: &str) -> Vec<&str> {
        let [entry] = self.log.as_slice() else { panic!("{:?}", self.log) };
        assert_eq!(
            (entry["line"].as_u64(), entry["action"].as_str()),
            (Some(line as u64), Some(action))
        );
        entry["faults"]
            .as_array()
            .unwrap()
            .iter()
            .map(|fault| fault.as_str().unwrap())
            .collect()
    }
}

/// The line and message of each fault.
fn described(faults: &[ChronicleFault]) -> Vec<(usize, &str)> {
    faults.iter().map(|fault| (fault.line, fault.message.as_str())).collect()
}

/// The faults of the last event streamed under `Abort`, which must have been refused with faults.
fn aborted_with(events: Vec<Event>) -> Vec<(usize, String)> {
    let mut run = Run::of(FaultPolicy::Abort, events);
    match run.results.pop() {
        Some(Err(StreamError::Faults(faults))) => described(&faults).into_iter().map(|(line, m)| (line, m.to_owned())).collect(),
        other => panic!("expected faults, got {other:?}"),
    }
}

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
        .source(POLL_KEY)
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
    let answer = PollAnswer::of_source("rita", POLL_KEY, "opt-b");
    let text = streamed(FaultPolicy::Keep, vec![keyed_poll(), answer.into()]);
    assert!(event_line(&text, 2).contains(r#""poll":"ship","option":"No""#), "{text}");
    load("poll-answer", &text).unwrap();
}

#[test]
fn a_reaction_by_id_reacts_to_that_id() {
    let reaction = Reaction::new("sam", "hello", "👀").id("hello.seen");
    let text = streamed(FaultPolicy::Keep, vec![hello(), reaction.into()]);
    assert_eq!(
        event_line(&text, 2),
        r#"{"t":1.0,"kind":"reaction","id":"hello.seen","actor":"sam","reacts_to":"hello","emoji":"👀"}"#
    );
    load("reaction", &text).unwrap();
}

#[test]
fn a_reaction_by_source_key_reacts_to_the_messages_id() {
    let text = streamed(FaultPolicy::Keep, vec![hello(), Reaction::of_source("sam", KEY, "👀").into()]);
    assert!(event_line(&text, 2).contains(r#""reacts_to":"hello","emoji":"👀""#), "{text}");
    load("reaction-of-source", &text).unwrap();
}

#[test]
fn a_keyed_reaction_is_removed_by_redaction_of_source() {
    let seen = Reaction::of_source("sam", KEY, "👀")
        .id("hello.seen")
        .source("$seen:matrix.example");
    let events = vec![
        hello(),
        seen.into(),
        Redaction::of_source("$seen:matrix.example").into(),
        Reaction::of_source("sam", KEY, "✅").into(),
    ];
    let text = streamed(FaultPolicy::Abort, events);
    assert_eq!(event_line(&text, 3), r#"{"t":2.0,"kind":"redaction","redacts":"hello.seen"}"#);
    assert!(!text.contains("matrix.example"), "{text}");
    load("reaction-redacted", &text).unwrap();
}

#[test]
fn a_source_key_is_never_written() {
    let text = streamed(FaultPolicy::Keep, vec![hello(), keyed_poll()]);
    assert!(!text.contains("matrix.example") && !text.contains("opt-a"), "{text}");
}

#[test]
fn a_file_by_source_key_is_redacted_by_its_id() {
    let file = File::new("rita", "assets/notes.pdf", "application/pdf").id("notes").source(KEY);
    let text = streamed(FaultPolicy::Keep, vec![file.into(), Redaction::of_source(KEY).into()]);
    assert_eq!(event_line(&text, 2), r#"{"t":1.0,"kind":"redaction","redacts":"notes"}"#);
}

#[test]
fn each_unknown_key_is_its_references_only_fault() {
    let unknown = |field: &str| format!("`{field}` names a source key no event was written with");
    let cases: [(Event, String); 6] = [
        (Message::new("sam", "Hi").reply_to_source(KEY).into(), unknown("reply_to")),
        (Edit::of_source(KEY, "Hello!").into(), unknown("replaces")),
        (Redaction::of_source(KEY).into(), unknown("redacts")),
        (Reaction::of_source("rita", KEY, "👀").into(), unknown("reacts_to")),
        (PollAnswer::of_source("rita", KEY, "opt-a").into(), unknown("poll")),
        (
            PollAnswer::of_source("rita", POLL_KEY, "opt-z").into(),
            "`option` names an option key poll `ship` does not have".to_owned(),
        ),
    ];
    cases
        .into_iter()
        .for_each(|(event, message)| assert_eq!(aborted_with(vec![keyed_poll(), event]), [(3, message)]));
}

#[test]
fn an_unknown_key_and_an_unknown_actor_are_both_reported() {
    let faults = aborted_with(vec![Message::new("ghost", "Boo").reply_to_source(KEY).into()]);
    let ghost = "`actor` `ghost` is not one of the header's actors";
    assert_eq!(faults, [(2, UNKNOWN_REPLY.to_owned()), (2, ghost.to_owned())]);
}

#[test]
fn an_unknown_key_with_an_event_out_of_time_order_reports_both() {
    let mut out = Vec::new();
    let mut streamer = ChronicleStreamer::start(header(), &mut out)
        .unwrap()
        .fault_policy(FaultPolicy::Abort);
    streamer.add_at(5.0, hello()).unwrap();
    let Err(StreamError::Faults(faults)) = streamer.add_at(1.0, Edit::of_source("$other", "Hi!")) else {
        panic!("expected faults")
    };
    let order = "`t` is 1, but the line before is at 5: lines must be in time order";
    assert_eq!(
        described(&faults),
        [(3, "`replaces` names a source key no event was written with"), (3, order)]
    );
}

#[test]
fn under_keep_an_unknown_key_is_written_empty_logged_once_and_never_loads() {
    let run = Run::of(FaultPolicy::Keep, vec![Edit::of_source(KEY, "Hello!").into()]);
    assert!(run.results.iter().all(Result::is_ok));
    assert_eq!(event_line(&run.text, 1), r#"{"t":0.0,"kind":"edit","replaces":"","text":"Hello!"}"#);
    assert_eq!(run.logged(2, "kept"), ["`replaces` names a source key no event was written with"]);
    assert!(!run.text.contains("matrix.example"), "{}", run.text);
    assert!(load("unknown-keep", &run.text).is_err());
}

#[test]
fn under_keep_an_unknown_option_key_never_loads_even_with_an_empty_option() {
    let poll = Poll::new_keyed("ship", "sam", "Ship today?", [("opt-a", "Yes"), ("opt-b", "")]).source(POLL_KEY);
    let run = Run::of(
        FaultPolicy::Keep,
        vec![poll.into(), PollAnswer::of_source("rita", POLL_KEY, "opt-z").into()],
    );
    assert_eq!(
        event_line(&run.text, 2),
        r#"{"t":1.0,"kind":"poll_answer","actor":"rita","poll":"","option":""}"#
    );
    assert_eq!(run.logged(3, "kept"), ["`option` names an option key poll `ship` does not have"]);
    assert!(load("unknown-option-keep", &run.text).is_err());
}

#[test]
fn under_replace_an_unknown_key_becomes_a_placeholder_labelled_with_its_faults() {
    let run = Run::of(FaultPolicy::Replace, vec![Message::new("ghost", "Boo").reply_to_source(KEY).into()]);
    let ghost = "`actor` `ghost` is not one of the header's actors";
    let placeholder = format!(r#"{{"t":0.0,"kind":"marker","id":"fault-2","label":"{UNKNOWN_REPLY}; {ghost}"}}"#);
    assert_eq!(event_line(&run.text, 1), placeholder);
    assert_eq!(run.logged(2, "replaced"), [UNKNOWN_REPLY, ghost]);
    load("unknown-replace", &run.text).unwrap();
}

#[test]
fn under_abort_an_unknown_key_writes_nothing_and_is_logged_once() {
    let run = Run::of(FaultPolicy::Abort, vec![Redaction::of_source(KEY).into()]);
    assert_eq!(run.text.lines().count(), 1, "{}", run.text);
    assert_eq!(run.logged(2, "aborted"), ["`redacts` names a source key no event was written with"]);
}

#[test]
fn a_source_key_without_an_id_is_refused_under_any_policy() {
    let keyless: [fn() -> Event; 3] = [
        || Message::new("rita", "Hello").source(KEY).into(),
        || File::new("rita", "assets/notes.pdf", "application/pdf").source(KEY).into(),
        || Reaction::new("rita", "hello", "👀").source(KEY).into(),
    ];
    POLICIES.into_iter().for_each(|policy| {
        keyless.iter().for_each(|event| {
            let run = Run::of(policy, vec![event()]);
            assert!(matches!(&run.results[..], [Err(StreamError::SourceKeyWithoutId(key))] if key == KEY));
            assert!(run.log.is_empty() && run.text.lines().count() == 1, "{}", run.text);
        });
    });
}

#[test]
fn a_keyed_poll_with_an_option_key_twice_is_refused_under_any_policy() {
    POLICIES.into_iter().for_each(|policy| {
        let poll = Poll::new_keyed("ship", "sam", "Ship today?", [("opt-a", "Yes"), ("opt-a", "No")]);
        let run = Run::of(policy, vec![poll.into()]);
        assert!(matches!(&run.results[..], [Err(StreamError::OptionKeyReused(key))] if key == "opt-a"));
        assert!(run.log.is_empty() && run.text.lines().count() == 1, "{}", run.text);
    });
}

#[test]
fn a_poll_id_kept_twice_keeps_the_first_polls_option_keys() {
    let second = Poll::new_keyed("ship", "sam", "Again?", [("opt-x", "Maybe")]).source("$again");
    let answer = PollAnswer::of_source("rita", POLL_KEY, "opt-b");
    let text = streamed(FaultPolicy::Keep, vec![keyed_poll(), second.into(), answer.into()]);
    assert!(event_line(&text, 3).contains(r#""poll":"ship","option":"No""#), "{text}");
}

#[test]
fn the_last_reply_set_is_the_messages() {
    let by_id = Message::new("sam", "Hi").reply_to_source("$unknown").reply_to("hello");
    let by_key = Message::new("sam", "Hi").reply_to("nothing").reply_to_source(KEY);
    let text = streamed(FaultPolicy::Abort, vec![hello(), by_id.into(), by_key.into()]);
    assert!(event_line(&text, 2).contains(r#""reply_to":"hello""#), "{text}");
    assert!(event_line(&text, 3).contains(r#""reply_to":"hello""#), "{text}");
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

#[test]
fn under_drop_an_edit_redaction_or_answer_with_an_unknown_key_is_left_out_and_logged_as_dropped() {
    let cases: [(Event, &str); 4] = [
        (
            Edit::of_source(KEY, "Hello!").into(),
            "`replaces` names a source key no event was written with",
        ),
        (
            Redaction::of_source(KEY).into(),
            "`redacts` names a source key no event was written with",
        ),
        (
            PollAnswer::of_source("rita", KEY, "opt-a").into(),
            "`poll` names a source key no event was written with",
        ),
        (
            PollAnswer::of_source("rita", POLL_KEY, "opt-z").into(),
            "`option` names an option key poll `ship` does not have",
        ),
    ];
    cases.into_iter().for_each(|(event, message)| {
        let after = Message::new("sam", "Still here").into();
        let run = Run::with(FaultPolicy::Abort, UnknownSourceKeyPolicy::Drop, vec![keyed_poll(), event, after]);
        assert!(run.results.iter().all(Result::is_ok), "{:?}", run.results);
        assert_eq!(run.text.lines().count(), 3, "{}", run.text);
        assert!(event_line(&run.text, 2).contains("Still here"), "{}", run.text);
        assert_eq!(run.logged(3, "dropped"), [message]);
        load("drop-left-out", &run.text).unwrap();
    });
}

#[test]
fn under_drop_a_reaction_with_an_unknown_key_is_left_out_and_logged_as_dropped() {
    let events = vec![
        Reaction::of_source("sam", KEY, "👀").into(),
        Message::new("sam", "Still here").into(),
    ];
    let run = Run::with(FaultPolicy::Abort, UnknownSourceKeyPolicy::Drop, events);
    assert!(run.results.iter().all(Result::is_ok), "{:?}", run.results);
    assert_eq!(run.text.lines().count(), 2, "{}", run.text);
    assert!(event_line(&run.text, 1).contains("Still here"), "{}", run.text);
    assert_eq!(
        run.logged(2, "dropped"),
        ["`reacts_to` names a source key no event was written with"]
    );
    load("drop-reaction", &run.text).unwrap();
}

#[test]
fn under_drop_a_message_with_an_unknown_reply_is_written_without_reply_to() {
    let run = Run::with(
        FaultPolicy::Abort,
        UnknownSourceKeyPolicy::Drop,
        vec![Message::new("sam", "Hi").reply_to_source(KEY).into()],
    );
    assert!(run.results.iter().all(Result::is_ok), "{:?}", run.results);
    assert_eq!(event_line(&run.text, 1), r#"{"t":0.0,"kind":"message","actor":"sam","text":"Hi"}"#);
    assert_eq!(run.logged(2, "dropped"), [UNKNOWN_REPLY]);
    load("drop-reply", &run.text).unwrap();
}

#[test]
fn under_drop_the_rest_of_a_message_without_its_reply_is_still_checked() {
    let run = Run::with(
        FaultPolicy::Replace,
        UnknownSourceKeyPolicy::Drop,
        vec![Message::new("ghost", "Boo").reply_to_source(KEY).into()],
    );
    let ghost = "`actor` `ghost` is not one of the header's actors";
    let logged: Vec<_> = run
        .log
        .iter()
        .map(|entry| (entry["action"].as_str(), entry["faults"].clone()))
        .collect();
    assert_eq!(
        logged,
        [
            (Some("dropped"), serde_json::json!([UNKNOWN_REPLY])),
            (Some("replaced"), serde_json::json!([ghost]))
        ]
    );
    assert!(event_line(&run.text, 1).contains(r#""id":"fault-2""#), "{}", run.text);
}

#[test]
fn under_drop_a_known_key_resolves_as_under_fault() {
    let events = || vec![hello(), Edit::of_source(KEY, "Hello!").into()];
    let dropping = Run::with(FaultPolicy::Abort, UnknownSourceKeyPolicy::Drop, events());
    assert_eq!(dropping.text, streamed(FaultPolicy::Abort, events()));
    assert!(dropping.log.is_empty());
}

#[test]
fn fault_set_explicitly_reports_an_unknown_key_as_the_default_does() {
    let events = || vec![Redaction::of_source(KEY).into()];
    let explicit = Run::with(FaultPolicy::Keep, UnknownSourceKeyPolicy::Fault, events());
    let default = Run::of(FaultPolicy::Keep, events());
    assert_eq!((explicit.text, explicit.log), (default.text, default.log));
}

#[test]
fn under_drop_key_misuse_is_still_refused() {
    let run = Run::with(
        FaultPolicy::Keep,
        UnknownSourceKeyPolicy::Drop,
        vec![
            Message::new("rita", "Hello").source(KEY).into(),
            hello(),
            Message::new("sam", "Hi").id("hi").source(KEY).into(),
        ],
    );
    assert!(matches!(&run.results[0], Err(StreamError::SourceKeyWithoutId(key)) if key == KEY));
    assert!(matches!(&run.results[2], Err(StreamError::SourceKeyReused(key)) if key == KEY));
    assert!(run.log.is_empty() && run.text.lines().count() == 2, "{}", run.text);
}
