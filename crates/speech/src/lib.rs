//! Speech: turns each scene's narration into a clip in the storyboard's voice through the speech provider, and makes the captions.

pub mod caption;
pub mod clip_store;
pub mod settings;
mod speak;

use kinesmith_storyboard::{scene::Narration, transition::Length};
pub use speak::{SpeechError, speak};

/// Tenths of a second one word takes at 2.5 words a second (150 a minute).
const TENTHS_PER_WORD: u64 = 4;

/// A stand-in for a clip's length before any speech exists: the narration's whitespace-separated words at 2.5 a second,
/// rounded up to a tenth of a second. EP-12 replaces it with each clip's measured length.
pub fn estimated_clip_length(narration: &Narration) -> Length {
    // Counting in whole tenths keeps the round-up exact: each word is exactly 4 tenths.
    let tenths = narration.text().split_whitespace().count() as u64 * TENTHS_PER_WORD;
    Length::try_from(tenths as f64 / 10.0).expect("a word count gives a length of zero or more")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn estimate(text: &str) -> f64 {
        let narration: Narration = toml::from_str(&format!("text = {text:?}")).expect("narration parses");
        estimated_clip_length(&narration).seconds()
    }

    #[test]
    fn a_line_with_no_words_takes_no_time() {
        assert_eq!(estimate(" \t "), 0.0);
    }

    #[test]
    fn one_word_takes_four_tenths() {
        assert_eq!(estimate("Hello."), 0.4);
    }

    #[test]
    fn the_examples_longest_line_takes_seven_point_two_seconds() {
        // ua-5's 18 words.
        assert_eq!(
            estimate("Rita asks for a meeting. Naomi finds a time, sets out the details, and waits for her approval."),
            7.2
        );
    }
}
