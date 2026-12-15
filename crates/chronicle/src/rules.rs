//! The rules of chronicle §1.2 and §1.3 that span lines: time order, unique ids, who and where, and references.

use std::collections::BTreeMap;

use crate::{ChronicleFault, ConversationId, Edit, Event, EventId, EventKind, File, Header, Message, PollAnswer, Redaction};

/// Applies the rules to the events that parsed, whatever else in the file failed. Time order and unique ids need only the
/// events; who and where need the header, so they run only when it parsed, after a left-out `conversation` is filled in with
/// the header's only one. Returns the events and the faults found, in no particular order.
pub(crate) fn check(header: Option<&Header>, mut events: Vec<(usize, Event)>) -> (Vec<(usize, Event)>, Vec<ChronicleFault>) {
    if let Some(header) = header {
        fill_left_out_conversation(header, &mut events);
    }
    let header_faults = header.map(|header| who_and_where(header, &events)).unwrap_or_default();
    let index = id_index(&events);
    let faults = [
        time_order(&events),
        unique_ids(&index, &events),
        references(&index, &events),
        header_faults,
    ]
    .concat();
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

/// Each id's first use, with its line. A later use of the same id is a fault of its own and is not in the index.
type IdIndex<'a> = BTreeMap<&'a EventId, &'a (usize, Event)>;

fn id_index(events: &[(usize, Event)]) -> IdIndex<'_> {
    events
        .iter()
        .rev()
        .filter_map(|entry| entry.1.kind.id().map(|id| (id, entry)))
        .collect()
}

/// Each id is used once in the file; every later use is a fault naming the line of the first.
fn unique_ids(index: &IdIndex, events: &[(usize, Event)]) -> Vec<ChronicleFault> {
    ids(events)
        .filter_map(|(line, id)| {
            let first = index[id].0;
            (first != line).then(|| ChronicleFault::new(line, format!("the id `{}` is already used on line {first}", id.as_str())))
        })
        .collect()
}

fn ids(events: &[(usize, Event)]) -> impl Iterator<Item = (usize, &EventId)> {
    events.iter().filter_map(|(line, event)| event.kind.id().map(|id| (*line, id)))
}

/// A reference on a line: the field it is in, the id it names, and the kinds of line it may name.
struct Reference<'a> {
    field: &'static str,
    id: &'a EventId,
    kinds: &'static [&'static str],
}

const A_MESSAGE: &[&str] = &["message"];

/// The line's reference, for the kinds that have one.
fn reference(kind: &EventKind) -> Option<Reference<'_>> {
    let (field, id, kinds): (_, _, &'static [&'static str]) = match kind {
        EventKind::Message(Message { reply_to: Some(id), .. }) => ("reply_to", id, A_MESSAGE),
        EventKind::Edit(Edit { replaces, .. }) => ("replaces", replaces, A_MESSAGE),
        EventKind::File(File { attached_to: Some(id), .. }) => ("attached_to", id, A_MESSAGE),
        EventKind::Redaction(Redaction { redacts, .. }) => ("redacts", redacts, &["message", "file", "poll"]),
        EventKind::PollAnswer(PollAnswer { poll, .. }) => ("poll", poll, &["poll"]),
        _ => return None,
    };
    Some(Reference { field, id, kinds })
}

/// Each reference names an earlier line of a kind it may name, and a poll answer's `option` is one of its poll's options.
/// An edit naming an earlier edit is refused as the wrong kind: an edit always names the first message.
fn references(index: &IdIndex, events: &[(usize, Event)]) -> Vec<ChronicleFault> {
    events
        .iter()
        .filter_map(|(line, event)| {
            let reference = reference(&event.kind)?;
            named_event(index, *line, &reference)
                .and_then(|named| unknown_option(*line, &event.kind, named))
                .err()
        })
        .collect()
}

/// The event a reference names, or the fault when it names no line, a line that is not earlier, or a line of the wrong kind.
fn named_event<'a>(index: &IdIndex<'a>, line: usize, reference: &Reference) -> Result<&'a Event, ChronicleFault> {
    let Reference { field, id, kinds } = reference;
    let fault = |problem: String| ChronicleFault::new(line, format!("`{field}` `{}` {problem}", id.as_str()));
    let (named_line, named) = index.get(id).ok_or_else(|| fault("names no line".to_string()))?;
    let kind = named.kind.name();
    if *named_line >= line {
        Err(fault(format!("names line {named_line}, but a reference must name an earlier line")))
    } else if !kinds.contains(&kind) {
        Err(fault(format!(
            "names line {named_line}, whose kind is `{kind}`, but it must name a {}",
            either(kinds)
        )))
    } else {
        Ok(named)
    }
}

/// Lists kinds the way a sentence does: `a`, `b` or `c`.
fn either(kinds: &[&str]) -> String {
    let quoted: Vec<_> = kinds.iter().map(|kind| format!("`{kind}`")).collect();
    match quoted.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} or {last}", rest.join(", ")),
        None => String::new(),
    }
}

/// A poll answer's `option` is one of its poll's options, word for word.
fn unknown_option(line: usize, kind: &EventKind, named: &Event) -> Result<(), ChronicleFault> {
    match (kind, &named.kind) {
        (EventKind::PollAnswer(answer), EventKind::Poll(poll)) if !poll.options().contains(&answer.option) => Err(ChronicleFault::new(
            line,
            format!("`option` `{}` is not one of poll `{}`'s options", answer.option, poll.id().as_str()),
        )),
        _ => Ok(()),
    }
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
    const POLL: &str = r#"{"t": 2, "kind": "poll", "id": "p1", "actor": "ana", "question": "Q?", "options": ["Yes", "No"]}"#;
    const ANSWER: &str = r#"{"t": 3, "kind": "poll_answer", "actor": "ana", "poll": "p1", "option": "Yes"}"#;

    /// A line of each kind with a reference, naming `ID`, with the kind of line each may name.
    const REFERRING: [(&str, &str, &str); 5] = [
        (
            "reply_to",
            r#"{"t": 1, "kind": "message", "actor": "ana", "text": "Hi", "reply_to": "ID"}"#,
            "message",
        ),
        (
            "replaces",
            r#"{"t": 1, "kind": "edit", "replaces": "ID", "text": "Hello"}"#,
            "message",
        ),
        (
            "attached_to",
            r#"{"t": 1, "kind": "file", "actor": "ana", "path": "assets/a.pdf", "mime": "application/pdf", "attached_to": "ID"}"#,
            "message",
        ),
        ("redacts", r#"{"t": 1, "kind": "redaction", "redacts": "ID"}"#, "message"),
        (
            "poll",
            r#"{"t": 1, "kind": "poll_answer", "actor": "ana", "poll": "ID", "option": "Yes"}"#,
            "poll",
        ),
    ];

    /// A line of `kind` with the id `x`, at `t` 2.
    fn named(kind: &str) -> String {
        match kind {
            "poll" => POLL.replace("p1", "x"),
            _ => MESSAGE.replace(r#""t": 1"#, r#""t": 2"#).replacen('{', r#"{"id": "x", "#, 1),
        }
    }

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
        let events = check_lines(ONE_CONVERSATION, &[MARKER, MESSAGE, POLL, ANSWER]).unwrap();
        let conversations: Vec<_> = events
            .iter()
            .map(|(_, event)| event.kind.conversation().map(|c| c.as_ref().map(ConversationId::as_str)))
            .collect();
        assert_eq!(conversations, [None, Some(Some("hq")), Some(Some("hq")), None]);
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

    #[test]
    fn accepts_each_reference_to_an_earlier_line_of_its_kind() {
        REFERRING.iter().for_each(|(field, referring, kind)| {
            let referring = referring.replace("ID", "x").replace(r#""t": 1"#, r#""t": 3"#);
            assert!(
                check_lines(ONE_CONVERSATION, &[MARKER, &named(kind), &referring]).is_ok(),
                "{field}"
            );
        });
    }

    #[test]
    fn refuses_each_reference_that_names_no_line() {
        REFERRING.iter().for_each(|(field, referring, _)| {
            let faults = faults(ONE_CONVERSATION, &[MARKER, &referring.replace("ID", "x")]);
            assert_one_fault(&faults, 3, &format!("`{field}` `x` names no line"));
        });
    }

    #[test]
    fn refuses_each_reference_that_names_a_later_line() {
        REFERRING.iter().for_each(|(field, referring, kind)| {
            let faults = faults(ONE_CONVERSATION, &[MARKER, &referring.replace("ID", "x"), &named(kind)]);
            assert_one_fault(
                &faults,
                3,
                &format!("`{field}` `x` names line 4, but a reference must name an earlier line"),
            );
        });
    }

    #[test]
    fn refuses_each_reference_that_names_the_wrong_kind() {
        REFERRING.iter().for_each(|(field, referring, _)| {
            let faults = faults(ONE_CONVERSATION, &[MARKER, &referring.replace("ID", "m0")]);
            assert_one_fault(&faults, 3, &format!("`{field}` `m0` names line 2, whose kind is `marker`"));
        });
    }

    #[test]
    fn says_which_kinds_a_reference_may_name() {
        let faults = faults(ONE_CONVERSATION, &[MARKER, &REFERRING[3].1.replace("ID", "m0")]);
        assert_one_fault(&faults, 3, "but it must name a `message`, `file` or `poll`");
    }

    #[test]
    fn redacts_may_name_a_file_or_a_poll() {
        let file = REFERRING[2].1.replace(r#""attached_to": "ID""#, r#""id": "f1""#);
        let lines = [
            MARKER,
            &file,
            POLL,
            r#"{"t": 3, "kind": "redaction", "redacts": "f1"}"#,
            r#"{"t": 3, "kind": "redaction", "redacts": "p1"}"#,
        ];
        assert!(check_lines(ONE_CONVERSATION, &lines).is_ok());
    }

    #[test]
    fn refuses_an_edit_that_names_an_earlier_edit() {
        let message = MESSAGE.replacen('{', r#"{"id": "m1", "#, 1);
        let edit = r#"{"t": 2, "kind": "edit", "id": "e1", "replaces": "m1", "text": "Hello"}"#;
        let faults = faults(
            ONE_CONVERSATION,
            &[
                MARKER,
                &message,
                edit,
                &edit.replace(r#""e1", "replaces": "m1""#, r#""e2", "replaces": "e1""#),
            ],
        );
        assert_one_fault(
            &faults,
            5,
            "`replaces` `e1` names line 4, whose kind is `edit`, but it must name a `message`",
        );
    }

    #[test]
    fn refuses_a_poll_answer_with_an_option_its_poll_does_not_have() {
        let faults = faults(ONE_CONVERSATION, &[MARKER, POLL, &ANSWER.replace("Yes", "yes")]);
        assert_one_fault(&faults, 4, "`option` `yes` is not one of poll `p1`'s options");
    }
}
