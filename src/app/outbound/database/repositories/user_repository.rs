use sqlx::{ query, Postgres, Row };
use anyhow::anyhow;

use crate::app::{
    domain::{
        common::models::id::Id,
        users::{ models::create_user::{ CreateUserError }, port::UserRepository },
    },
    outbound::database::Database,
};

impl UserRepository for Database {
    async fn create_user(
        &self,
        req: &crate::app::domain::users::models::create_user::HashedCreateUserRequest
    ) -> Result<Id, CreateUserError> {
        query::<Postgres>(
            "INSERT INTO users (firstname, lastname, username, email, password) values ($1, $2, $3, $4, $5) RETURNING id;"
        )
            .bind(&req.firstname.0)
            .bind(&req.lastname.0)
            .bind(&req.username.0)
            .bind(&req.email.0)
            .bind(&req.password.0)
            .fetch_one(&self.pool).await
            .map_err(|e| {
                let database_error = e.as_database_error();
                match database_error {
                    Some(error) => {
                        if error.is_unique_violation() {
                            CreateUserError::Duplicate { value: error.to_string() }
                        } else {
                            anyhow!(e).context("failed to save user").into()
                        }
                    }
                    None => anyhow!(e).context("failed to save user").into(),
                }
            })
            .map(|row| { Id::new(row.get("id")) })
    }
}
