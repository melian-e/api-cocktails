use thiserror::Error;

use crate::app::domain::common::models::{
    email::EmailAddress,
    first_name::FirstName,
    last_name::LastName,
    password::{ self, HashedPassword, Password, PasswordHashError },
    username::Username,
};

pub struct CreateUserRequest {
    pub firstname: FirstName,
    pub lastname: LastName,
    pub email: EmailAddress,
    pub username: Username,
    pub password: Password,
}

impl CreateUserRequest {
    pub fn new(
        firstname: FirstName,
        lastname: LastName,
        username: Username,
        email: EmailAddress,
        password: Password
    ) -> Self {
        Self { email, firstname, lastname, password, username }
    }

    pub async fn to_hashed_create_user(
        &self
    ) -> Result<HashedCreateUserRequest, PasswordHashError> {
        Ok(HashedCreateUserRequest::new(&self)?)
    }
}

pub struct HashedCreateUserRequest {
    pub firstname: FirstName,
    pub lastname: LastName,
    pub email: EmailAddress,
    pub username: Username,
    pub password: HashedPassword,
}

impl HashedCreateUserRequest {
    pub fn new(request: &CreateUserRequest) -> Result<Self, PasswordHashError> {
        Ok(HashedCreateUserRequest {
            firstname: request.firstname.clone(),
            lastname: request.lastname.clone(),
            email: request.email.clone(),
            username: request.username.clone(),
            password: request.password.clone().to_hashed_password()?,
        })
    }
}

#[derive(Debug, Error)]
pub enum CreateUserError {
    #[error("user with {value} already exists")] Duplicate {
        value: String,
    },
    #[error(transparent)] PasswordHashError(#[from] PasswordHashError),
    #[error(transparent)] Unknown(#[from] anyhow::Error),
}
