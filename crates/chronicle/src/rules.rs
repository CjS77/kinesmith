//! The rules of chronicle §1.2 that span lines but don't follow references: time order, unique ids, and who and where.

use std::collections::BTreeMap;

use crate::{ChronicleFault, ConversationId, Event, EventId, Header};

/// Applies the rules to the events that parsed, whatever else in the file failed. Time order and unique ids need only the
/// events; who and where need the header, so they run only when it parsed, after a left-out `conversation` is filled in with
/// the header's only one. Returns the events and the faults found, in no particular order.
pub(crate) fn check(header: Option<&Header>, mut events: Vec<(usize, Event)>) -> (Vec<(usize, Event)>, Vec<ChronicleFault>) {
    if let Some(header) = header {
        fill_left_out_conversation(header, &mut events);
    }
    let header_faults = header.map(|header| who_and_where(header, &events)).unwrap_or_default();
    let faults = [time_order(&events), unique_ids(&events), header_faults].concat();
    (events, faults)
}

/// An event that leaves out its conversation belongs to the header's only one, when there is only one.
fn fill_left_out_conversation(header: &Header, events: &mut [(usize, Event)]) {
    let Some(only) = only_conversation(header) else {
        return;
    };
    events
        .iter_mut()
        .filter_map(|(_, event)| event.kind.conversation_mut())
        .filter(|conversation| conversation.is_none())
        .for_each(|conversation| *conversation = Some(only.clone()));
}

fn only_conversation(header: &Header) -> Option<&ConversationId> {
    let conversations = header.conversations();
    conversations.keys().next().filter(|_| conversations.len() == 1)
}

/// An event's `t` is never less than the `t` of the line before it.
fn time_order(events: &[(usize, Event)]) -> Vec<ChronicleFault> {
    events
        .windows(2)
        .filter_map(|pair| match pair {
            [(_, before), (line, event)] if event.t < before.t => Some(ChronicleFault::new(
                *line,
                format!(
                    "`t` is {}, but the line before is at {}: lines must be in time order",
                    event.t, before.t
                ),
            )),
            _ => None,
        })
        .collect()
}

/// Each id is used once in the file; every later use is a fault naming the line of the first.
fn unique_ids(events: &[(usize, Event)]) -> Vec<ChronicleFault> {
    let first_lines: BTreeMap<_, _> = ids(events).rev().map(|(line, id)| (id, line)).collect();
    ids(events)
        .filter_map(|(line, id)| {
            let first = first_lines[id];
            (first != line).then(|| ChronicleFault::new(line, format!("the id `{}` is already used on line {first}", id.as_str())))
        })
        .collect()
}

fn ids(events: &[(usize, Event)]) -> impl DoubleEndedIterator<Item = (usize, &EventId)> {
    events.iter().filter_map(|(line, event)| event.kind.id().map(|id| (*line, id)))
}

/// `actor` names an actor in the header, and `conversation` names a conversation in the header.
fn who_and_where(header: &Header, events: &[(usize, Event)]) -> Vec<ChronicleFault> {
    events
        .iter()
        .flat_map(|(line, event)| {
            unknown_actor(header, *line, event)
                .into_iter()
                .chain(unknown_conversation(header, *line, event))
        })
        .collect()
}

fn unknown_actor(header: &Header, line: usize, event: &Event) -> Option<ChronicleFault> {
    let actor = event.kind.actor()?;
    (!header.actors().contains_key(actor))
        .then(|| ChronicleFault::new(line, format!("`actor` `{}` is not one of the header's actors", actor.as_str())))
}

/// A conversation not in the header, or one left out when the header has more than one to choose from.
fn unknown_conversation(header: &Header, line: usize, event: &Event) -> Option<ChronicleFault> {
    let conversations = header.conversations();
    match event.kind.conversation()? {
        Some(conversation) if conversations.contains_key(conversation) => None,
        Some(conversation) => Some(ChronicleFault::new(
            line,
            format!(
                "`conversation` `{}` is not one of the header's conversations",
                conversation.as_str()
            ),
        )),
        None => Some(ChronicleFault::new(
            line,
            format!(
                "`conversation` is left out, but the header has {} conversations, so the line must name one",
                conversations.len()
            ),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_CONVERSATION: &str = r#"{"kinesmith": 1, "title": "T", "started": "2026-12-14T09:12:03Z", "actors": {"ana": {"name": "Ana"}},
        "conversations": {"hq": {"title": "HQ"}}}"#;
    const MARKER: &str = r#"{"t": 0, "kind": "marker", "id": "m0"}"#;
    const MESSAGE: &str = r#"{"t": 1, "kind": "message", "actor": "ana", "text": "Hi"}"#;

    fn two_conversations() -> String {
        ONE_CONVERSATION.replace(
            r#"{"hq": {"title": "HQ"}}"#,
            r#"{"hq": {"title": "HQ"}, "mail": {"title": "Mail"}}"#,
        )
    }

    /// Checks a test chronicle of a header and event lines, numbering the events from line 2. Fails with the faults, sorted by
    /// line, when there are any.
    fn check_lines(header: &str, lines: &[&str]) -> Result<Vec<(usize, Event)>, Vec<ChronicleFault>> {
        let header = Header::parse(&header.replace('\n', "")).unwrap();
        let (events, mut faults) = check(Some(&header), events(lines));
        faults.sort_by_key(|f| f.line);
        if faults.is_empty() { Ok(events) } else { Err(faults) }
    }

    fn events(lines: &[&str]) -> Vec<(usize, Event)> {
        (2..)
            .zip(lines)
            .map(|(line, text)| (line, Event::parse(line, text).unwrap()))
            .collect()
    }

    fn faults(header: &str, lines: &[&str]) -> Vec<ChronicleFault> {
        check_lines(header, lines).expect_err("the chronicle was accepted")
    }

    fn assert_one_fault(faults: &[ChronicleFault], line: usize, expected: &str) {
        match faults {
            [fault] => assert!(fault.line == line && fault.message.contains(expected), "{fault}"),
            _ => panic!("{faults:?}"),
        }
    }

    #[test]
    fn accepts_events_at_the_same_time() {
        assert!(check_lines(ONE_CONVERSATION, &[MARKER, &MESSAGE.replace(r#""t": 1"#, r#""t": 0"#)]).is_ok());
    }

    #[test]
    fn refuses_a_line_that_goes_back_in_time() {
        let earlier = MESSAGE.replace(r#""t": 1"#, r#""t": 0.5"#);
        let faults = faults(ONE_CONVERSATION, &[MARKER, &MESSAGE.replace(r#""t": 1"#, r#""t": 5"#), &earlier]);
        assert_one_fault(&faults, 4, "`t` is 0.5, but the line before is at 5");
    }

    #[test]
    fn refuses_a_reused_id_on_each_later_use_naming_the_first() {
        let reused = MESSAGE.replacen('{', r#"{"id": "m0", "#, 1);
        let faults = faults(ONE_CONVERSATION, &[MARKER, MESSAGE, &reused, &reused]);
        assert_eq!(faults.iter().map(|f| f.line).collect::<Vec<_>>(), [4, 5]);
        assert!(
            faults.iter().all(|f| f.message == "the id `m0` is already used on line 2"),
            "{faults:?}"
        );
    }

    #[test]
    fn refuses_an_actor_not_in_the_header() {
        let faults = faults(ONE_CONVERSATION, &[MARKER, &MESSAGE.replace("ana", "bob")]);
        assert_one_fault(&faults, 3, "`actor` `bob` is not one of the header's actors");
    }

    #[test]
    fn refuses_a_conversation_not_in_the_header() {
        let faults = faults(
            ONE_CONVERSATION,
            &[MARKER, &MESSAGE.replacen('{', r#"{"conversation": "mail", "#, 1)],
        );
        assert_one_fault(&faults, 3, "`conversation` `mail` is not one of the header's conversations");
    }

    #[test]
    fn refuses_a_left_out_conversation_when_the_header_has_two() {
        let faults = faults(&two_conversations(), &[MARKER, MESSAGE]);
        assert_one_fault(&faults, 3, "`conversation` is left out, but the header has 2 conversations");
    }

    #[test]
    fn accepts_a_named_conversation_when_the_header_has_two() {
        assert!(
            check_lines(
                &two_conversations(),
                &[MARKER, &MESSAGE.replacen('{', r#"{"conversation": "mail", "#, 1)]
            )
            .is_ok()
        );
    }

    #[test]
    fn fills_in_the_only_conversation_where_it_is_left_out() {
        let answer = r#"{"t": 2, "kind": "poll_answer", "actor": "ana", "poll": "p1", "option": "Yes"}"#;
        let events = check_lines(ONE_CONVERSATION, &[MARKER, MESSAGE, answer]).unwrap();
        let conversations: Vec<_> = events
            .iter()
            .map(|(_, event)| event.kind.conversation().map(|c| c.as_ref().map(ConversationId::as_str)))
            .collect();
        assert_eq!(conversations, [None, Some(Some("hq")), None]);
    }

    #[test]
    fn reports_faults_from_every_rule_sorted_by_line() {
        let lines = [
            MARKER,
            &MESSAGE.replace("ana", "bob"),
            &MESSAGE.replace(r#""t": 1"#, r#""t": 0"#),
            MARKER,
        ];
        let faults = faults(ONE_CONVERSATION, &lines);
        assert_eq!(faults.iter().map(|f| f.line).collect::<Vec<_>>(), [3, 4, 5]);
    }
}
