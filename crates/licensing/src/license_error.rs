//! Why a license could not be read, or is not valid.

use std::{fmt, io, path::PathBuf};

use jiff::civil::Date;

/// Why a license could not be read, or is not valid on a day.
#[derive(Debug)]
pub enum LicenseError {
    /// The license file could not be read.
    Unreadable { path: PathBuf, source: io::Error },
    /// The license is not TOML of the license's shape: a missing, mistyped or unknown field, or a bad date.
    Malformed(toml::de::Error),
    /// A field that must not be empty is.
    EmptyField(&'static str),
    /// The license's format version is not one this kinesmith reads.
    UnsupportedVersion(i64),
    /// The license names a signature scheme this kinesmith does not know.
    UnsupportedScheme(String),
    /// The signature is not standard base64.
    InvalidBase64(data_encoding::DecodeError),
    /// The signature is not the developer's signature over the license.
    InvalidSignature,
    /// The license ended before the day of the render.
    Expired { until: Date, rendered_on: Date },
}

impl fmt::Display for LicenseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { path, source } => write!(f, "cannot read the license {}: {source}", path.display()),
            Self::Malformed(error) => write!(f, "the license is malformed: {error}"),
            Self::EmptyField(field) => write!(f, "the license's `{field}` is empty"),
            Self::UnsupportedVersion(version) => write!(f, "the license is version {version}; only version 1 is supported"),
            Self::UnsupportedScheme(scheme) => write!(f, "the license's signature scheme `{scheme}` is not supported"),
            Self::InvalidBase64(error) => write!(f, "the license's signature is not valid base64: {error}"),
            Self::InvalidSignature => write!(f, "the license's signature is not valid"),
            Self::Expired { until, rendered_on } => write!(f, "the license ended on {until}, before {rendered_on}"),
        }
    }
}

impl std::error::Error for LicenseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Unreadable { source, .. } => Some(source),
            Self::Malformed(error) => Some(error),
            Self::InvalidBase64(error) => Some(error),
            _ => None,
        }
    }
}
