//! Frame stepper: turns the player into frames: one 2x screenshot for each frame of the print, 30 to a second.
//!
//! It opens the player in headless Chrome and has it draw one video time at a time. Chrome is reached over the DevTools protocol, and
//! only the `devtools` module speaks it: the rest of the crate speaks in players, video times and frames.

mod chrome;
mod devtools;
mod error;
mod numbering;

use std::{fs, ops::Range, path::Path};

use kinesmith_running_order::VideoTime;
use kinesmith_storyboard::transition::Length;

pub use crate::error::FrameStepperError;
use crate::{
    chrome::Chrome,
    devtools::Tab,
    numbering::{frame_time, frames_in},
};

/// Waits for the page to load, then for the player's `ready`. The player's script runs before the load event, so `window.kinesmith`
/// exists by then.
const AWAIT_READY: &str = r#"new Promise((loaded) =>
        document.readyState === "complete" ? loaded() : addEventListener("load", loaded, { once: true }))
    .then(() => window.kinesmith.ready)
    .then(() => {})"#;

/// The player, open in its own headless Chrome and ready to draw. Dropping it stops that Chrome and removes its profile folder.
pub struct Player {
    tab: Tab,
    chrome: Chrome,
}

impl Player {
    /// Starts Chrome, opens the player at `url` and waits until the player says it is ready.
    pub fn open(url: &str) -> Result<Self, FrameStepperError> {
        let (chrome, devtools_url) = Chrome::launch()?;
        let mut player = Self {
            tab: Tab::open(&devtools_url)?,
            chrome,
        };
        player.tab.navigate(url)?;
        player.tab.await_script(AWAIT_READY)?;
        Ok(player)
    }

    /// Has the player draw video time `t`, and captures the frame once it has.
    pub fn frame_at(&mut self, t: VideoTime) -> Result<Frame, FrameStepperError> {
        self.tab
            .await_script(&format!("window.kinesmith.draw({}).then(() => {{}})", t.seconds()))?;
        self.tab.capture_png().map(|png| Frame { png })
    }

    /// Writes each frame of a print `length` long whose video time falls in `span`, `[from, to)`, or every frame when there is no
    /// span. Frame `n` goes to `<folder>/<n:06>.png`, counted from the print's start, so a span's files have the names the same frames
    /// have in the whole print. After each frame, `progress` is told how many are done and how many there are in all.
    pub fn write_frames(
        &mut self,
        length: Length,
        span: Option<Range<VideoTime>>,
        folder: &Path,
        mut progress: impl FnMut(u64, u64),
    ) -> Result<(), FrameStepperError> {
        let frames = frames_in(length, span);
        let total = frames.end - frames.start;
        frames.zip(1..).try_for_each(|(n, done)| {
            self.write_frame(n, folder)?;
            progress(done, total);
            Ok(())
        })
    }

    fn write_frame(&mut self, n: u64, folder: &Path) -> Result<(), FrameStepperError> {
        let frame = self.frame_at(frame_time(n))?;
        let path = folder.join(format!("{n:06}.png"));
        fs::write(&path, frame.png()).map_err(|e| FrameStepperError::WriteFailed {
            path: path.display().to_string(),
            reason: e.to_string(),
        })
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        // Chrome asked to close stops its helper processes before it exits. Killed instead, it leaves them writing to its profile
        // folder while the folder is being removed.
        if self.tab.close_chrome().is_ok() {
            self.chrome.wait_for_exit();
        }
    }
}

/// One picture of the print: the player at one video time, as a 3840x2160 PNG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    png: Vec<u8>,
}

impl Frame {
    /// The frame's PNG file, as bytes.
    pub fn png(&self) -> &[u8] {
        &self.png
    }
}
