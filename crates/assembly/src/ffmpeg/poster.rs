//! The poster's ffmpeg run: one frame scaled to the web files' size and written as a JPEG.

use std::{ffi::OsStr, path::Path};

use crate::AssemblyError;

/// Scales `frame` with lanczos to 1920x1080, the web files' size, and writes it to `poster` as a JPEG of quality 2.
pub fn poster(frame: &Path, poster: &Path) -> Result<(), AssemblyError> {
    let args: [&OsStr; 8] = [
        "-i".as_ref(),
        frame.as_os_str(),
        "-vf".as_ref(),
        "scale=1920:1080:flags=lanczos".as_ref(),
        "-q:v".as_ref(),
        "2".as_ref(),
        "-frames:v".as_ref(),
        "1".as_ref(),
    ];
    super::run(args.into_iter().chain([poster.as_os_str()])).map(|_| ())
}

#[cfg(test)]
mod tests {
    use std::{ffi::OsStr, fs};

    use super::*;
    use crate::ffmpeg::run;

    /// The width and height in a baseline JPEG's start-of-frame segment.
    fn jpeg_size(bytes: &[u8]) -> (u16, u16) {
        let sof = bytes.windows(2).position(|pair| pair == [0xFF, 0xC0]).expect("a baseline JPEG");
        let at = |i: usize| u16::from_be_bytes([bytes[sof + i], bytes[sof + i + 1]]);
        (at(7), at(5))
    }

    #[test]
    fn a_4k_png_becomes_a_1080p_jpeg() {
        let dir = std::env::temp_dir().join(format!("kinesmith-poster-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let (frame, jpeg) = (dir.join("frame.png"), dir.join("poster.jpg"));
        let source = ["-f", "lavfi", "-i", "testsrc=size=3840x2160", "-frames:v", "1"].map(OsStr::new);
        run(source.into_iter().chain([frame.as_os_str()])).unwrap();
        poster(&frame, &jpeg).unwrap();
        let bytes = fs::read(&jpeg).unwrap();
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(&bytes[..2], [0xFF, 0xD8]);
        assert_eq!(jpeg_size(&bytes), (1920, 1080));
    }
}
