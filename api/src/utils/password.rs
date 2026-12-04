//! Password hashing (ADR-0002): Argon2id for new hashes, bcrypt accepted for legacy rows
//! written by the Next.js `bcryptjs` code.

use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;

use crate::constants::PasswordAlgorithm;
use crate::exceptions::AppException;

/// Matches the cost the legacy code used (`bcrypt.hash(password, 10)`).
const BCRYPT_COST: u32 = 10;

pub fn hash_password(password: &str, algorithm: PasswordAlgorithm) -> Result<String, AppException> {
    match algorithm {
        PasswordAlgorithm::Argon2id => {
            let salt = SaltString::generate(&mut OsRng);
            Argon2::default()
                .hash_password(password.as_bytes(), &salt)
                .map(|h| h.to_string())
                .map_err(|e| AppException::Internal(format!("argon2 hash: {e}")))
        }
        PasswordAlgorithm::Bcrypt => bcrypt::hash(password, BCRYPT_COST)
            .map_err(|e| AppException::Internal(format!("bcrypt hash: {e}"))),
    }
}

/// Outcome of a verification attempt.
#[derive(Debug, PartialEq, Eq)]
pub enum Verified {
    No,
    Yes,
    /// Correct password, but the stored hash should be replaced with `preferred`'s format.
    YesNeedsRehash,
}

pub fn verify_password(password: &str, stored: &str, preferred: PasswordAlgorithm) -> Verified {
    if stored.starts_with("$argon2") {
        let ok = PasswordHash::new(stored)
            .map(|parsed| {
                Argon2::default()
                    .verify_password(password.as_bytes(), &parsed)
                    .is_ok()
            })
            .unwrap_or(false);
        return if ok { Verified::Yes } else { Verified::No };
    }
    if stored.starts_with("$2") {
        return match bcrypt::verify(password, stored) {
            Ok(true) if preferred == PasswordAlgorithm::Argon2id => Verified::YesNeedsRehash,
            Ok(true) => Verified::Yes,
            _ => Verified::No,
        };
    }
    Verified::No
}

/// Burns roughly the same time as a real verification so unknown usernames cannot be
/// distinguished from wrong passwords by timing.
pub fn dummy_verify(password: &str) {
    static DUMMY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let hash = DUMMY.get_or_init(|| {
        hash_password("dummy-password-for-timing", PasswordAlgorithm::Argon2id).unwrap_or_default()
    });
    let _ = verify_password(password, hash, PasswordAlgorithm::Argon2id);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argon2_round_trip() {
        let h = hash_password("correct horse", PasswordAlgorithm::Argon2id).unwrap();
        assert!(h.starts_with("$argon2id$"));
        assert_eq!(
            verify_password("correct horse", &h, PasswordAlgorithm::Argon2id),
            Verified::Yes
        );
        assert_eq!(
            verify_password("wrong", &h, PasswordAlgorithm::Argon2id),
            Verified::No
        );
    }

    #[test]
    fn legacy_bcrypt_is_accepted_and_flagged_for_upgrade() {
        let h = bcrypt::hash("AdminAdmin", 4).unwrap();
        assert_eq!(
            verify_password("AdminAdmin", &h, PasswordAlgorithm::Argon2id),
            Verified::YesNeedsRehash
        );
        assert_eq!(
            verify_password("AdminAdmin", &h, PasswordAlgorithm::Bcrypt),
            Verified::Yes
        );
        assert_eq!(
            verify_password("nope", &h, PasswordAlgorithm::Argon2id),
            Verified::No
        );
    }

    #[test]
    fn unknown_hash_format_is_rejected() {
        assert_eq!(
            verify_password("x", "plaintext", PasswordAlgorithm::Argon2id),
            Verified::No
        );
    }
}
