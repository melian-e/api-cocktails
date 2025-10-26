use axum::{ extract::{ Path, State }, http::StatusCode, Json };
use chrono::{ Duration, Utc };
use jsonwebtoken::{ Algorithm, EncodingKey, Header };
use sqlx::{ query, query_as, Error, Postgres };
use crate::{
    routes::{ auth::{ dtos::LoginInDto, entities::TokenClaims }, users::entities::User },
    AppState,
};

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginInDto>
) -> Result<String, StatusCode> {
    let res = query_as::<Postgres, User>("SELECT * FROM users WHERE email = $1;")
        .bind(payload.email)
        .fetch_one(&state.db).await;

    match res {
        Ok(user) => {
            let is_valid = User::verify_password(&user.password, &payload.password).await?;

            if !is_valid {
                return Err(StatusCode::UNAUTHORIZED);
            }

            match create_jwt(user.clone()) {
                Ok(token) => {
                    return Ok(token);
                }
                Err(error) => {
                    return Err(error);
                }
            }
        }
        Err(Error::RowNotFound) => {
            return Err(StatusCode::UNAUTHORIZED);
        }
        Err(_) => {
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    }
}

fn create_jwt(user: User) -> Result<String, StatusCode> {
    let expiration = Utc::now()
        .checked_add_signed(Duration::hours(24))
        .expect("valid timestamp")
        .timestamp();

    let claims = TokenClaims::new(user, expiration as usize, vec!["admin".to_string()]);

    let secret = match dotenv::var("SECRET_JWT") {
        Err(_) => panic!("Please set a SECRET_JWT env variable"),
        Ok(secret) => secret,
    };

    let encoding_key = EncodingKey::from_secret(secret.as_ref());
    let token = jsonwebtoken
        ::encode(&Header::new(Algorithm::HS256), &claims, &encoding_key)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(token)
}
