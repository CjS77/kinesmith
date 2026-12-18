//! Every line of a chronicle after the header: something that happened at a chronicle time (chronicle §1.2, §1.3).

use std::collections::HashSet;

use serde::Deserialize;

use crate::{ActorId, ChronicleFault, ChronicleTime, ConversationId, EventId, fault::without_position};

/// One event line, valid by construction.
///
/// `conversation` is optional on every kind that takes one: whether it may be left out depends on the header. In a loaded
/// `Chronicle` it is always set, to the header's only conversation where the line left it out.
/// `flatten` lets unknown fields through this struct, but each kind's struct denies them.
#[derive(Debug, Deserialize)]
pub struct Event {
    pub t: ChronicleTime,
    #[serde(flatten)]
    pub kind: EventKind,
}

/// What sort of event a line is, with the fields that kind takes and no others.
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EventKind {
    Marker(Marker),
    Message(Message),
    Edit(Edit),
    Redaction(Redaction),
    Typing(Typing),
    Poll(Poll),
    PollAnswer(PollAnswer),
    Reaction(Reaction),
    File(File),
    ToolCall(ToolCall),
    Terminal(Terminal),
}

/// A point in the chronicle that draws nothing and belongs to no conversation.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Marker {
    pub id: EventId,
    pub label: Option<String>,
}

/// Something an actor says in a conversation. `text` is Markdown, kept exactly as written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Message {
    pub id: Option<EventId>,
    pub actor: ActorId,
    pub conversation: Option<ConversationId>,
    pub text: String,
    pub subject: Option<String>,
    pub reply_to: Option<EventId>,
}

/// A new whole text for the first message, named in `replaces`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    pub id: Option<EventId>,
    pub replaces: EventId,
    pub text: String,
}

/// Removes the message, file, poll or reaction named in `redacts`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Redaction {
    pub id: Option<EventId>,
    pub redacts: EventId,
}

/// An actor starts (`on`) or stops typing.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Typing {
    pub id: Option<EventId>,
    pub actor: ActorId,
    pub conversation: Option<ConversationId>,
    pub on: bool,
}

/// A question put to a conversation, with two or more different options.
#[derive(Debug, Deserialize)]
#[serde(try_from = "RawPoll")]
pub struct Poll {
    id: EventId,
    actor: ActorId,
    conversation: Option<ConversationId>,
    question: String,
    options: Vec<String>,
}

/// An actor's answer to a poll. It has no conversation of its own: it is in its poll's.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PollAnswer {
    pub id: Option<EventId>,
    pub actor: ActorId,
    pub poll: EventId,
    pub option: String,
}

/// An actor's `emoji` on the message, file or poll named in `reacts_to`. It has no conversation of its own: it is in its target's.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reaction {
    pub id: Option<EventId>,
    pub actor: ActorId,
    pub reacts_to: EventId,
    pub emoji: String,
}

/// A file put into a conversation, standing alone or belonging to the message named in `attached_to`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    pub id: Option<EventId>,
    pub actor: ActorId,
    pub conversation: Option<ConversationId>,
    pub path: String,
    pub mime: String,
    pub name: Option<String>,
    pub attached_to: Option<EventId>,
}

/// A tool an actor ran. The event's `t` is when it returned; `duration_s` is how long it ran.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolCall {
    pub id: Option<EventId>,
    pub actor: ActorId,
    pub conversation: Option<ConversationId>,
    pub tool: String,
    pub summary: String,
    pub ok: bool,
    pub duration_s: Option<f64>,
}

/// A terminal session, recorded as an asciicast at `path`. The event's `t` is when the session began.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Terminal {
    pub id: Option<EventId>,
    pub actor: ActorId,
    pub conversation: Option<ConversationId>,
    pub path: String,
}

impl Event {
    /// Reads one event line into an event, or the fault that stops it.
    pub fn parse(line: usize, text: &str) -> Result<Self, ChronicleFault> {
        serde_json::from_str(text).map_err(|e| ChronicleFault::new(line, without_position(&e)))
    }
}

impl EventKind {
    /// The kind's name, as a line writes it in `kind`.
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::Marker(_) => "marker",
            Self::Message(_) => "message",
            Self::Edit(_) => "edit",
            Self::Redaction(_) => "redaction",
            Self::Typing(_) => "typing",
            Self::Poll(_) => "poll",
            Self::PollAnswer(_) => "poll_answer",
            Self::Reaction(_) => "reaction",
            Self::File(_) => "file",
            Self::ToolCall(_) => "tool_call",
            Self::Terminal(_) => "terminal",
        }
    }

    /// The event's id, when it has one.
    pub fn id(&self) -> Option<&EventId> {
        match self {
            Self::Marker(marker) => Some(&marker.id),
            Self::Poll(poll) => Some(&poll.id),
            Self::Message(Message { id, .. })
            | Self::Edit(Edit { id, .. })
            | Self::Redaction(Redaction { id, .. })
            | Self::Typing(Typing { id, .. })
            | Self::PollAnswer(PollAnswer { id, .. })
            | Self::Reaction(Reaction { id, .. })
            | Self::File(File { id, .. })
            | Self::ToolCall(ToolCall { id, .. })
            | Self::Terminal(Terminal { id, .. }) => id.as_ref(),
        }
    }

    /// Who did it, for the kinds that have an `actor`.
    pub(crate) fn actor(&self) -> Option<&ActorId> {
        match self {
            Self::Marker(_) | Self::Edit(_) | Self::Redaction(_) => None,
            Self::Poll(poll) => Some(&poll.actor),
            Self::Message(Message { actor, .. })
            | Self::Typing(Typing { actor, .. })
            | Self::PollAnswer(PollAnswer { actor, .. })
            | Self::Reaction(Reaction { actor, .. })
            | Self::File(File { actor, .. })
            | Self::ToolCall(ToolCall { actor, .. })
            | Self::Terminal(Terminal { actor, .. }) => Some(actor),
        }
    }

    /// The `conversation` field: `None` for a kind that belongs to no conversation, `Some(None)` for one whose line left it out.
    pub(crate) fn conversation(&self) -> Option<&Option<ConversationId>> {
        match self {
            Self::Marker(_) | Self::Edit(_) | Self::Redaction(_) | Self::PollAnswer(_) | Self::Reaction(_) => None,
            Self::Message(Message { conversation, .. })
            | Self::Typing(Typing { conversation, .. })
            | Self::Poll(Poll { conversation, .. })
            | Self::File(File { conversation, .. })
            | Self::ToolCall(ToolCall { conversation, .. })
            | Self::Terminal(Terminal { conversation, .. }) => Some(conversation),
        }
    }

    /// The `conversation` field to fill in, for the kinds that belong to a conversation.
    pub(crate) fn conversation_mut(&mut self) -> Option<&mut Option<ConversationId>> {
        match self {
            Self::Marker(_) | Self::Edit(_) | Self::Redaction(_) | Self::PollAnswer(_) | Self::Reaction(_) => None,
            Self::Message(Message { conversation, .. })
            | Self::Typing(Typing { conversation, .. })
            | Self::Poll(Poll { conversation, .. })
            | Self::File(File { conversation, .. })
            | Self::ToolCall(ToolCall { conversation, .. })
            | Self::Terminal(Terminal { conversation, .. }) => Some(conversation),
        }
    }
}

impl Poll {
    pub fn id(&self) -> &EventId {
        &self.id
    }

    pub fn actor(&self) -> &ActorId {
        &self.actor
    }

    pub fn conversation(&self) -> Option<&ConversationId> {
        self.conversation.as_ref()
    }

    pub fn question(&self) -> &str {
        &self.question
    }

    pub fn options(&self) -> &[String] {
        &self.options
    }
}

/// A poll as written, before its options are checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPoll {
    id: EventId,
    actor: ActorId,
    conversation: Option<ConversationId>,
    question: String,
    options: Vec<String>,
}

impl TryFrom<RawPoll> for Poll {
    type Error = String;

    fn try_from(raw: RawPoll) -> Result<Self, Self::Error> {
        check_options(&raw.options)?;
        Ok(Self {
            id: raw.id,
            actor: raw.actor,
            conversation: raw.conversation,
            question: raw.question,
            options: raw.options,
        })
    }
}

fn check_options(options: &[String]) -> Result<(), String> {
    if options.len() < 2 {
        return Err("`options` needs two or more entries".to_string());
    }
    let mut seen = HashSet::new();
    options
        .iter()
        .find(|option| !seen.insert(*option))
        .map_or(Ok(()), |option| Err(format!("`options` lists `{option}` more than once")))
}

#[cfg(test)]
mod tests {
    use super::*;

    const UA_1: &str = include_str!("../../../examples/ua-1-report/ua-1.chronicle.jsonl");
    const UA_5: &str = include_str!("../../../examples/ua-5-meeting/ua-5.chronicle.jsonl");

    /// One valid line of each kind, giving every field the kind takes.
    const EACH_KIND: [&str; 11] = [
        r#"{"t": 0, "kind": "marker", "id": "part-1", "label": "Start"}"#,
        r#"{"t": 1, "kind": "message", "id": "m1", "actor": "ana", "conversation": "hq", "text": "Hi", "subject": "S", "reply_to": "m0"}"#,
        r#"{"t": 2, "kind": "edit", "id": "e1", "replaces": "m1", "text": "Hello"}"#,
        r#"{"t": 3, "kind": "redaction", "id": "r1", "redacts": "m1"}"#,
        r#"{"t": 4, "kind": "typing", "id": "y1", "actor": "naomi", "conversation": "hq", "on": true}"#,
        r#"{"t": 5, "kind": "poll", "id": "p1", "actor": "naomi", "conversation": "hq", "question": "Q?", "options": ["Yes", "No"]}"#,
        r#"{"t": 6, "kind": "poll_answer", "id": "a1", "actor": "owner", "poll": "p1", "option": "Yes"}"#,
        r#"{"t": 6.5, "kind": "reaction", "id": "x1", "actor": "owner", "reacts_to": "m1", "emoji": "👀"}"#,
        r#"{"t": 7, "kind": "file", "id": "f1", "actor": "naomi", "conversation": "hq", "path": "assets/a.pdf", "mime": "application/pdf",
            "name": "a.pdf", "attached_to": "m1"}"#,
        r#"{"t": 8, "kind": "tool_call", "id": "c1", "actor": "naomi", "conversation": "hq", "tool": "shell", "summary": "ls", "ok": true,
            "duration_s": 0.5}"#,
        r#"{"t": 9, "kind": "terminal", "id": "s1", "actor": "naomi", "conversation": "hq", "path": "assets/s.cast"}"#,
    ];

    const POLL: &str = r#"{"t": 5, "kind": "poll", "id": "p1", "actor": "naomi", "question": "Q?", "options": ["Yes", "No"]}"#;

    fn refusal(text: &str) -> ChronicleFault {
        Event::parse(7, text).expect_err("the event was accepted")
    }

    fn assert_refused(text: &str, expected: &str) {
        let fault = refusal(text);
        assert!(fault.message.contains(expected), "{fault}");
    }

    fn parses_every_event_line(chronicle: &str) {
        chronicle.lines().enumerate().skip(1).for_each(|(index, text)| {
            Event::parse(index + 1, text).unwrap_or_else(|fault| panic!("{fault}"));
        });
    }

    #[test]
    fn parses_every_event_line_of_ua_1() {
        parses_every_event_line(UA_1);
    }

    #[test]
    fn parses_every_event_line_of_ua_5() {
        parses_every_event_line(UA_5);
    }

    #[test]
    fn parses_each_kind_with_all_its_fields() {
        EACH_KIND.iter().for_each(|text| {
            Event::parse(1, text).unwrap_or_else(|fault| panic!("{fault}"));
        });
    }

    #[test]
    fn reads_t_and_the_kind_fields() {
        let event = Event::parse(1, EACH_KIND[9]).unwrap();
        assert_eq!(event.t.seconds(), 8.0);
        let EventKind::ToolCall(call) = event.kind else {
            panic!("{:?}", event.kind)
        };
        assert_eq!((call.tool.as_str(), call.ok, call.duration_s), ("shell", true, Some(0.5)));
    }

    #[test]
    fn keeps_text_exactly_as_written() {
        let event = Event::parse(1, r#"{"t": 1, "kind": "edit", "replaces": "m1", "text": "**a**\n\n<b>c</b>  "}"#).unwrap();
        let EventKind::Edit(edit) = event.kind else {
            panic!("{:?}", event.kind)
        };
        assert_eq!(edit.text, "**a**\n\n<b>c</b>  ");
    }

    #[test]
    fn id_is_optional_on_kinds_other_than_marker_and_poll() {
        [
            r#"{"t": 1, "kind": "message", "actor": "owner", "text": "Hi"}"#,
            r#"{"t": 2, "kind": "edit", "replaces": "m1", "text": "Hello"}"#,
            r#"{"t": 3, "kind": "redaction", "redacts": "m1"}"#,
            r#"{"t": 4, "kind": "typing", "actor": "naomi", "on": false}"#,
            r#"{"t": 6, "kind": "poll_answer", "actor": "owner", "poll": "p1", "option": "Yes"}"#,
            r#"{"t": 6.5, "kind": "reaction", "actor": "owner", "reacts_to": "m1", "emoji": "✅"}"#,
            r#"{"t": 7, "kind": "file", "actor": "naomi", "path": "assets/a.pdf", "mime": "application/pdf"}"#,
            r#"{"t": 8, "kind": "tool_call", "actor": "naomi", "tool": "shell", "summary": "ls", "ok": false}"#,
            r#"{"t": 9, "kind": "terminal", "actor": "naomi", "path": "assets/s.cast"}"#,
        ]
        .iter()
        .for_each(|text| {
            Event::parse(1, text).unwrap_or_else(|fault| panic!("{fault}"));
        });
    }

    #[test]
    fn a_fault_carries_its_line_number() {
        assert_eq!(refusal("{").line, 7);
        assert!(!refusal("{").message.contains("column"));
    }

    #[test]
    fn refuses_an_unknown_kind() {
        assert_refused(r#"{"t": 0, "kind": "sticker", "id": "x"}"#, "unknown variant `sticker`");
    }

    #[test]
    fn refuses_a_missing_kind() {
        assert_refused(r#"{"t": 0, "id": "x"}"#, "missing field `kind`");
    }

    #[test]
    fn refuses_an_unknown_field_on_each_kind() {
        EACH_KIND
            .iter()
            .map(|text| text.replacen('{', r#"{"colour": "red", "#, 1))
            .for_each(|text| assert_refused(&text, "unknown field `colour`"));
    }

    #[test]
    fn refuses_a_shared_field_the_kind_does_not_take() {
        [
            (EACH_KIND[0], "actor"),
            (EACH_KIND[0], "conversation"),
            (EACH_KIND[2], "actor"),
            (EACH_KIND[2], "conversation"),
            (EACH_KIND[3], "actor"),
            (EACH_KIND[6], "conversation"),
            (EACH_KIND[7], "conversation"),
        ]
        .iter()
        .for_each(|(text, field)| {
            assert_refused(
                &text.replacen('{', &format!(r#"{{"{field}": "hq", "#), 1),
                &format!("unknown field `{field}`"),
            )
        });
    }

    #[test]
    fn refuses_a_marker_with_no_id() {
        assert_refused(r#"{"t": 0, "kind": "marker", "label": "Start"}"#, "missing field `id`");
    }

    #[test]
    fn refuses_a_poll_with_no_id() {
        assert_refused(&POLL.replace(r#""id": "p1", "#, ""), "missing field `id`");
    }

    #[test]
    fn refuses_a_poll_with_only_one_option() {
        assert_refused(&POLL.replace(r#"["Yes", "No"]"#, r#"["Yes"]"#), "two or more");
    }

    #[test]
    fn refuses_a_poll_with_a_repeated_option() {
        assert_refused(&POLL.replace(r#"["Yes", "No"]"#, r#"["Yes", "No", "Yes"]"#), "`Yes` more than once");
    }

    #[test]
    fn refuses_a_missing_actor_where_the_kind_needs_one() {
        assert_refused(r#"{"t": 4, "kind": "typing", "on": true}"#, "missing field `actor`");
        assert_refused(
            r#"{"t": 6, "kind": "poll_answer", "poll": "p1", "option": "Yes"}"#,
            "missing field `actor`",
        );
        assert_refused(
            r#"{"t": 6, "kind": "reaction", "reacts_to": "m1", "emoji": "👀"}"#,
            "missing field `actor`",
        );
    }

    #[test]
    fn refuses_a_field_of_the_wrong_type() {
        assert_refused(
            r#"{"t": "4", "kind": "typing", "actor": "naomi", "on": true}"#,
            "invalid type: string \"4\", expected f64",
        );
        assert_refused(r#"{"t": 4, "kind": "typing", "actor": "naomi", "on": "yes"}"#, "invalid type");
        assert_refused(
            r#"{"t": 8, "kind": "tool_call", "actor": "n", "tool": "a", "summary": "b", "ok": 1}"#,
            "invalid type",
        );
    }

    #[test]
    fn refuses_a_missing_t() {
        assert_refused(r#"{"kind": "redaction", "redacts": "m1"}"#, "missing field `t`");
    }

    #[test]
    fn refuses_a_negative_t_on_its_line() {
        let fault = refusal(r#"{"t": -0.5, "kind": "redaction", "redacts": "m1"}"#);
        assert_eq!(fault.line, 7);
        assert!(fault.message.contains("zero or more, not -0.5"), "{fault}");
    }

    #[test]
    fn refuses_a_duplicate_t() {
        assert_refused(r#"{"t": 1, "t": 0, "kind": "redaction", "redacts": "m1"}"#, "duplicate field `t`");
    }

    #[test]
    fn refuses_a_duplicate_kind() {
        assert_refused(
            r#"{"t": 1, "kind": "typing", "kind": "redaction", "redacts": "m1"}"#,
            "duplicate field `kind`",
        );
    }

    #[test]
    fn refuses_a_duplicate_kind_field() {
        assert_refused(
            r#"{"t": 2, "kind": "edit", "replaces": "m1", "text": "secret", "text": "shown"}"#,
            "duplicate field `text`",
        );
        assert_refused(
            r#"{"t": 0, "kind": "marker", "id": "part-1", "id": "part-2"}"#,
            "duplicate field `id`",
        );
    }
}
