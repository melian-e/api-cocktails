use axum::{ http::StatusCode, response::{ IntoResponse, Response }, Json };

use crate::app::{
    domain::users::models::create_user::CreateUserError,
    inbound::http::responses::ErrorResponseBody,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    InternalServerError(String),
    UnprocessableEntity(String),
}

impl From<anyhow::Error> for ApiError {
    fn from(e: anyhow::Error) -> Self {
        Self::InternalServerError(e.to_string())
    }
}

// Errors from each handler

impl From<CreateUserError> for ApiError {
    fn from(value: CreateUserError) -> Self {
        match value {
            CreateUserError::Duplicate { value } =>
                Self::UnprocessableEntity(format!("user with {} already exists", value)),

            CreateUserError::Unknown(error) => {
                tracing::error!("{}", error);
                Self::InternalServerError("Internal server error".to_string())
            }
            CreateUserError::PasswordHashError(password_hash_error) => {
                tracing::error!("{}", password_hash_error);
                Self::InternalServerError("Internal server error".to_string())
            }
        }
    }
}

//

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        use ApiError::*;

        match self {
            InternalServerError(e) => {
                tracing::error!("{}", e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ErrorResponseBody::new("Internal server error".to_string())),
                ).into_response()
            }
            UnprocessableEntity(message) =>
                (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(ErrorResponseBody::new(message)),
                ).into_response(),
        }
    }
}
