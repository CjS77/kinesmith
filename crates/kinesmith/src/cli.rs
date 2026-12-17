//! The command line: what `kinesmith` takes. Kept apart from `main.rs` so a test can walk it against the book's CLI page.

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use kinesmith_running_order::VideoTime;

/// Turns a chronicle into a video using a storyboard.
#[derive(Debug, Parser)]
#[command(name = "kinesmith", version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Check a chronicle or storyboard, printing each warning and fault.
    ///
    /// A storyboard is checked with the chronicle it names and the files its scenes show.
    Check {
        /// The file to check, ending in `.chronicle.jsonl` or `.storyboard.toml`.
        path: PathBuf,
    },
    /// Preview a storyboard in the player.
    ///
    /// Checks the storyboard as `check` does, then serves the player on a free port of 127.0.0.1 until stopped. Never calls the speech
    /// provider: a clip that isn't in the clip store is timed by the stand-in estimate.
    Preview {
        /// The storyboard to preview, ending in `.storyboard.toml`.
        storyboard: PathBuf,
        /// Draw the watermark, whether or not this build draws it by default.
        #[arg(long)]
        watermark: bool,
    },
    /// Render a storyboard's frames and captions, and with no `--from` or `--to` the whole print's outputs.
    ///
    /// Speaks each narration the clip store doesn't have, and keeps the clip. Writes everything to `<print>.render/` beside the storyboard.
    Render {
        /// The storyboard to render, ending in `.storyboard.toml`.
        storyboard: PathBuf,
        /// The video time, in seconds, of the first frame to write. Defaults to the print's start.
        #[arg(long, value_parser = video_time)]
        from: Option<VideoTime>,
        /// The video time, in seconds, the frames stop before. Defaults to the print's end.
        #[arg(long, value_parser = video_time)]
        to: Option<VideoTime>,
        /// Draw the watermark, whether or not this build draws it by default.
        #[arg(long)]
        watermark: bool,
    },
}

fn video_time(seconds: &str) -> Result<VideoTime, String> {
    seconds.parse::<f64>().map_err(|e| e.to_string()).and_then(VideoTime::try_from)
}
