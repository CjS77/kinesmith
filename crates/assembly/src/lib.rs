//! Assembly: joins the frames and clips with ffmpeg into the print's outputs.
//!
//! It runs the installed ffmpeg, and only the `ffmpeg` module knows its arguments or reads its output: the rest of the crate speaks in
//! frames, clips and outputs.

mod error;
mod ffmpeg;

pub use crate::{
    error::AssemblyError,
    ffmpeg::{MASTER_ENCODERS, check_encoders, encode_master},
};
