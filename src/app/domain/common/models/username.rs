use std::fmt::{ Display, Formatter };

use regex::Regex;
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Username(pub(crate) String);

#[derive(Clone, Debug, Error)]
#[error("Invalid username")]
pub struct UsernameError;

impl Username {
    pub fn new(raw: &str) -> Result<Self, UsernameError> {
        let trimmed = raw.trim();
        Self::validate_first_name(trimmed)?;
        Ok(Self(trimmed.to_string()))
    }

    fn validate_first_name(username: &str) -> Result<(), UsernameError> {
        let re = Regex::new(r"^[a-zA-Z0-9-_]+$").unwrap();
        match re.is_match(username) {
            true => Ok(()),
            false => Err(UsernameError),
        }
    }
}

impl Display for Username {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
