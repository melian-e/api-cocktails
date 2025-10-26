use serde::{ Deserialize, Serialize };

use crate::routes::users::entities::User;

#[derive(Deserialize, Serialize, Debug)]
pub struct TokenClaims {
    pub exp: usize,
    pub user: User,
    pub rights: Vec<String>,
}

impl TokenClaims {
    pub fn new(user: User, exp: usize, rights: Vec<String>) -> Self {
        Self {
            exp,
            user,
            rights,
        }
    }
}
