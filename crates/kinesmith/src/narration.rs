//! Each narrated scene's clip length, for the running order. `render` takes a clip from the clip store or speaks it and keeps it;
//! `preview` never calls the speech provider, so it uses the stand-in estimate for a clip the store doesn't have.

use std::{
    env,
    error::Error,
    path::{Path, PathBuf},
};

use kinesmith_running_order::Length;
use kinesmith_speech::{
    clip_store::{ClipKey, ClipStore, StoredClip},
    estimated_clip_length,
    settings::{Provider, Voice, load_settings},
    speak,
};
use kinesmith_storyboard::{Storyboard, scene::Narration};

/// What to do for a narration whose clip isn't in the clip store.
#[derive(Debug, Clone, Copy)]
pub enum Missing {
    /// Speak it through the provider and keep it in the store.
    Speak,
    /// Use the stand-in estimate.
    Estimate,
}

/// Where a narration's clip length came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    Spoken,
    Stored,
    Estimated,
}

/// A narration's clip length, where it came from, and the clip's file in the clip store, which an estimated clip doesn't have.
struct Clip {
    length: Length,
    source: Source,
    path: Option<PathBuf>,
}

/// Each scene's clip, `None` for a scene without narration.
pub struct ClipLengths(Vec<Option<Clip>>);

impl ClipLengths {
    /// The lengths the running order takes, one per scene.
    pub fn lengths(&self) -> Vec<Option<Length>> {
        self.0.iter().map(|clip| clip.as_ref().map(|clip| clip.length)).collect()
    }

    /// Each scene's clip file in the clip store, `None` for a scene without narration or whose clip is estimated.
    pub fn paths(&self) -> Vec<Option<&Path>> {
        self.0
            .iter()
            .map(|clip| clip.as_ref().and_then(|clip| clip.path.as_deref()))
            .collect()
    }

    /// How many clip lengths came from `source`.
    fn count(&self, source: Source) -> usize {
        self.0.iter().flatten().filter(|clip| clip.source == source).count()
    }

    /// What `render` says it did, such as `narration: 2 spoken, 6 from the clip store`.
    pub fn spoken_summary(&self) -> String {
        format!(
            "narration: {} spoken, {} from the clip store",
            self.count(Source::Spoken),
            self.count(Source::Stored)
        )
    }

    /// How many scenes use the stand-in estimate.
    pub fn estimated(&self) -> usize {
        self.count(Source::Estimated)
    }
}

/// The clip length of each of the checked `storyboard`'s scenes. The settings are loaded only when some scene has narration.
///
/// # Errors
/// Why the settings couldn't be loaded, a clip couldn't be read or kept, or the provider wouldn't speak.
pub fn clip_lengths(storyboard: &Storyboard, missing: Missing) -> Result<ClipLengths, Box<dyn Error>> {
    let narrations: Vec<_> = storyboard.scenes().iter().map(|scene| scene.narration.as_ref()).collect();
    if narrations.iter().all(Option::is_none) {
        return Ok(ClipLengths(narrations.iter().map(|_| None).collect()));
    }
    let folder = env::current_dir()?.join(storyboard.folder());
    let settings = load_settings(&folder, &env::home_dir().unwrap_or_default())?;
    let voice = settings.voice(storyboard.voice().expect("a checked storyboard with narration names its voice"))?;
    let store = ClipStore::beside(&folder);
    narrations
        .into_iter()
        .map(|narration| {
            narration
                .map(|narration| clip_length(&store, settings.provider(), &voice, narration, missing))
                .transpose()
        })
        .collect::<Result<_, _>>()
        .map(ClipLengths)
}

/// `narration`'s clip: from the store, or as `missing` says when the store doesn't have it.
fn clip_length(
    store: &ClipStore,
    provider: &Provider,
    voice: &Voice,
    narration: &Narration,
    missing: Missing,
) -> Result<Clip, Box<dyn Error>> {
    let key = ClipKey::new(voice, narration);
    if let Some(clip) = store.clip(&key)? {
        return Ok(stored(&clip, Source::Stored));
    }
    match missing {
        Missing::Speak => Ok(stored(
            &store.keep(&key, &speak(provider, voice, narration.text())?)?,
            Source::Spoken,
        )),
        Missing::Estimate => Ok(Clip {
            length: estimated_clip_length(narration),
            source: Source::Estimated,
            path: None,
        }),
    }
}

fn stored(clip: &StoredClip, source: Source) -> Clip {
    Clip {
        length: clip.length(),
        source,
        path: Some(clip.path().to_path_buf()),
    }
}
