//! The edition a print is rendered as: community, with the watermark, or commercial, with a valid license. It decides what the
//! player is told at `/licensing.json` (`schema/license.md` §2) and which metadata tags assembly writes (spec §9, §9.2).

use std::path::Path;

use jiff::civil::Date;
use serde_json::{Value, json};

use crate::{License, LicenseError};

/// The licensing JSON's format version.
const LICENSING_JSON_VERSION: i64 = 1;

/// The `comment` tag of a community render: the community notice.
const COMMUNITY_COMMENT: &str =
    "Created by Kinesmith — Community edition, licensed under the Kinesmith License (ELv2-based). https://kinesmith.sharrock.dev";

/// The `comment` tag of a commercially licensed render.
const COMMERCIAL_COMMENT: &str =
    "Created by Kinesmith — Commercial license, licensed under the Kinesmith License (ELv2-based). https://kinesmith.sharrock.dev";

/// Which edition a print is rendered as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edition {
    /// No license: the print carries the watermark.
    Community { watermark: String },
    /// A license the developer signed, valid on the day of the render.
    Licensed { license: License, rendered_on: Date },
}

impl Edition {
    /// The community edition, with the watermark for this kinesmith's version.
    pub fn community() -> Self {
        Self::Community {
            watermark: watermark_for_version(env!("CARGO_PKG_VERSION")),
        }
    }

    /// The licensed edition, if `license` is the developer's and still runs on `rendered_on`.
    pub fn licensed(license: License, rendered_on: Date) -> Result<Self, LicenseError> {
        license.validate_on(rendered_on)?;
        Ok(Self::Licensed { license, rendered_on })
    }

    /// The licensed edition of the license file at `path`, if it is valid on `rendered_on`.
    pub fn from_license_file(path: &Path, rendered_on: Date) -> Result<Self, LicenseError> {
        Self::licensed(License::load(path)?, rendered_on)
    }

    /// The watermark text the print carries, if any.
    pub fn watermark(&self) -> Option<&str> {
        match self {
            Self::Community { watermark } => Some(watermark),
            Self::Licensed { .. } => None,
        }
    }

    /// The licensing JSON served to the player at `/licensing.json`.
    pub fn licensing_json(&self) -> Value {
        match self.watermark() {
            Some(watermark) => json!({"kinesmith": LICENSING_JSON_VERSION, "watermark": watermark}),
            None => json!({"kinesmith": LICENSING_JSON_VERSION}),
        }
    }

    /// The container metadata tags assembly writes, as (key, value) pairs.
    pub fn metadata_tags(&self) -> Vec<(&'static str, String)> {
        match self {
            Self::Community { .. } => vec![("comment", COMMUNITY_COMMENT.to_string())],
            Self::Licensed { license, rendered_on } => vec![
                ("comment", COMMERCIAL_COMMENT.to_string()),
                ("kinesmith_license", license.to_toml()),
                ("kinesmith_rendered", rendered_on.to_string()),
            ],
        }
    }
}

/// The watermark for a package version: `"Created by Kinesmith v{major}.{minor}"`.
pub fn watermark_for_version(cargo_version: &str) -> String {
    let major_minor = cargo_version.splitn(3, '.').take(2).collect::<Vec<_>>().join(".");
    format!("Created by Kinesmith v{major_minor}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_watermark_names_the_major_and_minor_version() {
        assert_eq!(watermark_for_version("0.1.0"), "Created by Kinesmith v0.1");
        assert_eq!(watermark_for_version("1.2.3"), "Created by Kinesmith v1.2");
    }

    #[test]
    fn the_community_edition_draws_the_watermark_and_writes_the_community_notice() {
        let edition = Edition::community();
        let watermark = watermark_for_version(env!("CARGO_PKG_VERSION"));
        assert_eq!(edition.licensing_json(), json!({"kinesmith": 1, "watermark": watermark}));
        let tags = edition.metadata_tags();
        assert_eq!(tags.iter().map(|(key, _)| *key).collect::<Vec<_>>(), ["comment"]);
        let comment = &tags[0].1;
        ["Created by Kinesmith", "Kinesmith License", "https://kinesmith.sharrock.dev"]
            .iter()
            .for_each(|part| assert!(comment.contains(part), "{comment}"));
    }

    #[cfg(feature = "test-key")]
    mod licensed {
        use jiff::civil::date;

        use super::*;

        const UNTIL: Date = date(2027, 12, 31);

        fn license() -> License {
            License::issue_with_test_key("KS-2026-0042", "Example Ltd", "video@example.com", UNTIL)
        }

        #[test]
        fn a_licensed_edition_has_no_watermark_and_writes_the_license() {
            let edition = Edition::licensed(license(), date(2027, 6, 1)).unwrap();
            assert_eq!(edition.watermark(), None);
            assert_eq!(edition.licensing_json(), json!({"kinesmith": 1}));
            let tags = edition.metadata_tags();
            let keys = tags.iter().map(|(key, _)| *key).collect::<Vec<_>>();
            assert_eq!(keys, ["comment", "kinesmith_license", "kinesmith_rendered"]);
            assert!(tags[0].1.contains("Commercial license"), "{}", tags[0].1);
            assert_eq!(License::parse(&tags[1].1).unwrap(), license());
            assert_eq!(tags[2].1, "2027-06-01");
        }

        #[test]
        fn an_expired_license_is_refused() {
            let result = Edition::licensed(license(), date(2028, 1, 1));
            assert!(matches!(result, Err(LicenseError::Expired { .. })));
        }

        #[test]
        fn a_tampered_license_is_refused() {
            let tampered = license().to_toml().replace("Example Ltd", "Someone Else");
            let result = Edition::licensed(License::parse(&tampered).unwrap(), date(2027, 6, 1));
            assert!(matches!(result, Err(LicenseError::InvalidSignature)));
        }
    }
}
