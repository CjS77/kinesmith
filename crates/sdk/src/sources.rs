//! Source keys: the recorder's names for events in the source system, mapped to the ids the streamer wrote those events with.
//!
//! A source key never reaches the chronicle (chronicle §1.4), not even in a fault's message, since a placeholder's label is
//! its faults' messages.

use std::collections::HashMap;

use kinesmith_chronicle::ChronicleFault;

use crate::{Edit, Event, Message, PollAnswer, Redaction};

/// The source keys of the events written so far, and the option keys of the keyed polls among them.
#[derive(Debug, Default)]
pub(crate) struct SourceKeys {
    /// Source key to the id of the event written with it.
    ids: HashMap<String, String>,
    /// A keyed poll's id to its options, option key to label.
    options: HashMap<String, HashMap<String, String>>,
}

impl SourceKeys {
    /// `event`'s source key, if an event written earlier already has it.
    pub(crate) fn reused<'a>(&self, event: &'a Event) -> Option<&'a str> {
        source(event).filter(|key| self.ids.contains_key(*key))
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
            self.options.insert(poll.id.clone(), options);
        }
    }

    /// Resolves an answer's poll key to the poll's id and its option key to the option's label.
    fn resolve_answer(&self, line: usize, answer: &mut PollAnswer) -> Vec<ChronicleFault> {
        let Some((poll_key, option_key)) = &answer.of_source else {
            return Vec::new();
        };
        let (poll, poll_fault) = self.id_of(line, "poll", poll_key);
        let (option, option_fault) = match poll_fault {
            Some(_) => (String::new(), None),
            None => self.label_of(line, &poll, option_key),
        };
        (answer.poll, answer.option) = (poll, option);
        poll_fault.into_iter().chain(option_fault).collect()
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

/// The source key of a message, file or poll.
fn source(event: &Event) -> Option<&str> {
    match event {
        Event::Message(message) => message.source.as_deref(),
        Event::File(file) => file.source.as_deref(),
        Event::Poll(poll) => poll.source.as_deref(),
        _ => None,
    }
}

/// The id of a message, file or poll.
fn id(event: &Event) -> Option<&str> {
    match event {
        Event::Message(message) => message.id.as_deref(),
        Event::File(file) => file.id.as_deref(),
        Event::Poll(poll) => Some(&poll.id),
        _ => None,
    }
}
