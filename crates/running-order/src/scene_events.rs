//! A `chat` or `mail` scene's events: the range `from`..`to` of its conversation, both ends included (storyboard §3).

use kinesmith_chronicle::{Chronicle, ConversationId, Event, EventId};

/// The events a `chat` or `mail` scene shows, in line order, each with its line: every event in `conversation` between `from`
/// and `to`, both included, and `from` and `to` themselves when they are markers. A marker draws nothing, but it bounds the
/// scene's time. `conversation` is the scene's, with a left-out one already filled in, and the storyboard check has found
/// `from` and `to` real and in order.
pub fn scene_events<'c>(chronicle: &'c Chronicle, conversation: &ConversationId, from: &EventId, to: &EventId) -> Vec<(usize, &'c Event)> {
    let (first, last) = (line_of(chronicle, from), line_of(chronicle, to));
    chronicle
        .events()
        .iter()
        .filter(|(line, _)| (first..=last).contains(line))
        .filter(|(line, event)| *line == first || *line == last || chronicle.conversation_of(event) == Some(conversation))
        .map(|(line, event)| (*line, event))
        .collect()
}

fn line_of(chronicle: &Chronicle, id: &EventId) -> usize {
    chronicle
        .event(id)
        .map(|(line, _)| line)
        .unwrap_or_else(|| panic!("the storyboard check found no event \"{}\"", id.as_str()))
}

#[cfg(test)]
mod tests {
    use kinesmith_chronicle::EventKind;

    use super::*;

    fn load(example: &str) -> Chronicle {
        let name = example.split('-').take(2).collect::<Vec<_>>().join("-");
        let path = format!("{}/../../examples/{example}/{name}.chronicle.jsonl", env!("CARGO_MANIFEST_DIR"));
        Chronicle::load(path).unwrap().unwrap()
    }

    fn id(raw: &str) -> EventId {
        EventId::try_from(raw.to_string()).unwrap()
    }

    fn conversation<'c>(chronicle: &'c Chronicle, raw: &str) -> &'c ConversationId {
        chronicle.header().conversations().keys().find(|id| id.as_str() == raw).unwrap()
    }

    fn lines(events: &[(usize, &Event)]) -> Vec<usize> {
        events.iter().map(|(line, _)| *line).collect()
    }

    fn lines_of(chronicle: &Chronicle, ids: &[&str]) -> Vec<usize> {
        ids.iter().map(|raw| line_of(chronicle, &id(raw))).collect()
    }

    fn kind(event: &Event) -> &'static str {
        match event.kind {
            EventKind::Marker(_) => "marker",
            EventKind::Message(_) => "message",
            EventKind::Typing(_) => "typing",
            EventKind::ToolCall(_) => "tool_call",
            EventKind::File(_) => "file",
            EventKind::PollAnswer(_) => "poll_answer",
            _ => "other",
        }
    }

    #[test]
    fn ua_1_first_chat_runs_from_its_marker_to_the_report() {
        let chronicle = load("ua-1-report");
        let main = chronicle.header().conversations().keys().next().unwrap();
        let events = scene_events(&chronicle, main, &id("turn-1"), &id("turn-1.pdf"));
        let kinds: Vec<_> = events.iter().map(|(_, event)| kind(event)).collect();
        let expected: Vec<_> = ["marker", "message", "typing"]
            .into_iter()
            .chain(["tool_call"; 6])
            .chain(["typing", "message", "file"])
            .collect();
        assert_eq!(kinds, expected);
        assert_eq!(lines(&events), (2..=13).collect::<Vec<_>>());
    }

    #[test]
    fn ua_5_first_mail_keeps_only_its_conversation_and_its_end_markers() {
        let chronicle = load("ua-5-meeting");
        let events = scene_events(&chronicle, conversation(&chronicle, "charlie-mail"), &id("part-1"), &id("part-2"));
        assert_eq!(
            lines(&events),
            lines_of(&chronicle, &["part-1", "part-1.charlie", "part-1.charlie.ics", "part-2"])
        );
    }

    #[test]
    fn a_poll_answer_is_in_its_poll_conversation() {
        let chronicle = load("ua-5-meeting");
        let events = scene_events(&chronicle, conversation(&chronicle, "hq"), &id("part-1.ask"), &id("part-1.done"));
        assert!(events.iter().any(|(_, event)| kind(event) == "poll_answer"));
        assert!(
            events
                .iter()
                .all(|(_, event)| chronicle.conversation_of(event).map(ConversationId::as_str) == Some("hq"))
        );
    }

    #[test]
    fn markers_inside_the_range_are_left_out() {
        let chronicle = load("ua-1-report");
        let main = chronicle.header().conversations().keys().next().unwrap();
        let events = scene_events(&chronicle, main, &id("turn-1.ask"), &id("turn-2.pdf"));
        assert!(!lines(&events).contains(&line_of(&chronicle, &id("turn-2"))));
        assert!(events.iter().all(|(_, event)| kind(event) != "marker"));
    }
}
