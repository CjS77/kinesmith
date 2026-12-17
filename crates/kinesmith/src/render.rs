//! `kinesmith render`: serves a checked storyboard's site, opens the player on it in headless Chrome, writes the print's frames and
//! captions, then has assembly join them with the narration into the print's outputs.

use std::{
    error::Error,
    fs, io,
    ops::Range,
    path::{Path, PathBuf},
    process::ExitCode,
    thread,
};

use kinesmith_assembly::{
    MASTER_ENCODERS, WEB_ENCODERS, chapters_file, check_encoders, encode_master, encode_mp4, encode_webm, make_narration_track,
    thumbnail_frame, write_poster, write_thumbnail,
};
use kinesmith_frame_stepper::Player;
use kinesmith_running_order::{Length, RunningOrder, VideoTime};
use kinesmith_speech::caption::{Caption, srt, vtt};

use crate::{
    STORYBOARD_ENDING,
    site::{self, Site},
};

/// What the outputs are made from besides the frames: the print's captions, each clip with its narration start, the thumbnail's frame
/// and the chapters file.
pub struct OutputSources {
    captions: Vec<Caption>,
    clips: Vec<(VideoTime, PathBuf)>,
    thumbnail: Option<u64>,
    chapters: Option<String>,
}

impl OutputSources {
    /// Places each scene's clip file in `clips` at its narration start in `running_order`.
    pub fn new(running_order: &RunningOrder, clips: &[Option<&Path>], captions: Vec<Caption>) -> Self {
        let clips = running_order
            .scenes()
            .iter()
            .zip(clips)
            .filter_map(|(scene, clip)| Some((scene.narration_start()?, (*clip)?.to_path_buf())))
            .collect();
        Self {
            captions,
            clips,
            thumbnail: thumbnail_frame(running_order),
            chapters: chapters_file(running_order),
        }
    }
}

/// Checks that the installed ffmpeg has every encoder the outputs need, printing why not and giving the exit code when it hasn't.
pub fn check_output_encoders() -> Result<(), ExitCode> {
    check_encoders(&[MASTER_ENCODERS.as_slice(), &WEB_ENCODERS].concat()).map_err(|e| {
        eprintln!("{e}");
        ExitCode::from(2)
    })
}

/// Writes the frames of the storyboard at `path` whose video time falls in `[from, to)` to `<print>.render/frames/` beside it, `from`
/// defaulting to the print's start and `to` to its end, then all of the print's captions as `<print>.srt` and `<print>.vtt` to
/// `<print>.render/`, whatever the span. A range render stops there. A full render empties the frames folder first, and then writes
/// the print's other outputs to `<print>.render/`.
pub fn render(path: &Path, site: Site, sources: &OutputSources, from: Option<VideoTime>, to: Option<VideoTime>) -> ExitCode {
    if !site.player_dist().is_dir() {
        eprintln!("{}", site.player_not_built());
        return ExitCode::from(2);
    }
    let length = site.length();
    let span = (from.is_some() || to.is_some()).then(|| from.unwrap_or_default()..to.unwrap_or(VideoTime::default() + length));
    let print = print_name(path);
    let render_folder = path.parent().unwrap_or(Path::new("")).join(format!("{print}.render"));
    let folder = render_folder.join("frames");
    let range = span.is_some();
    let written = prepare(&folder, !range)
        .and_then(|()| write_frames(site, length, span, &folder))
        .and_then(|()| write_captions(&sources.captions, &render_folder, &print))
        .and_then(|()| match range {
            true => {
                println!("outputs: skipped for a range render");
                Ok(())
            }
            false => write_outputs(sources, length, &render_folder, &print),
        });
    match written {
        Ok(()) => {
            println!("{}", render_folder.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            ExitCode::from(2)
        }
    }
}

/// Writes the print's outputs from the frames in `<folder>/frames`: the narration track, the master, the web WebM and MP4, the thumbnail
/// and poster, and the chapters file, in that order, saying on stderr as each starts.
fn write_outputs(sources: &OutputSources, length: Length, folder: &Path, print: &str) -> Result<(), Box<dyn Error>> {
    let frames = folder.join("frames");
    let track = folder.join("narration.wav");
    let output = |ending: &str| folder.join(format!("{print}.{ending}"));
    eprintln!("narration track: making");
    let clips: Vec<_> = sources.clips.iter().map(|(start, clip)| (*start, clip.as_path())).collect();
    make_narration_track(length, &clips, &track)?;
    eprintln!("master: encoding");
    encode_master(&frames, &track, &output("master.mp4"))?;
    eprintln!("web WebM: encoding");
    encode_webm(&frames, &track, &output("web.webm"))?;
    eprintln!("web MP4: encoding");
    encode_mp4(&frames, &track, &output("web.mp4"))?;
    write_covers(sources.thumbnail, &frames, &output("thumbnail.png"), &output("poster.jpg"))?;
    write_chapters(sources.chapters.as_deref(), &output("chapters.txt"))
}

/// Writes the thumbnail and poster from frame `thumbnail` in `frames`, or says there are none when the storyboard sets no `thumbnail_s`.
fn write_covers(thumbnail: Option<u64>, frames: &Path, thumbnail_file: &Path, poster: &Path) -> Result<(), Box<dyn Error>> {
    let Some(number) = thumbnail else {
        eprintln!("thumbnail and poster: none, as no scene sets thumbnail_s");
        return Ok(());
    };
    let frame = frames.join(format!("{number:06}.png"));
    eprintln!("thumbnail: writing");
    write_thumbnail(&frame, thumbnail_file)?;
    eprintln!("poster: writing");
    Ok(write_poster(&frame, poster)?)
}

/// Writes the chapters file, when the print has chapters.
fn write_chapters(chapters: Option<&str>, file: &Path) -> Result<(), Box<dyn Error>> {
    chapters.map_or(Ok(()), |text| {
        eprintln!("chapters: writing");
        Ok(fs::write(file, text)?)
    })
}

/// The print's name: the storyboard's file name without its ending.
fn print_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    name.strip_suffix(STORYBOARD_ENDING).unwrap_or(&name).to_string()
}

/// Writes `captions` as `<print>.srt` and `<print>.vtt` to `folder`.
fn write_captions(captions: &[Caption], folder: &Path, print: &str) -> Result<(), Box<dyn Error>> {
    fs::write(folder.join(format!("{print}.srt")), srt(captions))?;
    Ok(fs::write(folder.join(format!("{print}.vtt")), vtt(captions))?)
}

/// Makes the frames folder, emptying it first when `empty` is set.
fn prepare(folder: &Path, empty: bool) -> Result<(), Box<dyn Error>> {
    if empty && folder.exists() {
        fs::remove_dir_all(folder)?;
    }
    Ok(fs::create_dir_all(folder)?)
}

/// Serves `site` on a background thread, opens the player on it and writes the frames in `span`, showing progress on one line of stderr.
fn write_frames(site: Site, length: Length, span: Option<Range<VideoTime>>, folder: &Path) -> Result<(), Box<dyn Error>> {
    let (server, port) = site::listen().map_err(|e| io::Error::other(format!("cannot start the render server: {e}")))?;
    thread::spawn(move || site::serve(&site, &server));
    let mut player = Player::open(&format!("http://127.0.0.1:{port}/"))?;
    player.write_frames(length, span, folder, |done, total| eprint!("\rframe {done} of {total}"))?;
    eprintln!();
    Ok(())
}
