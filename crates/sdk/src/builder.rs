//! The builder: holds a chronicle in memory while a recorder replays its logs, and writes it sorted by time at the end.

use std::{
    collections::{BTreeMap, HashMap},
    io::Write,
};

use crate::{
    Actor, ChronicleStreamer, Event, FaultPolicy, Header, StreamError, UnknownSourceKeyPolicy,
    sources::{named_source, source},
};

/// Holds a chronicle's header and events in memory, and at [`finish`](Self::finish) writes them sorted by `t` through a
/// [`ChronicleStreamer`], with its checks, fault policy and fault log.
///
/// It is for a recorder that replays logs: their events come from several sources on their own clocks, so they arrive out of
/// time order, and the recorder learns who the actors are as it reads. The builder takes events in any order, and actors and
/// conversations until the end. It holds every event in memory, so a live capture uses the streamer instead.
///
/// Nothing is checked until `finish`. There, events at equal `t` keep the order they were added in, and line numbers in faults,
/// placeholders and the fault log are lines of the written file, in time order.
///
/// ```
/// use kinesmith_sdk::{Actor, ChronicleBuilder, Header, Message};
///
/// let mut builder = ChronicleBuilder::new(Header::new("Standup", None));
/// builder.add_at(
///     4.5,
///     Message::new("sam", "Let's ask the team.").reply_to("turn-1"),
/// );
/// builder.add_at(
///     1.0,
///     Message::new("rita", "Shall we ship today?").id("turn-1"),
/// );
/// builder.actor("rita", Actor::named("Rita"));
/// builder.actor("sam", Actor::named("Sam"));
///
/// let mut out = Vec::new();
/// builder.finish(&mut out)?;
/// let text = String::from_utf8(out).unwrap();
/// assert!(text.lines().nth(1).unwrap().starts_with(r#"{"t":1.0,"#));
/// # Ok::<(), kinesmith_sdk::StreamError>(())
/// ```
pub struct ChronicleBuilder {
    header: Header,
    events: Vec<(f64, Event)>,
    policy: FaultPolicy,
    unknown_key_policy: UnknownSourceKeyPolicy,
    log: Option<Box<dyn Write + Send>>,
    keys: HeldKeys,
}

/// The source keys of the held events, and the references to them that are unknown in the order `finish` writes in, kept up
/// to date as each event is added.
#[derive(Default)]
struct HeldKeys {
    /// Each source key a held event has, with the smallest `t` of the events that have it.
    earliest: HashMap<String, f64>,
    /// Each source key unknown to a held event that names it, with those events, in the order they were added.
    unknown: BTreeMap<String, Vec<(f64, Event)>>,
}

impl ChronicleBuilder {
    /// A builder for a chronicle with `header`, which may name no actors yet. Nothing is checked or written until
    /// [`finish`](Self::finish).
    pub fn new(header: Header) -> Self {
        Self {
            header,
            events: Vec::new(),
            policy: FaultPolicy::default(),
            unknown_key_policy: UnknownSourceKeyPolicy::default(),
            log: None,
            keys: HeldKeys::default(),
        }
    }

    /// Sets what the streamer does with a faulty event, as [`ChronicleStreamer::fault_policy`] does.
    pub fn fault_policy(self, policy: FaultPolicy) -> Self {
        Self { policy, ..self }
    }

    /// Sets what the streamer does with a reference to an unknown source key, as
    /// [`ChronicleStreamer::unknown_source_key_policy`] does. Whether a key is unknown is decided at `finish`, after the sort,
    /// so it follows the order of the written file, not the order events were added in.
    pub fn unknown_source_key_policy(self, policy: UnknownSourceKeyPolicy) -> Self {
        Self {
            unknown_key_policy: policy,
            ..self
        }
    }

    /// Sets the fault log, as [`ChronicleStreamer::fault_log`] does. Its entries are written at `finish`, in time order.
    pub fn fault_log(self, log: impl Write + Send + 'static) -> Self {
        Self {
            log: Some(Box::new(log)),
            ..self
        }
    }

    /// Names an actor in the header. Naming an id again replaces its actor where it stands, so the header never repeats an id.
    pub fn actor(&mut self, id: impl Into<String>, actor: Actor) {
        self.header.set_actor(id.into(), actor);
    }

    /// Names a conversation in the header. Naming an id again replaces its title where it stands.
    pub fn conversation(&mut self, id: impl Into<String>, title: impl Into<String>) {
        self.header.set_conversation(id.into(), title.into());
    }

    /// Holds `event` at the chronicle time `t`. It is checked at `finish`, against the events that sort before it.
    pub fn add_at(&mut self, t: f64, event: impl Into<Event>) {
        let event = event.into();
        self.keys.hold(t, &event);
        self.events.push((t, event));
    }

    /// The source keys that are unknown to at least one held event, each with those events and their `t`, in the order they
    /// were added: the references to unknown keys that `finish` would find, so a recorder can see its loose ends first.
    ///
    /// A key is unknown to an event when no held event with that key sorts before it in `finish`'s order: by `t`, and at equal
    /// `t` in the order added. The keys listed are those named by `reply_to_source`, `replaces_source`, `redacts_source`,
    /// `reacts_to_source` and a poll answer's poll key. A poll answer's option key is not a source key, so an option its poll
    /// lacks is not listed. A held event's key counts as known even if `finish` will leave that event out, as a fault policy or
    /// [`UnknownSourceKeyPolicy::Drop`] may.
    pub fn unknown_source_keys(&self) -> &BTreeMap<String, Vec<(f64, Event)>> {
        &self.keys.unknown
    }

    /// Sorts the events by `t`, equal times in the order added, and writes them to `out` through a streamer. A header with
    /// `started: None` gets the time `finish` runs.
    ///
    /// It fails as the streamer would: with the header's fault, writing nothing; or with the first error an event meets in time
    /// order, such as its faults under [`FaultPolicy::Abort`] or a reused source key, after flushing the lines before it.
    pub fn finish<W: Write>(self, out: W) -> Result<(), StreamError> {
        let Self {
            header,
            mut events,
            policy,
            unknown_key_policy,
            log,
            keys: _,
        } = self;
        events.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        let streamer = ChronicleStreamer::start(header, out)?
            .fault_policy(policy)
            .unknown_source_key_policy(unknown_key_policy);
        let mut streamer = match log {
            Some(log) => streamer.fault_log(log),
            None => streamer,
        };
        let written = events.into_iter().try_for_each(|(t, event)| streamer.add_at(t, event));
        let flushed = streamer.finish();
        written.and(flushed.map_err(StreamError::from))
    }
}

impl HeldKeys {
    /// Records `event`, held at `t` and added after every event held so far. Its reference is checked before its own key is
    /// recorded, as `finish` resolves an event's references before it remembers its key.
    fn hold(&mut self, t: f64, event: &Event) {
        if let Some(key) = named_source(event) {
            self.name(key, t, event);
        }
        if let Some(key) = source(event) {
            self.have(key, t);
        }
    }

    /// `event` at `t` names `key`, and is listed under it unless a held event with `key` sorts before it. Every held event was
    /// added before it, so one sorts before it when its `t` is no greater.
    fn name(&mut self, key: &str, t: f64, event: &Event) {
        let known = self.earliest.get(key).is_some_and(|earliest| earliest.total_cmp(&t).is_le());
        if !known {
            self.unknown.entry(key.to_owned()).or_default().push((t, event.clone()));
        }
    }

    /// An event at `t` has `key`, so the events listed under `key` that sort after it are known. Each was added before it, so
    /// one sorts after it when its `t` is greater. A key left with no events is no longer listed.
    fn have(&mut self, key: &str, t: f64) {
        let earliest = self.earliest.entry(key.to_owned()).or_insert(t);
        if t.total_cmp(earliest).is_lt() {
            *earliest = t;
        }
        if let Some(references) = self.unknown.get_mut(key) {
            references.retain(|(at, _)| at.total_cmp(&t).is_le());
            if references.is_empty() {
                self.unknown.remove(key);
            }
        }
    }
}
