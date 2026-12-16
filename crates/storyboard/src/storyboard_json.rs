//! The storyboard JSON (`schema/storyboard-json.md`): the form of a checked storyboard the player reads each scene's content from.

use serde::Serialize;

use crate::{
    Layout, Storyboard,
    scene::{Scene, SceneKind},
};

/// The storyboard JSON's format version.
const FORMAT_VERSION: u64 = 1;

/// Writes `storyboard` as the storyboard JSON.
pub fn storyboard_json(storyboard: &Storyboard) -> serde_json::Value {
    serde_json::to_value(StoryboardJson::from(storyboard)).expect("the storyboard JSON is always representable")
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
}

impl<'a> From<&'a Storyboard> for StoryboardJson<'a> {
    fn from(storyboard: &'a Storyboard) -> Self {
        Self {
            kinesmith: FORMAT_VERSION,
            layout: storyboard.layout(),
            show_skips: storyboard.pace().show_skips(),
            scenes: storyboard.scenes().iter().map(SceneJson::from).collect(),
        }
    }
}

impl<'a> From<&'a Scene> for SceneJson<'a> {
    fn from(scene: &'a Scene) -> Self {
        let text = match &scene.kind {
            SceneKind::Card(card) => Some(card.text.as_str()),
            _ => None,
        };
        Self {
            kind: scene.kind.name(),
            text,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use serde_json::json;

    use super::*;

    fn written(file: &str) -> serde_json::Value {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples").join(file);
        storyboard_json(
            &Storyboard::load(path)
                .expect("the example is read")
                .expect("the example is a storyboard"),
        )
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
        assert_eq!(json["scenes"][1], json!({ "kind": "chat" }));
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
        assert_eq!(json["scenes"][7]["text"], "Real session: {duration}. Shown in {length}.");
    }
}
