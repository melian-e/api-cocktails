use std::fmt::{ Display, Formatter };

use regex::Regex;
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LastName(pub(crate) String);

#[derive(Clone, Debug, Error)]
#[error("Invalid lastname")]
pub struct LastNameError;

impl LastName {
    pub fn new(raw: &str) -> Result<Self, LastNameError> {
        let trimmed = raw.trim();
        Self::validate_first_name(trimmed)?;
        Ok(Self(trimmed.to_string()))
    }

    fn validate_first_name(last_name: &str) -> Result<(), LastNameError> {
        let re = Regex::new(r"^[A-ZÀ-ÿ-,a-z. ']+$").unwrap();

        match re.is_match(last_name) {
            true => Ok(()),
            false => Err(LastNameError),
        }
    }
}

impl Display for LastName {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
