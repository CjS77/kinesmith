//! The license: a licensee's signed permission to render without the watermark until a day (`schema/license.md` §1).

use std::{fs, path::Path};

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::{
    LicenseError,
    signature::{DEVELOPER_PUBLIC_KEY, PublicKey, Signature, SignatureScheme, verify_signature},
};

/// The license file format version this kinesmith reads and writes.
const VERSION: i64 = 1;

/// The bytes every signed message starts with, so a license signature is never valid for anything else.
const DOMAIN_SEPARATOR: &[u8] = b"kinesmith-license-v1\0";

/// A license file's fields as written (`schema/license.md` §1).
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct LicenseFile {
    kinesmith: i64,
    id: String,
    licensee: String,
    contact: String,
    until: Date,
    scheme: String,
    signature: String,
}

/// A well-formed license. Whether the developer signed it is a separate question: see `verify`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct License {
    id: String,
    licensee: String,
    contact: String,
    until: Date,
    signature: Signature,
}

impl License {
    /// The license in a license file's `text`.
    pub fn parse(text: &str) -> Result<Self, LicenseError> {
        let file: LicenseFile = toml::from_str(text).map_err(LicenseError::Malformed)?;
        Self::from_file(file)
    }

    /// The license in the license file at `path`.
    pub fn load(path: &Path) -> Result<Self, LicenseError> {
        let text = fs::read_to_string(path).map_err(|source| LicenseError::Unreadable {
            path: path.to_path_buf(),
            source,
        })?;
        Self::parse(&text)
    }

    /// Whether the developer signed this license.
    pub fn verify(&self) -> bool {
        self.verify_with(&DEVELOPER_PUBLIC_KEY)
    }

    /// Whether the holder of `key` signed this license.
    pub fn verify_with(&self, key: &PublicKey) -> bool {
        verify_signature(key, &self.signed_message(), &self.signature)
    }

    /// Whether the license is the developer's and still runs on `date`, its last day included.
    pub fn validate_on(&self, date: Date) -> Result<(), LicenseError> {
        self.validate_with(&DEVELOPER_PUBLIC_KEY, date)
    }

    /// The license as license file text, for embedding in a video's metadata.
    pub fn to_toml(&self) -> String {
        toml::to_string(&self.to_file()).expect("a license file always serialises")
    }

    /// The license's last day as `dd mmm YYYY`, such as `05 Jan 2027`.
    pub fn until_display(&self) -> String {
        self.until.strftime("%d %b %Y").to_string()
    }

    /// Whether the holder of `key` signed this license and it still runs on `date`, its last day included.
    pub(crate) fn validate_with(&self, key: &PublicKey, date: Date) -> Result<(), LicenseError> {
        if !self.verify_with(key) {
            return Err(LicenseError::InvalidSignature);
        }
        if date > self.until {
            return Err(LicenseError::Expired {
                until: self.until,
                rendered_on: date,
            });
        }
        Ok(())
    }

    fn from_file(file: LicenseFile) -> Result<Self, LicenseError> {
        if file.kinesmith != VERSION {
            return Err(LicenseError::UnsupportedVersion(file.kinesmith));
        }
        let fields = [("id", &file.id), ("licensee", &file.licensee), ("contact", &file.contact)];
        if let Some((name, _)) = fields.iter().find(|(_, value)| value.is_empty()) {
            return Err(LicenseError::EmptyField(name));
        }
        let scheme = SignatureScheme::from_name(&file.scheme).ok_or_else(|| LicenseError::UnsupportedScheme(file.scheme.clone()))?;
        let signature = Signature::from_base64(scheme, &file.signature).map_err(LicenseError::InvalidBase64)?;
        Ok(Self {
            id: file.id,
            licensee: file.licensee,
            contact: file.contact,
            until: file.until,
            signature,
        })
    }

    fn to_file(&self) -> LicenseFile {
        LicenseFile {
            kinesmith: VERSION,
            id: self.id.clone(),
            licensee: self.licensee.clone(),
            contact: self.contact.clone(),
            until: self.until,
            scheme: self.signature.scheme.name().to_string(),
            signature: self.signature.to_base64(),
        }
    }

    /// The bytes the signature is over (`schema/license.md` §1.1): the domain separator, then each field as its `u64` big-endian
    /// length and its UTF-8 bytes.
    fn signed_message(&self) -> Vec<u8> {
        signed_message(self.signature.scheme, &self.id, &self.licensee, &self.contact, self.until)
    }
}

fn signed_message(scheme: SignatureScheme, id: &str, licensee: &str, contact: &str, until: Date) -> Vec<u8> {
    let until = until.to_string();
    [scheme.name(), id, licensee, contact, &until]
        .iter()
        .fold(DOMAIN_SEPARATOR.to_vec(), |mut message, field| {
            message.extend((field.len() as u64).to_be_bytes());
            message.extend(field.as_bytes());
            message
        })
}

#[cfg(any(test, feature = "test-key"))]
impl License {
    /// A license signed with the test key (`signature::test_key`), which verifies under the `test-key` feature.
    pub fn issue_with_test_key(id: &str, licensee: &str, contact: &str, until: Date) -> Self {
        let message = signed_message(SignatureScheme::Ed25519, id, licensee, contact, until);
        Self {
            id: id.to_string(),
            licensee: licensee.to_string(),
            contact: contact.to_string(),
            until,
            signature: crate::signature::test_key::sign(&message),
        }
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;
    use crate::signature::test_key;

    const UNTIL: Date = date(2027, 12, 31);

    fn signed() -> License {
        License::issue_with_test_key("KS-2026-0042", "Example Ltd", "video@example.com", UNTIL)
    }

    /// The signed license's text with `field`'s line replaced by `line`.
    fn with_line(field: &str, line: &str) -> String {
        signed()
            .to_toml()
            .lines()
            .map(|l| if l.starts_with(&format!("{field} =")) { line } else { l })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn verifies(text: &str) -> bool {
        License::parse(text).unwrap().verify_with(&test_key::PUBLIC_KEY)
    }

    #[test]
    fn a_signed_license_round_trips_and_verifies() {
        let license = signed();
        let parsed = License::parse(&license.to_toml()).unwrap();
        assert_eq!(parsed, license);
        assert!(parsed.verify_with(&test_key::PUBLIC_KEY));
    }

    #[test]
    fn the_schema_example_parses() {
        let text = "kinesmith = 1\nid = \"KS-2026-0042\"\nlicensee = \"Example Ltd\"\ncontact = \"video@example.com\"\n\
                    until = \"2027-12-31\"\nscheme = \"ed25519\"\nsignature = \"q83vEjRWeJq8\"\n";
        assert_eq!(License::parse(text).unwrap().until, UNTIL);
    }

    #[test]
    fn a_license_is_valid_until_its_last_day_inclusive() {
        let license = signed();
        assert!(license.validate_with(&test_key::PUBLIC_KEY, date(2027, 1, 1)).is_ok());
        assert!(license.validate_with(&test_key::PUBLIC_KEY, UNTIL).is_ok());
        let result = license.validate_with(&test_key::PUBLIC_KEY, date(2028, 1, 1));
        assert!(matches!(result, Err(LicenseError::Expired { until: UNTIL, rendered_on }) if rendered_on == date(2028, 1, 1)));
    }

    #[test]
    fn an_unsigned_license_is_not_valid_even_before_its_end() {
        let mut license = signed();
        license.licensee = "Someone Else".to_string();
        let result = license.validate_with(&test_key::PUBLIC_KEY, date(2027, 1, 1));
        assert!(matches!(result, Err(LicenseError::InvalidSignature)));
    }

    #[test]
    fn altering_any_signed_field_fails_verification() {
        let altered = [
            ("id", "id = \"KS-2026-0043\""),
            ("licensee", "licensee = \"Example Ltd.\""),
            ("contact", "contact = \"other@example.com\""),
            ("until", "until = \"2028-12-31\""),
        ];
        altered
            .iter()
            .for_each(|(field, line)| assert!(!verifies(&with_line(field, line)), "{field}"));
    }

    #[test]
    fn altering_the_signature_fails_verification() {
        let mut license = signed();
        license.signature.bytes[0] ^= 1;
        assert!(!license.verify_with(&test_key::PUBLIC_KEY));
    }

    #[test]
    fn the_scheme_is_part_of_the_signed_message() {
        let message = signed().signed_message();
        assert!(message.starts_with(b"kinesmith-license-v1\0\0\0\0\0\0\0\0\x07ed25519"));
    }

    #[test]
    fn another_key_fails_verification() {
        let other_key = PublicKey {
            scheme: SignatureScheme::Ed25519,
            bytes: &[0; 32],
        };
        assert!(!signed().verify_with(&other_key));
    }

    #[test]
    fn malformed_licenses_are_refused() {
        let refused = |text: &str| License::parse(text).unwrap_err();
        assert!(matches!(
            refused(&format!("{}\nextra = 1", signed().to_toml())),
            LicenseError::Malformed(_)
        ));
        assert!(matches!(
            refused(&with_line("kinesmith", "kinesmith = 2")),
            LicenseError::UnsupportedVersion(2)
        ));
        assert!(matches!(
            refused(&with_line("licensee", "licensee = \"\"")),
            LicenseError::EmptyField("licensee")
        ));
        assert!(matches!(
            refused(&with_line("signature", "signature = \"not base64!\"")),
            LicenseError::InvalidBase64(_)
        ));
        assert!(matches!(refused(&with_line("scheme", "scheme = \"ed448\"")), LicenseError::UnsupportedScheme(s) if s == "ed448"));
        assert!(matches!(
            refused(&with_line("until", "until = \"31 Dec 2027\"")),
            LicenseError::Malformed(_)
        ));
    }

    #[test]
    fn until_displays_as_day_month_year() {
        let display = |until| License::issue_with_test_key("id", "licensee", "contact", until).until_display();
        assert_eq!(display(date(2027, 1, 5)), "05 Jan 2027");
        assert_eq!(display(UNTIL), "31 Dec 2027");
    }

    #[test]
    fn loading_a_missing_file_names_it() {
        let error = License::load(Path::new("/no/such/license.toml")).unwrap_err();
        assert!(error.to_string().contains("/no/such/license.toml"));
    }

    #[cfg(feature = "test-key")]
    #[test]
    fn the_test_key_is_the_developer_key_under_the_test_key_feature() {
        assert!(signed().verify());
        assert!(signed().validate_on(UNTIL).is_ok());
    }
}
