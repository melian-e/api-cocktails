use axum::{ extract::State, http::StatusCode, response::{ IntoResponse, Response }, Json };
use serde::{ Deserialize, Serialize };
use thiserror::Error;

use crate::app::{
    domain::{
        common::models::{
            email::{ EmailAddress, EmailAddressError },
            first_name::{ FirstName, FirstNameError },
            id::Id,
            last_name::{ LastName, LastNameError },
            password::{ Password, PasswordError },
            username::{ Username, UsernameError },
        },
        users::{ models::create_user::{ CreateUserError, CreateUserRequest }, port::UserService },
    },
    inbound::http::{ responses::{ ErrorResponseBody, ResponseBody }, AppState },
};

#[derive(Debug, Clone)]
pub struct ApiSuccess<T: Serialize + PartialEq>(StatusCode, Json<ResponseBody<T>>);

impl<T: Serialize + PartialEq> ApiSuccess<T> {
    fn new(status: StatusCode, data: T) -> Self {
        Self(status, Json(ResponseBody::new(status.as_u16(), data)))
    }
}

impl<T: Serialize + PartialEq> IntoResponse for ApiSuccess<T> {
    fn into_response(self) -> Response {
        (self.0, self.1).into_response()
    }
}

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

impl From<CreateUserError> for ApiError {
    fn from(e: CreateUserError) -> Self {
        match e {
            CreateUserError::Duplicate { value } =>
                Self::UnprocessableEntity(format!("user with {} already exists", value)),

            CreateUserError::Unknown(error) => {
                tracing::error!("{:?}\n{}", error, error.backtrace());
                Self::InternalServerError("Internal server error".to_string())
            }
            CreateUserError::PasswordHashError(password_hash_error) => {
                tracing::error!("{:?}\n", password_hash_error);
                Self::InternalServerError("Internal server error".to_string())
            }
        }
    }
}

impl From<ParseCreateUserRequestError> for ApiError {
    fn from(e: ParseCreateUserRequestError) -> Self {
        let message = match e {
            ParseCreateUserRequestError::FirstName(first_name_error) =>
                format!("{}", first_name_error),
            ParseCreateUserRequestError::LastName(last_name_error) =>
                format!("{}", last_name_error),
            ParseCreateUserRequestError::Username(username_error) => format!("{}", username_error),
            ParseCreateUserRequestError::EmailAddress(email_address_error) =>
                format!("{}", email_address_error),
            ParseCreateUserRequestError::PasswordError(password_error) =>
                format!("{}", password_error),
        };

        Self::UnprocessableEntity(message)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        use ApiError::*;

        match self {
            InternalServerError(error) => {
                tracing::error!("{}", error);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ErrorResponseBody::new("Internal server error".to_string())),
                ).into_response()
            }
            UnprocessableEntity(error) =>
                (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(ErrorResponseBody::new(error)),
                ).into_response(),
        }
    }
}

#[derive(Deserialize)]
pub(crate) struct CreateUserRequestBody {
    firstname: String,
    lastname: String,
    username: String,
    email: String,
    password: String,
}

impl CreateUserRequestBody {
    /// Converts the HTTP request body into a domain request.
    fn try_into_domain(self) -> Result<CreateUserRequest, ParseCreateUserRequestError> {
        let firstname = FirstName::new(&self.firstname)?;
        let lastname = LastName::new(&self.lastname)?;
        let username = Username::new(&self.username)?;
        let email = EmailAddress::new(&self.email)?;
        let password = Password::new(&self.password)?;

        Ok(CreateUserRequest::new(firstname, lastname, username, email, password))
    }
}

#[derive(Debug, Clone, Error)]
enum ParseCreateUserRequestError {
    #[error(transparent)] FirstName(#[from] FirstNameError),
    #[error(transparent)] LastName(#[from] LastNameError),
    #[error(transparent)] Username(#[from] UsernameError),
    #[error(transparent)] EmailAddress(#[from] EmailAddressError),
    #[error(transparent)] PasswordError(#[from] PasswordError),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct CreateUserResponse {
    id: String,
}

impl From<&Id> for CreateUserResponse {
    fn from(id: &Id) -> Self {
        Self { id: id.to_string() }
    }
}

pub(crate) async fn create_user_handler<US: UserService>(
    State(state): State<AppState<US>>,
    Json(body): Json<CreateUserRequestBody>
) -> Result<ApiSuccess<CreateUserResponse>, ApiError> {
    let domain_req = body.try_into_domain()?;
    state.user_service
        .create_user(&domain_req).await
        .map_err(ApiError::from)
        .map(|ref id| ApiSuccess::new(StatusCode::CREATED, id.into()))
}
