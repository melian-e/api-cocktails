use crate::app::domain::{
    common::models::id::Id,
    users::{
        models::create_user::{ CreateUserError, CreateUserRequest },
        port::{ UserRepository, UserService },
    },
};

#[derive(Debug, Clone)]
pub struct Service<R> where R: UserRepository {
    repo: R,
}

impl<R> Service<R> where R: UserRepository {
    pub fn new(repo: R) -> Self {
        Self {
            repo,
        }
    }
}

impl<R> UserService for Service<R> where R: UserRepository {
    async fn create_user(&self, req: &CreateUserRequest) -> Result<Id, CreateUserError> {
        let database_ready_user = req.to_hashed_create_user().await?;
        let result = self.repo.create_user(&database_ready_user).await?;

        Ok(result)
    }
}
