//! Frame stepper: turns the player into frames: one 2x screenshot for each frame of the print, 30 to a second.
//!
//! It opens the player in headless Chrome and has it draw one video time at a time. Chrome is reached over the DevTools protocol, and
//! only the `devtools` module speaks it: the rest of the crate speaks in players, video times and frames.

mod chrome;
mod devtools;
mod error;

use kinesmith_running_order::VideoTime;

pub use crate::error::FrameStepperError;
use crate::{chrome::Chrome, devtools::Tab};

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
