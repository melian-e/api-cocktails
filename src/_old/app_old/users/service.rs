use axum::{ extract::{ Path, State }, http::StatusCode, Json };
use sqlx::{ query, query_as, Postgres };
use crate::{ routes::users::{ entities::User, dtos::CreateUserDto }, AppState };

pub async fn get_users(State(state): State<AppState>) -> Result<Json<Vec<User>>, StatusCode> {
    let res = query_as::<Postgres, User>("Select * from users").fetch_all(&state.db).await;

    match res {
        Ok(users) => {
            return Ok(Json(users));
        }
        Err(_) => {
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    }
}

pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserDto>
) -> Result<String, StatusCode> {
    let user = User::new(
        payload.firstname,
        payload.lastname,
        payload.username,
        payload.email,
        payload.password
    ).await?;

    let res = query::<Postgres>(
        "INSERT INTO users (firstname, lastname, username, email, password) values ($1, $2, $3, $4, $5);"
    )
        .bind(user.firstname)
        .bind(user.lastname)
        .bind(user.username)
        .bind(user.email)
        .bind(user.password)
        .execute(&state.db).await;

    match res {
        Ok(_) => {
            return Ok("Sucess".to_string());
        }
        Err(_) => {
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    }
}

pub async fn delete_user(
    State(state): State<AppState>,
    Path(drink_id): Path<i32>
) -> Result<String, StatusCode> {
    let res = query::<Postgres>("DELETE FROM users WHERE id = $1;")
        .bind(drink_id)
        .execute(&state.db).await;

    match res {
        Ok(_) => {
            return Ok("Sucess".to_string());
        }
        Err(_) => {
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    }
}
