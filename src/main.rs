pub mod app;

use crate::app::{
    domain::users::service::Service,
    inbound::http::{ HttpConfig, HttpServer },
    outbound::database::Database,
};

#[tokio::main(flavor = "multi_thread", worker_threads = 10)]
async fn main() -> Result<(), anyhow::Error> {
    tracing_subscriber::fmt().with_max_level(tracing::Level::DEBUG).init();
    tracing::info!("Application startup");

    let db_url = dotenv::var("DATABASE_URL")?;

    // Database with repositories
    let db = Database::new(&db_url).await?;

    // Services to inject
    let user_service = Service::new(db);

    let http_config = HttpConfig::new("0.0.0.0:3200".to_string());

    let http_server = HttpServer::new(user_service, &http_config).await?;
    Ok(http_server.run().await?)
}
