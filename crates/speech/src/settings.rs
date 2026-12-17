//! The project settings: how to reach the speech provider, and what each voice a storyboard names stands for.
//!
//! Parsing one `kinesmith.toml` is pure; finding and reading the files is kept to [`load_settings`].

use std::{
    collections::BTreeMap,
    fmt, fs,
    path::{Path, PathBuf},
};

use serde::Deserialize;

/// The name of a settings file.
pub const SETTINGS_FILE_NAME: &str = "kinesmith.toml";

/// The kind of speech provider.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderKind {
    #[default]
    Venice,
}

impl ProviderKind {
    /// Where the provider's API is when the settings don't say.
    pub fn default_url(self) -> &'static str {
        match self {
            Self::Venice => "https://api.venice.ai/api/v1",
        }
    }
}

/// How to reach the speech provider: the settings' `[provider]` table.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provider {
    #[serde(default)]
    kind: ProviderKind,
    url: Option<String>,
    socket: Option<PathBuf>,
    key_env: Option<String>,
}

impl Provider {
    pub fn kind(&self) -> ProviderKind {
        self.kind
    }

    /// Where the provider's API is: the settings' `url`, or the kind's default.
    pub fn url(&self) -> &str {
        self.url.as_deref().unwrap_or(self.kind.default_url())
    }

    /// The Unix socket to reach the URL through, if any.
    pub fn socket(&self) -> Option<&Path> {
        self.socket.as_deref()
    }

    /// The environment variable whose value is sent as the bearer key, if any.
    pub fn key_env(&self) -> Option<&str> {
        self.key_env.as_deref()
    }
}

/// One `[voices.<name>]` table: the provider's model, its own name for the voice and, optionally, the voice's style.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct VoiceTable {
    model: String,
    voice: String,
    style: Option<String>,
}

/// What a storyboard's voice stands for: the provider kind, its model, its own name for the voice and the voice's style, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Voice {
    pub provider: ProviderKind,
    pub model: String,
    pub voice: String,
    /// How the narration is delivered, in plain words; sent to the provider as its style prompt.
    pub style: Option<String>,
}

/// One parsed `kinesmith.toml`. Either table may be missing, so another file can supply it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsFile {
    provider: Option<Provider>,
    voices: Option<BTreeMap<String, VoiceTable>>,
}

/// The project settings, each table taken from the nearest file that has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    provider: Provider,
    voices: BTreeMap<String, VoiceTable>,
    files: Vec<PathBuf>,
}

/// Why the settings could not be read, or a voice not resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsError {
    /// A settings file exists but could not be read.
    Unreadable { path: PathBuf, reason: String },
    /// A settings file is not valid TOML, or has a field the format doesn't list.
    Invalid { path: PathBuf, reason: String },
    /// No settings file names the voice.
    UnknownVoice { name: String, files: Vec<PathBuf> },
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { path, reason } => write!(f, "can't read {}: {reason}", path.display()),
            Self::Invalid { path, reason } => write!(f, "{}: {reason}", path.display()),
            Self::UnknownVoice { name, files } if files.is_empty() => {
                write!(f, "voice `{name}` is not in the settings: no {SETTINGS_FILE_NAME} was found")
            }
            Self::UnknownVoice { name, files } => {
                let looked_in = files.iter().map(|file| file.display().to_string()).collect::<Vec<_>>().join(", ");
                write!(f, "voice `{name}` is not in the settings; looked in {looked_in}")
            }
        }
    }
}

impl std::error::Error for SettingsError {}

/// Parses one settings file's text. `path` only names the file in an error.
pub fn parse_settings_file(text: &str, path: &Path) -> Result<SettingsFile, SettingsError> {
    toml::from_str(text).map_err(|e| SettingsError::Invalid {
        path: path.to_path_buf(),
        reason: e.message().to_string(),
    })
}

impl Settings {
    /// Takes each table from the first of `files` that has it, nearest first. A missing `[provider]` is venice with its defaults.
    pub fn from_files(files: Vec<(PathBuf, SettingsFile)>) -> Self {
        let provider = files.iter().find_map(|(_, file)| file.provider.clone()).unwrap_or_default();
        let voices = files.iter().find_map(|(_, file)| file.voices.clone()).unwrap_or_default();
        Self {
            provider,
            voices,
            files: files.into_iter().map(|(path, _)| path).collect(),
        }
    }

    pub fn provider(&self) -> &Provider {
        &self.provider
    }

    /// What the voice `name` stands for, or an error naming the files looked in.
    pub fn voice(&self, name: &str) -> Result<Voice, SettingsError> {
        self.voices
            .get(name)
            .map(|table| Voice {
                provider: self.provider.kind,
                model: table.model.clone(),
                voice: table.voice.clone(),
                style: table.style.clone(),
            })
            .ok_or_else(|| SettingsError::UnknownVoice {
                name: name.to_string(),
                files: self.files.clone(),
            })
    }
}

/// The settings files that may apply, nearest first: `kinesmith.toml` in `storyboard_folder` and each folder above it, then
/// `<home>/.config/kinesmith.toml`. `storyboard_folder` should be absolute, so the walk reaches the root.
pub fn settings_file_candidates(storyboard_folder: &Path, home: &Path) -> Vec<PathBuf> {
    storyboard_folder
        .ancestors()
        .map(|folder| folder.join(SETTINGS_FILE_NAME))
        .chain([home.join(".config").join(SETTINGS_FILE_NAME)])
        .collect()
}

/// Reads and merges the settings files that exist among the candidates for `storyboard_folder` and `home`.
pub fn load_settings(storyboard_folder: &Path, home: &Path) -> Result<Settings, SettingsError> {
    let files = settings_file_candidates(storyboard_folder, home)
        .into_iter()
        .filter(|path| path.is_file())
        .map(read_settings_file)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Settings::from_files(files))
}

fn read_settings_file(path: PathBuf) -> Result<(PathBuf, SettingsFile), SettingsError> {
    let text = fs::read_to_string(&path).map_err(|e| SettingsError::Unreadable {
        path: path.clone(),
        reason: e.to_string(),
    })?;
    parse_settings_file(&text, &path).map(|file| (path, file))
}

#[cfg(test)]
mod tests {
    use std::process;

    use super::*;

    const FULL: &str = r#"
[provider]
kind = "venice"
url = "http://local/venice/api/v1"
socket = "/run/iron-vault/proxy.sock"
key_env = "VENICE_API_KEY"

[voices.narrator]
model = "tts-qwen3-1-7b"
voice = "Serena"
style = "Bright, sunny and welcoming."
"#;

    fn parse(text: &str) -> Result<SettingsFile, SettingsError> {
        parse_settings_file(text, Path::new("/project/kinesmith.toml"))
    }

    fn settings(text: &str) -> Settings {
        Settings::from_files(vec![(
            PathBuf::from("/project/kinesmith.toml"),
            parse(text).expect("settings parse"),
        )])
    }

    #[test]
    fn every_field_is_read() {
        let settings = settings(FULL);
        let provider = settings.provider();
        assert_eq!(provider.kind(), ProviderKind::Venice);
        assert_eq!(provider.url(), "http://local/venice/api/v1");
        assert_eq!(provider.socket(), Some(Path::new("/run/iron-vault/proxy.sock")));
        assert_eq!(provider.key_env(), Some("VENICE_API_KEY"));
        let narrator = settings.voice("narrator").expect("narrator is named");
        assert_eq!(
            narrator,
            Voice {
                provider: ProviderKind::Venice,
                model: "tts-qwen3-1-7b".into(),
                voice: "Serena".into(),
                style: Some("Bright, sunny and welcoming.".into())
            }
        );
    }

    #[test]
    fn a_voice_without_a_style_has_none() {
        let narrator = settings("[voices.narrator]\nmodel = \"tts-kokoro\"\nvoice = \"bm_george\"")
            .voice("narrator")
            .expect("narrator is named");
        assert_eq!(narrator.style, None);
    }

    #[test]
    fn an_empty_provider_table_is_venice_with_its_defaults() {
        let provider = settings("[provider]").provider().clone();
        assert_eq!(provider.kind(), ProviderKind::Venice);
        assert_eq!(provider.url(), "https://api.venice.ai/api/v1");
        assert_eq!((provider.socket(), provider.key_env()), (None, None));
    }

    #[test]
    fn no_provider_table_at_all_is_venice_with_its_defaults() {
        assert_eq!(settings("").provider(), &Provider::default());
    }

    #[test]
    fn an_unknown_field_is_refused_with_the_files_path() {
        let error = parse("[provider]\nkind = \"venice\"\ntoken = \"secret\"")
            .expect_err("token is not a field")
            .to_string();
        assert!(error.starts_with("/project/kinesmith.toml: "), "{error}");
        assert!(error.contains("token"), "{error}");
    }

    #[test]
    fn an_unknown_field_in_a_voice_is_refused() {
        assert!(parse("[voices.narrator]\nmodel = \"m\"\nvoice = \"v\"\nspeed = 1.2").is_err());
    }

    #[test]
    fn an_unknown_table_is_refused() {
        assert!(parse("[music]\nfile = \"a.mp3\"").is_err());
    }

    #[test]
    fn a_voice_not_in_the_settings_names_the_files_looked_in() {
        let error = settings(FULL).voice("villain").expect_err("villain is not named").to_string();
        assert_eq!(error, "voice `villain` is not in the settings; looked in /project/kinesmith.toml");
    }

    /// A fresh folder under the system's temporary folder, removed when dropped.
    struct TempFolder(PathBuf);

    impl TempFolder {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("kinesmith-settings-{name}-{}", process::id()));
            let _ = fs::remove_dir_all(&folder);
            fs::create_dir_all(&folder).expect("temporary folder is made");
            Self(folder)
        }

        fn write(&self, relative: &str, text: &str) {
            let path = self.0.join(relative);
            fs::create_dir_all(path.parent().expect("a file has a folder")).expect("folder is made");
            fs::write(path, text).expect("settings file is written");
        }
    }

    impl Drop for TempFolder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const MACHINE: &str =
        "[provider]\nsocket = \"/run/iron-vault/proxy.sock\"\n\n[voices.narrator]\nmodel = \"tts-home\"\nvoice = \"af_home\"";

    #[test]
    fn the_nearest_file_wins() {
        let temp = TempFolder::new("nearest");
        temp.write(
            "project/kinesmith.toml",
            "[voices.narrator]\nmodel = \"tts-outer\"\nvoice = \"outer\"",
        );
        temp.write(
            "project/cut/kinesmith.toml",
            "[voices.narrator]\nmodel = \"tts-inner\"\nvoice = \"inner\"",
        );
        temp.write("home/.config/kinesmith.toml", MACHINE);
        let settings = load_settings(&temp.0.join("project/cut"), &temp.0.join("home")).expect("settings load");
        assert_eq!(settings.voice("narrator").expect("narrator is named").voice, "inner");
    }

    #[test]
    fn each_table_falls_back_on_its_own() {
        let temp = TempFolder::new("fallback");
        temp.write(
            "project/kinesmith.toml",
            "[voices.narrator]\nmodel = \"tts-kokoro\"\nvoice = \"bm_george\"",
        );
        temp.write("home/.config/kinesmith.toml", MACHINE);
        let settings = load_settings(&temp.0.join("project/cut"), &temp.0.join("home")).expect("settings load");
        assert_eq!(settings.voice("narrator").expect("narrator is named").voice, "bm_george");
        assert_eq!(settings.provider().socket(), Some(Path::new("/run/iron-vault/proxy.sock")));
    }

    #[test]
    fn the_machines_file_is_used_when_the_project_has_none() {
        let temp = TempFolder::new("machine");
        temp.write("home/.config/kinesmith.toml", MACHINE);
        let settings = load_settings(&temp.0.join("project"), &temp.0.join("home")).expect("settings load");
        assert_eq!(settings.voice("narrator").expect("narrator is named").voice, "af_home");
    }

    #[test]
    fn an_unknown_voice_lists_every_file_read_nearest_first() {
        let temp = TempFolder::new("unknown");
        temp.write("project/kinesmith.toml", "");
        temp.write("home/.config/kinesmith.toml", MACHINE);
        let settings = load_settings(&temp.0.join("project"), &temp.0.join("home")).expect("settings load");
        let SettingsError::UnknownVoice { files, .. } = settings.voice("villain").expect_err("villain is not named") else {
            panic!("expected an unknown voice");
        };
        assert_eq!(
            files,
            [temp.0.join("project/kinesmith.toml"), temp.0.join("home/.config/kinesmith.toml")]
        );
    }
}
