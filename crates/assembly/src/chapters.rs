//! The chapters file: the print's chapters as text for a video description.

use kinesmith_running_order::{RunningOrder, VideoTime};

/// The chapters file, one line a chapter: its start, a space, its name. `None` when the print has no chapters, so no file.
pub fn chapters_file(order: &RunningOrder) -> Option<String> {
    chapters_text(order.chapters().iter().map(|chapter| (chapter.start(), chapter.name())))
}

fn chapters_text<'a>(chapters: impl Iterator<Item = (VideoTime, &'a str)>) -> Option<String> {
    let text: String = chapters.map(|(start, name)| format!("{} {name}\n", timestamp(start))).collect();
    (!text.is_empty()).then_some(text)
}

/// A start in whole seconds, rounded down: `M:SS` under an hour and `H:MM:SS` from an hour on, as video sites read them.
fn timestamp(start: VideoTime) -> String {
    let total = start.seconds().floor() as u64;
    let (hours, minutes, seconds) = (total / 3600, total / 60 % 60, total % 60);
    match hours {
        0 => format!("{minutes}:{seconds:02}"),
        _ => format!("{hours}:{minutes:02}:{seconds:02}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(seconds: f64) -> VideoTime {
        VideoTime::try_from(seconds).unwrap()
    }

    #[test]
    fn each_chapter_is_its_start_then_its_name() {
        let chapters = [(at(0.0), "A"), (at(65.4), "B"), (at(3725.0), "C")];
        assert_eq!(chapters_text(chapters.into_iter()).as_deref(), Some("0:00 A\n1:05 B\n1:02:05 C\n"));
    }

    #[test]
    fn no_chapters_is_no_file() {
        assert_eq!(chapters_text(std::iter::empty()), None);
    }
}
