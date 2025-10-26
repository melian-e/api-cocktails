use sqlx::{ Pool, Postgres };

pub mod repositories;

#[derive(Clone)]
pub struct Database {
    pool: Pool<Postgres>,
}

impl Database {
    pub async fn new(path: &str) -> Result<Database, anyhow::Error> {
        tracing::info!("Trying to connect to database");
        let pool = sqlx::postgres::PgPoolOptions::new().max_connections(5).connect(&path).await?;
        tracing::info!("Connected To database");

        Ok(Self {
            pool,
        })
    }
}
