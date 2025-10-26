use std::fmt::{ Display, Formatter };

use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(pub(crate) i32);

#[derive(Clone, Debug, Error)]
#[error("Invalid id")]
pub struct IdError;

impl Id {
    pub fn new(raw: i32) -> Self {
        Self(raw)
    }

    fn validate_first_name(id: &str) -> Result<(), IdError> {
        // let re = Regex::new(r"(?i)^(?:(?![×Þß÷þø])[-'0-9a-zÀ-ÿ])+$").unwrap();
        // match re.is_match(last_name) {
        //     true => Ok(()),
        //     false => Err(IdError),
        // }
        Ok(())
    }
}

impl Display for Id {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        // Format the inner i32 value
        write!(f, "{}", self.0)
    }
}
