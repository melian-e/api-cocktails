use std::fmt::{ Display, Formatter };

use regex::Regex;
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FirstName(pub(crate) String);

#[derive(Clone, Debug, Error)]
#[error("Invalid firstname")]
pub struct FirstNameError;

impl FirstName {
    pub fn new(raw: &str) -> Result<Self, FirstNameError> {
        let trimmed = raw.trim();
        Self::validate_first_name(trimmed)?;
        Ok(Self(trimmed.to_string()))
    }

    fn validate_first_name(first_name: &str) -> Result<(), FirstNameError> {
        let re = Regex::new(r"^[A-ZÀ-ÿ-,a-z. ']+$").unwrap();
        match re.is_match(first_name) {
            true => Ok(()),
            false => Err(FirstNameError),
        }
    }
}

impl Display for FirstName {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
