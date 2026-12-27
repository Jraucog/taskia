use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use pbkdf2::pbkdf2_hmac;
use rand_core::OsRng;
use sha2::Sha256;
use subtle::ConstantTimeEq;

use crate::error::AppError;

const COMMON_PASSWORDS: [&str; 12] = [
    "password", "123456", "12345678", "qwerty", "abc123", "monkey", "letmein", "dragon",
    "baseball", "football", "iloveyou", "admin123",
];

/// Validates password complexity (6..=128 chars, not entirely numeric, not a common password).
pub fn validate_password_strength(password: &str) -> Result<(), AppError> {
    if password.len() < 6 || password.len() > 128 {
        return Err(AppError::BadRequest(
            "La contraseña debe tener entre 6 y 128 caracteres.".to_owned(),
        ));
    }
    if password.chars().all(|c| c.is_ascii_digit()) {
        return Err(AppError::BadRequest(
            "La contraseña no puede ser completamente numérica.".to_owned(),
        ));
    }
    let lower = password.to_ascii_lowercase();
    if COMMON_PASSWORDS.iter().any(|&c| c == lower) {
        return Err(AppError::BadRequest(
            "La contraseña elegida es demasiado común.".to_owned(),
        ));
    }
    Ok(())
}

/// Hashes a password with Argon2id and a CSPRNG salt.
pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("argon2 hash failure: {e}")))
}

/// Result of password verification, indicating whether a legacy Django hash should be upgraded to Argon2id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyOutcome {
    Invalid,
    ValidCurrent,
    ValidNeedsRehash,
}

/// Verifies a plaintext password against either an Argon2id PHC string or a legacy Django `pbkdf2_sha256` hash.
#[must_use]
pub fn verify_password(password: &str, stored_hash: &str) -> VerifyOutcome {
    if stored_hash.starts_with("$argon2") {
        let Ok(parsed) = PasswordHash::new(stored_hash) else {
            return VerifyOutcome::Invalid;
        };
        if Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
        {
            return VerifyOutcome::ValidCurrent;
        }
        return VerifyOutcome::Invalid;
    }

    // Legacy Django format: pbkdf2_sha256$<iterations>$<salt>$<base64_digest>
    if let Some(rest) = stored_hash.strip_prefix("pbkdf2_sha256$") {
        let parts: Vec<&str> = rest.split('$').collect();
        if parts.len() == 3
            && let Ok(iterations) = parts[0].parse::<u32>()
            && iterations > 0
            && let Ok(expected_bytes) = BASE64.decode(parts[2])
            && expected_bytes.len() == 32
        {
            let mut derived = [0u8; 32];
            pbkdf2_hmac::<Sha256>(
                password.as_bytes(),
                parts[1].as_bytes(),
                iterations,
                &mut derived,
            );
            if bool::from(derived.ct_eq(expected_bytes.as_slice())) {
                return VerifyOutcome::ValidNeedsRehash;
            }
        }
    }

    VerifyOutcome::Invalid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_and_verifies_argon2_password() {
        let hash = hash_password("UltraPass99!").expect("hash");
        assert!(hash.starts_with("$argon2"));
        assert_eq!(
            verify_password("UltraPass99!", &hash),
            VerifyOutcome::ValidCurrent
        );
        assert_eq!(verify_password("WrongPass!", &hash), VerifyOutcome::Invalid);
    }

    #[test]
    fn verifies_legacy_django_pbkdf2_and_flags_rehash() {
        let salt = "taskiaSalt123";
        let iterations = 10_000u32;
        let mut derived = [0u8; 32];
        pbkdf2_hmac::<Sha256>(b"LegacyPass99!", salt.as_bytes(), iterations, &mut derived);
        let django_hash = format!(
            "pbkdf2_sha256${iterations}${salt}${}",
            BASE64.encode(derived)
        );

        assert_eq!(
            verify_password("LegacyPass99!", &django_hash),
            VerifyOutcome::ValidNeedsRehash
        );
        assert_eq!(
            verify_password("WrongPass!", &django_hash),
            VerifyOutcome::Invalid
        );
    }
}
