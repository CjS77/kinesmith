//! The SDK's drafts of the eleven event kinds, and their serialisation to an event line (chronicle §1.3).
//!
//! A draft is not checked as it is built, and no id is made up for it: an event without an id is written without one, since
//! numbered ids would change from one recording to the next (chronicle §1.4). A recorder that wants them anyway asks the
//! streamer's `next_id` for one.
//!
//! Source keys, and references by source key, are fields the streamer reads and never writes: they are skipped when a draft is
//! serialised.

use serde::Serialize;

/// A draft of any event, so one function can take `impl Into<Event>`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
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

/// A named point in the chronicle, which storyboards anchor on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Marker {
    id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<String>,
}

/// Something an actor says in a conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Message {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) id: Option<String>,
    actor: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    conversation: Option<String>,
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) reply_to: Option<String>,
    #[serde(skip)]
    pub(crate) source: Option<String>,
    #[serde(skip)]
    pub(crate) reply_to_source: Option<String>,
}

/// A message's whole new text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Edit {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    pub(crate) replaces: String,
    text: String,
    #[serde(skip)]
    pub(crate) replaces_source: Option<String>,
}

/// The removal of a message, file, poll or reaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Redaction {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    pub(crate) redacts: String,
    #[serde(skip)]
    pub(crate) redacts_source: Option<String>,
}

/// An actor starts or stops typing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Typing {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    actor: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    conversation: Option<String>,
    on: bool,
}

/// A question an actor asks, with the options to answer it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Poll {
    pub(crate) id: String,
    actor: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    conversation: Option<String>,
    question: String,
    pub(crate) options: Vec<String>,
    #[serde(skip)]
    pub(crate) source: Option<String>,
    /// The options' keys, in the order of `options`; empty when the options have none.
    #[serde(skip)]
    pub(crate) option_keys: Vec<String>,
}

/// An actor's answer to a poll, one of its options word for word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PollAnswer {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    actor: String,
    pub(crate) poll: String,
    pub(crate) option: String,
    /// The poll's source key and the option's key, when the answer names them by key.
    #[serde(skip)]
    pub(crate) of_source: Option<(String, String)>,
}

/// An actor's emoji on a message, file or poll.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reaction {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) id: Option<String>,
    actor: String,
    pub(crate) reacts_to: String,
    emoji: String,
    #[serde(skip)]
    pub(crate) source: Option<String>,
    #[serde(skip)]
    pub(crate) reacts_to_source: Option<String>,
}

/// A file an actor shares, kept in `assets/`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct File {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) id: Option<String>,
    actor: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    conversation: Option<String>,
    path: String,
    mime: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    attached_to: Option<String>,
    #[serde(skip)]
    pub(crate) source: Option<String>,
}

/// A tool an actor ran. Its `t` is when it returned.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ToolCall {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    actor: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    conversation: Option<String>,
    tool: String,
    summary: String,
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    duration_s: Option<f64>,
}

/// A terminal session, recorded as an asciicast in `assets/`. Its `t` is when the session began.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Terminal {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    actor: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    conversation: Option<String>,
    path: String,
}

impl Event {
    /// The id of the event if it is a marker.
    pub(crate) fn marker_id(&self) -> Option<&str> {
        match self {
            Self::Marker(marker) => Some(&marker.id),
            _ => None,
        }
    }

    /// The event's line: `t`, `kind`, then the kind's fields in the order of chronicle §1.3, unset ones left out.
    ///
    /// `t` is a plain number, not a `ChronicleTime`, so that a faulty `t` is written as submitted, for the checker to report.
    pub(crate) fn line(&self, t: f64) -> String {
        let line = EventLine { t, event: self };
        serde_json::to_string(&line).expect("an event line always serialises")
    }
}

/// An event line as written: `t` first, then the event with its `kind`.
#[derive(Serialize)]
pub(crate) struct EventLine<'a> {
    pub(crate) t: f64,
    #[serde(flatten)]
    pub(crate) event: &'a Event,
}

impl Marker {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: None,
        }
    }

    /// A chapter's default title.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Message {
    /// A message from `actor`; its `text` is Markdown.
    pub fn new(actor: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            id: None,
            actor: actor.into(),
            conversation: None,
            text: text.into(),
            subject: None,
            reply_to: None,
            source: None,
            reply_to_source: None,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn conversation(mut self, conversation: impl Into<String>) -> Self {
        self.conversation = Some(conversation.into());
        self
    }

    /// A mail's subject.
    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into());
        self
    }

    /// The id of the message this one answers.
    pub fn reply_to(mut self, message: impl Into<String>) -> Self {
        self.reply_to = Some(message.into());
        self.reply_to_source = None;
        self
    }

    /// The source key of the message this one answers, resolved by the streamer to its id. It and
    /// [`reply_to`](Self::reply_to) replace each other: the last one set is the message's.
    pub fn reply_to_source(mut self, key: impl Into<String>) -> Self {
        self.reply_to_source = Some(key.into());
        self.reply_to = None;
        self
    }

    /// The source system's own name for this message, such as a Matrix event id, by which later events can refer to it. The
    /// streamer never writes it, and refuses a message with a source key but no id, as only an event with an id can be referred
    /// to.
    pub fn source(mut self, key: impl Into<String>) -> Self {
        self.source = Some(key.into());
        self
    }
}

impl Edit {
    /// Replaces the text of the message `replaces`, which is always the first message, never an earlier edit of it.
    pub fn new(replaces: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            id: None,
            replaces: replaces.into(),
            text: text.into(),
            replaces_source: None,
        }
    }

    /// Replaces the text of the message with source key `key`, resolved by the streamer to its id.
    pub fn of_source(key: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            replaces_source: Some(key.into()),
            ..Self::new(String::new(), text)
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl Redaction {
    /// Removes the message, file, poll or reaction `redacts`.
    pub fn new(redacts: impl Into<String>) -> Self {
        Self {
            id: None,
            redacts: redacts.into(),
            redacts_source: None,
        }
    }

    /// Removes the message, file, poll or reaction with source key `key`, resolved by the streamer to its id.
    pub fn of_source(key: impl Into<String>) -> Self {
        Self {
            redacts_source: Some(key.into()),
            ..Self::new(String::new())
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl Typing {
    /// `actor` starts typing when `on`, and stops when not.
    pub fn new(actor: impl Into<String>, on: bool) -> Self {
        Self {
            id: None,
            actor: actor.into(),
            conversation: None,
            on,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn conversation(mut self, conversation: impl Into<String>) -> Self {
        self.conversation = Some(conversation.into());
        self
    }
}

impl Poll {
    /// A poll needs two or more different options; `["Approve", "Deny"]` will do.
    pub fn new(
        id: impl Into<String>,
        actor: impl Into<String>,
        question: impl Into<String>,
        options: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            id: id.into(),
            actor: actor.into(),
            conversation: None,
            question: question.into(),
            options: options.into_iter().map(Into::into).collect(),
            source: None,
            option_keys: Vec::new(),
        }
    }

    /// A poll whose options each have a key, the source system's name for the option, given as `(key, label)` pairs. An
    /// answer by [`PollAnswer::of_source`] names an option by its key and is written with its label. The streamer refuses a poll that
    /// gives two options the same key.
    pub fn new_keyed(
        id: impl Into<String>,
        actor: impl Into<String>,
        question: impl Into<String>,
        options: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) -> Self {
        let (option_keys, labels): (Vec<String>, Vec<String>) = options.into_iter().map(|(key, label)| (key.into(), label.into())).unzip();
        Self {
            option_keys,
            ..Self::new(id, actor, question, labels)
        }
    }

    pub fn conversation(mut self, conversation: impl Into<String>) -> Self {
        self.conversation = Some(conversation.into());
        self
    }

    /// The source system's own name for this poll, such as a Matrix event id, by which later events can refer to it. The
    /// streamer never writes it; a poll always has an id.
    pub fn source(mut self, key: impl Into<String>) -> Self {
        self.source = Some(key.into());
        self
    }
}

impl PollAnswer {
    /// `actor` answers the poll `poll` with `option`, word for word.
    pub fn new(actor: impl Into<String>, poll: impl Into<String>, option: impl Into<String>) -> Self {
        Self {
            id: None,
            actor: actor.into(),
            poll: poll.into(),
            option: option.into(),
            of_source: None,
        }
    }

    /// `actor` answers the poll with source key `poll_key` with the option keyed `option_key`, resolved by the streamer to the
    /// poll's id and the option's label. The poll must have been made with [`Poll::new_keyed`]. A vote for several options is
    /// one answer per option.
    pub fn of_source(actor: impl Into<String>, poll_key: impl Into<String>, option_key: impl Into<String>) -> Self {
        Self {
            of_source: Some((poll_key.into(), option_key.into())),
            ..Self::new(actor, String::new(), String::new())
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl Reaction {
    /// `actor` reacts with `emoji`, usually one emoji but any short text, to the message, file or poll `reacts_to`.
    pub fn new(actor: impl Into<String>, reacts_to: impl Into<String>, emoji: impl Into<String>) -> Self {
        Self {
            id: None,
            actor: actor.into(),
            reacts_to: reacts_to.into(),
            emoji: emoji.into(),
            source: None,
            reacts_to_source: None,
        }
    }

    /// `actor` reacts with `emoji` to the message, file or poll with source key `key`, resolved by the streamer to its id.
    pub fn of_source(actor: impl Into<String>, key: impl Into<String>, emoji: impl Into<String>) -> Self {
        Self {
            reacts_to_source: Some(key.into()),
            ..Self::new(actor, String::new(), emoji)
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The source system's own name for this reaction, such as a Matrix event id, by which a later redaction can remove it. The
    /// streamer never writes it, and refuses a reaction with a source key but no id, as only an event with an id can be referred
    /// to.
    pub fn source(mut self, key: impl Into<String>) -> Self {
        self.source = Some(key.into());
        self
    }
}

impl File {
    /// `actor` shares the file at `path` in `assets/`, of type `mime`.
    pub fn new(actor: impl Into<String>, path: impl Into<String>, mime: impl Into<String>) -> Self {
        Self {
            id: None,
            actor: actor.into(),
            conversation: None,
            path: path.into(),
            mime: mime.into(),
            name: None,
            attached_to: None,
            source: None,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn conversation(mut self, conversation: impl Into<String>) -> Self {
        self.conversation = Some(conversation.into());
        self
    }

    /// The name shown.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// The id of the message the file belongs to, such as a mail it is attached to. Without it, the file stands alone.
    pub fn attached_to(mut self, message: impl Into<String>) -> Self {
        self.attached_to = Some(message.into());
        self
    }

    /// The source system's own name for this file, such as a Matrix event id, by which later events can refer to it. The
    /// streamer never writes it, and refuses a file with a source key but no id, as only an event with an id can be referred
    /// to.
    pub fn source(mut self, key: impl Into<String>) -> Self {
        self.source = Some(key.into());
        self
    }
}

impl ToolCall {
    /// `actor` ran `tool`, told in a one-line `summary`; `ok` says whether it succeeded.
    pub fn new(actor: impl Into<String>, tool: impl Into<String>, summary: impl Into<String>, ok: bool) -> Self {
        Self {
            id: None,
            actor: actor.into(),
            conversation: None,
            tool: tool.into(),
            summary: summary.into(),
            ok,
            duration_s: None,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn conversation(mut self, conversation: impl Into<String>) -> Self {
        self.conversation = Some(conversation.into());
        self
    }

    /// How long it ran, in seconds.
    pub fn duration_s(mut self, seconds: f64) -> Self {
        self.duration_s = Some(seconds);
        self
    }
}

impl Terminal {
    /// `actor`'s terminal session, an asciicast at `path` in `assets/`.
    pub fn new(actor: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            id: None,
            actor: actor.into(),
            conversation: None,
            path: path.into(),
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn conversation(mut self, conversation: impl Into<String>) -> Self {
        self.conversation = Some(conversation.into());
        self
    }
}

/// `From` each draft into `Event`.
macro_rules! into_event {
    ($($kind:ident),*) => {
        $(impl From<$kind> for Event {
            fn from(draft: $kind) -> Self {
                Self::$kind(draft)
            }
        })*
    };
}

into_event!(
    Marker, Message, Edit, Redaction, Typing, Poll, PollAnswer, Reaction, File, ToolCall, Terminal
);

#[cfg(test)]
mod tests {
    use kinesmith_chronicle::{ConversationId, EventId, EventKind};

    use super::*;

    const T: f64 = 12.5;

    fn line(draft: impl Into<Event>) -> String {
        draft.into().line(T)
    }

    fn parse(draft: impl Into<Event>) -> EventKind {
        let event = kinesmith_chronicle::Event::parse(2, &line(draft)).unwrap();
        assert_eq!(event.t.seconds(), T);
        event.kind
    }

    fn id(id: Option<&EventId>) -> Option<&str> {
        id.map(EventId::as_str)
    }

    fn conversation(conversation: Option<&ConversationId>) -> Option<&str> {
        conversation.map(ConversationId::as_str)
    }

    #[test]
    fn a_marker_round_trips() {
        let EventKind::Marker(bare) = parse(Marker::new("part-1")) else {
            panic!()
        };
        assert_eq!((bare.id.as_str(), bare.label), ("part-1", None));
        let EventKind::Marker(full) = parse(Marker::new("part-1").label("A meeting")) else {
            panic!()
        };
        assert_eq!(full.label.as_deref(), Some("A meeting"));
    }

    #[test]
    fn a_message_round_trips() {
        let EventKind::Message(bare) = parse(Message::new("naomi", "Hello *there*")) else {
            panic!()
        };
        assert_eq!((bare.actor.as_str(), bare.text.as_str()), ("naomi", "Hello *there*"));
        assert_eq!((id(bare.id.as_ref()), conversation(bare.conversation.as_ref())), (None, None));
        assert_eq!((bare.subject, id(bare.reply_to.as_ref())), (None, None));
        let draft = Message::new("naomi", "Yes")
            .id("m2")
            .conversation("mail")
            .subject("Re: today")
            .reply_to("m1");
        let EventKind::Message(full) = parse(draft) else { panic!() };
        assert_eq!(
            (id(full.id.as_ref()), conversation(full.conversation.as_ref())),
            (Some("m2"), Some("mail"))
        );
        assert_eq!(
            (full.subject.as_deref(), id(full.reply_to.as_ref())),
            (Some("Re: today"), Some("m1"))
        );
    }

    #[test]
    fn a_message_line_keeps_the_field_order_of_the_schema() {
        let draft = Message::new("naomi", "Yes")
            .id("m2")
            .conversation("mail")
            .subject("Re: today")
            .reply_to("m1");
        assert_eq!(
            line(draft),
            r#"{"t":12.5,"kind":"message","id":"m2","actor":"naomi","conversation":"mail","text":"Yes","subject":"Re: today","reply_to":"m1"}"#
        );
    }

    #[test]
    fn an_edit_round_trips() {
        let EventKind::Edit(bare) = parse(Edit::new("m1", "New text")) else {
            panic!()
        };
        assert_eq!(
            (id(bare.id.as_ref()), bare.replaces.as_str(), bare.text.as_str()),
            (None, "m1", "New text")
        );
        let EventKind::Edit(full) = parse(Edit::new("m1", "New text").id("e1")) else {
            panic!()
        };
        assert_eq!(id(full.id.as_ref()), Some("e1"));
    }

    #[test]
    fn a_redaction_round_trips() {
        let EventKind::Redaction(bare) = parse(Redaction::new("m1")) else {
            panic!()
        };
        assert_eq!((id(bare.id.as_ref()), bare.redacts.as_str()), (None, "m1"));
        let EventKind::Redaction(full) = parse(Redaction::new("m1").id("r1")) else {
            panic!()
        };
        assert_eq!(id(full.id.as_ref()), Some("r1"));
    }

    #[test]
    fn a_typing_round_trips() {
        let EventKind::Typing(bare) = parse(Typing::new("naomi", true)) else {
            panic!()
        };
        assert_eq!(
            (
                id(bare.id.as_ref()),
                bare.actor.as_str(),
                conversation(bare.conversation.as_ref()),
                bare.on
            ),
            (None, "naomi", None, true)
        );
        let EventKind::Typing(full) = parse(Typing::new("naomi", false).id("y1").conversation("hq")) else {
            panic!()
        };
        assert_eq!(
            (id(full.id.as_ref()), conversation(full.conversation.as_ref()), full.on),
            (Some("y1"), Some("hq"), false)
        );
    }

    #[test]
    fn a_poll_round_trips() {
        let EventKind::Poll(bare) = parse(Poll::new("p1", "naomi", "Send it?", ["Approve", "Deny"])) else {
            panic!()
        };
        assert_eq!(
            (bare.id().as_str(), bare.actor().as_str(), bare.question()),
            ("p1", "naomi", "Send it?")
        );
        assert_eq!(
            (bare.conversation(), bare.options()),
            (None, &["Approve".to_string(), "Deny".to_string()][..])
        );
        let EventKind::Poll(full) = parse(Poll::new("p1", "naomi", "Send it?", ["Approve", "Deny"]).conversation("hq")) else {
            panic!()
        };
        assert_eq!(conversation(full.conversation()), Some("hq"));
    }

    #[test]
    fn a_poll_answer_round_trips() {
        let EventKind::PollAnswer(bare) = parse(PollAnswer::new("owner", "p1", "Approve")) else {
            panic!()
        };
        assert_eq!(
            (id(bare.id.as_ref()), bare.actor.as_str(), bare.poll.as_str(), bare.option.as_str()),
            (None, "owner", "p1", "Approve")
        );
        let EventKind::PollAnswer(full) = parse(PollAnswer::new("owner", "p1", "Approve").id("a1")) else {
            panic!()
        };
        assert_eq!(id(full.id.as_ref()), Some("a1"));
    }

    #[test]
    fn a_reaction_round_trips() {
        let EventKind::Reaction(bare) = parse(Reaction::new("naomi", "m1", "👀")) else {
            panic!()
        };
        assert_eq!(
            (
                id(bare.id.as_ref()),
                bare.actor.as_str(),
                bare.reacts_to.as_str(),
                bare.emoji.as_str()
            ),
            (None, "naomi", "m1", "👀")
        );
        let EventKind::Reaction(full) = parse(Reaction::new("naomi", "m1", "✅").id("m1.done")) else {
            panic!()
        };
        assert_eq!((id(full.id.as_ref()), full.emoji.as_str()), (Some("m1.done"), "✅"));
    }

    #[test]
    fn a_reaction_line_keeps_the_field_order_of_the_schema() {
        assert_eq!(
            line(Reaction::new("naomi", "m1", "👀").id("m1.seen")),
            r#"{"t":12.5,"kind":"reaction","id":"m1.seen","actor":"naomi","reacts_to":"m1","emoji":"👀"}"#
        );
    }

    #[test]
    fn a_file_round_trips() {
        let EventKind::File(bare) = parse(File::new("charlie", "assets/plan.pdf", "application/pdf")) else {
            panic!()
        };
        assert_eq!(
            (bare.actor.as_str(), bare.path.as_str(), bare.mime.as_str()),
            ("charlie", "assets/plan.pdf", "application/pdf")
        );
        assert_eq!((id(bare.id.as_ref()), conversation(bare.conversation.as_ref())), (None, None));
        assert_eq!((bare.name, id(bare.attached_to.as_ref())), (None, None));
        let draft = File::new("charlie", "assets/plan.pdf", "application/pdf")
            .id("f1")
            .conversation("mail")
            .name("Plan.pdf")
            .attached_to("m1");
        let EventKind::File(full) = parse(draft) else { panic!() };
        assert_eq!(
            (id(full.id.as_ref()), conversation(full.conversation.as_ref())),
            (Some("f1"), Some("mail"))
        );
        assert_eq!(
            (full.name.as_deref(), id(full.attached_to.as_ref())),
            (Some("Plan.pdf"), Some("m1"))
        );
    }

    #[test]
    fn a_tool_call_round_trips() {
        let EventKind::ToolCall(bare) = parse(ToolCall::new("naomi", "shell", "ls assets", true)) else {
            panic!()
        };
        assert_eq!(
            (bare.actor.as_str(), bare.tool.as_str(), bare.summary.as_str(), bare.ok),
            ("naomi", "shell", "ls assets", true)
        );
        assert_eq!(
            (id(bare.id.as_ref()), conversation(bare.conversation.as_ref()), bare.duration_s),
            (None, None, None)
        );
        let draft = ToolCall::new("naomi", "shell", "ls assets", false)
            .id("c1")
            .conversation("hq")
            .duration_s(1.5);
        let EventKind::ToolCall(full) = parse(draft) else { panic!() };
        assert_eq!(
            (id(full.id.as_ref()), conversation(full.conversation.as_ref())),
            (Some("c1"), Some("hq"))
        );
        assert_eq!((full.ok, full.duration_s), (false, Some(1.5)));
    }

    #[test]
    fn a_terminal_round_trips() {
        let EventKind::Terminal(bare) = parse(Terminal::new("naomi", "assets/session.cast")) else {
            panic!()
        };
        assert_eq!(
            (id(bare.id.as_ref()), bare.actor.as_str(), bare.path.as_str()),
            (None, "naomi", "assets/session.cast")
        );
        assert_eq!(conversation(bare.conversation.as_ref()), None);
        let EventKind::Terminal(full) = parse(Terminal::new("naomi", "assets/session.cast").id("s1").conversation("hq")) else {
            panic!()
        };
        assert_eq!(
            (id(full.id.as_ref()), conversation(full.conversation.as_ref())),
            (Some("s1"), Some("hq"))
        );
    }
}
