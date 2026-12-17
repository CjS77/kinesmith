//! Assembles the same frames and clips twice, into two folders, and checks that every output ffmpeg writes is the same, byte for
//! byte: the narration track, the master, both web files and the poster, and the thumbnail beside them. It needs ffmpeg on `PATH`.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{self, Command},
};

use kinesmith_assembly::{encode_master, encode_mp4, encode_webm, make_narration_track, write_poster, write_thumbnail};
use kinesmith_running_order::{Length, VideoTime};

/// The fixture's length: two seconds, 60 frames.
const PRINT_S: f64 = 2.0;

/// The frame the thumbnail and poster show.
const COVER_FRAME: &str = "000030.png";

/// The files one assembly writes, each compared with its twin.
const OUTPUTS: [&str; 6] = ["narration.wav", "master.mp4", "web.webm", "web.mp4", "thumbnail.png", "poster.jpg"];

/// Runs ffmpeg with the whitespace-separated `args`, writing to `out`.
fn ffmpeg(args: &str, out: &Path) {
    let status = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y"])
        .args(args.split_whitespace())
        .arg(out)
        .status()
        .unwrap();
    assert!(status.success(), "ffmpeg {args} {} failed", out.display());
}

/// A fresh folder holding the fixture: 60 moving 3840x2160 frames in `frames/` and a one-second 24 kHz clip in `clip.wav`.
fn fixture() -> PathBuf {
    let folder = env::temp_dir().join(format!("kinesmith-output-determinism-{}", process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("frames")).unwrap();
    let frames = format!("-f lavfi -i testsrc2=size=3840x2160:rate=30:duration={PRINT_S},format=rgb24");
    ffmpeg(&frames, &folder.join("frames/%06d.png"));
    ffmpeg(
        "-f lavfi -i sine=frequency=440:sample_rate=24000:duration=1",
        &folder.join("clip.wav"),
    );
    folder
}

/// Assembles every output from the fixture in `fixture` into its subfolder `name`, and returns that folder.
fn assemble(fixture: &Path, name: &str) -> PathBuf {
    let (frames, out) = (fixture.join("frames"), fixture.join(name));
    fs::create_dir_all(&out).unwrap();
    let (track, cover, clip) = (out.join("narration.wav"), frames.join(COVER_FRAME), fixture.join("clip.wav"));
    let clips = [(VideoTime::try_from(0.5).unwrap(), clip.as_path())];
    make_narration_track(Length::try_from(PRINT_S).unwrap(), &clips, &track).unwrap();
    encode_master(&frames, &track, &out.join("master.mp4")).unwrap();
    encode_webm(&frames, &track, &out.join("web.webm")).unwrap();
    encode_mp4(&frames, &track, &out.join("web.mp4")).unwrap();
    write_thumbnail(&cover, &out.join("thumbnail.png")).unwrap();
    write_poster(&cover, &out.join("poster.jpg")).unwrap();
    out
}

#[test]
fn two_assemblies_of_the_same_frames_and_clips_write_the_same_bytes() {
    let fixture = fixture();
    let (first, second) = (assemble(&fixture, "first"), assemble(&fixture, "second"));
    let differing: Vec<&str> = OUTPUTS
        .into_iter()
        .filter(|output| fs::read(first.join(output)).unwrap() != fs::read(second.join(output)).unwrap())
        .collect();
    fs::remove_dir_all(fixture).unwrap();
    assert!(differing.is_empty(), "these outputs differ between two assemblies: {differing:?}");
}
