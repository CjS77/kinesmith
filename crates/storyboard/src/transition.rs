//! Transitions (storyboard schema §4): how a scene arrives (`transition_in`) or leaves (`transition_out`).
//!
//! Every value here is valid on construction, so a storyboard that deserialises holds only valid transitions.

use serde::{Deserialize, Serialize};

/// How a scene arrives or leaves: an inline table whose `kind` is `cut`, `fade`, `slide` or `zoom`. A cut if left out.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Transition {
    /// A hard change, with no fields.
    Cut {},
    Fade(Fade),
    Slide(Slide),
    Zoom(Zoom),
}

impl Default for Transition {
    fn default() -> Self {
        Self::Cut {}
    }
}

/// From black on the way in, to black on the way out.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fade {
    pub duration_s: PositiveLength,
}

/// The scene moves in or out in `direction`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slide {
    pub direction: SlideDirection,
    pub duration_s: PositiveLength,
}

/// The scene starts (in) or ends (out) at `factor` of its size at `position`, over the scene next to it, for `overlap_s`, then grows
/// or shrinks over `duration_s`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Zoom {
    pub factor: ZoomFactor,
    pub position: ZoomPosition,
    pub duration_s: PositiveLength,
    #[serde(default)]
    pub overlap_s: Length,
}

/// Which way a `slide` moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SlideDirection {
    Left,
    Right,
    Up,
    Down,
}

/// Where a `zoom`'s small scene sits: the center, a side or a corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ZoomPosition {
    Center,
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// A span of video time in seconds, zero or more.
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(try_from = "f64")]
pub struct Length(f64);

impl Length {
    pub fn seconds(self) -> f64 {
        self.0
    }
}

impl TryFrom<f64> for Length {
    type Error = String;

    fn try_from(seconds: f64) -> Result<Self, Self::Error> {
        (seconds.is_finite() && seconds >= 0.0)
            .then_some(Self(seconds))
            .ok_or_else(|| format!("a length must be zero or more seconds, not {seconds}"))
    }
}

/// A span of video time in seconds, more than zero.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(try_from = "f64")]
pub struct PositiveLength(f64);

impl PositiveLength {
    pub fn seconds(self) -> f64 {
        self.0
    }
}

impl TryFrom<f64> for PositiveLength {
    type Error = String;

    fn try_from(seconds: f64) -> Result<Self, Self::Error> {
        (seconds.is_finite() && seconds > 0.0)
            .then_some(Self(seconds))
            .ok_or_else(|| format!("a length must be more than zero seconds, not {seconds}"))
    }
}

/// A `zoom`'s scale at its small end, strictly between 0 and 1.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(try_from = "f64")]
pub struct ZoomFactor(f64);

impl ZoomFactor {
    pub fn value(self) -> f64 {
        self.0
    }
}

impl TryFrom<f64> for ZoomFactor {
    type Error = String;

    fn try_from(factor: f64) -> Result<Self, Self::Error> {
        (factor > 0.0 && factor < 1.0)
            .then_some(Self(factor))
            .ok_or_else(|| format!("a zoom factor must be between 0 and 1, not {factor}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Deserialize)]
    struct Scene {
        transition_in: Transition,
    }

    fn parse(table: &str) -> Result<Transition, toml::de::Error> {
        toml::from_str::<Scene>(&format!("transition_in = {table}")).map(|scene| scene.transition_in)
    }

    fn refused(table: &str) -> String {
        parse(table).expect_err("should be refused").to_string()
    }

    #[test]
    fn parses_cut() {
        assert_eq!(parse(r#"{ kind = "cut" }"#).unwrap(), Transition::Cut {});
    }

    #[test]
    fn parses_fade() {
        let fade = parse(r#"{ kind = "fade", duration_s = 0.5 }"#).unwrap();
        assert_eq!(
            fade,
            Transition::Fade(Fade {
                duration_s: PositiveLength(0.5)
            })
        );
    }

    #[test]
    fn parses_slide() {
        let slide = parse(r#"{ kind = "slide", direction = "up", duration_s = 1.0 }"#).unwrap();
        assert_eq!(
            slide,
            Transition::Slide(Slide {
                direction: SlideDirection::Up,
                duration_s: PositiveLength(1.0)
            })
        );
    }

    #[test]
    fn parses_zoom() {
        let zoom = parse(r#"{ kind = "zoom", factor = 0.25, position = "bottom-right", duration_s = 2.0, overlap_s = 5.0 }"#).unwrap();
        let expected = Zoom {
            factor: ZoomFactor(0.25),
            position: ZoomPosition::BottomRight,
            duration_s: PositiveLength(2.0),
            overlap_s: Length(5.0),
        };
        assert_eq!(zoom, Transition::Zoom(expected));
    }

    #[test]
    fn zoom_overlap_defaults_to_zero() {
        let Transition::Zoom(zoom) = parse(r#"{ kind = "zoom", factor = 0.5, position = "center", duration_s = 2.0 }"#).unwrap() else {
            panic!("expected a zoom");
        };
        assert_eq!(zoom.overlap_s.seconds(), 0.0);
    }

    #[test]
    fn refuses_unknown_kind() {
        assert!(refused(r#"{ kind = "wipe" }"#).contains("wipe"));
    }

    #[test]
    fn refuses_unknown_field() {
        assert!(refused(r#"{ kind = "fade", duration_s = 1.0, colour = "white" }"#).contains("colour"));
    }

    #[test]
    fn refuses_field_on_cut() {
        assert!(refused(r#"{ kind = "cut", duration_s = 1.0 }"#).contains("duration_s"));
    }

    #[test]
    fn refuses_factor_of_zero() {
        assert!(refused(r#"{ kind = "zoom", factor = 0.0, position = "center", duration_s = 1.0 }"#).contains("between 0 and 1"));
    }

    #[test]
    fn refuses_factor_of_one() {
        assert!(refused(r#"{ kind = "zoom", factor = 1.0, position = "center", duration_s = 1.0 }"#).contains("between 0 and 1"));
    }

    #[test]
    fn refuses_bad_direction() {
        assert!(refused(r#"{ kind = "slide", direction = "sideways", duration_s = 1.0 }"#).contains("sideways"));
    }

    #[test]
    fn refuses_bad_position() {
        assert!(refused(r#"{ kind = "zoom", factor = 0.5, position = "middle", duration_s = 1.0 }"#).contains("middle"));
    }

    #[test]
    fn refuses_non_positive_duration() {
        assert!(refused(r#"{ kind = "fade", duration_s = 0.0 }"#).contains("more than zero"));
    }

    #[test]
    fn refuses_negative_overlap() {
        assert!(
            refused(r#"{ kind = "zoom", factor = 0.5, position = "center", duration_s = 1.0, overlap_s = -1.0 }"#).contains("zero or more")
        );
    }
}
