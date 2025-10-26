use axum::{ routing::post, Router };

use crate::{ routes::auth, AppState };

pub fn routes() -> Router<AppState> {
    Router::new().route("/login", post(auth::service::login))
}
