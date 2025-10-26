use std::fmt::{ Display, Formatter };

use regex::Regex;
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EmailAddress(pub(crate) String);

#[derive(Clone, Debug, Error)]
#[error("Invalid email")]
pub struct EmailAddressError;

impl EmailAddress {
    pub fn new(raw: &str) -> Result<Self, EmailAddressError> {
        let trimmed = raw.trim();
        Self::validate_email_address(trimmed)?;
        Ok(Self(trimmed.to_string()))
    }

    fn validate_email_address(email: &str) -> Result<(), EmailAddressError> {
        let re = Regex::new(r"^[\w\.-]+@[\w\.-]+\.\w{2,4}$").unwrap();
        match re.is_match(email) {
            true => Ok(()),
            false => Err(EmailAddressError),
        }
    }
}

impl Display for EmailAddress {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
