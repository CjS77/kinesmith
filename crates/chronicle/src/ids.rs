//! The ids that name events, actors and conversations.

use std::fmt;

use serde::Deserialize;

/// An event's name, unique in the file: letters, digits, `.`, `-` and `_` (chronicle §1.2).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(try_from = "String")]
pub struct EventId(String);

impl EventId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for EventId {
    type Error = String;

    fn try_from(id: String) -> Result<Self, Self::Error> {
        if id.is_empty() {
            Err("an id can't be empty".to_string())
        } else if !id.chars().all(is_id_char) {
            Err(format!("the id `{id}` may only use letters, digits, `.`, `-` and `_`"))
        } else {
            Ok(Self(id))
        }
    }
}

impl fmt::Display for EventId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn is_id_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')
}

/// An actor's key in the header's `actors` map (chronicle §1.1).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(transparent)]
pub struct ActorId(String);

impl ActorId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ActorId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A conversation's key in the header's `conversations` map (chronicle §1.1).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(transparent)]
pub struct ConversationId(String);

impl ConversationId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ConversationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event_id(raw: &str) -> Result<EventId, String> {
        EventId::try_from(raw.to_string())
    }

    #[test]
    fn event_id_accepts_letters_digits_dots_dashes_and_underscores() {
        assert_eq!(event_id("turn-2.reply_A").unwrap().as_str(), "turn-2.reply_A");
    }

    #[test]
    fn event_id_refuses_an_empty_id() {
        assert!(event_id("").is_err());
    }

    #[test]
    fn event_id_refuses_other_characters() {
        ["turn 2", "turn/2", "café", "a:b"]
            .iter()
            .for_each(|raw| assert!(event_id(raw).is_err(), "{raw} was accepted"));
    }

    #[test]
    fn event_id_deserialising_goes_through_the_check() {
        assert!(serde_json::from_str::<EventId>(r#""turn 2""#).is_err());
        assert!(serde_json::from_str::<EventId>(r#""turn-2""#).is_ok());
    }
}
