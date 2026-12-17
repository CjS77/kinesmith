//! The `kinesmith` CLI: wires the contexts together behind `kinesmith check`, `kinesmith preview` and `kinesmith render`, and
//! holds no domain logic.

use std::{
    io,
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use kinesmith_chronicle::{Chronicle, ChronicleFault};
use kinesmith_running_order::{RunningOrder, VideoTime};
use kinesmith_speech::caption::captions;
use kinesmith_storyboard::{FilesOnDisk, Storyboard, StoryboardFault};
use narration::{Missing, clip_lengths};
use render::OutputSources;
use site::{PagePictures, Site};

mod narration;
mod render;
mod site;

/// The file endings `check` accepts.
const CHRONICLE_ENDING: &str = ".chronicle.jsonl";
const STORYBOARD_ENDING: &str = ".storyboard.toml";

/// Turns a chronicle into a video using a storyboard.
#[derive(Debug, Parser)]
#[command(name = "kinesmith", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Check a chronicle or storyboard.
    Check { path: PathBuf },
    /// Preview a storyboard in the player.
    Preview { storyboard: PathBuf },
    /// Render a storyboard's frames, from video time `--from` to `--to` in seconds, or the whole print and its outputs.
    Render {
        storyboard: PathBuf,
        #[arg(long, value_parser = video_time)]
        from: Option<VideoTime>,
        #[arg(long, value_parser = video_time)]
        to: Option<VideoTime>,
    },
}

fn video_time(seconds: &str) -> Result<VideoTime, String> {
    seconds.parse::<f64>().map_err(|e| e.to_string()).and_then(VideoTime::try_from)
}

/// Exit codes: 0 when the file checks out, 1 when it has faults, 2 when it cannot be checked, served or rendered at all.
fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Check { path } => check(&path),
        Command::Preview { storyboard } => preview(&storyboard),
        Command::Render { storyboard, from, to } => render(&storyboard, from, to),
    }
}

/// Renders the storyboard at `path`. A full render checks the encoders before speech and frames, so a missing one fails at once.
fn render(path: &Path, from: Option<VideoTime>, to: Option<VideoTime>) -> ExitCode {
    let full = from.is_none() && to.is_none();
    let checked = match full {
        true => render::check_output_encoders(),
        false => Ok(()),
    };
    match checked.and_then(|()| checked_site(path, Missing::Speak)) {
        Ok((site, sources)) => render::render(path, site, &sources, from, to),
        Err(code) => code,
    }
}

fn check(path: &Path) -> ExitCode {
    let name = path.to_string_lossy();
    if name.ends_with(CHRONICLE_ENDING) {
        check_chronicle(path)
    } else if name.ends_with(STORYBOARD_ENDING) {
        check_storyboard(path)
    } else {
        eprintln!(
            "{}: cannot check this file; accepted endings: {CHRONICLE_ENDING}, {STORYBOARD_ENDING}",
            path.display()
        );
        ExitCode::from(2)
    }
}

fn check_chronicle(path: &Path) -> ExitCode {
    match load_chronicle(path) {
        Ok(_) => ok(path),
        Err(code) => code,
    }
}

fn check_storyboard(path: &Path) -> ExitCode {
    match load_checked_storyboard(path) {
        Ok(_) => ok(path),
        Err(code) => code,
    }
}

/// Checks the storyboard as `check` does, makes its page pictures, then serves it in the player until the process is stopped. A clip
/// that isn't in the clip store is timed by the stand-in estimate.
fn preview(path: &Path) -> ExitCode {
    let site = match checked_site(path, Missing::Estimate) {
        Ok((site, _)) => site,
        Err(code) => return code,
    };
    if !site.player_dist().is_dir() {
        eprintln!("{}", site.player_not_built());
    }
    match site::listen() {
        Ok((server, port)) => {
            println!("Previewing at http://127.0.0.1:{port}/?preview");
            site::serve(&site, &server);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("cannot start the preview server: {e}");
            ExitCode::from(2)
        }
    }
}

/// Checks the storyboard as `check` does, measures its clips, doing as `missing` says for any not in the clip store, makes its page
/// pictures, times the print, and builds the site that serves them and what the outputs are made from, giving the exit code when any step
/// fails.
fn checked_site(path: &Path, missing: Missing) -> Result<(Site, OutputSources), ExitCode> {
    let (storyboard, chronicle, files) = load_checked_storyboard(path)?;
    let clips = clip_lengths(&storyboard, missing).map_err(|e| {
        eprintln!("{}: {e}", path.display());
        ExitCode::from(2)
    })?;
    match missing {
        Missing::Speak => println!("{}", clips.spoken_summary()),
        Missing::Estimate if clips.estimated() > 0 => {
            eprintln!("narration: {} timed by the stand-in estimate", clips.estimated())
        }
        Missing::Estimate => {}
    }
    let page_pictures = PagePictures::make(&storyboard, &files).map_err(|e| {
        eprintln!("{}: {e}", path.display());
        ExitCode::from(2)
    })?;
    let lengths = clips.lengths();
    let running_order = RunningOrder::new(&chronicle, &storyboard, &lengths).map_err(|faults| {
        faults.iter().for_each(|fault| eprintln!("{}: {}", path.display(), fault.message));
        ExitCode::from(1)
    })?;
    let sources = OutputSources::new(&running_order, &clips.paths(), captions(&storyboard, &running_order, &lengths));
    Ok((Site::build(&storyboard, &chronicle, &files, &running_order, page_pictures), sources))
}

/// Loads a storyboard and its chronicle, surveys the files it names, and checks them, printing any warnings and faults, and giving the
/// exit code when they did not check out.
fn load_checked_storyboard(path: &Path) -> Result<(Storyboard, Chronicle, FilesOnDisk), ExitCode> {
    let storyboard = match Storyboard::load(path) {
        Ok(Ok(storyboard)) => storyboard,
        Ok(Err(fault)) => return Err(report_storyboard_faults(path, &[fault])),
        Err(e) => return Err(cannot_read(path, &e)),
    };
    let chronicle = load_chronicle(storyboard.chronicle())?;
    let files = FilesOnDisk::survey(&storyboard);
    let report = kinesmith_storyboard::check(&storyboard, &chronicle, &files);
    report
        .warnings
        .iter()
        .for_each(|warning| eprintln!("{}: warning: {warning}", path.display()));
    match report.faults.is_empty() {
        true => Ok((storyboard, chronicle, files)),
        false => Err(report_storyboard_faults(path, &report.faults)),
    }
}

/// Loads a chronicle, printing its faults or why it could not be read, and giving the exit code when it did not load.
fn load_chronicle(path: &Path) -> Result<Chronicle, ExitCode> {
    match Chronicle::load(path) {
        Ok(Ok(chronicle)) => Ok(chronicle),
        Ok(Err(faults)) => Err(report_chronicle_faults(path, &faults)),
        Err(e) => Err(cannot_read(path, &e)),
    }
}

fn ok(path: &Path) -> ExitCode {
    println!("{}: ok", path.display());
    ExitCode::SUCCESS
}

fn cannot_read(path: &Path, e: &io::Error) -> ExitCode {
    eprintln!("{}: {e}", path.display());
    ExitCode::from(2)
}

fn report_chronicle_faults(path: &Path, faults: &[ChronicleFault]) -> ExitCode {
    faults
        .iter()
        .for_each(|fault| eprintln!("{}:{}: {}", path.display(), fault.line, fault.message));
    ExitCode::from(1)
}

fn report_storyboard_faults(path: &Path, faults: &[StoryboardFault]) -> ExitCode {
    faults.iter().for_each(|fault| eprintln!("{}: {}", path.display(), fault.message));
    ExitCode::from(1)
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::Cli;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }
}
