//! `kinesmith render`: serves a checked storyboard's site, opens the player on it in headless Chrome, and writes the print's frames
//! and captions.

use std::{fs, io, ops::Range, path::Path, process::ExitCode, thread};

use kinesmith_frame_stepper::Player;
use kinesmith_running_order::{Length, VideoTime};
use kinesmith_speech::caption::{Caption, srt, vtt};

use crate::{
    STORYBOARD_ENDING,
    site::{self, Site},
};

/// Writes the frames of the storyboard at `path` whose video time falls in `[from, to)` to `<print>.render/frames/` beside it, `from`
/// defaulting to the print's start and `to` to its end. With neither, it renders the whole print and empties the folder first. Then it
/// writes all of the print's `captions` as `<print>.srt` and `<print>.vtt` to `<print>.render/`, whatever the span.
pub fn render(path: &Path, site: Site, captions: &[Caption], from: Option<VideoTime>, to: Option<VideoTime>) -> ExitCode {
    if !site.player_dist().is_dir() {
        eprintln!("{}", site.player_not_built());
        return ExitCode::from(2);
    }
    let length = site.length();
    let span = (from.is_some() || to.is_some()).then(|| from.unwrap_or_default()..to.unwrap_or(VideoTime::default() + length));
    let print = print_name(path);
    let render_folder = path.parent().unwrap_or(Path::new("")).join(format!("{print}.render"));
    let folder = render_folder.join("frames");
    let written = prepare(&folder, span.is_none())
        .and_then(|()| write_frames(site, length, span, &folder))
        .and_then(|()| write_captions(captions, &render_folder, &print));
    match written {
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

/// The print's name: the storyboard's file name without its ending.
fn print_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    name.strip_suffix(STORYBOARD_ENDING).unwrap_or(&name).to_string()
}

/// Writes `captions` as `<print>.srt` and `<print>.vtt` to `folder`.
fn write_captions(captions: &[Caption], folder: &Path, print: &str) -> Result<(), Box<dyn std::error::Error>> {
    fs::write(folder.join(format!("{print}.srt")), srt(captions))?;
    Ok(fs::write(folder.join(format!("{print}.vtt")), vtt(captions))?)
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
