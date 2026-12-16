//! The storyboard JSON (`schema/storyboard-json.md`): the form of a checked storyboard the player reads each scene's content from.

use std::path::Path;

use kinesmith_chronicle::{ActorId, Chronicle, ConversationId, EventId};
use serde::Serialize;

use crate::{
    FilesOnDisk, Layout, Storyboard,
    anchors::left_out_conversation,
    scene::{Callout, Device, Move, Pages, Scene, SceneKind},
};

/// The storyboard JSON's format version.
const FORMAT_VERSION: u64 = 1;

/// Writes `storyboard`, checked against `chronicle` and the `files` on disk, as the storyboard JSON.
pub fn storyboard_json(storyboard: &Storyboard, chronicle: &Chronicle, files: &FilesOnDisk) -> serde_json::Value {
    serde_json::to_value(StoryboardJson::new(storyboard, chronicle, files)).expect("the storyboard JSON is always representable")
}

#[derive(Serialize)]
struct StoryboardJson<'a> {
    kinesmith: u64,
    layout: Layout,
    show_skips: bool,
    scenes: Vec<SceneJson<'a>>,
}

#[derive(Serialize)]
struct SceneJson<'a> {
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    conversation: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    viewer: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    device: Option<Device>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tap: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<&'a Path>,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pages: Option<Vec<u32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    before: Option<&'a Path>,
    #[serde(rename = "move", skip_serializing_if = "Option::is_none")]
    r#move: Option<Move>,
    #[serde(skip_serializing_if = "Option::is_none")]
    callouts: Option<&'a [Callout]>,
}

impl<'a> StoryboardJson<'a> {
    fn new(storyboard: &'a Storyboard, chronicle: &'a Chronicle, files: &FilesOnDisk) -> Self {
        Self {
            kinesmith: FORMAT_VERSION,
            layout: storyboard.layout(),
            show_skips: storyboard.pace().show_skips(),
            scenes: storyboard
                .scenes()
                .iter()
                .map(|scene| SceneJson::new(scene, storyboard, chronicle, files))
                .collect(),
        }
    }
}

impl<'a> SceneJson<'a> {
    fn new(scene: &'a Scene, storyboard: &Storyboard, chronicle: &'a Chronicle, files: &FilesOnDisk) -> Self {
        let bare = Self {
            kind: scene.kind.name(),
            text: None,
            conversation: None,
            viewer: None,
            device: None,
            tap: None,
            file: None,
            label: None,
            pages: None,
            before: None,
            r#move: None,
            callouts: None,
        };
        match &scene.kind {
            SceneKind::Card(card) => Self {
                text: Some(card.text.as_str()),
                ..bare
            },
            SceneKind::Chat(chat) => Self {
                tap: chat.tap.as_ref().map(EventId::as_str),
                ..bare.drawn_on(chat.conversation.as_ref(), &chat.viewer, chronicle, storyboard.device_for(scene))
            },
            SceneKind::Mail(mail) => bare.drawn_on(mail.conversation.as_ref(), &mail.viewer, chronicle, storyboard.device_for(scene)),
            SceneKind::Pages(pages) => bare.pages(pages, storyboard, files),
            SceneKind::Still(still) => Self {
                file: Some(still.file.as_path()),
                label: still.label.as_deref(),
                ..bare
            },
            SceneKind::Terminal(_) => bare,
        }
    }

    /// A `pages` scene's PDF, the pages it shows, the PDF it is compared against, its move and its callouts.
    fn pages(self, pages: &'a Pages, storyboard: &Storyboard, files: &FilesOnDisk) -> Self {
        Self {
            file: pages.file().map(|file| file.as_path()),
            pages: pages.file().map(|file| shown_pages(pages, storyboard, files, file)),
            before: pages.before().map(|before| before.as_path()),
            r#move: Some(pages.r#move()),
            callouts: Some(pages.callouts()),
            ..self
        }
    }

    /// A `chat` or `mail` scene's conversation, viewer and device; a left-out conversation is the chronicle's one.
    fn drawn_on(self, conversation: Option<&'a ConversationId>, viewer: &'a ActorId, chronicle: &'a Chronicle, device: Device) -> Self {
        Self {
            conversation: conversation
                .or_else(|| left_out_conversation(chronicle))
                .map(ConversationId::as_str),
            viewer: Some(viewer.as_str()),
            device: Some(device),
            ..self
        }
    }
}

/// The page numbers a `pages` scene shows of `file`: those it names, else every page the survey counted.
pub fn shown_pages(pages: &Pages, storyboard: &Storyboard, files: &FilesOnDisk, file: &Path) -> Vec<u32> {
    match pages.pages() {
        [] => (1..=files.page_count(storyboard, file).unwrap_or(0)).collect(),
        named => named.iter().map(|page| page.get()).collect(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use serde_json::json;

    use super::*;

    fn written(file: &str) -> serde_json::Value {
        let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let storyboard = Storyboard::load(examples.join(file))
            .expect("the example is read")
            .expect("the example is a storyboard");
        let chronicle = Chronicle::load(storyboard.chronicle())
            .expect("the chronicle is read")
            .expect("the chronicle is valid");
        storyboard_json(&storyboard, &chronicle, &FilesOnDisk::survey(&storyboard))
    }

    fn kinds(json: &serde_json::Value) -> Vec<&str> {
        json["scenes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|scene| scene["kind"].as_str().unwrap())
            .collect()
    }

    #[test]
    fn writes_the_ua_1_example() {
        let json = written("ua-1-report/ua-1.storyboard.toml");
        assert_eq!(
            (&json["kinesmith"], &json["layout"], &json["show_skips"]),
            (&json!(1), &json!("16:9"), &json!(true))
        );
        assert_eq!(kinds(&json), ["card", "chat", "pages", "chat", "pages", "card"]);
        assert_eq!(
            json["scenes"][0],
            json!({ "kind": "card", "text": "A finished report, from one message." })
        );
        let chat = |tap| json!({ "kind": "chat", "conversation": "hq", "viewer": "owner", "device": "phone", "tap": tap });
        assert_eq!((&json["scenes"][1], &json["scenes"][3]), (&chat("turn-1.pdf"), &chat("turn-2.pdf")));
        assert_eq!(
            json["scenes"][2],
            json!({
                "kind": "pages",
                "file": "assets/report-v1.pdf",
                "pages": [1, 2],
                "move": "pan",
                "callouts": [{ "page": 1, "text": "The standard template", "at": [0.5, 0.06] }]
            })
        );
        assert_eq!(
            json["scenes"][4],
            json!({
                "kind": "pages",
                "file": "assets/report-v2.pdf",
                "pages": [1, 2],
                "before": "assets/report-v1.pdf",
                "move": "none",
                "callouts": []
            })
        );
        assert_eq!(json["scenes"][5]["text"], "Real session: {duration}. Shown in {length}.");
    }

    #[test]
    fn writes_the_ua_5_example() {
        let json = written("ua-5-meeting/ua-5.storyboard.toml");
        assert_eq!(
            (&json["kinesmith"], &json["layout"], &json["show_skips"]),
            (&json!(1), &json!("16:9"), &json!(true))
        );
        assert_eq!(kinds(&json), ["card", "chat", "mail", "mail", "chat", "still", "mail", "card"]);
        let drawn =
            |kind, conversation, viewer, device| json!({ "kind": kind, "conversation": conversation, "viewer": viewer, "device": device });
        assert_eq!(json["scenes"][1], drawn("chat", "hq", "owner", "phone"));
        assert_eq!(json["scenes"][2], drawn("mail", "charlie-mail", "charlie", "browser"));
        assert_eq!(json["scenes"][3], drawn("mail", "dana-mail", "dana", "browser"));
        assert_eq!(json["scenes"][4], drawn("chat", "hq", "owner", "phone"));
        assert_eq!(
            json["scenes"][5],
            json!({ "kind": "still", "file": "assets/calendar.png", "label": "Rita's calendar, Friday 18 December" })
        );
        assert_eq!(json["scenes"][6], drawn("mail", "charlie-mail", "charlie", "browser"));
        assert_eq!(json["scenes"][7]["text"], "Real session: {duration}. Shown in {length}.");
    }
}
