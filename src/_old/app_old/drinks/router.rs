use axum::{ middleware::from_fn, routing::{ delete, get, post }, Router };

use crate::{ middlewares, routes::drinks, AppState };

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(drinks::service::get_drinks))
        .route_layer(middlewares::guards::rights::RightGuardLayer::new("drinks:read"))
        .route("/", post(drinks::service::create_drink))
        .route_layer(middlewares::guards::rights::RightGuardLayer::new("drinks:write"))
        .route("/{drink_id}", delete(drinks::service::delete_drink))
        .route_layer(middlewares::guards::rights::RightGuardLayer::new("drinks:delete"))
        .layer(from_fn(middlewares::guards::auth::auth_guard))
}
