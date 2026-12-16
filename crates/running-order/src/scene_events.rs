//! A `chat` or `mail` scene's events: the range `from`..`to` of its conversation, both ends included (storyboard §3).

use kinesmith_chronicle::{Chronicle, Event, EventId};
use kinesmith_storyboard::{
    left_out_conversation,
    scene::{Scene, SceneKind},
};

/// The events a `chat` or `mail` scene shows, in line order, each with its line: every event in the scene's conversation between
/// `from` and `to`, both included, and `from` and `to` themselves when they are markers. A marker draws nothing, but it bounds the
/// scene's time. The storyboard check has found the conversation, `from` and `to` real and in order.
pub fn scene_events<'c>(chronicle: &'c Chronicle, scene: &Scene) -> Vec<(usize, &'c Event)> {
    let (conversation, from, to) = match &scene.kind {
        SceneKind::Chat(chat) => (&chat.conversation, &chat.from, &chat.to),
        SceneKind::Mail(mail) => (&mail.conversation, &mail.from, &mail.to),
        other => unreachable!(
            "only a chat or mail scene has events of a conversation, not a {} scene",
            other.name()
        ),
    };
    let conversation = conversation
        .as_ref()
        .or_else(|| left_out_conversation(chronicle))
        .expect("the storyboard check found the scene's conversation");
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
    use kinesmith_chronicle::{ActorId, ConversationId, EventKind};
    use kinesmith_storyboard::{Storyboard, scene::Chat};

    use super::*;

    fn path(example: &str, file: &str) -> String {
        let name = example.split('-').take(2).collect::<Vec<_>>().join("-");
        format!("{}/../../examples/{example}/{name}.{file}", env!("CARGO_MANIFEST_DIR"))
    }

    fn load(example: &str) -> Chronicle {
        Chronicle::load(path(example, "chronicle.jsonl")).unwrap().unwrap()
    }

    /// The storyboard's first scene of `kind`.
    fn first_scene(example: &str, kind: &str) -> Scene {
        let storyboard = Storyboard::load(path(example, "storyboard.toml")).unwrap().unwrap();
        storyboard.scenes().iter().find(|scene| scene.kind.name() == kind).unwrap().clone()
    }

    fn conversation(chronicle: &Chronicle, raw: &str) -> ConversationId {
        chronicle
            .header()
            .conversations()
            .keys()
            .find(|id| id.as_str() == raw)
            .unwrap()
            .clone()
    }

    fn owner(chronicle: &Chronicle) -> ActorId {
        chronicle
            .header()
            .actors()
            .keys()
            .find(|id| id.as_str() == "owner")
            .unwrap()
            .clone()
    }

    /// A chat scene of `conversation` from `from` to `to`, seen by the owner; a `named` of `None` leaves the conversation out.
    fn chat(chronicle: &Chronicle, named: Option<&str>, from: &str, to: &str) -> Scene {
        Scene {
            narration: None,
            chapter: None,
            transition_in: None,
            transition_out: None,
            thumbnail_s: None,
            kind: SceneKind::Chat(Chat {
                conversation: named.map(|raw| conversation(chronicle, raw)),
                from: id(from),
                to: id(to),
                viewer: owner(chronicle),
                device: None,
                trim: Default::default(),
                tap: None,
            }),
        }
    }

    fn id(raw: &str) -> EventId {
        EventId::try_from(raw.to_string()).unwrap()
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
            EventKind::Edit(_) => "edit",
            _ => "other",
        }
    }

    #[test]
    fn ua_1_first_chat_runs_from_its_marker_to_the_report() {
        let chronicle = load("ua-1-report");
        let events = scene_events(&chronicle, &first_scene("ua-1-report", "chat"));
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
        let events = scene_events(&chronicle, &first_scene("ua-5-meeting", "mail"));
        assert_eq!(
            lines(&events),
            lines_of(&chronicle, &["part-1", "part-1.charlie", "part-1.charlie.ics", "part-2"])
        );
    }

    #[test]
    fn a_poll_answer_is_in_its_poll_conversation() {
        let chronicle = load("ua-5-meeting");
        let events = scene_events(&chronicle, &chat(&chronicle, Some("hq"), "part-1.ask", "part-1.done"));
        let answer = events.iter().find(|(_, event)| kind(event) == "poll_answer");
        assert_eq!(answer.map(|(line, _)| *line), Some(9));
    }

    #[test]
    fn an_edit_is_in_its_referent_conversation() {
        let chronicle = load("ua-1-report");
        let events = scene_events(&chronicle, &chat(&chronicle, None, "turn-1.ask", "turn-2.pdf"));
        let edits: Vec<_> = events
            .iter()
            .filter(|(_, event)| kind(event) == "edit")
            .map(|(line, _)| *line)
            .collect();
        assert_eq!(edits, [22, 23]);
    }

    #[test]
    fn markers_inside_the_range_are_left_out() {
        let chronicle = load("ua-1-report");
        let events = scene_events(&chronicle, &chat(&chronicle, None, "turn-1.ask", "turn-2.pdf"));
        assert!(!lines(&events).contains(&line_of(&chronicle, &id("turn-2"))));
        assert!(events.iter().all(|(_, event)| kind(event) != "marker"));
    }
}
