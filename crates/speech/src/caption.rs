//! Captions: each narrated scene's narration as text in step with its clip, split into cues and written as `.srt` and `.vtt`.
//!
//! Everything here is pure; writing the files is the CLI's job.

use kinesmith_running_order::{Length, RunningOrder, VideoTime};
use kinesmith_storyboard::Storyboard;

/// The most characters a cue's line holds.
const LINE_CHARS: usize = 42;
/// The most lines a cue holds.
const CUE_LINES: usize = 2;

/// One timed piece of a caption: at most two lines of at most 42 characters each.
#[derive(Debug, Clone, PartialEq)]
pub struct Cue {
    start: VideoTime,
    end: VideoTime,
    lines: Vec<String>,
}

impl Cue {
    pub fn start(&self) -> VideoTime {
        self.start
    }

    pub fn end(&self) -> VideoTime {
        self.end
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }
}

/// A scene's narration shown as text in step with its clip: cues that run back to back from the narration's start for the clip's
/// length, each getting a share of that length in proportion to its characters.
#[derive(Debug, Clone, PartialEq)]
pub struct Caption {
    cues: Vec<Cue>,
}

impl Caption {
    /// The caption of `text`, whose clip starts at `start` and lasts `clip`.
    pub fn new(text: &str, start: VideoTime, clip: Length) -> Self {
        let pieces: Vec<Vec<String>> = wrap(text).chunks(CUE_LINES).map(<[String]>::to_vec).collect();
        let total = pieces.iter().map(|lines| chars(lines)).sum::<usize>().max(1);
        let at = |before: usize| {
            VideoTime::try_from(start.seconds() + clip.seconds() * before as f64 / total as f64).expect("a time within the clip")
        };
        let cues = pieces
            .into_iter()
            .scan(0, |before, lines| {
                let cue_start = at(*before);
                *before += chars(&lines);
                Some(Cue {
                    start: cue_start,
                    end: at(*before),
                    lines,
                })
            })
            .collect();
        Self { cues }
    }

    pub fn cues(&self) -> &[Cue] {
        &self.cues
    }
}

/// The captions of the storyboard's narrated scenes, in storyboard order: each starts at its scene's narration start in the
/// `running_order` and lasts its clip's length in `clips`, one per scene.
pub fn captions(storyboard: &Storyboard, running_order: &RunningOrder, clips: &[Option<Length>]) -> Vec<Caption> {
    storyboard
        .scenes()
        .iter()
        .zip(running_order.scenes())
        .zip(clips)
        .filter_map(|((scene, timing), clip)| Some(Caption::new(scene.narration.as_ref()?.text(), timing.narration_start()?, (*clip)?)))
        .collect()
}

/// The captions as SubRip text: cues numbered from 1, times as `HH:MM:SS,mmm`.
pub fn srt(captions: &[Caption]) -> String {
    all_cues(captions)
        .enumerate()
        .map(|(i, cue)| format!("{}\n{}", i + 1, cue_text(cue, ',')))
        .collect()
}

/// The captions as WebVTT text: a `WEBVTT` header, then the cues with times as `HH:MM:SS.mmm`.
pub fn vtt(captions: &[Caption]) -> String {
    let cues: String = all_cues(captions).map(|cue| cue_text(cue, '.')).collect();
    format!("WEBVTT\n\n{cues}")
}

fn all_cues(captions: &[Caption]) -> impl Iterator<Item = &Cue> {
    captions.iter().flat_map(Caption::cues)
}

/// A cue's timing line and its lines, then a blank line, with `separator` before the milliseconds.
fn cue_text(cue: &Cue, separator: char) -> String {
    format!(
        "{} --> {}\n{}\n\n",
        timestamp(cue.start, separator),
        timestamp(cue.end, separator),
        cue.lines.join("\n")
    )
}

/// `time` as `HH:MM:SS<separator>mmm`, to the nearest millisecond.
fn timestamp(time: VideoTime, separator: char) -> String {
    let millis = (time.seconds() * 1000.0).round() as u64;
    let (hours, minutes, seconds) = (millis / 3_600_000, millis / 60_000 % 60, millis / 1000 % 60);
    format!("{hours:02}:{minutes:02}:{seconds:02}{separator}{:03}", millis % 1000)
}

/// The words of `text` wrapped greedily into lines of at most 42 characters. A word longer than that gets a line of its own.
fn wrap(text: &str) -> Vec<String> {
    text.split_whitespace().fold(Vec::new(), |mut lines: Vec<String>, word| {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= LINE_CHARS => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
        lines
    })
}

fn chars(lines: &[String]) -> usize {
    lines.iter().map(|line| line.chars().count()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const UA_5_LONGEST: &str = "Rita asks for a meeting. Naomi finds a time, sets out the details, and waits for her approval.";

    fn caption(text: &str, start: f64, clip: f64) -> Caption {
        Caption::new(text, VideoTime::try_from(start).unwrap(), Length::try_from(clip).unwrap())
    }

    #[test]
    fn a_short_narration_gives_one_cue() {
        let caption = caption("And Dana gets hers.", 4.0, 1.5);
        assert_eq!(
            caption.cues(),
            [Cue {
                start: VideoTime::try_from(4.0).unwrap(),
                end: VideoTime::try_from(5.5).unwrap(),
                lines: vec!["And Dana gets hers.".to_string()],
            }]
        );
    }

    #[test]
    fn ua_5s_longest_narration_splits_into_cues_of_short_lines() {
        let caption = caption(UA_5_LONGEST, 0.0, 7.2);
        assert!(caption.cues().len() > 1, "{caption:?}");
        caption.cues().iter().for_each(|cue| {
            assert!(cue.lines().len() <= CUE_LINES, "{cue:?}");
            assert!(cue.lines().iter().all(|line| line.chars().count() <= LINE_CHARS), "{cue:?}");
        });
    }

    #[test]
    fn a_captions_cues_run_back_to_back_and_add_up_to_its_clip() {
        let caption = caption(&[UA_5_LONGEST; 2].join(" "), 3.25, 14.4);
        let cues = caption.cues();
        assert!(cues.len() > 1);
        cues.windows(2).for_each(|pair| assert_eq!(pair[0].end(), pair[1].start()));
        assert_eq!(cues[0].start().seconds(), 3.25);
        assert_eq!(cues[cues.len() - 1].end().seconds(), 3.25 + 14.4);
        let total: f64 = cues.iter().map(|cue| cue.end().seconds() - cue.start().seconds()).sum();
        assert!((total - 14.4).abs() < 1e-9, "{total}");
    }

    fn two_narrated_scenes() -> Vec<Caption> {
        vec![
            caption("And Dana gets hers.", 1.5, 2.0),
            caption(
                "Charlie can't make ten, so Rita moves it. Naomi asks again before she changes anything.",
                3661.25,
                8.5,
            ),
        ]
    }

    #[test]
    fn srt_numbers_the_cues_and_times_them_with_commas() {
        assert_eq!(
            srt(&two_narrated_scenes()),
            "1\n00:00:01,500 --> 00:00:03,500\nAnd Dana gets hers.\n\n\
             2\n01:01:01,250 --> 01:01:08,850\nCharlie can't make ten, so Rita moves it.\nNaomi asks again before she changes\n\n\
             3\n01:01:08,850 --> 01:01:09,750\nanything.\n\n"
        );
    }

    #[test]
    fn vtt_has_a_header_and_times_the_cues_with_points() {
        assert_eq!(
            vtt(&two_narrated_scenes()),
            "WEBVTT\n\n\
             00:00:01.500 --> 00:00:03.500\nAnd Dana gets hers.\n\n\
             01:01:01.250 --> 01:01:08.850\nCharlie can't make ten, so Rita moves it.\nNaomi asks again before she changes\n\n\
             01:01:08.850 --> 01:01:09.750\nanything.\n\n"
        );
    }

    #[test]
    fn each_caption_starts_at_its_scenes_narration_start_and_ends_with_its_clip() {
        let folder = format!("{}/../../examples/ua-5-meeting", env!("CARGO_MANIFEST_DIR"));
        let chronicle = kinesmith_chronicle::Chronicle::load(format!("{folder}/ua-5.chronicle.jsonl"))
            .unwrap()
            .unwrap();
        let storyboard = Storyboard::load(format!("{folder}/ua-5.storyboard.toml")).unwrap().unwrap();
        let clips: Vec<_> = storyboard
            .scenes()
            .iter()
            .map(|scene| scene.narration.as_ref().map(|_| Length::try_from(2.5).unwrap()))
            .collect();
        let order = RunningOrder::new(&chronicle, &storyboard, &clips).unwrap();
        let starts: Vec<_> = order.scenes().iter().filter_map(|timing| timing.narration_start()).collect();
        let captions = captions(&storyboard, &order, &clips);
        assert_eq!(captions.len(), starts.len());
        captions.iter().zip(starts).for_each(|(caption, start)| {
            assert_eq!(caption.cues()[0].start(), start);
            assert!((caption.cues()[caption.cues().len() - 1].end().seconds() - (start.seconds() + 2.5)).abs() < 1e-9);
        });
    }
}
