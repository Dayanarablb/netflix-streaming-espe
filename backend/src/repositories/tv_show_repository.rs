use async_trait::async_trait;

use crate::errors::AppResult;
use crate::models::season::CreateSeasonInput;
use crate::models::tv_show::{
    CreateTvShowInput, TvShow, TvShowWithSeasons, TxOutcome, UpdateTvShowInput,
};

// DIP: la transacción ACID también se expone como abstracción inyectable.
#[async_trait]
pub trait TvShowRepository: Send + Sync {
    async fn list(&self, title_pattern: Option<&str>) -> AppResult<Vec<TvShow>>;
    async fn find_by_id(&self, id: i64) -> AppResult<Option<TvShow>>;
    async fn find_with_seasons(&self, id: i64) -> AppResult<Option<TvShowWithSeasons>>;
    async fn create(&self, input: &CreateTvShowInput) -> AppResult<TvShow>;
    async fn update(&self, id: i64, input: &UpdateTvShowInput) -> AppResult<Option<TvShow>>;
    async fn delete(&self, id: i64) -> AppResult<bool>;
    async fn create_with_season(
        &self,
        show: &CreateTvShowInput,
        season: &CreateSeasonInput,
    ) -> AppResult<TxOutcome>;
}
