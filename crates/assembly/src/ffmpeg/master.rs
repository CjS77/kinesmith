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

/// Moves the MP4's index to the front, so the master starts playing before it has fully downloaded.
const FASTSTART: &str = "-movflags +faststart";

/// Encodes the master to `out` from the frames in `frames` (`<n:06>.png`, 30 to a second) and the narration in the WAV file
/// `narration`.
pub fn encode_master(frames: &Path, narration: &Path, out: &Path) -> Result<(), AssemblyError> {
    run(master_args(frames, narration, out)).map(drop)
}

/// The ffmpeg arguments that encode the master.
fn master_args(frames: &Path, narration: &Path, out: &Path) -> Vec<OsString> {
    let pattern = frames.join(FRAMES);
    let inputs = [OsStr::new("-framerate"), OsStr::new("30"), OsStr::new("-i"), pattern.as_os_str()]
        .into_iter()
        .chain([OsStr::new("-i"), narration.as_os_str()]);
    let codecs = [VIDEO, BT709_TAGS, AUDIO, FASTSTART].into_iter().flat_map(str::split_whitespace);
    let encoding = ["-vf", TO_BT709].into_iter().chain(codecs).map(OsStr::new);
    inputs.chain(encoding).chain([out.as_os_str()]).map(OsStr::to_os_string).collect()
}

#[cfg(test)]
mod tests {
    use std::{env, fs, path::PathBuf, process};

    use super::*;

    #[test]
    fn the_master_is_encoded_as_spec_6_asks() {
        let args = master_args(Path::new("frames"), Path::new("narration.wav"), Path::new("master.mp4"));
        let expected = concat!(
            "-framerate 30 -i frames/%06d.png -i narration.wav -vf scale=out_color_matrix=bt709:out_range=tv ",
            "-c:v libx264 -profile:v high -crf 16 -pix_fmt yuv420p -r 30 ",
            "-colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv ",
            "-c:a aac -ar 48000 -b:a 192k -movflags +faststart master.mp4",
        );
        assert_eq!(args, expected.split_whitespace().map(OsString::from).collect::<Vec<_>>());
    }

    /// A folder of its own for one test, emptied first.
    fn scratch(name: &str) -> PathBuf {
        let folder = env::temp_dir().join(format!("kinesmith-master-{name}-{}", process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("frames")).unwrap();
        folder
    }

    /// Writes 30 frames of sRGB #3366CC and 1 s of silence into `folder`. The source makes RGB itself: left to pick, it makes YUV,
    /// and its conversion to RGB would shift the colour before the master sees it.
    fn solid_inputs(folder: &Path) {
        run_into(
            "-f lavfi -i color=c=0x3366CC:s=3840x2160:r=30:d=1,format=rgb24",
            &folder.join("frames/%06d.png"),
        );
        run_into("-f lavfi -i anullsrc=r=48000:cl=mono -t 1", &folder.join("narration.wav"));
    }

    /// Runs ffmpeg with the whitespace-separated `args`, writing to `out`.
    fn run_into(args: &str, out: &Path) {
        run(args.split_whitespace().map(OsStr::new).chain([out.as_os_str()])).unwrap();
    }

    /// What ffprobe reports of `file`'s streams, as `key=value` lines.
    fn probe(file: &Path) -> String {
        let entries = "stream=codec_name,profile,width,height,r_frame_rate,pix_fmt,color_space,color_primaries,color_transfer,color_range,sample_rate";
        let output = process::Command::new("ffprobe")
            .args(["-v", "error", "-show_entries", entries, "-of", "default=noprint_wrappers=1"])
            .arg(file)
            .output()
            .unwrap();
        String::from_utf8(output.stdout).unwrap()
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
        let folder = scratch("solid");
        solid_inputs(&folder);
        let master = folder.join("master.mp4");
        encode_master(&folder.join("frames"), &folder.join("narration.wav"), &master).unwrap();

        let report = probe(&master);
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
        expected
            .iter()
            .for_each(|line| assert!(report.lines().any(|l| l == *line), "no {line} in:\n{report}"));

        let decoded = first_frame_colour(&folder, &master);
        let wanted = [0x33, 0x66, 0xCC];
        assert!(
            decoded.iter().zip(wanted).all(|(&got, want)| got.abs_diff(want) <= 3),
            "decoded {decoded:02X?}, wanted {wanted:02X?}"
        );
        fs::remove_dir_all(folder).unwrap();
    }
}
