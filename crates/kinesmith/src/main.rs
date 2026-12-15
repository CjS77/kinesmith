//! The `kinesmith` CLI: wires the contexts together behind `kinesmith check`, `kinesmith preview` and `kinesmith render`, and
//! holds no domain logic.

use std::{path::PathBuf, process::ExitCode};

use clap::{Parser, Subcommand};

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

fn main() -> ExitCode {
    let name = Cli::parse().command.name();
    eprintln!("kinesmith {name}: not built yet");
    ExitCode::from(2)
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
