use serde::Deserialize;

#[derive(Deserialize)]
pub struct CreateUserDto {
    pub firstname: String,
    pub lastname: String,
    pub username: String,
    pub email: String,
    pub password: String,
}
