//! Line 1 of a chronicle: its version, title, start time, zone, actors and conversations (chronicle §1.1).

use std::collections::BTreeMap;

use jiff::{Timestamp, tz::TimeZone};
use serde::Deserialize;

use crate::{ActorId, ChronicleFault, ChronicleTime, ConversationId, fault::without_position};

/// The only chronicle format version this kinesmith reads.
const FORMAT_VERSION: u64 = 1;

/// The header is always line 1.
const HEADER_LINE: usize = 1;

/// A chronicle's header, valid by construction.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "RawHeader")]
pub struct Header {
    title: String,
    started: Timestamp,
    time_zone: TimeZone,
    duration_s: Option<ChronicleTime>,
    actors: BTreeMap<ActorId, Actor>,
    conversations: BTreeMap<ConversationId, Conversation>,
}

/// Anyone who does anything in the chronicle.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Actor {
    pub name: String,
    pub avatar: Option<String>,
    pub handle: Option<String>,
}

/// A place where things are said, such as a chat or a mailbox.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Conversation {
    pub title: String,
}

impl Header {
    /// Reads a chronicle's first line into its header, or the fault that stops it.
    pub fn parse(line: &str) -> Result<Self, ChronicleFault> {
        serde_json::from_str(line).map_err(|e| ChronicleFault::new(HEADER_LINE, without_position(&e)))
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    /// The moment of chronicle time 0.
    pub fn started(&self) -> Timestamp {
        self.started
    }

    /// The zone clock times are shown in.
    pub fn time_zone(&self) -> &TimeZone {
        &self.time_zone
    }

    /// The chronicle's span, from `started`, when the header gives one.
    pub fn duration_s(&self) -> Option<ChronicleTime> {
        self.duration_s
    }

    pub fn actors(&self) -> &BTreeMap<ActorId, Actor> {
        &self.actors
    }

    pub fn conversations(&self) -> &BTreeMap<ConversationId, Conversation> {
        &self.conversations
    }
}

/// The header as written, before its values are checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawHeader {
    kinesmith: u64,
    title: String,
    started: String,
    time_zone: Option<String>,
    duration_s: Option<ChronicleTime>,
    actors: BTreeMap<ActorId, Actor>,
    conversations: BTreeMap<ConversationId, Conversation>,
}

impl TryFrom<RawHeader> for Header {
    type Error = String;

    fn try_from(raw: RawHeader) -> Result<Self, Self::Error> {
        check_version(raw.kinesmith)?;
        check_has_conversations(&raw.conversations)?;
        Ok(Self {
            title: raw.title,
            started: utc_time(&raw.started)?,
            time_zone: raw.time_zone.as_deref().map_or(Ok(TimeZone::UTC), iana_zone)?,
            duration_s: raw.duration_s,
            actors: raw.actors,
            conversations: raw.conversations,
        })
    }
}

fn check_version(version: u64) -> Result<(), String> {
    (version == FORMAT_VERSION)
        .then_some(())
        .ok_or_else(|| format!("`kinesmith` is {version}, but only chronicle format version {FORMAT_VERSION} can be read"))
}

fn check_has_conversations(conversations: &BTreeMap<ConversationId, Conversation>) -> Result<(), String> {
    (!conversations.is_empty())
        .then_some(())
        .ok_or_else(|| "`conversations` needs at least one conversation".to_string())
}

/// Parses `started`, which must be an RFC 3339 time in UTC: ending in `Z` or `+00:00`.
fn utc_time(raw: &str) -> Result<Timestamp, String> {
    let time = raw
        .parse::<Timestamp>()
        .map_err(|e| format!("`started` is not an RFC 3339 time ({e})"))?;
    is_utc(raw)
        .then_some(time)
        .ok_or_else(|| format!("`started` must be in UTC, ending in `Z`, but is `{raw}`"))
}

fn is_utc(raw: &str) -> bool {
    raw.ends_with(['Z', 'z']) || raw.ends_with("+00:00")
}

fn iana_zone(name: &str) -> Result<TimeZone, String> {
    TimeZone::get(name).map_err(|_| format!("`time_zone` `{name}` is not a known IANA zone name, such as `Europe/Lisbon`"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const UA_1: &str = include_str!("../../../examples/ua-1-report/ua-1.chronicle.jsonl");
    const UA_5: &str = include_str!("../../../examples/ua-5-meeting/ua-5.chronicle.jsonl");

    const MINIMAL: &str = r#"{"kinesmith": 1, "title": "T", "started": "2026-12-14T09:12:03Z", "actors": {"owner": {"name": "Rita"}},
        "conversations": {"hq": {"title": "HQ"}}}"#;

    fn first_line(chronicle: &str) -> &str {
        chronicle.lines().next().unwrap()
    }

    fn refusal(line: &str) -> ChronicleFault {
        Header::parse(line).expect_err("the header was accepted")
    }

    #[test]
    fn parses_the_first_line_of_ua_1() {
        let header = Header::parse(first_line(UA_1)).unwrap();
        assert_eq!(header.title(), "A report on our standard template");
        assert_eq!(header.time_zone().iana_name(), Some("Europe/Lisbon"));
        assert_eq!(header.conversations().len(), 1);
    }

    #[test]
    fn parses_the_first_line_of_ua_5() {
        let header = Header::parse(first_line(UA_5)).unwrap();
        assert_eq!(header.actors().len(), 5);
        assert_eq!(header.conversations().len(), 3);
        assert_eq!(header.started(), "2026-12-14T09:12:03Z".parse::<Timestamp>().unwrap());
    }

    #[test]
    fn time_zone_is_utc_when_left_out() {
        assert_eq!(Header::parse(MINIMAL).unwrap().time_zone(), &TimeZone::UTC);
    }

    #[test]
    fn started_may_be_written_with_a_zero_offset() {
        assert!(Header::parse(&MINIMAL.replace("09:12:03Z", "09:12:03+00:00")).is_ok());
    }

    #[test]
    fn refuses_a_wrong_version() {
        let fault = refusal(&MINIMAL.replace(r#""kinesmith": 1"#, r#""kinesmith": 2"#));
        assert_eq!(fault.line, 1);
        assert!(fault.message.contains("version"), "{fault}");
    }

    #[test]
    fn refuses_a_started_with_a_non_utc_offset() {
        let fault = refusal(&MINIMAL.replace("09:12:03Z", "10:12:03+01:00"));
        assert!(fault.message.contains("UTC"), "{fault}");
    }

    #[test]
    fn refuses_an_unknown_zone() {
        let fault = refusal(&MINIMAL.replace(r#""title": "T","#, r#""title": "T", "time_zone": "Europe/Atlantis","#));
        assert!(fault.message.contains("Europe/Atlantis"), "{fault}");
    }

    #[test]
    fn reads_duration_s_as_chronicle_time() {
        let header = Header::parse(&MINIMAL.replace(r#""title": "T","#, r#""title": "T", "duration_s": 90.5,"#)).unwrap();
        assert_eq!(header.duration_s().map(ChronicleTime::seconds), Some(90.5));
    }

    #[test]
    fn refuses_a_negative_duration_s() {
        let fault = refusal(&MINIMAL.replace(r#""title": "T","#, r#""title": "T", "duration_s": -1,"#));
        assert!(fault.message.contains("zero or more, not -1"), "{fault}");
    }

    #[test]
    fn refuses_no_conversations() {
        let fault = refusal(&MINIMAL.replace(r#"{"hq": {"title": "HQ"}}"#, "{}"));
        assert!(fault.message.contains("at least one conversation"), "{fault}");
    }

    #[test]
    fn refuses_an_unknown_field_in_the_header() {
        let fault = refusal(&MINIMAL.replace(r#""title": "T","#, r#""title": "T", "colour": "red","#));
        assert!(fault.message.contains("unknown field `colour`"), "{fault}");
    }

    #[test]
    fn refuses_an_unknown_field_in_an_actor() {
        let fault = refusal(&MINIMAL.replace(r#"{"name": "Rita"}"#, r#"{"name": "Rita", "age": 40}"#));
        assert!(fault.message.contains("unknown field `age`"), "{fault}");
    }

    #[test]
    fn refuses_an_unknown_field_in_a_conversation() {
        let fault = refusal(&MINIMAL.replace(r#"{"title": "HQ"}"#, r#"{"title": "HQ", "kind": "chat"}"#));
        assert!(fault.message.contains("unknown field `kind`"), "{fault}");
    }

    #[test]
    fn a_fault_carries_no_json_position() {
        assert!(!refusal("{").message.contains("column"));
    }
}
