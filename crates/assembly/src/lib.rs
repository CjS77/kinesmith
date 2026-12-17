//! Assembly: joins the frames and clips with ffmpeg into the print's outputs.
//!
//! It runs the installed ffmpeg, and only the `ffmpeg` module knows its arguments or reads its output: the rest of the crate speaks in
//! frames, clips and outputs.

mod chapters;
mod covers;
mod error;
mod ffmpeg;

pub use crate::{
    chapters::chapters_file,
    covers::{thumbnail_frame, write_poster, write_thumbnail},
    error::AssemblyError,
    ffmpeg::{MASTER_ENCODERS, WEB_ENCODERS, check_encoders, encode_master, encode_mp4, encode_webm, make_narration_track},
};
