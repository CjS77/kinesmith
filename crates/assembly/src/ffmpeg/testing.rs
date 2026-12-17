//! Inputs and probes shared by the tests that run ffmpeg end to end.

use std::{
    env,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process,
};

use super::run;

/// A folder of its own for one test, emptied first, holding 30 frames of sRGB #3366CC at `width`x`height` in `frames/` and 1 s
/// of silence in `narration.wav`. The source makes RGB itself: left to pick, it makes YUV, and its conversion to RGB would shift
/// the colour before the encoder sees it.
pub(super) fn scratch(name: &str, width: u32, height: u32) -> PathBuf {
    let folder = env::temp_dir().join(format!("kinesmith-{name}-{}", process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("frames")).unwrap();
    let colour = format!("-f lavfi -i color=c=0x3366CC:s={width}x{height}:r=30:d=1,format=rgb24");
    run_into(&colour, &folder.join("frames/%06d.png"));
    run_into("-f lavfi -i anullsrc=r=48000:cl=mono -t 1", &folder.join("narration.wav"));
    folder
}

/// Runs ffmpeg with the whitespace-separated `args`, writing to `out`.
pub(super) fn run_into(args: &str, out: &Path) {
    run(args.split_whitespace().map(OsStr::new).chain([out.as_os_str()])).unwrap();
}

/// Asserts that ffprobe reports every `key=value` line in `expected` of `file`'s streams.
pub(super) fn assert_probed(file: &Path, expected: &[&str]) {
    let entries =
        "stream=codec_name,profile,width,height,r_frame_rate,pix_fmt,color_space,color_primaries,color_transfer,color_range,sample_rate";
    let output = process::Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", entries, "-of", "default=noprint_wrappers=1"])
        .arg(file)
        .output()
        .unwrap();
    let report = String::from_utf8(output.stdout).unwrap();
    expected
        .iter()
        .for_each(|line| assert!(report.lines().any(|l| l == *line), "no {line} in:\n{report}"));
}

/// The `comment` tag ffprobe reports of `file`'s container.
pub(super) fn probed_comment(file: &Path) -> String {
    let output = process::Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format_tags=comment",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
        ])
        .arg(file)
        .output()
        .unwrap();
    String::from_utf8(output.stdout).unwrap().trim_end().to_owned()
}
