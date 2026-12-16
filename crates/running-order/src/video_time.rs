//! Video time: seconds from the start of the print.

use std::{fmt, ops::Add};

use kinesmith_storyboard::transition::Length;

/// A point in video time, in seconds from the start of the print: finite, and zero or more.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct VideoTime(f64);

impl VideoTime {
    pub fn seconds(self) -> f64 {
        self.0
    }
}

impl TryFrom<f64> for VideoTime {
    type Error = String;

    fn try_from(seconds: f64) -> Result<Self, Self::Error> {
        (seconds.is_finite() && seconds >= 0.0)
            .then_some(Self(seconds))
            .ok_or_else(|| format!("video time counts seconds from the start of the print, so must be zero or more, not {seconds}"))
    }
}

/// The video time `length` later.
impl Add<Length> for VideoTime {
    type Output = Self;

    fn add(self, length: Length) -> Self {
        Self(self.0 + length.seconds())
    }
}

impl fmt::Display for VideoTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_zero_and_more() {
        [0.0, 0.5, 3600.0]
            .iter()
            .for_each(|&seconds| assert_eq!(VideoTime::try_from(seconds).unwrap().seconds(), seconds));
    }

    #[test]
    fn refuses_negative_and_non_finite_seconds() {
        [-0.5, f64::NAN, f64::INFINITY]
            .iter()
            .for_each(|&seconds| assert!(VideoTime::try_from(seconds).is_err(), "{seconds} was accepted"));
    }

    #[test]
    fn adding_a_length_moves_it_later() {
        let later = VideoTime::try_from(2.0).unwrap() + Length::try_from(1.5).unwrap();
        assert_eq!(later.seconds(), 3.5);
    }
}
