//! `kinesmith render`: serves a checked storyboard's site, opens the player on it in headless Chrome, and writes the print's frames.

use std::{
    fs, io,
    ops::Range,
    path::{Path, PathBuf},
    process::ExitCode,
    thread,
};

use kinesmith_frame_stepper::Player;
use kinesmith_running_order::{Length, VideoTime};

use crate::{
    STORYBOARD_ENDING,
    site::{self, Site},
};

/// Writes the frames of the storyboard at `path` whose video time falls in `[from, to)` to `<print>.render/frames/` beside it, `from`
/// defaulting to the print's start and `to` to its end. With neither, it renders the whole print and empties the folder first.
pub fn render(path: &Path, site: Site, from: Option<VideoTime>, to: Option<VideoTime>) -> ExitCode {
    if !site.player_dist().is_dir() {
        eprintln!("{}", site.player_not_built());
        return ExitCode::from(2);
    }
    let length = site.length();
    let span = (from.is_some() || to.is_some()).then(|| from.unwrap_or_default()..to.unwrap_or(VideoTime::default() + length));
    let folder = frames_folder(path);
    match prepare(&folder, span.is_none()).and_then(|()| write_frames(site, length, span, &folder)) {
        Ok(()) => {
            println!("{}", folder.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            ExitCode::from(2)
        }
    }
}

/// `<storyboard's folder>/<print>.render/frames`, where `<print>` is the storyboard's file name without its ending.
fn frames_folder(path: &Path) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let print = name.strip_suffix(STORYBOARD_ENDING).unwrap_or(&name);
    path.parent()
        .unwrap_or(Path::new(""))
        .join(format!("{print}.render"))
        .join("frames")
}

/// Makes the frames folder, emptying it first when `empty` is set.
fn prepare(folder: &Path, empty: bool) -> Result<(), Box<dyn std::error::Error>> {
    if empty && folder.exists() {
        fs::remove_dir_all(folder)?;
    }
    Ok(fs::create_dir_all(folder)?)
}

/// Serves `site` on a background thread, opens the player on it and writes the frames in `span`, showing progress on one line of stderr.
fn write_frames(site: Site, length: Length, span: Option<Range<VideoTime>>, folder: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let (server, port) = site::listen().map_err(|e| io::Error::other(format!("cannot start the render server: {e}")))?;
    thread::spawn(move || site::serve(&site, &server));
    let mut player = Player::open(&format!("http://127.0.0.1:{port}/"))?;
    player.write_frames(length, span, folder, |done, total| eprint!("\rframe {done} of {total}"))?;
    eprintln!();
    Ok(())
}
