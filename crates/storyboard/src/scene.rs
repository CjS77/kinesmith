//! Scenes (storyboard schema §2 and §3): one `[[scene]]` table each, of one of six kinds.
//!
//! Every field a scene's kind doesn't list is refused, so a scene that deserialises holds only what the schema allows.

use std::{collections::BTreeMap, num::NonZeroU32, path::PathBuf};

use kinesmith_chronicle::{ActorId, ConversationId, EventId};
use serde::{Deserialize, Deserializer, Serialize};

use crate::transition::{Length, PositiveLength, Transition};

/// One part of a storyboard: the fields every scene may have, and its kind with that kind's own fields.
///
/// The kind is flattened into the scene, so every key the scene's own fields don't take goes to the kind, whose fields refuse any key
/// they don't list. That is why the scene itself needs no `deny_unknown_fields`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Scene {
    pub narration: Option<Narration>,
    pub chapter: Option<String>,
    /// How the scene arrives; `None` when left out, which plays as a cut. Kept apart from an explicit cut because a `zoom` next to an
    /// explicit transition is warned about (§4).
    pub transition_in: Option<Transition>,
    /// How the scene leaves; `None` when left out, which plays as a cut.
    pub transition_out: Option<Transition>,
    pub thumbnail_s: Option<Length>,
    #[serde(flatten)]
    pub kind: SceneKind,
}

/// What the voice says over a scene: its `text`, never empty, starting `offset_s` after the scene does (0 when left out).
/// Valid by construction: deserialisation is the only way to build one.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "NarrationTable")]
pub struct Narration {
    text: String,
    offset_s: Length,
}

impl Narration {
    pub fn text(&self) -> &str {
        &self.text
    }

    /// How long after the scene starts the voice starts.
    pub fn offset_s(&self) -> Length {
        self.offset_s
    }
}

/// A `narration` table as written, before its `text` is checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NarrationTable {
    text: String,
    #[serde(default)]
    offset_s: Length,
}

impl TryFrom<NarrationTable> for Narration {
    type Error = String;

    fn try_from(table: NarrationTable) -> Result<Self, Self::Error> {
        (!table.text.is_empty())
            .then_some(Self {
                text: table.text,
                offset_s: table.offset_s,
            })
            .ok_or_else(|| "a narration's `text` can't be empty".to_string())
    }
}

/// What a scene shows, with the fields of that kind.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum SceneKind {
    Chat(Chat),
    Mail(Mail),
    Pages(Pages),
    Terminal(Terminal),
    Card(Card),
    Still(Still),
}

impl SceneKind {
    /// The kind's name, as written in `kind`.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Chat(_) => "chat",
            Self::Mail(_) => "mail",
            Self::Pages(_) => "pages",
            Self::Terminal(_) => "terminal",
            Self::Card(_) => "card",
            Self::Still(_) => "still",
        }
    }
}

/// A range of one conversation drawn as bubbles on a device.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chat {
    pub conversation: Option<ConversationId>,
    pub from: EventId,
    pub to: EventId,
    pub viewer: ActorId,
    pub device: Option<Device>,
    #[serde(default)]
    pub trim: BTreeMap<EventId, String>,
    pub tap: Option<EventId>,
}

/// A range of one conversation drawn as a thread of mails with sender, subject and attachments.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mail {
    pub conversation: Option<ConversationId>,
    pub from: EventId,
    pub to: EventId,
    pub viewer: ActorId,
    pub device: Option<Device>,
    pub tap: Option<EventId>,
}

/// What a `chat` or `mail` scene is drawn on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Device {
    #[default]
    Phone,
    Tablet,
    Browser,
}

/// A document's pages: either a PDF `file`, with the `pages` to show (all if left out) and an optional `before`, or a list of
/// `images`. Exactly one of `file` and `images` is given, and `pages` and `before` only with `file`; neither list may be empty.
/// Valid by construction: deserialisation is the only way to build one.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "PagesTable")]
pub struct Pages {
    file: Option<PathBuf>,
    pages: Vec<NonZeroU32>,
    before: Option<PathBuf>,
    images: Vec<PathBuf>,
    r#move: Move,
    callouts: Vec<Callout>,
    seconds: PositiveLength,
}

impl Pages {
    /// The PDF the pages come from, when they don't come from `images`.
    pub fn file(&self) -> Option<&PathBuf> {
        self.file.as_ref()
    }

    /// The pages of `file` to show; empty means every page.
    pub fn pages(&self) -> &[NonZeroU32] {
        &self.pages
    }

    /// The PDF this one is compared against, when there is one.
    pub fn before(&self) -> Option<&PathBuf> {
        self.before.as_ref()
    }

    /// The pictures shown as pages, when there is no `file`; empty otherwise.
    pub fn images(&self) -> &[PathBuf] {
        &self.images
    }

    pub fn r#move(&self) -> Move {
        self.r#move
    }

    pub fn callouts(&self) -> &[Callout] {
        &self.callouts
    }

    pub fn seconds(&self) -> PositiveLength {
        self.seconds
    }
}

/// A `pages` table as written, before the rules on `file` and `images` are checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PagesTable {
    file: Option<PathBuf>,
    pages: Option<Vec<NonZeroU32>>,
    before: Option<PathBuf>,
    images: Option<Vec<PathBuf>>,
    #[serde(default)]
    r#move: Move,
    #[serde(default)]
    callouts: Vec<Callout>,
    seconds: PositiveLength,
}

impl TryFrom<PagesTable> for Pages {
    type Error = String;

    fn try_from(table: PagesTable) -> Result<Self, Self::Error> {
        check_pages_source(&table)?;
        Ok(Self {
            file: table.file,
            pages: table.pages.unwrap_or_default(),
            before: table.before,
            images: table.images.unwrap_or_default(),
            r#move: table.r#move,
            callouts: table.callouts,
            seconds: table.seconds,
        })
    }
}

fn check_pages_source(table: &PagesTable) -> Result<(), String> {
    match (&table.file, &table.images) {
        (Some(_), Some(_)) => Err("a pages scene takes `file` or `images`, not both".to_string()),
        (None, None) => Err("a pages scene needs `file` or `images`".to_string()),
        (None, Some(images)) if images.is_empty() => Err("a pages scene's `images` can't be empty".to_string()),
        (None, Some(_)) if table.pages.is_some() || table.before.is_some() => {
            Err("`pages` and `before` go only with `file`, not with `images`".to_string())
        }
        _ if table.pages.as_ref().is_some_and(Vec::is_empty) => {
            Err("a pages scene's `pages` can't be empty; leave it out to show every page".to_string())
        }
        _ => Ok(()),
    }
}

/// How a `pages` scene moves over its pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Move {
    #[default]
    None,
    Pan,
    Zoom,
}

/// A note on a `pages` scene. `at` is `[x, y]`, each from 0 to 1 across and down the page, where it points; without `at` it sits
/// beside the page. Valid by construction: deserialisation is the only way to build one.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Callout {
    page: NonZeroU32,
    text: String,
    #[serde(default, deserialize_with = "point_on_page")]
    at: Option<[f64; 2]>,
}

impl Callout {
    pub fn page(&self) -> NonZeroU32 {
        self.page
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Where on the page the note points, `[x, y]` from 0 to 1; `None` when it sits beside the page.
    pub fn at(&self) -> Option<[f64; 2]> {
        self.at
    }
}

fn point_on_page<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<[f64; 2]>, D::Error> {
    let at = <[f64; 2]>::deserialize(deserializer)?;
    at.iter()
        .all(|coordinate| (0.0..=1.0).contains(coordinate))
        .then_some(Some(at))
        .ok_or_else(|| serde::de::Error::custom(format!("a callout's `at` must be from 0 to 1 across and down, not {at:?}")))
}

/// An asciicast `file`, played through asciinema-player.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Terminal {
    pub file: PathBuf,
}

/// Text on its own, for title and end cards. Its `text` may hold `{duration}` and `{length}`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub text: String,
    pub seconds: PositiveLength,
}

/// One picture, such as a screenshot, with an optional `label`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Still {
    pub file: PathBuf,
    pub label: Option<String>,
    pub seconds: PositiveLength,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Storyboard {
        scene: Vec<Scene>,
    }

    fn parse(table: &str) -> Result<Scene, toml::de::Error> {
        toml::from_str(table)
    }

    fn refused(table: &str) -> String {
        parse(table).expect_err("should be refused").to_string()
    }

    fn scenes(storyboard: &str) -> Vec<Scene> {
        toml::from_str::<Storyboard>(storyboard).expect("every scene parses").scene
    }

    fn pages(table: &str) -> Pages {
        let SceneKind::Pages(pages) = parse(&format!("kind = \"pages\"\nseconds = 1\n{table}")).unwrap().kind else {
            panic!("expected a pages scene");
        };
        pages
    }

    const CHAT: &str = "kind = \"chat\"\nviewer = \"owner\"\nfrom = \"a\"\nto = \"b\"\n";
    const MAIL: &str = "kind = \"mail\"\nviewer = \"owner\"\nfrom = \"a\"\nto = \"b\"\n";
    const PAGES: &str = "kind = \"pages\"\nfile = \"a.pdf\"\nseconds = 1\n";
    const TERMINAL: &str = "kind = \"terminal\"\nfile = \"a.cast\"\n";
    const CARD: &str = "kind = \"card\"\ntext = \"Hello\"\nseconds = 1\n";
    const STILL: &str = "kind = \"still\"\nfile = \"a.png\"\nseconds = 1\n";
    const EVERY_KIND: [&str; 6] = [CHAT, MAIL, PAGES, TERMINAL, CARD, STILL];

    #[test]
    fn parses_every_scene_of_the_ua_1_example() {
        assert_eq!(scenes(include_str!("../../../examples/ua-1-report/ua-1.storyboard.toml")).len(), 6);
    }

    #[test]
    fn parses_every_scene_of_the_ua_5_example() {
        assert_eq!(scenes(include_str!("../../../examples/ua-5-meeting/ua-5.storyboard.toml")).len(), 8);
    }

    #[test]
    fn parses_every_kind_with_only_its_needed_fields() {
        EVERY_KIND
            .iter()
            .for_each(|table| assert!(parse(table).is_ok(), "refused:\n{table}"));
    }

    #[test]
    fn parses_the_fields_every_scene_may_have() {
        let scene = parse(&format!(
            "{CARD}narration = {{ text = \"Hi\", offset_s = 0.5 }}\nchapter = \"One\"\nthumbnail_s = 0.5\ntransition_out = {{ kind = \"fade\", duration_s = 1.0 }}\n"
        ))
        .unwrap();
        let narration = scene.narration.unwrap();
        assert_eq!((narration.text(), narration.offset_s().seconds()), ("Hi", 0.5));
        assert_eq!(scene.chapter.as_deref(), Some("One"));
        assert_eq!(scene.thumbnail_s.map(Length::seconds), Some(0.5));
        assert_eq!(scene.transition_in, None);
        assert!(matches!(scene.transition_out, Some(Transition::Fade(_))));
    }

    #[test]
    fn parses_a_full_chat() {
        let table = format!("{CHAT}conversation = \"hq\"\ndevice = \"tablet\"\ntap = \"b\"\ntrim = {{ e7 = \"Here is the report.\" }}\n");
        let SceneKind::Chat(chat) = parse(&table).unwrap().kind else {
            panic!("expected a chat scene");
        };
        assert_eq!(chat.conversation.as_ref().map(ConversationId::as_str), Some("hq"));
        assert_eq!(chat.device, Some(Device::Tablet));
        assert_eq!(chat.tap.as_ref().map(EventId::as_str), Some("b"));
        assert_eq!(
            chat.trim
                .into_iter()
                .map(|(id, text)| (id.as_str().to_string(), text))
                .collect::<Vec<_>>(),
            [("e7".to_string(), "Here is the report.".to_string())]
        );
    }

    #[test]
    fn parses_pages_from_a_file() {
        let pages = pages("file = \"b.pdf\"\npages = [1, 3]\nbefore = \"a.pdf\"\nmove = \"zoom\"\n");
        assert_eq!(pages.file(), Some(&PathBuf::from("b.pdf")));
        assert_eq!(pages.pages().iter().map(|page| page.get()).collect::<Vec<_>>(), [1, 3]);
        assert_eq!(pages.before(), Some(&PathBuf::from("a.pdf")));
        assert_eq!(pages.r#move(), Move::Zoom);
    }

    #[test]
    fn parses_pages_from_images() {
        let pages = pages("images = [\"1.png\", \"2.png\"]\n");
        assert_eq!(pages.images(), [PathBuf::from("1.png"), PathBuf::from("2.png")]);
        assert_eq!(pages.r#move(), Move::None);
    }

    #[test]
    fn parses_callouts_with_and_without_at() {
        let pages = pages("file = \"a.pdf\"\ncallouts = [{ page = 1, text = \"Here\", at = [0, 1.0] }, { page = 2, text = \"Beside\" }]\n");
        assert_eq!(
            pages.callouts().iter().map(Callout::at).collect::<Vec<_>>(),
            [Some([0.0, 1.0]), None]
        );
    }

    #[test]
    fn a_narration_offset_defaults_to_zero() {
        let narration = parse(&format!("{CARD}narration = {{ text = \"Hi\" }}\n"))
            .unwrap()
            .narration
            .unwrap();
        assert_eq!(narration.offset_s().seconds(), 0.0);
    }

    #[test]
    fn refuses_an_empty_narration() {
        assert!(refused(&format!("{CARD}narration = {{ text = \"\" }}\n")).contains("`text` can't be empty"));
    }

    #[test]
    fn refuses_narration_as_a_plain_string() {
        assert!(parse(&format!("{CARD}narration = \"Hi\"\n")).is_err());
    }

    #[test]
    fn refuses_an_unknown_kind() {
        assert!(refused("kind = \"slideshow\"\nseconds = 1\n").contains("slideshow"));
    }

    #[test]
    fn refuses_an_unknown_field_on_every_kind() {
        EVERY_KIND.iter().for_each(|table| {
            assert!(
                refused(&format!("{table}colour = \"red\"\n")).contains("colour"),
                "accepted:\n{table}"
            )
        });
    }

    #[test]
    fn refuses_a_field_from_another_kind() {
        [
            (MAIL, "trim", "{ a = \"x\" }"),
            (CHAT, "seconds", "1"),
            (PAGES, "label", "\"x\""),
            (CARD, "file", "\"a.png\""),
            (TERMINAL, "seconds", "1"),
            (STILL, "text", "\"x\""),
        ]
        .iter()
        .for_each(|(table, name, value)| {
            assert!(
                refused(&format!("{table}{name} = {value}\n")).contains(&format!("unknown field `{name}`")),
                "accepted `{name}` on:\n{table}"
            )
        });
    }

    #[test]
    fn refuses_pages_with_both_file_and_images() {
        assert!(refused(&format!("{PAGES}images = [\"1.png\"]\n")).contains("not both"));
    }

    #[test]
    fn refuses_pages_with_neither_file_nor_images() {
        assert!(refused("kind = \"pages\"\nseconds = 1\n").contains("needs `file` or `images`"));
    }

    #[test]
    fn refuses_pages_with_no_images() {
        assert!(refused("kind = \"pages\"\nseconds = 1\nimages = []\n").contains("`images` can't be empty"));
    }

    #[test]
    fn refuses_an_empty_list_of_pages() {
        assert!(refused(&format!("{PAGES}pages = []\n")).contains("`pages` can't be empty"));
    }

    #[test]
    fn refuses_page_numbers_with_images() {
        assert!(refused("kind = \"pages\"\nseconds = 1\nimages = [\"1.png\"]\npages = [1]\n").contains("only with `file`"));
    }

    #[test]
    fn refuses_before_with_images() {
        assert!(refused("kind = \"pages\"\nseconds = 1\nimages = [\"1.png\"]\nbefore = \"a.pdf\"\n").contains("only with `file`"));
    }

    #[test]
    fn refuses_page_zero() {
        assert!(parse(&format!("{PAGES}pages = [0]\n")).is_err());
    }

    #[test]
    fn refuses_a_callout_at_outside_0_to_1() {
        ["[1.5, 0.5]", "[0.5, -0.1]"].iter().for_each(|at| {
            let table = format!("{PAGES}callouts = [{{ page = 1, text = \"Here\", at = {at} }}]\n");
            assert!(refused(&table).contains("from 0 to 1"), "accepted {at}");
        });
    }

    #[test]
    fn refuses_a_card_with_no_seconds() {
        assert!(refused("kind = \"card\"\ntext = \"Hello\"\n").contains("seconds"));
    }

    #[test]
    fn refuses_non_positive_seconds() {
        assert!(refused("kind = \"card\"\ntext = \"Hello\"\nseconds = 0\n").contains("more than zero"));
    }

    #[test]
    fn refuses_an_unknown_device() {
        assert!(refused(&format!("{CHAT}device = \"watch\"\n")).contains("watch"));
    }
}
