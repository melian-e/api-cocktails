use argon2::{ password_hash::{ rand_core::OsRng, SaltString }, PasswordVerifier, PasswordHasher };
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Password(pub(crate) String);

#[derive(Clone, Debug, Error)]
#[error("Invalid password")]
pub struct PasswordError;

impl Password {
    pub fn new(raw: &str) -> Result<Self, PasswordError> {
        Self::validate_password(raw)?;
        Ok(Self(raw.to_string()))
    }

    pub fn to_hashed_password(self) -> Result<HashedPassword, PasswordHashError> {
        Ok(HashedPassword::new(&self)?)
    }

    fn validate_password(password: &str) -> Result<(), PasswordError> {
        const SPECIALS: &str = "@$!%*?&";

        if password.len() < 8 {
            return Err(PasswordError);
        }

        let mut has_lower = false;
        let mut has_upper = false;
        let mut has_digit = false;
        let mut has_special = false;

        for ch in password.chars() {
            if ch.is_ascii_lowercase() {
                has_lower = true;
            }
            if ch.is_ascii_uppercase() {
                has_upper = true;
            }
            if ch.is_ascii_digit() {
                has_digit = true;
            }
            if SPECIALS.contains(ch) {
                has_special = true;
            }
        }

        if has_lower && has_upper && has_digit && has_special {
            Ok(())
        } else {
            Err(PasswordError)
        }
    }
}

#[derive(Copy, Clone, Debug, Error)]
#[error("Password hash error")]
pub struct PasswordHashError;

pub struct HashedPassword(pub(crate) String);

impl HashedPassword {
    pub fn new(password: &Password) -> Result<Self, PasswordHashError> {
        Ok(Self(Self::hash_password(password)?))
    }

    pub async fn verify_password(self, password: &Password) -> Result<bool, PasswordHashError> {
        let parsed_hash = argon2::PasswordHash
            ::new(self.0.as_str())
            .map_err(|_| PasswordHashError)?;

        let argon2 = argon2::Argon2::default();

        match argon2.verify_password(password.0.as_bytes(), &parsed_hash) {
            Ok(_) => Ok(true),
            Err(argon2::password_hash::Error::Password) => Ok(false),
            Err(_) => Err(PasswordHashError),
        }
    }

    fn hash_password(password: &Password) -> Result<String, PasswordHashError> {
        let salt = SaltString::generate(&mut OsRng);

        let argon2 = argon2::Argon2::default();

        let hash = argon2
            .hash_password(password.0.as_bytes(), &salt)
            .map_err(|_| PasswordHashError)
            .map(|hash| hash.to_string());

        return hash;
    }
}
