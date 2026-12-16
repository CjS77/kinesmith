//! The `kinesmith` CLI: wires the contexts together behind `kinesmith check`, `kinesmith preview` and `kinesmith render`, and
//! holds no domain logic.

use std::{
    io,
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use kinesmith_chronicle::{Chronicle, ChronicleFault};
use kinesmith_storyboard::{FilesOnDisk, Storyboard, StoryboardFault};

mod preview;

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
    /// Render a storyboard to video.
    Render { storyboard: PathBuf },
}

impl Command {
    fn name(&self) -> &'static str {
        match self {
            Self::Check { .. } => "check",
            Self::Preview { .. } => "preview",
            Self::Render { .. } => "render",
        }
    }
}

/// Exit codes: 0 when the file checks out, 1 when it has faults, 2 when it cannot be checked or served at all.
fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Check { path } => check(&path),
        Command::Preview { storyboard } => preview(&storyboard),
        command => {
            eprintln!("kinesmith {}: not built yet", command.name());
            ExitCode::from(2)
        }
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

/// Checks the storyboard as `check` does, makes its page pictures, then serves it in the player until the process is stopped.
fn preview(path: &Path) -> ExitCode {
    let (storyboard, chronicle, files) = match load_checked_storyboard(path) {
        Ok(checked) => checked,
        Err(code) => return code,
    };
    let page_pictures = match preview::PagePictures::make(&storyboard, &files) {
        Ok(page_pictures) => page_pictures,
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            return ExitCode::from(2);
        }
    };
    match preview::Site::build(&storyboard, &chronicle, &files, page_pictures) {
        Ok(site) => preview::serve(&site),
        Err(faults) => {
            faults.iter().for_each(|fault| eprintln!("{}: {}", path.display(), fault.message));
            ExitCode::from(1)
        }
    }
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
