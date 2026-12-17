//! The master (spec §6): 3840x2160 at 30 fps, H.264 High at CRF 16 in BT.709, with AAC at 48 kHz, in an MP4 that starts playing
//! before it has fully downloaded.

use std::{
    ffi::{OsStr, OsString},
    path::Path,
};

use super::{
    colour::{BT709_TAGS, TO_BT709},
    run,
};
use crate::AssemblyError;

/// The encoders the master needs, each paired with the output's name, for `check_encoders`.
pub const MASTER_ENCODERS: [(&str, &str); 2] = [("libx264", "master"), ("aac", "master")];

/// The frames' file names in their folder, numbered from the first frame.
const FRAMES: &str = "%06d.png";

/// H.264 High at CRF 16, 4:2:0 at 30 fps.
const VIDEO: &str = "-c:v libx264 -profile:v high -crf 16 -pix_fmt yuv420p -r 30";

/// ffmpeg's own AAC encoder at 48 kHz and 192 kb/s.
const AUDIO: &str = "-c:a aac -ar 48000 -b:a 192k";

/// Moves the MP4's index to the front, so the master starts playing before it has fully downloaded, and writes its metadata as tags.
const FASTSTART: &str = "-movflags +faststart+use_metadata_tags";

/// The metadata notice (spec §9) as ffmpeg's `-metadata` value: written into every output's `comment` tag, whatever the build.
const METADATA_NOTICE: &str = "comment=Created by Kinesmith. https://kinesmith.sharrock.dev";

/// Encodes the master to `out` from the frames in `frames` (`<n:06>.png`, 30 to a second) and the narration in the WAV file
/// `narration`.
pub fn encode_master(frames: &Path, narration: &Path, out: &Path) -> Result<(), AssemblyError> {
    run(master_args(frames, narration, out)).map(drop)
}

/// The ffmpeg arguments that encode the master.
fn master_args(frames: &Path, narration: &Path, out: &Path) -> Vec<OsString> {
    let codecs = [VIDEO, BT709_TAGS, AUDIO, FASTSTART].into_iter().flat_map(str::split_whitespace);
    let encoding = ["-vf", TO_BT709].into_iter().chain(codecs).map(OsString::from);
    inputs(frames, narration)
        .into_iter()
        .chain(encoding)
        .chain(metadata_notice())
        .chain([out.into()])
        .collect()
}

/// The ffmpeg arguments that write the metadata notice into the output's `comment` tag.
pub(super) fn metadata_notice() -> [OsString; 2] {
    ["-metadata", METADATA_NOTICE].map(OsString::from)
}

/// The ffmpeg arguments that read the frames in `frames`, 30 to a second, and the narration in the WAV file `narration`.
pub(super) fn inputs(frames: &Path, narration: &Path) -> Vec<OsString> {
    let pattern = frames.join(FRAMES);
    [
        OsStr::new("-framerate"),
        OsStr::new("30"),
        OsStr::new("-i"),
        pattern.as_os_str(),
        OsStr::new("-i"),
        narration.as_os_str(),
    ]
    .into_iter()
    .map(OsStr::to_os_string)
    .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{super::testing::*, *};

    #[test]
    fn the_master_is_encoded_as_spec_6_asks() {
        let args = master_args(Path::new("frames"), Path::new("narration.wav"), Path::new("master.mp4"));
        let expected = concat!(
            "-framerate 30 -i frames/%06d.png -i narration.wav -vf scale=out_color_matrix=bt709:out_range=tv ",
            "-c:v libx264 -profile:v high -crf 16 -pix_fmt yuv420p -r 30 ",
            "-colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv ",
            "-c:a aac -ar 48000 -b:a 192k -movflags +faststart+use_metadata_tags",
        );
        let notice = [
            "-metadata",
            "comment=Created by Kinesmith. https://kinesmith.sharrock.dev",
            "master.mp4",
        ];
        let wanted: Vec<_> = expected.split_whitespace().chain(notice).map(OsString::from).collect();
        assert_eq!(args, wanted);
    }

    /// The middle pixel of `file`'s first frame, decoded back to RGB with the BT.709 matrix from limited range.
    fn first_frame_colour(folder: &Path, file: &Path) -> [u8; 3] {
        let raw = folder.join("first.rgb");
        let decode = "-frames:v 1 -vf scale=in_color_matrix=bt709:in_range=tv,format=rgb24 -f rawvideo";
        run_into(&format!("-i {} {decode}", file.display()), &raw);
        let pixels = fs::read(raw).unwrap();
        let middle = (1080 * 3840 + 1920) * 3;
        [pixels[middle], pixels[middle + 1], pixels[middle + 2]]
    }

    #[test]
    fn a_solid_colour_survives_the_master() {
        let folder = scratch("master-solid", 3840, 2160);
        let master = folder.join("master.mp4");
        encode_master(&folder.join("frames"), &folder.join("narration.wav"), &master).unwrap();

        let expected = [
            "codec_name=h264",
            "profile=High",
            "width=3840",
            "height=2160",
            "pix_fmt=yuv420p",
            "color_range=tv",
            "color_space=bt709",
            "color_transfer=bt709",
            "color_primaries=bt709",
            "r_frame_rate=30/1",
            "codec_name=aac",
            "sample_rate=48000",
        ];
        assert_probed(&master, &expected);
        assert_eq!(probed_comment(&master), "Created by Kinesmith. https://kinesmith.sharrock.dev");

        let decoded = first_frame_colour(&folder, &master);
        let wanted = [0x33, 0x66, 0xCC];
        assert!(
            decoded.iter().zip(wanted).all(|(&got, want)| got.abs_diff(want) <= 3),
            "decoded {decoded:02X?}, wanted {wanted:02X?}"
        );
        fs::remove_dir_all(folder).unwrap();
    }
}
