//! The rules that tie a `chat` or `mail` scene to its chronicle: the conversation and viewer it names are real, and its anchors
//! name events in that conversation, in order.

use std::ops::RangeInclusive;

use kinesmith_chronicle::{ActorId, Chronicle, ConversationId, Event, EventId, EventKind};

use crate::{
    Storyboard, StoryboardFault,
    scene::{Scene, SceneKind},
};

/// The conversation a `chat` or `mail` scene draws when it leaves `conversation` out: the chronicle's only one, or none when it has
/// several.
pub fn left_out_conversation(chronicle: &Chronicle) -> Option<&ConversationId> {
    let conversations = chronicle.header().conversations();
    (conversations.len() == 1).then(|| conversations.keys().next()).flatten()
}

/// Checks every `chat` and `mail` scene's names against `chronicle`.
pub(crate) fn check(storyboard: &Storyboard, chronicle: &Chronicle) -> Vec<StoryboardFault> {
    let file = storyboard.chronicle().file_name().unwrap_or_default().to_string_lossy();
    storyboard
        .scenes()
        .iter()
        .enumerate()
        .filter_map(|(index, scene)| {
            named(scene).map(|(kind, names)| {
                (
                    SceneCheck {
                        chronicle,
                        file: &file,
                        number: index + 1,
                        kind,
                    },
                    names,
                )
            })
        })
        .flat_map(|(scene, names)| scene.faults(&names))
        .collect()
}

/// What a `chat` or `mail` scene names in its chronicle.
struct Names<'s> {
    conversation: Option<&'s ConversationId>,
    viewer: &'s ActorId,
    from: &'s EventId,
    to: &'s EventId,
    tap: Option<&'s EventId>,
    trim: Vec<&'s EventId>,
}

fn named(scene: &Scene) -> Option<(&'static str, Names<'_>)> {
    match &scene.kind {
        SceneKind::Chat(chat) => Some((
            "chat",
            Names {
                conversation: chat.conversation.as_ref(),
                viewer: &chat.viewer,
                from: &chat.from,
                to: &chat.to,
                tap: chat.tap.as_ref(),
                trim: chat.trim.keys().collect(),
            },
        )),
        SceneKind::Mail(mail) => Some((
            "mail",
            Names {
                conversation: mail.conversation.as_ref(),
                viewer: &mail.viewer,
                from: &mail.from,
                to: &mail.to,
                tap: mail.tap.as_ref(),
                trim: Vec::new(),
            },
        )),
        SceneKind::Pages(_) | SceneKind::Terminal(_) | SceneKind::Card(_) | SceneKind::Still(_) => None,
    }
}

/// One scene being checked: where its faults are placed, and the chronicle, by its file name, that it is checked against.
struct SceneCheck<'c> {
    chronicle: &'c Chronicle,
    file: &'c str,
    number: usize,
    kind: &'static str,
}

impl<'c> SceneCheck<'c> {
    fn fault(&self, message: String) -> StoryboardFault {
        StoryboardFault::in_scene(self.number, Some(self.kind), &message)
    }

    /// The scene's faults in field order. Anchors are checked against the scene's conversation only when it is known.
    fn faults(&self, names: &Names) -> Vec<StoryboardFault> {
        let conversation = self.conversation(names.conversation);
        let within = conversation.as_ref().ok().copied();
        let from = self.end("from", names.from, within);
        let to = self.end("to", names.to, within);
        let range = match (&from, &to) {
            (Ok(from), Ok(to)) => Some(*from..=*to),
            _ => None,
        };
        [
            conversation.err(),
            self.viewer(names.viewer),
            from.err(),
            to.err(),
            range.as_ref().and_then(|range| self.in_order(names, range)),
            names.tap.and_then(|tap| self.tap(tap, within, range.as_ref())),
        ]
        .into_iter()
        .flatten()
        .chain(names.trim.iter().filter_map(|id| self.trim(id)))
        .collect()
    }

    /// The conversation the scene draws: the one it names, or the chronicle's only one when it names none.
    fn conversation(&self, named: Option<&ConversationId>) -> Result<&'c ConversationId, StoryboardFault> {
        let conversations = self.chronicle.header().conversations();
        match named {
            Some(id) => conversations
                .get_key_value(id)
                .map(|(id, _)| id)
                .ok_or_else(|| self.fault(format!("conversation = \"{}\" is not a conversation in {}", id.as_str(), self.file))),
            None => left_out_conversation(self.chronicle).ok_or_else(|| {
                self.fault(format!(
                    "conversation is left out, but {} has {} conversations; name one",
                    self.file,
                    conversations.len()
                ))
            }),
        }
    }

    fn viewer(&self, viewer: &ActorId) -> Option<StoryboardFault> {
        (!self.chronicle.header().actors().contains_key(viewer))
            .then(|| self.fault(format!("viewer = \"{}\" is not an actor in {}", viewer.as_str(), self.file)))
    }

    /// The event `id` names, with its line, or the fault when it names none. `what` is the field and id, as faults quote them.
    fn event(&self, what: &str, id: &EventId) -> Result<(usize, &'c Event), StoryboardFault> {
        self.chronicle
            .event(id)
            .ok_or_else(|| self.fault(format!("{what} is not an id in {}", self.file)))
    }

    /// The line of `from` or `to`, which names a marker or an event in the scene's conversation.
    fn end(&self, field: &str, id: &EventId, within: Option<&ConversationId>) -> Result<usize, StoryboardFault> {
        let what = quoted(field, id);
        let (line, event) = self.event(&what, id)?;
        match event.kind {
            EventKind::Marker(_) => Ok(line),
            _ => self.in_conversation(&what, event, within).map_or(Ok(line), Err),
        }
    }

    fn in_conversation(&self, what: &str, event: &Event, within: Option<&ConversationId>) -> Option<StoryboardFault> {
        within
            .filter(|&conversation| self.chronicle.conversation_of(event) != Some(conversation))
            .map(|conversation| self.fault(format!("{what} is not in conversation \"{}\"", conversation.as_str())))
    }

    fn in_order(&self, names: &Names, lines: &RangeInclusive<usize>) -> Option<StoryboardFault> {
        (lines.start() > lines.end()).then(|| {
            self.fault(format!(
                "{} (line {}) comes after {} (line {})",
                quoted("from", names.from),
                lines.start(),
                quoted("to", names.to),
                lines.end()
            ))
        })
    }

    /// `tap` names a message or a file in the scene's conversation, between `from` and `to`.
    fn tap(&self, id: &EventId, within: Option<&ConversationId>, lines: Option<&RangeInclusive<usize>>) -> Option<StoryboardFault> {
        let what = quoted("tap", id);
        let (line, event) = match self.event(&what, id) {
            Ok(found) => found,
            Err(fault) => return Some(fault),
        };
        if !matches!(event.kind, EventKind::Message(_) | EventKind::File(_)) {
            return Some(self.fault(format!("{what} is not a message or a file")));
        }
        self.in_conversation(&what, event, within).or_else(|| {
            lines.filter(|lines| !lines.contains(&line)).map(|lines| {
                self.fault(format!(
                    "{what} (line {line}) is not between from and to (lines {} to {})",
                    lines.start(),
                    lines.end()
                ))
            })
        })
    }

    /// Each `trim` key names a message.
    fn trim(&self, id: &EventId) -> Option<StoryboardFault> {
        let what = format!("trim key \"{}\"", id.as_str());
        match self.event(&what, id) {
            Ok((_, event)) if matches!(event.kind, EventKind::Message(_)) => None,
            Ok(_) => Some(self.fault(format!("{what} is not a message"))),
            Err(fault) => Some(fault),
        }
    }
}

/// A field and the id in it, as a fault quotes them: `to = "turn-1.pdf"`.
fn quoted(field: &str, id: &EventId) -> String {
    format!("{field} = \"{}\"", id.as_str())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    /// The faults in a storyboard whose top level is written for `example`'s chronicle and whose only scene is `scene`.
    fn faults(example: &str, scene: &str) -> Vec<String> {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../examples/{example}"));
        let name = example.split('-').take(2).collect::<Vec<_>>().join("-");
        let top = format!("kinesmith = 1\nchronicle = \"{name}.chronicle.jsonl\"\nlayout = \"16:9\"\n[[scene]]\n");
        let storyboard = Storyboard::parse(&format!("{top}{scene}"), &folder).expect("the storyboard parses");
        let chronicle = Chronicle::load(storyboard.chronicle()).unwrap().unwrap();
        check(&storyboard, &chronicle).into_iter().map(|fault| fault.message).collect()
    }

    /// The faults in a `chat` scene over ua-1, from `turn-1` to `turn-1.pdf` unless `fields` sets them.
    fn ua_1(fields: &str) -> Vec<String> {
        let defaults = [("viewer", "\"owner\""), ("from", "\"turn-1\""), ("to", "\"turn-1.pdf\"")]
            .iter()
            .filter(|(field, _)| !fields.contains(&format!("{field} =")))
            .map(|(field, value)| format!("{field} = {value}\n"))
            .collect::<String>();
        faults("ua-1-report", &format!("kind = \"chat\"\n{defaults}{fields}"))
    }

    /// The faults in a `mail` scene over ua-5's `charlie-mail`, with `fields` added.
    fn ua_5_mail(fields: &str) -> Vec<String> {
        faults(
            "ua-5-meeting",
            &format!("kind = \"mail\"\nconversation = \"charlie-mail\"\nviewer = \"charlie\"\n{fields}"),
        )
    }

    #[test]
    fn a_scene_naming_real_things_in_order_passes() {
        assert!(ua_1("tap = \"turn-1.pdf\"\ntrim = { \"turn-1.reply\" = \"Here.\" }").is_empty());
        assert!(ua_5_mail("from = \"part-1\"\nto = \"part-2.charlie.ics\"\ntap = \"part-1.charlie.ics\"").is_empty());
    }

    #[test]
    fn refuses_a_conversation_the_chronicle_does_not_have() {
        assert_eq!(
            ua_1("conversation = \"mail\""),
            ["scene 1 (chat): conversation = \"mail\" is not a conversation in ua-1.chronicle.jsonl"]
        );
    }

    #[test]
    fn refuses_leaving_out_the_conversation_when_there_are_several() {
        let scene = "kind = \"chat\"\nviewer = \"owner\"\nfrom = \"part-1\"\nto = \"part-1.done\"\n";
        assert_eq!(
            faults("ua-5-meeting", scene),
            ["scene 1 (chat): conversation is left out, but ua-5.chronicle.jsonl has 3 conversations; name one"]
        );
    }

    #[test]
    fn refuses_a_viewer_who_is_not_an_actor() {
        assert_eq!(
            ua_1("viewer = \"rita\""),
            ["scene 1 (chat): viewer = \"rita\" is not an actor in ua-1.chronicle.jsonl"]
        );
    }

    #[test]
    fn refuses_an_end_that_is_not_an_id() {
        assert_eq!(
            ua_1("to = \"turn-1.pdff\""),
            ["scene 1 (chat): to = \"turn-1.pdff\" is not an id in ua-1.chronicle.jsonl"]
        );
        assert_eq!(
            ua_1("from = \"turn-0\""),
            ["scene 1 (chat): from = \"turn-0\" is not an id in ua-1.chronicle.jsonl"]
        );
    }

    #[test]
    fn refuses_an_end_in_another_conversation() {
        assert_eq!(
            ua_5_mail("from = \"part-1.ask\"\nto = \"part-2\""),
            ["scene 1 (mail): from = \"part-1.ask\" is not in conversation \"charlie-mail\""]
        );
    }

    #[test]
    fn refuses_from_after_to() {
        assert_eq!(
            ua_1("from = \"turn-2\"\nto = \"turn-1.reply\""),
            ["scene 1 (chat): from = \"turn-2\" (line 14) comes after to = \"turn-1.reply\" (line 12)"]
        );
    }

    #[test]
    fn refuses_a_tap_that_is_not_an_id() {
        assert_eq!(
            ua_1("tap = \"turn-1.pdff\""),
            ["scene 1 (chat): tap = \"turn-1.pdff\" is not an id in ua-1.chronicle.jsonl"]
        );
    }

    #[test]
    fn refuses_a_tap_on_neither_a_message_nor_a_file() {
        assert_eq!(
            ua_1("tap = \"turn-1\""),
            ["scene 1 (chat): tap = \"turn-1\" is not a message or a file"]
        );
    }

    #[test]
    fn refuses_a_tap_in_another_conversation() {
        assert_eq!(
            ua_5_mail("from = \"part-1\"\nto = \"part-2\"\ntap = \"part-1.dana.ics\""),
            ["scene 1 (mail): tap = \"part-1.dana.ics\" is not in conversation \"charlie-mail\""]
        );
    }

    #[test]
    fn refuses_a_tap_outside_from_and_to() {
        assert_eq!(
            ua_1("tap = \"turn-2.pdf\""),
            ["scene 1 (chat): tap = \"turn-2.pdf\" (line 24) is not between from and to (lines 2 to 13)"]
        );
    }

    #[test]
    fn refuses_a_trim_key_that_is_not_a_message() {
        assert_eq!(
            ua_1("trim = { \"turn-1.pdf\" = \"A file\", \"turn-9\" = \"Gone\" }"),
            [
                "scene 1 (chat): trim key \"turn-1.pdf\" is not a message",
                "scene 1 (chat): trim key \"turn-9\" is not an id in ua-1.chronicle.jsonl"
            ]
        );
    }

    #[test]
    fn names_each_scene_by_its_number() {
        let scenes = "kind = \"card\"\ntext = \"Hi\"\nseconds = 1\n[[scene]]\nkind = \"chat\"\nviewer = \"nobody\"\nfrom = \"turn-1\"\nto = \"turn-2\"\n";
        assert_eq!(
            faults("ua-1-report", scenes),
            ["scene 2 (chat): viewer = \"nobody\" is not an actor in ua-1.chronicle.jsonl"]
        );
    }
}
