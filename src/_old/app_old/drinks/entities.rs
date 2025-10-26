use axum::{ http::StatusCode, response::{ IntoResponse, Response }, Json };
use chrono::{ NaiveDateTime };
use serde::Deserialize;
use serde_json::json;
use sqlx::{ Decode, FromRow };

#[derive(serde::Serialize, Clone, FromRow, Decode, Debug)]
pub struct Drink {
    pub id: Option<i32>,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

impl Drink {
    pub fn new(name: String, description: Option<String>) -> Self {
        Self { id: None, name, description, created_at: None, updated_at: None }
    }
}

impl IntoResponse for Drink {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(json!(self))).into_response()
    }
}
