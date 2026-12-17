//! A storyboard's top level (storyboard schema §1), loaded from its `.storyboard.toml`.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Deserializer, Serialize};
use toml::{Table, Value};

use crate::{
    StoryboardFault,
    scene::{Device, Scene, SceneKind},
    transition::Length,
};

/// The only storyboard format version this kinesmith reads.
const FORMAT_VERSION: u64 = 1;

/// How to tell a chronicle: its layout, voice, pace, scenes and music cues. Valid by construction: it always has a scene.
#[derive(Debug)]
pub struct Storyboard {
    folder: PathBuf,
    chronicle: PathBuf,
    layout: Layout,
    voice: Option<String>,
    device: Option<Device>,
    pace: Pace,
    scenes: Vec<Scene>,
    music: Vec<MusicCue>,
}

/// The print's shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum Layout {
    #[serde(rename = "16:9")]
    SixteenByNine,
    #[serde(rename = "9:16")]
    NineBySixteen,
}

/// The storyboard's pacing settings. Valid by construction: an idle limit is more than zero, a hold zero or more.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pace {
    #[serde(default, deserialize_with = "positive_seconds")]
    idle_limit_s: Option<f64>,
    #[serde(default = "shown")]
    show_skips: bool,
    #[serde(default = "default_hold")]
    hold_s: Length,
}

impl Pace {
    /// Waits longer than this many seconds of chronicle time are skipped; none are when it is `None`.
    pub fn idle_limit_s(&self) -> Option<f64> {
        self.idle_limit_s
    }

    /// Whether a skip chip is drawn at each skip.
    pub fn show_skips(&self) -> bool {
        self.show_skips
    }

    /// How long a `chat` or `mail` scene stays on screen after its last event.
    pub fn hold(&self) -> Length {
        self.hold_s
    }
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            idle_limit_s: None,
            show_skips: shown(),
            hold_s: default_hold(),
        }
    }
}

fn shown() -> bool {
    true
}

fn default_hold() -> Length {
    Length::try_from(1.5).expect("1.5 seconds is a length")
}

fn positive_seconds<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<f64>, D::Error> {
    let seconds = f64::deserialize(deserializer)?;
    (seconds.is_finite() && seconds > 0.0)
        .then_some(Some(seconds))
        .ok_or_else(|| serde::de::Error::custom(format!("`idle_limit_s` must be more than zero seconds, not {seconds}")))
}

/// A sound file mixed under the print, from `from` to `to`: each `"start"`, `"end"` or a chapter's name.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MusicCue {
    pub file: PathBuf,
    pub from: String,
    pub to: String,
    /// A note in words on how the track sits in the mix. kinesmith keeps it and never reads it.
    pub direction: String,
}

/// The storyboard as written, before its version and scenes are checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StoryboardTable {
    kinesmith: u64,
    chronicle: PathBuf,
    layout: Layout,
    voice: Option<String>,
    device: Option<Device>,
    #[serde(default)]
    pace: Pace,
    #[serde(default)]
    scene: Vec<Table>,
    #[serde(default)]
    music: Vec<MusicCue>,
}

impl Storyboard {
    /// Reads the storyboard at `path`. The outer result is the file failing to be read, which is an error, not a fault; the inner
    /// one is the storyboard, or the first fault that stops it.
    pub fn load(path: impl AsRef<Path>) -> io::Result<Result<Self, StoryboardFault>> {
        let path = path.as_ref();
        let text = fs::read_to_string(path)?;
        let folder = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        Ok(Self::parse(&text, folder))
    }

    /// Parses a storyboard's text; `folder` is the storyboard's own folder, which every path it names is relative to.
    pub(crate) fn parse(text: &str, folder: &Path) -> Result<Self, StoryboardFault> {
        let table: StoryboardTable = toml::from_str(text).map_err(|e| toml_fault(text, &e))?;
        check_version(table.kinesmith)?;
        check_has_scenes(&table.scene)?;
        Ok(Self {
            folder: folder.to_path_buf(),
            chronicle: folder.join(table.chronicle),
            layout: table.layout,
            voice: table.voice,
            device: table.device,
            pace: table.pace,
            scenes: scenes(table.scene)?,
            music: table.music,
        })
    }

    /// The storyboard's own folder: the paths its scenes and music cues name are relative to it.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The chronicle's path: the storyboard's `chronicle`, joined to the storyboard's folder.
    pub fn chronicle(&self) -> &Path {
        &self.chronicle
    }

    pub fn layout(&self) -> Layout {
        self.layout
    }

    /// The voice that speaks the narration, when the storyboard names one.
    pub fn voice(&self) -> Option<&str> {
        self.voice.as_deref()
    }

    pub fn pace(&self) -> &Pace {
        &self.pace
    }

    /// The scenes, in order. Never empty.
    pub fn scenes(&self) -> &[Scene] {
        &self.scenes
    }

    pub fn music(&self) -> &[MusicCue] {
        &self.music
    }

    /// What `scene` is drawn on: its own `device`, else the storyboard's, else a phone.
    pub fn device_for(&self, scene: &Scene) -> Device {
        let own = match &scene.kind {
            SceneKind::Chat(chat) => chat.device,
            SceneKind::Mail(mail) => mail.device,
            SceneKind::Pages(_) | SceneKind::Terminal(_) | SceneKind::Card(_) | SceneKind::Still(_) => None,
        };
        own.or(self.device).unwrap_or_default()
    }
}

/// A fault toml found in the text, placed by its line when toml gives one.
fn toml_fault(text: &str, error: &toml::de::Error) -> StoryboardFault {
    error.span().map_or_else(
        || StoryboardFault::new(error.message()),
        |span| StoryboardFault::at_line(text[..span.start].matches('\n').count() + 1, error.message()),
    )
}

fn check_version(version: u64) -> Result<(), StoryboardFault> {
    (version == FORMAT_VERSION).then_some(()).ok_or_else(|| {
        StoryboardFault::new(format!(
            "`kinesmith` is {version}, but only storyboard format version {FORMAT_VERSION} can be read"
        ))
    })
}

fn check_has_scenes(scenes: &[Table]) -> Result<(), StoryboardFault> {
    (!scenes.is_empty())
        .then_some(())
        .ok_or_else(|| StoryboardFault::new("a storyboard needs at least one `[[scene]]`"))
}

fn scenes(tables: Vec<Table>) -> Result<Vec<Scene>, StoryboardFault> {
    tables
        .into_iter()
        .enumerate()
        .map(|(index, table)| scene(index + 1, table))
        .collect()
}

/// Reads one `[[scene]]` table, the `number`th, into a scene, or a fault naming the scene's number, its kind and the field.
fn scene(number: usize, table: Table) -> Result<Scene, StoryboardFault> {
    Scene::deserialize(Value::Table(table.clone())).map_err(|e| {
        let kind = table.get("kind").and_then(Value::as_str);
        StoryboardFault::in_scene(number, kind, &naming_its_field(&table, e.message()))
    })
}

/// serde names the field in an unknown or missing field's message, but not in a bad value's, nor in any fault inside a nested table
/// such as `transition_out`: the kind's fields are flattened into the scene, which loses where the fault was. The field is the one that
/// gives the same message when it is the only one beside `kind`; `kind` is tried on its own first, so a bad kind is named as such. The
/// field is named in front of the message unless the message already names it.
fn naming_its_field(table: &Table, message: &str) -> String {
    std::iter::once("kind")
        .chain(table.keys().map(String::as_str).filter(|key| *key != "kind"))
        .find(|key| message_with_only(table, key).is_some_and(|alone| alone == message))
        .filter(|key| !message.contains(&format!("`{key}`")))
        .map_or_else(|| message.to_string(), |key| format!("`{key}`: {message}"))
}

/// A key no scene takes. It sorts after every field's name, so serde, reading a table's fields in order, reaches it last.
const REFUSED_LAST: &str = "~";

/// The message reading `table` gives when it holds only `kind`, `key` and [`REFUSED_LAST`], if it gives one. The refused key fails the
/// probe once every field before it has been read, so only a fault in `key` or `kind` comes out of it: never a missing field, nor a
/// rule a kind checks across its fields after reading them all, which would otherwise be pinned on whichever field the probe held.
fn message_with_only(table: &Table, key: &str) -> Option<String> {
    let only = table
        .iter()
        .filter(|(name, _)| *name == "kind" || *name == key)
        .map(|(name, value)| (name.clone(), value.clone()))
        .chain(std::iter::once((REFUSED_LAST.to_string(), Value::Boolean(true))))
        .collect();
    Scene::deserialize(Value::Table(only)).err().map(|e| e.message().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOP: &str = "kinesmith = 1\nchronicle = \"a.chronicle.jsonl\"\nlayout = \"9:16\"\n";
    const CARD: &str = "[[scene]]\nkind = \"card\"\ntext = \"Hello\"\nseconds = 1\n";
    const CHAT: &str = "[[scene]]\nkind = \"chat\"\nviewer = \"owner\"\nfrom = \"a\"\nto = \"b\"\n";

    fn parse(text: &str) -> Result<Storyboard, StoryboardFault> {
        Storyboard::parse(text, Path::new("films"))
    }

    fn refusal(text: &str) -> String {
        parse(text).expect_err("the storyboard was accepted").message
    }

    fn example(file: &str) -> Storyboard {
        Storyboard::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples").join(file))
            .expect("the example is read")
            .expect("the example is a storyboard")
    }

    #[test]
    fn loads_the_ua_1_example() {
        let storyboard = example("ua-1-report/ua-1.storyboard.toml");
        assert_eq!(storyboard.scenes().len(), 6);
        assert!(storyboard.chronicle().ends_with("examples/ua-1-report/ua-1.chronicle.jsonl"));
        assert_eq!(storyboard.layout(), Layout::SixteenByNine);
        assert_eq!(storyboard.voice(), Some("narrator"));
        assert_eq!(storyboard.pace().idle_limit_s(), Some(2.0));
        assert!(storyboard.pace().show_skips());
    }

    #[test]
    fn loads_the_ua_5_example() {
        assert_eq!(example("ua-5-meeting/ua-5.storyboard.toml").scenes().len(), 8);
    }

    #[test]
    fn a_missing_file_is_an_error_not_a_fault() {
        assert!(Storyboard::load("no/such.storyboard.toml").is_err());
    }

    #[test]
    fn parses_the_least_a_storyboard_needs() {
        let storyboard = parse(&format!("{TOP}{CARD}")).unwrap();
        assert_eq!(storyboard.chronicle(), Path::new("films/a.chronicle.jsonl"));
        assert_eq!(storyboard.layout(), Layout::NineBySixteen);
        assert_eq!(storyboard.voice(), None);
        assert_eq!(storyboard.pace().idle_limit_s(), None);
        assert!(storyboard.pace().show_skips());
        assert_eq!(storyboard.pace().hold().seconds(), 1.5);
        assert!(storyboard.music().is_empty());
    }

    #[test]
    fn parses_pace_and_music() {
        let music = "[[music]]\nfile = \"a.mp3\"\nfrom = \"start\"\nto = \"Moving it\"\ndirection = \"quiet\"\n";
        let text = format!("{TOP}{CARD}[pace]\nshow_skips = false\n{music}");
        let storyboard = parse(&text).unwrap();
        assert!(!storyboard.pace().show_skips());
        let cue = &storyboard.music()[0];
        assert_eq!(
            (cue.from.as_str(), cue.to.as_str(), cue.direction.as_str()),
            ("start", "Moving it", "quiet")
        );
    }

    #[test]
    fn a_scene_is_drawn_on_its_own_device_else_the_storyboards_else_a_phone() {
        let scenes = format!("{CHAT}{CHAT}device = \"browser\"\n");
        let devices = |storyboard: Storyboard| {
            storyboard
                .scenes()
                .iter()
                .map(|scene| storyboard.device_for(scene))
                .collect::<Vec<_>>()
        };
        assert_eq!(devices(parse(&format!("{TOP}{scenes}")).unwrap()), [Device::Phone, Device::Browser]);
        assert_eq!(
            devices(parse(&format!("{TOP}device = \"tablet\"\n{scenes}")).unwrap()),
            [Device::Tablet, Device::Browser]
        );
    }

    #[test]
    fn refuses_a_wrong_version() {
        assert!(refusal(&format!("{}{CARD}", TOP.replace("kinesmith = 1", "kinesmith = 2"))).contains("version 1"));
    }

    #[test]
    fn refuses_an_unknown_layout() {
        assert_eq!(
            refusal(&format!("{}{CARD}", TOP.replace("9:16", "4:3"))),
            "line 3: unknown variant `4:3`, expected `16:9` or `9:16`"
        );
    }

    #[test]
    fn refuses_a_storyboard_with_no_scenes() {
        assert!(refusal(TOP).contains("at least one `[[scene]]`"));
    }

    #[test]
    fn refuses_an_unknown_top_level_field() {
        assert!(refusal(&format!("{TOP}colour = \"red\"\n{CARD}")).starts_with("line 4: unknown field `colour`"));
    }

    #[test]
    fn refuses_a_music_cue_with_no_direction() {
        assert!(refusal(&format!("{TOP}{CARD}[[music]]\nfile = \"a.mp3\"\nfrom = \"start\"\nto = \"end\"\n")).contains("`direction`"));
    }

    #[test]
    fn refuses_a_non_positive_idle_limit() {
        assert!(refusal(&format!("{TOP}{CARD}[pace]\nidle_limit_s = 0\n")).contains("more than zero"));
    }

    #[test]
    fn accepts_a_zero_hold() {
        assert_eq!(
            parse(&format!("{TOP}{CARD}[pace]\nhold_s = 0\n")).unwrap().pace().hold().seconds(),
            0.0
        );
    }

    #[test]
    fn refuses_a_negative_hold() {
        assert!(refusal(&format!("{TOP}{CARD}[pace]\nhold_s = -1\n")).contains("zero or more"));
    }

    #[test]
    fn a_default_pace_holds_for_one_and_a_half_seconds() {
        assert_eq!(Pace::default().hold().seconds(), 1.5);
    }

    #[test]
    fn a_syntax_fault_carries_its_line() {
        assert!(refusal(&format!("{TOP}[[scene]\n")).starts_with("line 4: "));
    }

    #[test]
    fn an_unknown_scene_field_names_the_scene_its_kind_and_the_field() {
        assert!(refusal(&format!("{TOP}{CARD}{CARD}{CHAT}viewr = \"x\"\n")).starts_with("scene 3 (chat): unknown field `viewr`"));
    }

    #[test]
    fn a_bad_scene_value_names_the_scene_its_kind_and_the_field() {
        assert_eq!(
            refusal(&format!("{TOP}{CARD}{}", CARD.replace("seconds = 1", "seconds = 0"))),
            "scene 2 (card): `seconds`: a length must be more than zero seconds, not 0"
        );
    }

    #[test]
    fn a_bad_value_in_a_field_every_scene_may_have_is_named() {
        assert!(refusal(&format!("{TOP}{CHAT}thumbnail_s = -1\n")).starts_with("scene 1 (chat): `thumbnail_s`: "));
    }

    #[test]
    fn an_unknown_kind_is_named_as_the_kind() {
        assert!(refusal(&format!("{TOP}{}", CARD.replace("card", "slideshow"))).starts_with("scene 1 (slideshow): `kind`: "));
    }

    #[test]
    fn a_rule_across_a_kinds_fields_is_pinned_on_no_field() {
        assert_eq!(
            refusal(&format!("{TOP}[[scene]]\nkind = \"pages\"\nseconds = 3\n")),
            "scene 1 (pages): a pages scene needs `file` or `images`"
        );
    }

    #[test]
    fn a_fault_in_a_nested_table_names_its_field() {
        assert_eq!(
            refusal(&format!("{TOP}{CARD}transition_out = {{ kind = \"fade\" }}\n")),
            "scene 1 (card): `transition_out`: missing field `duration_s`"
        );
    }

    #[test]
    fn an_unknown_key_in_narration_names_narration() {
        assert!(
            refusal(&format!("{TOP}{CARD}narration = {{ text = \"Hi\", speed = 2 }}\n"))
                .starts_with("scene 1 (card): `narration`: unknown field `speed`")
        );
    }

    #[test]
    fn a_scene_with_no_kind_is_named_by_its_number() {
        assert_eq!(refusal(&format!("{TOP}[[scene]]\nseconds = 1\n")), "scene 1: missing field `kind`");
    }
}
