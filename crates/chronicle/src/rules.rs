//! The rules of chronicle §1.2 and §1.3 that span lines: time order, unique ids, who and where, and references. Each looks only
//! backward, so a [`ChronicleContext`] can apply them one event at a time.

use std::collections::BTreeMap;

use crate::{
    ChronicleFault, ChronicleTime, ConversationId, Edit, Event, EventId, EventKind, File, Header, Message, PollAnswer, Reaction, Redaction,
    asset::{asset_path, check_shape},
};

/// What the rules that span lines remember of the lines already read, so that one more event can be checked: the header when
/// it parsed, the `t` of the line before, and each id with its first line, its kind and, for a poll, its options. It keeps no
/// events.
///
/// Checking and remembering are separate steps: [`faults_in`](Self::faults_in) judges an event and changes nothing, and
/// [`admit`](Self::admit) remembers it. An event that is checked but never admitted leaves no trace.
#[derive(Debug)]
pub struct ChronicleContext {
    header: Option<Header>,
    last_t: Option<ChronicleTime>,
    named: BTreeMap<EventId, Named>,
}

/// What an id names: the line of its first use, that line's kind, and, when it is a poll, the poll's options.
#[derive(Debug)]
struct Named {
    line: usize,
    kind: &'static str,
    options: Vec<String>,
}

impl ChronicleContext {
    /// The context before the first event, after `header`, or after a header that did not parse. Without a header, `actor` and
    /// `conversation` are not checked.
    pub fn after(header: Option<&Header>) -> Self {
        Self {
            header: header.cloned(),
            last_t: None,
            named: BTreeMap::new(),
        }
    }

    /// Every fault in `event` on `line` that can be found without the disk. A left-out `conversation` is read as the header's
    /// only conversation when it has exactly one.
    pub fn faults_in(&self, line: usize, event: &Event) -> Vec<ChronicleFault> {
        self.faults_with(line, event, self.bad_reference(line, &event.kind))
    }

    /// Every fault [`faults_in`](Self::faults_in) finds but a bad reference, for a writer that has already found its event's
    /// reference faulty and reports that fault itself.
    pub fn faults_apart_from_references(&self, line: usize, event: &Event) -> Vec<ChronicleFault> {
        self.faults_with(line, event, None)
    }

    /// The faults in `event` on `line`, with `bad_reference` among them in its place.
    fn faults_with(&self, line: usize, event: &Event, bad_reference: Option<ChronicleFault>) -> Vec<ChronicleFault> {
        let who_and_where = self.header.iter().flat_map(|header| {
            unknown_actor(header, line, event)
                .into_iter()
                .chain(unknown_conversation(header, line, event))
        });
        self.out_of_time_order(line, event)
            .into_iter()
            .chain(self.reused_id(line, event))
            .chain(bad_reference)
            .chain(who_and_where)
            .chain(asset_path(event).and_then(|path| check_shape(line, path).err()))
            .collect()
    }

    /// Remembers `event` on `line` as the line before the next one. A left-out `conversation` is filled in with the header's
    /// only conversation, when it has exactly one. An id already in use keeps its first line.
    pub fn admit(&mut self, line: usize, event: &mut Event) {
        if let (Some(only), Some(conversation @ None)) = (self.header.as_ref().and_then(only_conversation), event.kind.conversation_mut()) {
            *conversation = Some(only.clone());
        }
        self.last_t = Some(event.t);
        if let Some(id) = event.kind.id() {
            self.named.entry(id.clone()).or_insert_with(|| Named::at(line, &event.kind));
        }
    }

    /// The `t` of the line before the next one: the last event admitted, if any.
    pub fn last_t(&self) -> Option<ChronicleTime> {
        self.last_t
    }

    /// An event's `t` is never less than the `t` of the line before it.
    fn out_of_time_order(&self, line: usize, event: &Event) -> Option<ChronicleFault> {
        let before = self.last_t.filter(|before| event.t < *before)?;
        Some(ChronicleFault::new(
            line,
            format!(
                "`t` is {}, but the line before is at {before}: lines must be in time order",
                event.t
            ),
        ))
    }

    /// Each id is used once in the file; a later use is a fault naming the line of the first.
    fn reused_id(&self, line: usize, event: &Event) -> Option<ChronicleFault> {
        let id = event.kind.id()?;
        let first = self.named.get(id)?.line;
        Some(ChronicleFault::new(
            line,
            format!("the id `{}` is already used on line {first}", id.as_str()),
        ))
    }

    /// A reference names an earlier line of a kind it may name, and a poll answer's `option` is one of its poll's options. An
    /// edit naming an earlier edit is refused as the wrong kind: an edit always names the first message.
    fn bad_reference(&self, line: usize, kind: &EventKind) -> Option<ChronicleFault> {
        let reference = reference(kind)?;
        self.named_line(line, &reference)
            .and_then(|named| unknown_option(line, kind, named))
            .err()
    }

    /// What a reference names, or the fault when it names no earlier line, or a line of the wrong kind.
    fn named_line(&self, line: usize, reference: &Reference) -> Result<&Named, ChronicleFault> {
        let Reference { field, id, kinds } = reference;
        let fault = |problem: String| ChronicleFault::new(line, format!("`{field}` `{}` {problem}", id.as_str()));
        let named = self.named.get(*id).ok_or_else(|| fault("names no line".to_string()))?;
        if kinds.contains(&named.kind) {
            Ok(named)
        } else {
            Err(fault(format!(
                "names line {}, whose kind is `{}`, but it must name a {}",
                named.line,
                named.kind,
                either(kinds)
            )))
        }
    }
}

impl Named {
    fn at(line: usize, kind: &EventKind) -> Self {
        let options = match kind {
            EventKind::Poll(poll) => poll.options().to_vec(),
            _ => Vec::new(),
        };
        Self {
            line,
            kind: kind.name(),
            options,
        }
    }
}

/// Applies the rules to the events that parsed, whatever else in the file failed, checking each event against the ones before
/// it and then admitting it. Returns the events, with a left-out `conversation` filled in where the header has only one, and
/// the faults found, in line order.
pub(crate) fn check(header: Option<&Header>, mut events: Vec<(usize, Event)>) -> (Vec<(usize, Event)>, Vec<ChronicleFault>) {
    let mut context = ChronicleContext::after(header);
    let faults = events
        .iter_mut()
        .flat_map(|(line, event)| {
            let faults = context.faults_in(*line, event);
            context.admit(*line, event);
            faults
        })
        .collect();
    (events, faults)
}

fn only_conversation(header: &Header) -> Option<&ConversationId> {
    let conversations = header.conversations();
    conversations.keys().next().filter(|_| conversations.len() == 1)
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
        EventKind::Redaction(Redaction { redacts, .. }) => ("redacts", redacts, &["message", "file", "poll", "reaction"]),
        EventKind::PollAnswer(PollAnswer { poll, .. }) => ("poll", poll, &["poll"]),
        EventKind::Reaction(Reaction { reacts_to, .. }) => ("reacts_to", reacts_to, &["message", "file", "poll"]),
        _ => return None,
    };
    Some(Reference { field, id, kinds })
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
fn unknown_option(line: usize, kind: &EventKind, named: &Named) -> Result<(), ChronicleFault> {
    match kind {
        EventKind::PollAnswer(answer) if !named.options.contains(&answer.option) => Err(ChronicleFault::new(
            line,
            format!(
                "`option` `{}` is not one of poll `{}`'s options",
                answer.option,
                answer.poll.as_str()
            ),
        )),
        _ => Ok(()),
    }
}

fn unknown_actor(header: &Header, line: usize, event: &Event) -> Option<ChronicleFault> {
    let actor = event.kind.actor()?;
    (!header.actors().contains_key(actor))
        .then(|| ChronicleFault::new(line, format!("`actor` `{}` is not one of the header's actors", actor.as_str())))
}

/// A conversation not in the header, or one left out when the header does not have exactly one to fill it with.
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
        None if conversations.len() == 1 => None,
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
    const REACTION: &str = r#"{"t": 1, "kind": "reaction", "id": "x1", "actor": "ana", "reacts_to": "ID", "emoji": "👀"}"#;

    /// A line of each kind with a reference, naming `ID`, with the kind of line each may name.
    const REFERRING: [(&str, &str, &str); 6] = [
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
        ("reacts_to", REACTION, "message"),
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
            assert_one_fault(&faults, 3, &format!("`{field}` `x` names no line"));
        });
    }

    #[test]
    fn refuses_a_reference_that_names_its_own_line() {
        let own = r#"{"t": 1, "kind": "message", "id": "x", "actor": "ana", "text": "Hi", "reply_to": "x"}"#;
        assert_one_fault(&faults(ONE_CONVERSATION, &[MARKER, own]), 3, "`reply_to` `x` names no line");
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
        assert_one_fault(&faults, 3, "but it must name a `message`, `file`, `poll` or `reaction`");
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
    fn reacts_to_may_name_a_file_or_a_poll_and_redacts_a_reaction() {
        let file = REFERRING[2].1.replace(r#""attached_to": "ID""#, r#""id": "f1""#);
        let lines = [
            MARKER,
            &file,
            POLL,
            &REACTION.replace("ID", "f1").replace(r#""t": 1"#, r#""t": 3"#),
            &REACTION.replace("ID", "p1").replace(r#""t": 1"#, r#""t": 3"#).replace("x1", "x2"),
            r#"{"t": 4, "kind": "redaction", "redacts": "x1"}"#,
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

    fn header(text: &str) -> Header {
        Header::parse(&text.replace('\n', "")).unwrap()
    }

    fn event(line: usize, text: &str) -> Event {
        Event::parse(line, text).unwrap()
    }

    /// A context that has admitted `lines`, numbered from line 2.
    fn admitted(header: &Header, lines: &[&str]) -> ChronicleContext {
        let mut context = ChronicleContext::after(Some(header));
        events(lines).iter_mut().for_each(|(line, event)| context.admit(*line, event));
        context
    }

    #[test]
    fn an_event_checked_but_not_admitted_leaves_no_trace() {
        let header = header(ONE_CONVERSATION);
        let context = admitted(&header, &[MARKER]);
        let late = MESSAGE.replace(r#""t": 1"#, r#""t": 9"#).replacen('{', r#"{"id": "m1", "#, 1);
        assert!(context.faults_in(3, &event(3, &late)).is_empty());
        let reuses_the_id = MESSAGE.replacen('{', r#"{"id": "m1", "#, 1);
        assert!(context.faults_in(3, &event(3, &reuses_the_id)).is_empty());
    }

    #[test]
    fn judges_time_order_against_the_last_admitted_event() {
        let context = admitted(&header(ONE_CONVERSATION), &[&MESSAGE.replace(r#""t": 1"#, r#""t": 5"#)]);
        let faults = context.faults_in(3, &event(3, MESSAGE));
        assert_one_fault(&faults, 3, "`t` is 1, but the line before is at 5");
    }

    #[test]
    fn a_left_out_conversation_is_accepted_with_one_conversation_and_filled_in_on_admit() {
        let mut context = ChronicleContext::after(Some(&header(ONE_CONVERSATION)));
        let mut message = event(2, MESSAGE);
        assert!(context.faults_in(2, &message).is_empty());
        context.admit(2, &mut message);
        let conversation = message.kind.conversation().and_then(Option::as_ref).map(ConversationId::as_str);
        assert_eq!(conversation, Some("hq"));
    }

    #[test]
    fn a_left_out_conversation_is_refused_with_two_conversations() {
        let context = ChronicleContext::after(Some(&header(&two_conversations())));
        let faults = context.faults_in(2, &event(2, MESSAGE));
        assert_one_fault(&faults, 2, "`conversation` is left out, but the header has 2 conversations");
    }

    #[test]
    fn checks_a_poll_answer_against_an_admitted_polls_options() {
        let context = admitted(&header(ONE_CONVERSATION), &[MARKER, POLL]);
        assert!(context.faults_in(4, &event(4, ANSWER)).is_empty());
        let faults = context.faults_in(4, &event(4, &ANSWER.replace("Yes", "Maybe")));
        assert_one_fault(&faults, 4, "`option` `Maybe` is not one of poll `p1`'s options");
    }

    #[test]
    fn faults_apart_from_references_skips_only_the_reference() {
        let context = admitted(&header(ONE_CONVERSATION), &[&MESSAGE.replace(r#""t": 1"#, r#""t": 5"#)]);
        let answer = ANSWER.replace("ana", "bob");
        assert_eq!(context.faults_in(3, &event(3, &answer)).len(), 3);
        let faults = context.faults_apart_from_references(3, &event(3, &answer));
        let messages: Vec<_> = faults.iter().map(|fault| fault.message.as_str()).collect();
        assert_eq!(messages.len(), 2, "{messages:?}");
        assert!(messages[0].starts_with("`t` is"), "{messages:?}");
        assert!(messages[1].starts_with("`actor` `bob`"), "{messages:?}");
    }

    #[test]
    fn reports_a_badly_shaped_asset_path() {
        let file = r#"{"t": 1, "kind": "file", "actor": "ana", "path": "/tmp/a.pdf", "mime": "application/pdf"}"#;
        let faults = ChronicleContext::after(None).faults_in(2, &event(2, file));
        assert_one_fault(&faults, 2, "the path \"/tmp/a.pdf\" must be relative, inside assets/");
    }
}
