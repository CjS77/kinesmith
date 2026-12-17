//! The clip store: the `clips/` folder beside a storyboard, holding each clip spoken so far as `<clip key>.wav`, so a narration is
//! spoken only once.
//!
//! Hashing and measuring are pure; reading and writing the folder is kept to [`ClipStore`].

use std::{
    fmt, fs, iter,
    path::{Path, PathBuf},
};

use kinesmith_storyboard::{scene::Narration, transition::Length};
use sha2::{Digest, Sha256};

use crate::settings::{ProviderKind, Voice};

/// The name of the clip store's folder, beside the storyboard.
pub const CLIPS_FOLDER: &str = "clips";

/// The hex SHA-256 of the provider kind, model, voice, narration text and, when the voice has one, its style, each prefixed by its
/// length so no two inputs run together. A voice with no style keeps the key it had before styles existed. How the provider is
/// reached isn't part of it, because that doesn't change the clip.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ClipKey(String);

impl ClipKey {
    /// The key of `narration` spoken in `voice`.
    pub fn new(voice: &Voice, narration: &Narration) -> Self {
        let inputs = [provider_name(voice.provider), &voice.model, &voice.voice, narration.text()];
        Self(hex_sha256_of(inputs.into_iter().chain(voice.style.as_deref())))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ClipKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The hex SHA-256 of `inputs`, each prefixed by its length in bytes so no two inputs run together.
fn hex_sha256_of<'a>(inputs: impl IntoIterator<Item = &'a str>) -> String {
    let hasher = inputs.into_iter().fold(Sha256::new(), |hasher, input| {
        hasher
            .chain_update((input.len() as u64).to_le_bytes())
            .chain_update(input.as_bytes())
    });
    hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The provider kind as hashed into a clip key. Fixed here so renaming the Rust variant can't change every key.
fn provider_name(kind: ProviderKind) -> &'static str {
    match kind {
        ProviderKind::Venice => "venice",
    }
}

/// A clip in the store: where its WAV file is, and how long it plays.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredClip {
    path: PathBuf,
    length: Length,
}

impl StoredClip {
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn length(&self) -> Length {
        self.length
    }
}

/// Why a clip couldn't be read, kept or measured.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipStoreError {
    /// A clip, or the clip store's folder, could not be read or written.
    Io { path: PathBuf, reason: String },
    /// A clip is not a WAV file whose length can be read from its header.
    MalformedWav { path: PathBuf, reason: String },
}

impl fmt::Display for ClipStoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, reason } => write!(f, "can't read or write {}: {reason}", path.display()),
            Self::MalformedWav { path, reason } => write!(f, "{} is not a readable WAV file: {reason}", path.display()),
        }
    }
}

impl std::error::Error for ClipStoreError {}

/// The `clips/` folder beside a storyboard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipStore {
    folder: PathBuf,
}

impl ClipStore {
    /// The clip store beside the storyboard in `storyboard_folder`. The folder is made when the first clip is kept.
    pub fn beside(storyboard_folder: &Path) -> Self {
        Self {
            folder: storyboard_folder.join(CLIPS_FOLDER),
        }
    }

    fn path_of(&self, key: &ClipKey) -> PathBuf {
        self.folder.join(format!("{key}.wav"))
    }

    /// The clip kept under `key`, measured, or `None` if there is none.
    pub fn clip(&self, key: &ClipKey) -> Result<Option<StoredClip>, ClipStoreError> {
        let path = self.path_of(key);
        if !path.is_file() {
            return Ok(None);
        }
        let bytes = fs::read(&path).map_err(|e| io_error(&path, e))?;
        stored_clip(path, &bytes).map(Some)
    }

    /// Keeps the WAV `bytes` under `key`. They are written to a temporary file in the store and then renamed, so a run that
    /// stops halfway can't leave a half-written clip that would count as present.
    pub fn keep(&self, key: &ClipKey, bytes: &[u8]) -> Result<StoredClip, ClipStoreError> {
        let path = self.path_of(key);
        let clip = stored_clip(path, bytes)?;
        let partial = self.folder.join(format!("{key}.wav.partial"));
        fs::create_dir_all(&self.folder).map_err(|e| io_error(&self.folder, e))?;
        fs::write(&partial, bytes).map_err(|e| io_error(&partial, e))?;
        fs::rename(&partial, &clip.path).map_err(|e| io_error(&clip.path, e))?;
        Ok(clip)
    }
}

fn stored_clip(path: PathBuf, bytes: &[u8]) -> Result<StoredClip, ClipStoreError> {
    match wav_length(bytes) {
        Ok(length) => Ok(StoredClip { path, length }),
        Err(reason) => Err(ClipStoreError::MalformedWav { path, reason }),
    }
}

fn io_error(path: &Path, e: std::io::Error) -> ClipStoreError {
    ClipStoreError::Io {
        path: path.to_path_buf(),
        reason: e.to_string(),
    }
}

/// How long a WAV file plays: its data chunk's size divided by the byte rate in its `fmt ` chunk.
pub fn wav_length(bytes: &[u8]) -> Result<Length, String> {
    let body = riff_wave_body(bytes).ok_or("it doesn't start with a RIFF WAVE header")?;
    let byte_rate = chunk(body, b"fmt ")
        .and_then(|fmt| fmt.get(8..12))
        .map(le_u32)
        .ok_or("it has no complete fmt chunk")?;
    let data = chunk(body, b"data").ok_or("it has no complete data chunk")?;
    if byte_rate == 0 {
        return Err("its byte rate is zero".into());
    }
    Length::try_from(data.len() as f64 / f64::from(byte_rate))
}

/// The chunks after a `RIFF....WAVE` header.
fn riff_wave_body(bytes: &[u8]) -> Option<&[u8]> {
    (bytes.get(0..4)? == b"RIFF" && bytes.get(8..12)? == b"WAVE").then(|| &bytes[12..])
}

/// The body of the first chunk with `id`, if it is there in full.
fn chunk<'a>(body: &'a [u8], id: &[u8; 4]) -> Option<&'a [u8]> {
    chunks(body).find(|(chunk_id, _)| chunk_id == id).map(|(_, chunk_body)| chunk_body)
}

/// Each chunk's id and body, in order, until the bytes run out. Chunks are padded to an even size.
fn chunks(mut rest: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    iter::from_fn(move || {
        let (id, tail) = rest.split_at_checked(4)?;
        let (size, tail) = tail.split_at_checked(4)?;
        let (body, tail) = tail.split_at_checked(le_u32(size) as usize)?;
        rest = tail.get(body.len() % 2..).unwrap_or_default();
        Some((id, body))
    })
}

fn le_u32(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes.try_into().expect("four bytes"))
}

#[cfg(test)]
mod tests {
    use std::process;

    use super::*;
    use crate::settings::{Settings, parse_settings_file};

    fn narration(text: &str) -> Narration {
        toml::from_str(&format!("text = {text:?}")).expect("narration parses")
    }

    fn voice(model: &str, name: &str) -> Voice {
        Voice {
            provider: ProviderKind::Venice,
            model: model.into(),
            voice: name.into(),
            style: None,
        }
    }

    /// The narrator voice from settings whose provider is reached at `url`.
    fn narrator_reached_at(url: &str) -> Voice {
        let text = format!("[provider]\nurl = {url:?}\n\n[voices.narrator]\nmodel = \"tts-kokoro\"\nvoice = \"bm_george\"");
        let path = PathBuf::from("/project/kinesmith.toml");
        let file = parse_settings_file(&text, &path).expect("settings parse");
        Settings::from_files(vec![(path, file)])
            .voice("narrator")
            .expect("narrator is named")
    }

    /// A 24 kHz, mono, 16-bit WAV with `data_bytes` bytes of silence.
    fn wav(data_bytes: u32) -> Vec<u8> {
        let header = [
            b"RIFF".as_slice(),
            &(36 + data_bytes).to_le_bytes(),
            b"WAVE",
            b"fmt ",
            &16u32.to_le_bytes(),
            &1u16.to_le_bytes(),      // PCM
            &1u16.to_le_bytes(),      // mono
            &24_000u32.to_le_bytes(), // sample rate
            &48_000u32.to_le_bytes(), // byte rate
            &2u16.to_le_bytes(),      // block align
            &16u16.to_le_bytes(),     // bits per sample
            b"data",
            &data_bytes.to_le_bytes(),
        ]
        .concat();
        header.into_iter().chain(iter::repeat_n(0, data_bytes as usize)).collect()
    }

    #[test]
    fn the_key_changes_with_each_of_its_inputs() {
        let base = ClipKey::new(&voice("tts-kokoro", "bm_george"), &narration("Hello."));
        assert_ne!(base, ClipKey::new(&voice("tts-other", "bm_george"), &narration("Hello.")));
        assert_ne!(base, ClipKey::new(&voice("tts-kokoro", "af_sky"), &narration("Hello.")));
        assert_ne!(base, ClipKey::new(&voice("tts-kokoro", "bm_george"), &narration("Goodbye.")));
        assert_eq!(base.as_str().len(), 64);
        assert!(base.as_str().chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn the_key_changes_with_the_provider_kind() {
        // Venice is the only kind so far, so the provider's part is checked on the hashed inputs.
        let venice = ClipKey::new(&voice("tts-kokoro", "bm_george"), &narration("Hello."));
        assert_eq!(venice.as_str(), hex_sha256_of(["venice", "tts-kokoro", "bm_george", "Hello."]));
        assert_ne!(venice.as_str(), hex_sha256_of(["other", "tts-kokoro", "bm_george", "Hello."]));
    }

    #[test]
    fn a_style_changes_the_key() {
        let plain = voice("tts-qwen3-1-7b", "Serena");
        let styled = Voice {
            style: Some("Bright and warm.".into()),
            ..plain.clone()
        };
        assert_ne!(
            ClipKey::new(&plain, &narration("Hello.")),
            ClipKey::new(&styled, &narration("Hello."))
        );
    }

    #[test]
    fn a_voice_with_no_style_keeps_the_key_it_had_before_styles() {
        let key = ClipKey::new(&voice("tts-kokoro", "bm_george"), &narration("Hello."));
        assert_eq!(key.as_str(), "9840204bee2240d50427d6607c36c1f399c6226ee586703f8d75a22dcd25a583");
    }

    #[test]
    fn inputs_do_not_run_together() {
        assert_ne!(
            hex_sha256_of(["venice", "tts-ko", "korobm_george", "Hello."]),
            hex_sha256_of(["venice", "tts-kokoro", "bm_george", "Hello."])
        );
    }

    #[test]
    fn the_key_does_not_change_with_the_url() {
        let hello = narration("Hello.");
        assert_eq!(
            ClipKey::new(&narrator_reached_at("https://api.venice.ai/api/v1"), &hello),
            ClipKey::new(&narrator_reached_at("http://local/venice/api/v1"), &hello)
        );
    }

    #[test]
    fn a_second_of_24_khz_mono_16_bit_measures_one_second() {
        assert_eq!(wav_length(&wav(48_000)).expect("the WAV measures").seconds(), 1.0);
    }

    #[test]
    fn a_file_that_is_not_wav_is_malformed() {
        assert!(wav_length(b"ID3 not a wav").is_err());
        let truncated = wav(48_000);
        assert!(wav_length(&truncated[..40]).is_err());
    }

    struct TempFolder(PathBuf);

    impl TempFolder {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("kinesmith-clips-{name}-{}", process::id()));
            let _ = fs::remove_dir_all(&folder);
            Self(folder)
        }
    }

    impl Drop for TempFolder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_kept_clip_is_found_again_with_the_same_path_and_length() {
        let storyboard = TempFolder::new("kept");
        let store = ClipStore::beside(&storyboard.0);
        let key = ClipKey::new(&voice("tts-kokoro", "bm_george"), &narration("Hello."));
        assert_eq!(store.clip(&key), Ok(None));
        let kept = store.keep(&key, &wav(48_000)).expect("the clip is kept");
        assert_eq!(kept.path(), storyboard.0.join("clips").join(format!("{key}.wav")));
        assert_eq!(store.clip(&key), Ok(Some(kept)));
    }

    #[test]
    fn a_malformed_clip_is_an_error_naming_the_file() {
        let storyboard = TempFolder::new("malformed");
        let store = ClipStore::beside(&storyboard.0);
        let key = ClipKey::new(&voice("tts-kokoro", "bm_george"), &narration("Hello."));
        fs::create_dir_all(storyboard.0.join("clips")).expect("clips folder is made");
        fs::write(storyboard.0.join("clips").join(format!("{key}.wav")), b"not a wav").expect("file is written");
        let error = store.clip(&key).expect_err("a malformed clip is an error");
        assert!(error.to_string().contains(&format!("{key}.wav")), "{error}");
    }
}
