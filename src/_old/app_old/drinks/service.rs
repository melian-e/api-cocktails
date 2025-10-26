use crate::routes::drinks::{ dtos::CreateDrinkDto, entities::Drink };

use axum::{ extract::{ Path, State }, http::StatusCode, Json };
use sqlx::{ query, query_as, Postgres };
use crate::{ AppState };

pub async fn get_drinks(State(state): State<AppState>) -> Result<Json<Vec<Drink>>, StatusCode> {
    let res = query_as::<Postgres, Drink>("Select * from drinks").fetch_all(&state.db).await;

    match res {
        Ok(drinks) => {
            return Ok(Json(drinks));
        }
        Err(_) => {
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    }
}

pub async fn create_drink(
    State(state): State<AppState>,
    Json(payload): Json<CreateDrinkDto>
) -> Result<String, StatusCode> {
    let res = query::<Postgres>("INSERT INTO drinks (name, description) values ($1, $2);")
        .bind(payload.name)
        .bind(payload.description)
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

pub async fn delete_drink(
    State(state): State<AppState>,
    Path(drink_id): Path<i32>
) -> Result<String, StatusCode> {
    let res = query::<Postgres>("DELETE FROM drinks WHERE id = $1;")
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
