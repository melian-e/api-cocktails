use axum::{ routing::{ delete, get, post }, Router };

use crate::{ routes::{ auth, drinks, users }, AppState };

pub fn routes() -> Router<AppState> {
    Router::new()
        .nest("/auth", auth::router::routes())
        .nest("/users", users::router::routes())
        .nest("/drinks", drinks::router::routes())
}
