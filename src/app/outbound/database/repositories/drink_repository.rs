pub struct DrinkRepository {}

impl DrinkRepository {
    pub fn new() -> Result<DrinkRepository, anyhow::Error> {
        Ok(Self {})
    }
}
