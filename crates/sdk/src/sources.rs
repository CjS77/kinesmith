//! Source keys: the recorder's names for events in the source system, mapped to the ids the streamer wrote those events with.
//!
//! A source key never reaches the chronicle (chronicle §1.4), not even in a fault's message, since a placeholder's label is
//! its faults' messages.

use std::collections::{HashMap, HashSet};

use kinesmith_chronicle::ChronicleFault;

use crate::{Edit, Event, Message, PollAnswer, Reaction, Redaction, StreamError};

/// The id a reference left empty by an unknown key is checked with, so that the rest of its event can be checked.
const STAND_IN: &str = "source-key";

/// The source keys of the events written so far, and the option keys of the keyed polls among them.
#[derive(Debug, Default)]
pub(crate) struct SourceKeys {
    /// Source key to the id of the event written with it.
    ids: HashMap<String, String>,
    /// A keyed poll's id to its options, option key to label.
    options: HashMap<String, HashMap<String, String>>,
}

impl SourceKeys {
    /// The recorder error that refuses `event` before it is checked: a source key on an event without an id, a source key an
    /// event written earlier already has, or an option key a keyed poll gives twice.
    pub(crate) fn refusal(&self, event: &Event) -> Option<StreamError> {
        let key = source(event);
        key.filter(|_| id(event).is_none())
            .map(|key| StreamError::SourceKeyWithoutId(key.to_owned()))
            .or_else(|| {
                key.filter(|key| self.ids.contains_key(*key))
                    .map(|key| StreamError::SourceKeyReused(key.to_owned()))
            })
            .or_else(|| repeated_option_key(event).map(StreamError::OptionKeyReused))
    }

    /// Replaces each of `event`'s references by source key with the id it stands for, and returns a fault on `line` for each
    /// key no written event has. An unknown key leaves its reference empty.
    pub(crate) fn resolve(&self, line: usize, event: &mut Event) -> Vec<ChronicleFault> {
        match event {
            Event::Message(Message {
                reply_to_source: Some(key),
                reply_to,
                ..
            }) => {
                let (id, fault) = self.id_of(line, "reply_to", key);
                *reply_to = Some(id);
                fault.into_iter().collect()
            }
            Event::Edit(Edit {
                replaces_source: Some(key),
                replaces,
                ..
            }) => self.settle(line, "replaces", key, replaces),
            Event::Redaction(Redaction {
                redacts_source: Some(key),
                redacts,
                ..
            }) => self.settle(line, "redacts", key, redacts),
            Event::Reaction(Reaction {
                reacts_to_source: Some(key),
                reacts_to,
                ..
            }) => self.settle(line, "reacts_to", key, reacts_to),
            Event::PollAnswer(answer) => self.resolve_answer(line, answer),
            _ => Vec::new(),
        }
    }

    /// Remembers the source key and option keys of `event`, just written.
    pub(crate) fn remember(&mut self, event: &Event) {
        if let (Some(key), Some(id)) = (source(event), id(event)) {
            self.ids.insert(key.to_owned(), id.to_owned());
        }
        if let Event::Poll(poll) = event
            && !poll.option_keys.is_empty()
        {
            let options = poll.option_keys.iter().cloned().zip(poll.options.iter().cloned()).collect();
            self.options.entry(poll.id.clone()).or_insert(options);
        }
    }

    /// Resolves an answer's poll key to the poll's id and its option key to the option's label. When either is unknown, both
    /// are left empty, so the line never parses, even for a poll with an empty option.
    fn resolve_answer(&self, line: usize, answer: &mut PollAnswer) -> Vec<ChronicleFault> {
        let Some((poll_key, option_key)) = &answer.of_source else {
            return Vec::new();
        };
        let (poll, poll_fault) = self.id_of(line, "poll", poll_key);
        let (option, option_fault) = match poll_fault {
            Some(_) => (String::new(), None),
            None => self.label_of(line, &poll, option_key),
        };
        let faults: Vec<_> = poll_fault.into_iter().chain(option_fault).collect();
        (answer.poll, answer.option) = if faults.is_empty() {
            (poll, option)
        } else {
            (String::new(), String::new())
        };
        faults
    }

    /// Writes the id `key` stands for into `reference`, returning the fault when there is none.
    fn settle(&self, line: usize, field: &str, key: &str, reference: &mut String) -> Vec<ChronicleFault> {
        let (id, fault) = self.id_of(line, field, key);
        *reference = id;
        fault.into_iter().collect()
    }

    /// The id `key` stands for, or an empty id and a fault naming `field`.
    fn id_of(&self, line: usize, field: &str, key: &str) -> (String, Option<ChronicleFault>) {
        self.ids.get(key).map_or_else(
            || {
                (
                    String::new(),
                    Some(ChronicleFault::new(
                        line,
                        format!("`{field}` names a source key no event was written with"),
                    )),
                )
            },
            |id| (id.clone(), None),
        )
    }

    /// The label of `poll`'s option keyed `key`, or an empty label and a fault.
    fn label_of(&self, line: usize, poll: &str, key: &str) -> (String, Option<ChronicleFault>) {
        self.options.get(poll).and_then(|options| options.get(key)).map_or_else(
            || {
                let message = format!("`option` names an option key poll `{poll}` does not have");
                (String::new(), Some(ChronicleFault::new(line, message)))
            },
            |label| (label.clone(), None),
        )
    }
}

/// `event`, whose reference by source key [`SourceKeys::resolve`] left empty, with a stand-in there: what is checked of an
/// event with an unknown key, so that its other faults are found and its reference's fault is not reported twice.
pub(crate) fn with_stand_in(event: &Event) -> Event {
    let mut event = event.clone();
    match &mut event {
        Event::Message(message) => message.reply_to = None,
        Event::Edit(edit) => edit.replaces = STAND_IN.to_owned(),
        Event::Redaction(redaction) => redaction.redacts = STAND_IN.to_owned(),
        Event::Reaction(reaction) => reaction.reacts_to = STAND_IN.to_owned(),
        Event::PollAnswer(answer) => (answer.poll, answer.option) = (STAND_IN.to_owned(), STAND_IN.to_owned()),
        _ => {}
    }
    event
}

/// What [`UnknownSourceKeyPolicy::Drop`](crate::UnknownSourceKeyPolicy::Drop) writes of `event`, whose reference by source key
/// [`SourceKeys::resolve`] found unknown: a message without its `reply_to`, or nothing.
pub(crate) fn without_unknown_reference(event: Event) -> Option<Event> {
    match event {
        Event::Message(mut message) => {
            message.reply_to = None;
            Some(message.into())
        }
        _ => None,
    }
}

/// The source key `event` names its target by: a reply's, an edit's, a redaction's or a reaction's, or a poll answer's poll
/// key. An option key is its poll's, not a source key, so it is not one of them.
pub(crate) fn named_source(event: &Event) -> Option<&str> {
    match event {
        Event::Message(message) => message.reply_to_source.as_deref(),
        Event::Edit(edit) => edit.replaces_source.as_deref(),
        Event::Redaction(redaction) => redaction.redacts_source.as_deref(),
        Event::Reaction(reaction) => reaction.reacts_to_source.as_deref(),
        Event::PollAnswer(answer) => answer.of_source.as_ref().map(|(poll, _)| poll.as_str()),
        _ => None,
    }
}

/// The first option key a keyed poll gives a second time.
fn repeated_option_key(event: &Event) -> Option<String> {
    let Event::Poll(poll) = event else { return None };
    let mut seen = HashSet::new();
    poll.option_keys.iter().find(|key| !seen.insert(*key)).cloned()
}

/// The source key of a message, file, poll or reaction.
pub(crate) fn source(event: &Event) -> Option<&str> {
    match event {
        Event::Message(message) => message.source.as_deref(),
        Event::File(file) => file.source.as_deref(),
        Event::Poll(poll) => poll.source.as_deref(),
        Event::Reaction(reaction) => reaction.source.as_deref(),
        _ => None,
    }
}

/// The id of a message, file, poll or reaction.
fn id(event: &Event) -> Option<&str> {
    match event {
        Event::Message(message) => message.id.as_deref(),
        Event::File(file) => file.id.as_deref(),
        Event::Poll(poll) => Some(&poll.id),
        Event::Reaction(reaction) => reaction.id.as_deref(),
        _ => None,
    }
}
