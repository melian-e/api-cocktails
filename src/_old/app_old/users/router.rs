use axum::{ middleware::from_fn, routing::{ delete, get, post }, Router };

use crate::{ middlewares, routes::users, AppState };

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(users::service::get_users))
        .route("/", post(users::service::create_user))
        .route("/{user_id}", delete(users::service::delete_user))
        .layer(middlewares::guards::rights::RightGuardLayer::new("admin"))
        .layer(from_fn(middlewares::guards::auth::auth_guard))
}
