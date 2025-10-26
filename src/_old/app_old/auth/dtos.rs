use serde::Deserialize;

#[derive(Deserialize)]
pub struct LoginInDto {
    pub email: String,
    pub password: String,
}
