//! Signature schemes: the only code in licensing that knows a scheme's algorithm. A new scheme, such as a post-quantum one, is one
//! more `SignatureScheme` variant, one more arm in each `match`, and its key constant; nothing outside this module assumes a key or
//! signature length.

use data_encoding::{BASE64, DecodeError};

/// The algorithm a license is signed with, named by the license file's `scheme` field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignatureScheme {
    Ed25519,
}

impl SignatureScheme {
    /// The scheme named `name` in a license file, if there is one.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "ed25519" => Some(Self::Ed25519),
            _ => None,
        }
    }

    /// The scheme's name in a license file.
    pub fn name(self) -> &'static str {
        match self {
            Self::Ed25519 => "ed25519",
        }
    }
}

/// A public key of one scheme, in that scheme's encoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PublicKey {
    pub scheme: SignatureScheme,
    pub bytes: &'static [u8],
}

/// A signature of one scheme, in that scheme's encoding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    pub scheme: SignatureScheme,
    pub bytes: Vec<u8>,
}

impl Signature {
    /// A signature of `scheme` from its standard base64 text.
    pub fn from_base64(scheme: SignatureScheme, text: &str) -> Result<Self, DecodeError> {
        BASE64.decode(text.as_bytes()).map(|bytes| Self { scheme, bytes })
    }

    /// The signature as standard base64 text.
    pub fn to_base64(&self) -> String {
        BASE64.encode(&self.bytes)
    }
}

/// The key the developer signs licenses with.
///
/// PLACEHOLDER: the production Ed25519 public key has not been supplied yet. All zeros is a small-order point, which strict
/// verification rejects, so until the real key replaces it no license verifies.
#[cfg(not(feature = "test-key"))]
pub const DEVELOPER_PUBLIC_KEY: PublicKey = PublicKey {
    scheme: SignatureScheme::Ed25519,
    bytes: &[0; 32],
};

/// The key the developer signs licenses with: the fixed test key, under the `test-key` feature.
#[cfg(feature = "test-key")]
pub const DEVELOPER_PUBLIC_KEY: PublicKey = test_key::PUBLIC_KEY;

/// Whether `signature` is a valid signature of `message` under `key`. A signature of another scheme than the key's never is.
pub fn verify_signature(key: &PublicKey, message: &[u8], signature: &Signature) -> bool {
    key.scheme == signature.scheme
        && match key.scheme {
            SignatureScheme::Ed25519 => verify_ed25519(key.bytes, message, &signature.bytes),
        }
}

fn verify_ed25519(key: &[u8], message: &[u8], signature: &[u8]) -> bool {
    let Ok(key) = key.try_into() else {
        return false;
    };
    let (Ok(key), Ok(signature)) = (
        ed25519_dalek::VerifyingKey::from_bytes(key),
        ed25519_dalek::Signature::from_slice(signature),
    ) else {
        return false;
    };
    key.verify_strict(message, &signature).is_ok()
}

/// Signs `message` with the Ed25519 key of this `seed`.
#[cfg(any(test, feature = "test-key"))]
fn sign_ed25519(seed: &[u8; 32], message: &[u8]) -> Signature {
    use ed25519_dalek::Signer;
    let bytes = ed25519_dalek::SigningKey::from_bytes(seed).sign(message).to_bytes().to_vec();
    Signature {
        scheme: SignatureScheme::Ed25519,
        bytes,
    }
}

/// A fixed Ed25519 test key pair, so tests can sign licenses without the developer's private key.
#[cfg(any(test, feature = "test-key"))]
pub mod test_key {
    use super::{PublicKey, Signature, SignatureScheme, sign_ed25519};

    /// The test key's seed. Public, so never a production key.
    const SEED: [u8; 32] = [0x4b; 32];

    /// The public key of `SEED`.
    pub const PUBLIC_KEY: PublicKey = PublicKey {
        scheme: SignatureScheme::Ed25519,
        bytes: &[
            126, 160, 227, 189, 82, 226, 7, 201, 211, 176, 235, 166, 92, 7, 4, 230, 111, 202, 45, 142, 22, 90, 23, 82, 24, 177, 116, 252,
            65, 96, 228, 19,
        ],
    };

    /// Signs `message` with the test key.
    pub fn sign(message: &[u8]) -> Signature {
        sign_ed25519(&SEED, message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MESSAGE: &[u8] = b"a message";

    #[test]
    fn the_test_public_key_belongs_to_its_seed() {
        let derived = ed25519_dalek::SigningKey::from_bytes(&[0x4b; 32]).verifying_key().to_bytes();
        assert_eq!(test_key::PUBLIC_KEY.bytes, derived);
    }

    #[test]
    fn a_signature_verifies_under_its_key() {
        assert!(verify_signature(&test_key::PUBLIC_KEY, MESSAGE, &test_key::sign(MESSAGE)));
    }

    #[test]
    fn a_signature_by_another_key_fails() {
        assert!(!verify_signature(&test_key::PUBLIC_KEY, MESSAGE, &sign_ed25519(&[1; 32], MESSAGE)));
    }

    #[test]
    fn a_signature_of_another_message_fails() {
        assert!(!verify_signature(
            &test_key::PUBLIC_KEY,
            b"another message",
            &test_key::sign(MESSAGE)
        ));
    }

    #[test]
    fn a_signature_of_the_wrong_length_fails() {
        let mut signature = test_key::sign(MESSAGE);
        signature.bytes.pop();
        assert!(!verify_signature(&test_key::PUBLIC_KEY, MESSAGE, &signature));
    }

    #[test]
    fn schemes_round_trip_through_their_names() {
        assert_eq!(
            SignatureScheme::from_name(SignatureScheme::Ed25519.name()),
            Some(SignatureScheme::Ed25519)
        );
        assert_eq!(SignatureScheme::from_name("ed448"), None);
    }
}
