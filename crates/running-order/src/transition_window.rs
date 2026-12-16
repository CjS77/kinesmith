//! Transition windows: when a scene's `transition_in` and `transition_out` play, inside the scene's own length.

use kinesmith_storyboard::transition::{Length, Transition};

use crate::VideoTime;

/// When one of a scene's transitions plays, from `start` to `end` in video time, with the transition itself for its kind and a slide's
/// direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransitionWindow {
    transition: Transition,
    start: VideoTime,
    end: VideoTime,
}

impl TransitionWindow {
    /// A `transition_in` plays over the first `duration_s` of a scene starting at `scene_start`; a cut has no window.
    pub(crate) fn arriving(transition: Option<Transition>, scene_start: VideoTime) -> Option<Self> {
        let transition = transition?;
        play_length(&transition).map(|length| Self {
            transition,
            start: scene_start,
            end: scene_start + length,
        })
    }

    /// A `transition_out` plays over the last `duration_s` of a scene ending at `scene_end`; a cut has no window. The running order
    /// lets a scene's transitions overrun it by rounding, so a first scene's window starts at zero at the earliest.
    pub(crate) fn leaving(transition: Option<Transition>, scene_end: VideoTime) -> Option<Self> {
        let transition = transition?;
        play_length(&transition).map(|length| Self {
            transition,
            start: VideoTime::try_from((scene_end.seconds() - length.seconds()).max(0.0))
                .expect("the running order checks that a scene's transitions fit inside it, to within rounding"),
            end: scene_end,
        })
    }

    /// The transition that plays: its kind, and a slide's direction.
    pub fn transition(&self) -> Transition {
        self.transition
    }

    pub fn start(&self) -> VideoTime {
        self.start
    }

    pub fn end(&self) -> VideoTime {
        self.end
    }
}

/// How long `transition` plays: a fade's or slide's `duration_s`, none for a cut.
pub(crate) fn play_length(transition: &Transition) -> Option<Length> {
    let duration_s = match transition {
        Transition::Cut {} => return None,
        Transition::Fade(fade) => fade.duration_s,
        Transition::Slide(slide) => slide.duration_s,
        Transition::Zoom(_) => unreachable!("the check refuses a zoom, which is not drawn yet"),
    };
    Some(Length::try_from(duration_s.seconds()).expect("a positive length is a length"))
}
