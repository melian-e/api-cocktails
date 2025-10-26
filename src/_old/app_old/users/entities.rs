use argon2::{ password_hash::{ rand_core::OsRng, SaltString }, PasswordVerifier, PasswordHasher };
use axum::{ http::StatusCode, response::{ IntoResponse, Response }, Json };
use chrono::{ NaiveDateTime };
use serde::Deserialize;
use serde_json::json;
use sqlx::{ prelude::FromRow, Decode };

#[derive(serde::Serialize, serde::Deserialize, Clone, FromRow, Decode, Debug)]
pub struct User {
    pub id: Option<i32>,
    pub firstname: String,
    pub lastname: String,
    pub email: String,
    pub username: String,

    #[serde(skip)]
    pub password: String,

    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

impl User {
    /**
     * Creates a new user with hashed password
     */
    pub async fn new(
        firstname: String,
        lastname: String,
        username: String,
        email: String,
        password: String
    ) -> Result<Self, StatusCode> {
        let hash = Self::hash_password(password).await?;

        Ok(User {
            id: None,
            firstname,
            lastname,
            username,
            email,
            password: hash,
            created_at: None,
            updated_at: None,
        })
    }

    async fn hash_password(password: String) -> Result<String, StatusCode> {
        let salt = SaltString::generate(&mut OsRng);

        let argon2 = argon2::Argon2::default();

        let hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
            .map(|hash| hash.to_string());

        return hash;
    }

    pub async fn verify_password(hash: &String, password: &String) -> Result<bool, StatusCode> {
        let parsed_hash = argon2::PasswordHash
            ::new(&hash)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        let argon2 = argon2::Argon2::default();

        match argon2.verify_password(password.as_bytes(), &parsed_hash) {
            Ok(_) => Ok(true),
            Err(argon2::password_hash::Error::Password) => Ok(false),
            Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
        }
    }
}

impl IntoResponse for User {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(json!(self))).into_response()
    }
}
