use async_trait::async_trait;

use crate::errors::AppResult;
use crate::models::season::{CreateSeasonInput, Season, UpdateSeasonInput};

#[async_trait]
pub trait SeasonRepository: Send + Sync {
    async fn list(&self, limit: i64, offset: i64) -> AppResult<Vec<Season>>;
    async fn count(&self) -> AppResult<i64>;
    async fn list_by_show(&self, show_id: i64) -> AppResult<Vec<Season>>;
    async fn find_by_id(&self, id: i64) -> AppResult<Option<Season>>;
    async fn create(&self, input: &CreateSeasonInput) -> AppResult<Season>;
    async fn update(&self, id: i64, input: &UpdateSeasonInput) -> AppResult<Option<Season>>;
    async fn delete(&self, id: i64) -> AppResult<bool>;
}
