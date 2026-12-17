//! The narration track: every clip placed at its narration start on one track as long as the print, silence elsewhere, and the whole
//! normalised for loudness with `loudnorm`.

use std::{ffi::OsStr, path::Path};

use kinesmith_running_order::{Length, VideoTime};

use super::run;
use crate::AssemblyError;

/// The narration track's sample rate, in Hz. The provider's clips are 24 kHz; every output's sound is 48 kHz.
const SAMPLE_RATE: u32 = 48_000;

/// One pass of `loudnorm` to -16 LUFS integrated, -1.5 dBTP true peak and 11 LU of loudness range, the usual level for video on the web.
const LOUDNORM: &str = "loudnorm=I=-16:TP=-1.5:LRA=11";

/// Makes the narration track of a print of `length` at `track`, a 48 kHz, 16-bit stereo WAV file. Each clip in `clips` starts at its
/// scene's narration start; a print with no clips gets a silent track, so that its videos still have a sound stream.
pub fn make_narration_track(length: Length, clips: &[(VideoTime, &Path)], track: &Path) -> Result<(), AssemblyError> {
    let starts: Vec<VideoTime> = clips.iter().map(|&(start, _)| start).collect();
    let graph = graph(length, &starts);
    let inputs = clips.iter().flat_map(|(_, clip)| [OsStr::new("-i"), clip.as_os_str()]);
    let output = ["-filter_complex", &graph, "-map", "[track]", "-c:a", "pcm_s16le", "-ac", "2"].map(OsStr::new);
    run(inputs.chain(output).chain([track.as_os_str()])).map(drop)
}

/// The filter graph that makes the narration track from clips starting at `starts`, input `i` being the clip at `starts[i]`. It ends in
/// `[track]`, exactly `length` long at 48 kHz. `amix` doesn't normalise, so a clip's level doesn't depend on how many clips there are;
/// `loudnorm` works at 192 kHz inside, so the track is resampled to 48 kHz after it.
fn graph(length: Length, starts: &[VideoTime]) -> String {
    let end = samples(length.seconds());
    if starts.is_empty() {
        return format!("anullsrc=r={SAMPLE_RATE},atrim=end_sample={end}[track]");
    }
    let placed: Vec<String> = starts.iter().enumerate().map(|(input, &start)| placed(input, start)).collect();
    let mixed: String = (0..starts.len()).map(|input| format!("[c{input}]")).collect();
    let count = starts.len();
    format!(
        "{};{mixed}amix=inputs={count}:normalize=0,apad,atrim=end_sample={end},{LOUDNORM},aresample={SAMPLE_RATE}[track]",
        placed.join(";")
    )
}

/// Input `input`'s clip at 48 kHz, delayed by whole samples to start at `start`, as `[c<input>]`.
fn placed(input: usize, start: VideoTime) -> String {
    let delay = samples(start.seconds());
    format!("[{input}:a]aresample={SAMPLE_RATE},adelay=delays={delay}S:all=1[c{input}]")
}

/// `seconds` counted in whole samples at 48 kHz.
fn samples(seconds: f64) -> u64 {
    (seconds * f64::from(SAMPLE_RATE)).round() as u64
}

#[cfg(test)]
mod tests {
    use std::{env, fs, path::PathBuf, process};

    use super::*;

    fn at(seconds: f64) -> VideoTime {
        VideoTime::try_from(seconds).unwrap()
    }

    fn length(seconds: f64) -> Length {
        Length::try_from(seconds).unwrap()
    }

    /// A test file's path as text, to pass to ffmpeg.
    fn text(path: &Path) -> &str {
        path.to_str().unwrap()
    }

    /// A fresh folder for the test `name`.
    fn folder(name: &str) -> PathBuf {
        let folder = env::temp_dir().join(format!("kinesmith-assembly-{name}-{}", process::id()));
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// Writes a 24 kHz tone of `frequency` Hz, `seconds` long, to `clip`, as the provider's clips are.
    fn tone(clip: &Path, frequency: u32, seconds: f64) {
        let source = format!("sine=frequency={frequency}:sample_rate=24000:duration={seconds}");
        run(["-f", "lavfi", "-i", &source, text(clip)]).unwrap();
    }

    /// The track's sound as raw 16-bit stereo, four bytes to a sample.
    fn sound(track: &Path) -> Vec<u8> {
        let raw = track.with_extension("pcm");
        run(["-i", text(track), "-f", "s16le", text(&raw)]).unwrap();
        fs::read(raw).unwrap()
    }

    /// Whether `sound` is silent from `from_s` up to `to_s`.
    fn silent(sound: &[u8], from_s: f64, to_s: f64) -> bool {
        let bytes = |seconds| usize::try_from(samples(seconds)).unwrap() * 4;
        sound[bytes(from_s)..bytes(to_s)].iter().all(|&byte| byte == 0)
    }

    /// The track's integrated loudness in LUFS, measured with `ebur128`.
    fn integrated_loudness(track: &Path) -> f64 {
        let log = track.with_extension("txt");
        let filter = format!("ebur128=metadata=1,ametadata=mode=print:key=lavfi.r128.I:file={}", text(&log));
        run(["-i", text(track), "-af", &filter, "-f", "null", "-"]).unwrap();
        let measured = fs::read_to_string(log).unwrap();
        let last = measured.lines().rev().find_map(|line| line.strip_prefix("lavfi.r128.I="));
        last.unwrap().parse().unwrap()
    }

    #[test]
    fn the_graph_places_two_clips_by_whole_samples_and_normalises_their_mix() {
        assert_eq!(
            graph(length(20.0), &[at(1.0), at(3.5)]),
            "[0:a]aresample=48000,adelay=delays=48000S:all=1[c0];\
             [1:a]aresample=48000,adelay=delays=168000S:all=1[c1];\
             [c0][c1]amix=inputs=2:normalize=0,apad,atrim=end_sample=960000,loudnorm=I=-16:TP=-1.5:LRA=11,aresample=48000[track]"
        );
    }

    #[test]
    fn the_graph_with_no_clips_is_silence_of_the_prints_length() {
        assert_eq!(graph(length(2.5), &[]), "anullsrc=r=48000,atrim=end_sample=120000[track]");
    }

    #[test]
    fn two_clips_make_a_track_of_the_prints_length_at_the_target_loudness() {
        let folder = folder("two-clips");
        let (first, second, track) = (folder.join("first.wav"), folder.join("second.wav"), folder.join("track.wav"));
        tone(&first, 440, 2.0);
        tone(&second, 660, 3.0);
        make_narration_track(length(20.0), &[(at(1.0), &first), (at(3.5), &second)], &track).unwrap();
        let sound = sound(&track);
        assert_eq!(sound.len() / 4, 960_000);
        assert!(silent(&sound, 0.0, 1.0), "sound before the first clip");
        // The resampler rings for a few samples after the first clip's end at 3.0 s, so the gap is checked from 10 ms later.
        assert!(silent(&sound, 3.01, 3.5), "sound between the clips");
        let loudness = integrated_loudness(&track);
        assert!((loudness + 16.0).abs() <= 1.0, "integrated loudness {loudness} LUFS");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_print_with_no_narration_gets_silence_of_its_length() {
        let folder = folder("no-narration");
        let track = folder.join("track.wav");
        make_narration_track(length(2.5), &[], &track).unwrap();
        let sound = sound(&track);
        assert_eq!(sound.len() / 4, 120_000);
        assert!(silent(&sound, 0.0, 2.5));
        fs::remove_dir_all(folder).unwrap();
    }
}
