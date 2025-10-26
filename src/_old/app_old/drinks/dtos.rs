use serde::Deserialize;

#[derive(Deserialize)]
pub struct CreateDrinkDto {
    pub name: String,
    pub description: Option<String>,
}
