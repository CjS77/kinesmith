//! The `kinesmith` CLI: wires the contexts together behind `kinesmith check`, `kinesmith preview` and `kinesmith render`, and
//! holds no domain logic.

use std::{
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use kinesmith_chronicle::{Chronicle, ChronicleFault};

/// The file endings `check` accepts.
const CHECKABLE_ENDINGS: [&str; 1] = [".chronicle.jsonl"];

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

/// Exit codes: 0 when the file checks out, 1 when it has faults, 2 when it cannot be checked at all.
fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Check { path } => check(&path),
        command => {
            eprintln!("kinesmith {}: not built yet", command.name());
            ExitCode::from(2)
        }
    }
}

fn check(path: &Path) -> ExitCode {
    let shown = path.display();
    if !CHECKABLE_ENDINGS.iter().any(|ending| path.to_string_lossy().ends_with(ending)) {
        eprintln!(
            "{shown}: cannot check this file; accepted endings: {}",
            CHECKABLE_ENDINGS.join(", ")
        );
        return ExitCode::from(2);
    }
    match Chronicle::load(path) {
        Ok(Ok(_)) => {
            println!("{shown}: ok");
            ExitCode::SUCCESS
        }
        Ok(Err(faults)) => report_faults(path, &faults),
        Err(e) => {
            eprintln!("{shown}: {e}");
            ExitCode::from(2)
        }
    }
}

fn report_faults(path: &Path, faults: &[ChronicleFault]) -> ExitCode {
    faults
        .iter()
        .for_each(|fault| eprintln!("{}:{}: {}", path.display(), fault.line, fault.message));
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
