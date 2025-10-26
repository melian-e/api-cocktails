use std::sync::Arc;
use axum::{ routing::post, serve, Router };
use tokio::net::TcpListener;
use tower_http::{ cors::{ Any, CorsLayer }, trace::TraceLayer };

use crate::app::{
    domain::users::port::UserService,
    inbound::http::routes::handlers::create_user::create_user_handler,
};

mod responses;
mod errors;
mod routes;

pub struct HttpServer {
    router: Router,
    listener: TcpListener,
}

#[derive(Clone)]
pub(crate) struct AppState<US: UserService> {
    user_service: Arc<US>,
}

impl HttpServer {
    pub async fn new(
        user_service: impl UserService,
        config: &HttpConfig
    ) -> Result<Self, anyhow::Error> {
        tracing::info!("Starting listener");
        let trace = TraceLayer::new_for_http();

        // Construct dependencies to inject into handlers.
        let state = AppState {
            user_service: Arc::new(user_service),
        };
        let cors = CorsLayer::new().allow_origin(Any);

        let router = Router::new()
            // .nest("/auth", auth::router::routes())
            .nest("/users", user_router())
            // .nest("/drinks", drinks::router::routes())
            .layer(trace)
            .layer(cors)
            .with_state(state);

        let listener = TcpListener::bind(&config.listen_to_ips).await?;

        Ok(Self { listener, router })
    }

    pub async fn run(self) -> Result<(), anyhow::Error> {
        tracing::info!("listening on {}", self.listener.local_addr().unwrap());
        Ok(serve(self.listener, self.router).await?)
    }
}

pub struct HttpConfig {
    listen_to_ips: String,
}

impl HttpConfig {
    pub fn new(listen_to_ips: String) -> Self {
        Self { listen_to_ips }
    }
}

pub(crate) fn user_router<US: UserService>() -> Router<AppState<US>> {
    Router::new().route("/", post(create_user_handler::<US>))
}
