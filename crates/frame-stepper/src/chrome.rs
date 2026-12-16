//! Finding the installed Chrome, starting it headless with a fresh profile, and stopping it again.

use std::{
    env, fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{self, Child, ChildStderr, Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
    thread,
};

use crate::FrameStepperError;

/// The names Chrome is installed under, in the order they are looked for on `PATH`.
const CHROME_NAMES: &[&str] = &["google-chrome", "google-chrome-stable", "chromium", "chromium-browser"];

/// What Chrome prints on stderr before the address of its DevTools socket.
const LISTENING: &str = "DevTools listening on ";

/// Counts the profiles made by this process, so players opened side by side each get their own.
static PROFILES: AtomicUsize = AtomicUsize::new(0);

/// A headless Chrome started by the frame stepper. Dropping it stops Chrome and removes its profile folder.
pub(crate) struct Chrome {
    process: Child,
    profile: PathBuf,
}

impl Chrome {
    /// Starts Chrome and returns it with the address of its DevTools socket.
    pub(crate) fn launch() -> Result<(Self, String), FrameStepperError> {
        let program = find_chrome()?;
        let profile = fresh_profile();
        let process = chrome_command(&program, &profile)
            .spawn()
            .map_err(|e| FrameStepperError::ChromeFailed {
                reason: format!("can't start {}: {e}", program.display()),
            })?;
        let mut chrome = Self { process, profile };
        let stderr = chrome.process.stderr.take().expect("Chrome's stderr is piped");
        devtools_url(stderr).map(|url| (chrome, url))
    }

    /// Waits for Chrome to exit, once it has been asked to close.
    pub(crate) fn wait_for_exit(&mut self) {
        let _ = self.process.wait();
    }
}

/// Kills Chrome if it is still running, then removes its profile folder.
impl Drop for Chrome {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
        let _ = fs::remove_dir_all(&self.profile);
    }
}

/// The first of Chrome's names found in a folder on `PATH`.
fn find_chrome() -> Result<PathBuf, FrameStepperError> {
    let folders: Vec<PathBuf> = env::var_os("PATH")
        .map(|path| env::split_paths(&path).collect())
        .unwrap_or_default();
    CHROME_NAMES
        .iter()
        .find_map(|name| folders.iter().map(|folder| folder.join(name)).find(|program| program.is_file()))
        .ok_or(FrameStepperError::ChromeNotFound { tried: CHROME_NAMES })
}

/// A profile folder no other Chrome uses. Chrome makes the folder itself.
fn fresh_profile() -> PathBuf {
    let number = PROFILES.fetch_add(1, Ordering::Relaxed);
    env::temp_dir().join(format!("kinesmith-frame-stepper-{}-{number}", process::id()))
}

fn chrome_command(program: &Path, profile: &Path) -> Command {
    let mut command = Command::new(program);
    command
        .args(["--headless", "--remote-debugging-port=0", "--hide-scrollbars", "--no-first-run"])
        .arg(format!("--user-data-dir={}", profile.display()))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    command
}

/// Reads Chrome's stderr up to the line giving its DevTools socket's address, then keeps reading it on a thread of its own, so Chrome
/// never stalls on a full pipe.
fn devtools_url(stderr: ChildStderr) -> Result<String, FrameStepperError> {
    let mut lines = BufReader::new(stderr).lines();
    let url = lines
        .by_ref()
        .map_while(Result::ok)
        .find_map(|line| line.strip_prefix(LISTENING).map(str::to_owned));
    thread::spawn(move || lines.for_each(drop));
    url.ok_or_else(|| FrameStepperError::ChromeFailed {
        reason: "Chrome exited before it opened its DevTools socket".to_owned(),
    })
}
