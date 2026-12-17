//! How sRGB frames become BT.709 video: one conversion and one set of tags, shared by every video output.

/// Converts RGB to YUV with the BT.709 matrix, in limited range. Left to itself, swscale converts with BT.601, so the colours would
/// shift while the tags still said BT.709.
pub(super) const TO_BT709: &str = "scale=out_color_matrix=bt709:out_range=tv";

/// Tags the video stream as BT.709 in limited range, matching what `TO_BT709` wrote.
pub(super) const BT709_TAGS: &str = "-colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv";
