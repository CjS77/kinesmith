//! The SDK's draft of a chronicle's header, and its serialisation to line 1 (chronicle §1.1).

use std::time::SystemTime;

use jiff::Timestamp;
use serde::{Serialize, Serializer};

/// The chronicle format version the SDK writes.
const FORMAT_VERSION: u64 = 1;

/// The id of the conversation a header gets when it names none.
const DEFAULT_CONVERSATION: &str = "main";

/// A draft of a chronicle's header. It is not checked as it is built: the streamer checks it when it starts.
#[derive(Debug, Clone, PartialEq)]
pub struct Header {
    title: String,
    started: Option<SystemTime>,
    time_zone: Option<String>,
    duration_s: Option<f64>,
    actors: Vec<(String, Actor)>,
    conversations: Vec<(String, Conversation)>,
}

/// Anyone who does anything in the chronicle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Actor {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    handle: Option<String>,
}

/// A place where things are said, such as a chat or a mailbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Conversation {
    title: String,
}

impl Header {
    /// A header with a title and a start time. `None` means "when the streamer starts".
    pub fn new(title: impl Into<String>, started: Option<SystemTime>) -> Self {
        Self {
            title: title.into(),
            started,
            time_zone: None,
            duration_s: None,
            actors: Vec::new(),
            conversations: Vec::new(),
        }
    }

    /// The IANA zone clock times are shown in, such as `Europe/Lisbon`.
    pub fn time_zone(mut self, name: impl Into<String>) -> Self {
        self.time_zone = Some(name.into());
        self
    }

    /// The length of the account, in seconds from the start time.
    pub fn duration_s(mut self, seconds: f64) -> Self {
        self.duration_s = Some(seconds);
        self
    }

    pub fn actor(mut self, id: impl Into<String>, actor: Actor) -> Self {
        self.actors.push((id.into(), actor));
        self
    }

    /// Names a conversation. A header that names none gets one, `main`, titled with the chronicle's title.
    pub fn conversation(mut self, id: impl Into<String>, title: impl Into<String>) -> Self {
        self.conversations.push((id.into(), Conversation { title: title.into() }));
        self
    }

    /// Names the actor `id`, replacing in its place an actor the header already has with that id.
    pub(crate) fn set_actor(&mut self, id: String, actor: Actor) {
        set(&mut self.actors, id, actor);
    }

    /// Names the conversation `id`, replacing in its place a conversation the header already has with that id.
    pub(crate) fn set_conversation(&mut self, id: String, title: String) {
        set(&mut self.conversations, id, Conversation { title });
    }

    /// The start time asked for, or `None` for "when the streamer starts".
    pub(crate) fn started(&self) -> Option<SystemTime> {
        self.started
    }

    /// The chronicle's line 1, written with `started`, the start time the streamer resolved.
    pub(crate) fn line(&self, started: Timestamp) -> String {
        let main = [(DEFAULT_CONVERSATION.to_string(), Conversation { title: self.title.clone() })];
        let conversations = if self.conversations.is_empty() {
            &main[..]
        } else {
            &self.conversations
        };
        let line = HeaderLine {
            kinesmith: FORMAT_VERSION,
            title: &self.title,
            started: started.to_string(),
            time_zone: self.time_zone.as_deref(),
            duration_s: self.duration_s,
            actors: InOrder(&self.actors),
            conversations: InOrder(conversations),
        };
        serde_json::to_string(&line).expect("a header line always serialises")
    }
}

impl Actor {
    pub fn named(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            avatar: None,
            handle: None,
        }
    }

    /// A picture in `assets/`.
    pub fn avatar(mut self, path: impl Into<String>) -> Self {
        self.avatar = Some(path.into());
        self
    }

    /// An address or number shown with the name.
    pub fn handle(mut self, text: impl Into<String>) -> Self {
        self.handle = Some(text.into());
        self
    }
}

/// Sets the value of `id` in `entries`: in its place if `id` is there, or at the end if not.
fn set<V>(entries: &mut Vec<(String, V)>, id: String, value: V) {
    match entries.iter_mut().find(|(key, _)| *key == id) {
        Some((_, held)) => *held = value,
        None => entries.push((id, value)),
    }
}

/// Line 1 as written: its fields in the order of chronicle §1.1, unset ones left out.
#[derive(Serialize)]
struct HeaderLine<'a> {
    kinesmith: u64,
    title: &'a str,
    started: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    time_zone: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    duration_s: Option<f64>,
    actors: InOrder<'a, Actor>,
    conversations: InOrder<'a, Conversation>,
}

/// A map written in the order its entries were added.
struct InOrder<'a, V>(&'a [(String, V)]);

impl<V: Serialize> Serialize for InOrder<'_, V> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(id, value)| (id, value)))
    }
}

#[cfg(test)]
mod tests {
    use kinesmith_chronicle::{ChronicleTime, ConversationId};

    use super::*;

    const STARTED: &str = "2026-12-14T09:12:03Z";

    fn started() -> Timestamp {
        STARTED.parse().unwrap()
    }

    fn smallest() -> Header {
        Header::new("A meeting", Some(SystemTime::try_from(started()).unwrap())).actor("owner", Actor::named("Rita"))
    }

    fn parse(header: &Header) -> kinesmith_chronicle::Header {
        kinesmith_chronicle::Header::parse(&header.line(started())).unwrap()
    }

    fn conversation_ids(header: &kinesmith_chronicle::Header) -> Vec<&str> {
        header.conversations().keys().map(ConversationId::as_str).collect()
    }

    fn actor<'h>(header: &'h kinesmith_chronicle::Header, id: &str) -> &'h kinesmith_chronicle::Actor {
        header
            .actors()
            .iter()
            .find(|(key, _)| key.as_str() == id)
            .map(|(_, actor)| actor)
            .unwrap()
    }

    fn conversation_title<'h>(header: &'h kinesmith_chronicle::Header, id: &str) -> &'h str {
        header
            .conversations()
            .iter()
            .find(|(key, _)| key.as_str() == id)
            .map(|(_, c)| c.title.as_str())
            .unwrap()
    }

    #[test]
    fn the_smallest_header_parses_with_a_main_conversation_titled_with_the_chronicle() {
        let header = parse(&smallest());
        assert_eq!(header.started(), started());
        assert_eq!(conversation_ids(&header), ["main"]);
        assert_eq!(conversation_title(&header, "main"), "A meeting");
    }

    #[test]
    fn a_header_with_every_field_set_parses_back_intact() {
        let draft = Header::new("A meeting", None)
            .time_zone("Europe/Lisbon")
            .duration_s(90.5)
            .actor("zoe", Actor::named("Zoe").avatar("assets/zoe.png").handle("+351 912 345 678"))
            .actor("adam", Actor::named("Adam"))
            .conversation("hq", "HQ")
            .conversation("mail", "Meeting today?");
        let line = draft.line(started());
        let header = parse(&draft);
        assert!(
            line.starts_with(r#"{"kinesmith":1,"title":"A meeting","started":"2026-12-14T09:12:03Z","#),
            "{line}"
        );
        assert!(line.find("zoe") < line.find("adam"), "{line}");
        assert_eq!(header.title(), "A meeting");
        assert_eq!(header.started(), started());
        assert_eq!(header.time_zone().iana_name(), Some("Europe/Lisbon"));
        assert_eq!(header.duration_s().map(ChronicleTime::seconds), Some(90.5));
        let zoe = actor(&header, "zoe");
        assert_eq!(
            (zoe.name.as_str(), zoe.avatar.as_deref(), zoe.handle.as_deref()),
            ("Zoe", Some("assets/zoe.png"), Some("+351 912 345 678"))
        );
        assert_eq!(actor(&header, "adam").name, "Adam");
        assert_eq!(conversation_title(&header, "hq"), "HQ");
        assert_eq!(conversation_title(&header, "mail"), "Meeting today?");
    }

    #[test]
    fn a_header_that_names_a_conversation_has_no_main() {
        assert_eq!(conversation_ids(&parse(&smallest().conversation("hq", "HQ"))), ["hq"]);
    }

    #[test]
    fn unset_fields_are_left_out_of_the_line() {
        let line = smallest().line(started());
        ["time_zone", "duration_s", "avatar", "handle", "null"]
            .iter()
            .for_each(|field| assert!(!line.contains(field), "{line}"));
    }
}
