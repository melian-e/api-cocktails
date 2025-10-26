use axum::{ extract::Request, middleware::Next, response::Response };
use jsonwebtoken::{ decode, Algorithm, DecodingKey, Validation };
use crate::routes::auth::entities::TokenClaims;

pub async fn auth_guard(mut request: Request, next: Next) -> Response {
    let authorization = request
        .headers()
        .get("Authorization")
        .map_or(None, |v| v.to_str().ok());

    match authorization {
        Some(key) => {
            let jwt = key.strip_prefix("Bearer ").unwrap_or("");

            let secret = match dotenv::var("SECRET_JWT") {
                Err(_) => panic!("Please set a SECRET_JWT env variable"),
                Ok(secret) => secret,
            };
            let decoding_key = DecodingKey::from_secret(secret.as_ref());
            let validation = Validation::new(Algorithm::HS256);

            let decoded = decode::<TokenClaims>(jwt, &decoding_key, &validation);

            let rights = match decoded {
                Ok(token_data) => token_data.claims.rights,
                Err(_) => {
                    return error_response();
                }
            };

            request.extensions_mut().insert(rights);
        }
        None => {
            return error_response();
        }
    }

    return next.run(request).await;
}

fn error_response() -> Response {
    Response::builder().status(401).body(axum::body::Body::from("Unauthorized")).unwrap()
}
