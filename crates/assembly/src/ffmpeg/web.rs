//! The web output (spec §6): a 1080p WebM in AV1 and Opus first, and an MP4 in H.264 and AAC as the fallback. Both are made
//! from the frames, not from the master, so the picture is compressed only once.

use std::{ffi::OsString, path::Path};

use super::{
    colour::{BT709_TAGS, TO_BT709},
    master::{inputs, metadata_notice},
    run,
};
use crate::AssemblyError;

/// The encoders the web output needs, each paired with the output's name, for `check_encoders`.
pub const WEB_ENCODERS: [(&str, &str); 4] = [
    ("libsvtav1", "web WebM"),
    ("libopus", "web WebM"),
    ("libx264", "web MP4"),
    ("aac", "web MP4"),
];

/// Scales the frames down to 1080p with Lanczos.
const TO_1080P: &str = "scale=1920:1080:flags=lanczos";

/// AV1 by SVT-AV1, the quickest of ffmpeg's AV1 encoders, at CRF 32 and preset 6, 4:2:0 at 30 fps.
const WEBM_VIDEO: &str = "-c:v libsvtav1 -crf 32 -preset 6 -pix_fmt yuv420p -r 30";

/// Opus at 48 kHz and 128 kb/s.
const WEBM_AUDIO: &str = "-c:a libopus -ar 48000 -b:a 128k";

/// Keeps the WebM muxer from writing a random segment UID and the time of writing, so that two encodes of the same frames and
/// narration are the same, byte for byte.
const WEBM_BITEXACT: &str = "-fflags +bitexact";

/// H.264 High at CRF 20, 4:2:0 at 30 fps, with its index at the front so it starts playing before it has fully downloaded, and its
/// metadata written as tags.
const MP4_VIDEO: &str = "-c:v libx264 -profile:v high -crf 20 -pix_fmt yuv420p -r 30 -movflags +faststart+use_metadata_tags";

/// ffmpeg's own AAC encoder at 48 kHz and 160 kb/s.
const MP4_AUDIO: &str = "-c:a aac -ar 48000 -b:a 160k";

/// Encodes the web WebM to `out` from the frames in `frames` (`<n:06>.png`, 30 to a second) and the narration in the WAV file
/// `narration`.
pub fn encode_webm(frames: &Path, narration: &Path, out: &Path) -> Result<(), AssemblyError> {
    run(web_args(frames, narration, WEBM_VIDEO, &[WEBM_AUDIO, WEBM_BITEXACT], out)).map(drop)
}

/// Encodes the web MP4 to `out` from the frames in `frames` (`<n:06>.png`, 30 to a second) and the narration in the WAV file
/// `narration`.
pub fn encode_mp4(frames: &Path, narration: &Path, out: &Path) -> Result<(), AssemblyError> {
    run(web_args(frames, narration, MP4_VIDEO, &[MP4_AUDIO], out)).map(drop)
}

/// The ffmpeg arguments that encode a web file with the `video` options, then the BT.709 tags, then the options in `rest`, scaled to
/// 1080p and in BT.709, with the metadata notice.
fn web_args(frames: &Path, narration: &Path, video: &str, rest: &[&str], out: &Path) -> Vec<OsString> {
    let filter = ["-vf".to_owned(), format!("{TO_1080P},{TO_BT709}")].map(OsString::from);
    let codecs = [video, BT709_TAGS]
        .into_iter()
        .chain(rest.iter().copied())
        .flat_map(str::split_whitespace)
        .map(OsString::from);
    inputs(frames, narration)
        .into_iter()
        .chain(filter)
        .chain(codecs)
        .chain(metadata_notice())
        .chain([out.into()])
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{
        super::{check_encoders, testing::*},
        *,
    };

    /// What ffprobe reports of both web files' video.
    const VIDEO_1080P: [&str; 7] = [
        "width=1920",
        "height=1080",
        "r_frame_rate=30/1",
        "color_range=tv",
        "color_space=bt709",
        "color_transfer=bt709",
        "color_primaries=bt709",
    ];

    /// The whitespace-separated `line`, then the metadata notice and `out`.
    fn args(line: &str, out: &str) -> Vec<OsString> {
        let notice = ["-metadata", "comment=Created by Kinesmith. https://kinesmith.sharrock.dev", out];
        line.split_whitespace().chain(notice).map(OsString::from).collect()
    }

    #[test]
    fn the_webm_is_encoded_as_spec_6_asks() {
        let got = web_args(
            Path::new("frames"),
            Path::new("narration.wav"),
            WEBM_VIDEO,
            &[WEBM_AUDIO, WEBM_BITEXACT],
            Path::new("web.webm"),
        );
        let expected = concat!(
            "-framerate 30 -i frames/%06d.png -i narration.wav ",
            "-vf scale=1920:1080:flags=lanczos,scale=out_color_matrix=bt709:out_range=tv ",
            "-c:v libsvtav1 -crf 32 -preset 6 -pix_fmt yuv420p -r 30 ",
            "-colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv ",
            "-c:a libopus -ar 48000 -b:a 128k -fflags +bitexact",
        );
        assert_eq!(got, args(expected, "web.webm"));
    }

    #[test]
    fn the_mp4_is_encoded_as_spec_6_asks() {
        let got = web_args(
            Path::new("frames"),
            Path::new("narration.wav"),
            MP4_VIDEO,
            &[MP4_AUDIO],
            Path::new("web.mp4"),
        );
        let expected = concat!(
            "-framerate 30 -i frames/%06d.png -i narration.wav ",
            "-vf scale=1920:1080:flags=lanczos,scale=out_color_matrix=bt709:out_range=tv ",
            "-c:v libx264 -profile:v high -crf 20 -pix_fmt yuv420p -r 30 -movflags +faststart+use_metadata_tags ",
            "-colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv ",
            "-c:a aac -ar 48000 -b:a 160k",
        );
        assert_eq!(got, args(expected, "web.mp4"));
    }

    #[test]
    fn the_web_files_are_1080p_av1_and_h264_in_bt709() {
        let folder = scratch("web", 3840, 2160);
        let (frames, narration) = (folder.join("frames"), folder.join("narration.wav"));
        let (webm, mp4) = (folder.join("web.webm"), folder.join("web.mp4"));
        encode_webm(&frames, &narration, &webm).unwrap();
        encode_mp4(&frames, &narration, &mp4).unwrap();

        assert_probed(
            &webm,
            &[VIDEO_1080P.as_slice(), &["codec_name=av1", "codec_name=opus", "sample_rate=48000"]].concat(),
        );
        let mp4_codecs = ["codec_name=h264", "profile=High", "codec_name=aac", "sample_rate=48000"];
        assert_probed(&mp4, &[VIDEO_1080P.as_slice(), &mp4_codecs].concat());
        [&webm, &mp4]
            .iter()
            .for_each(|file| assert_eq!(probed_comment(file), "Created by Kinesmith. https://kinesmith.sharrock.dev"));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn the_installed_ffmpeg_has_the_web_encoders() {
        assert_eq!(check_encoders(&WEB_ENCODERS), Ok(()));
    }
}
