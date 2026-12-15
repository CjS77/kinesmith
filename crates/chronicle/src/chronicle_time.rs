//! Chronicle time: seconds from the header's `started` (chronicle §1.1, §1.2).

use std::fmt;

use serde::Deserialize;

/// A point in chronicle time, in seconds from the header's `started`: finite, and zero or more.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Deserialize)]
#[serde(try_from = "f64")]
pub struct ChronicleTime(f64);

impl ChronicleTime {
    pub fn seconds(self) -> f64 {
        self.0
    }
}

impl TryFrom<f64> for ChronicleTime {
    type Error = String;

    fn try_from(seconds: f64) -> Result<Self, Self::Error> {
        (seconds.is_finite() && seconds >= 0.0)
            .then_some(Self(seconds))
            .ok_or_else(|| format!("chronicle time counts seconds from `started`, so must be zero or more, not {seconds}"))
    }
}

impl fmt::Display for ChronicleTime {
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
            .for_each(|&seconds| assert_eq!(ChronicleTime::try_from(seconds).unwrap().seconds(), seconds));
    }

    #[test]
    fn refuses_negative_and_non_finite_seconds() {
        [-0.5, f64::NAN, f64::INFINITY]
            .iter()
            .for_each(|&seconds| assert!(ChronicleTime::try_from(seconds).is_err(), "{seconds} was accepted"));
    }

    #[test]
    fn deserialising_goes_through_the_check() {
        assert!(serde_json::from_str::<ChronicleTime>("-1").is_err());
        assert_eq!(serde_json::from_str::<ChronicleTime>("2.5").unwrap().seconds(), 2.5);
    }
}
