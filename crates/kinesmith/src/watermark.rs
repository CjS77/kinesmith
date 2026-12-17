//! The watermark (spec §9.2): its text, whether a print carries it, and the watermark JSON the player is served
//! (`schema/watermark.md`).

use serde_json::json;

/// The watermark JSON's format version.
const WATERMARK_JSON_VERSION: u32 = 1;

/// Whether a print is watermarked: always when `--watermark` asks for it, and otherwise when the `watermark` feature is on.
pub fn watermarked(asked: bool) -> bool {
    asked || cfg!(feature = "watermark")
}

/// The watermark JSON: the watermark text for this build's version when the print is `watermarked`, and only the format version
/// otherwise.
pub fn watermark_json(watermarked: bool) -> String {
    match watermarked {
        true => json!({"kinesmith": WATERMARK_JSON_VERSION, "watermark": watermark_for_version(env!("CARGO_PKG_VERSION"))}),
        false => json!({"kinesmith": WATERMARK_JSON_VERSION}),
    }
    .to_string()
}

/// The watermark for a package version: `"Created by Kinesmith v{major}.{minor}"`.
fn watermark_for_version(cargo_version: &str) -> String {
    let major_minor = cargo_version.splitn(3, '.').take(2).collect::<Vec<_>>().join(".");
    format!("Created by Kinesmith v{major_minor}")
}

#[cfg(test)]
mod tests {
    use super::watermark_for_version;

    #[test]
    fn the_watermark_names_the_major_and_minor_version() {
        assert_eq!(watermark_for_version("0.1.0"), "Created by Kinesmith v0.1");
        assert_eq!(watermark_for_version("1.2.3"), "Created by Kinesmith v1.2");
    }
}
