use std::sync::Arc;

use crate::errors::{AppError, AppResult};
use crate::models::audit::{Principal, Role};
use crate::models::season::CreateSeasonInput;
use crate::models::tv_show::{
    CreateTvShowInput, TvShow, TvShowWithSeasons, TxOutcome, UpdateTvShowInput,
};
use crate::repositories::tv_show_repository::TvShowRepository;
use crate::services::catalog_proxy::CatalogProxy;

// SRP: reglas de negocio de series separadas del SQL y de la capa HTTP.
pub struct TvShowService {
    repository: Arc<dyn TvShowRepository>,
    proxy: Arc<CatalogProxy>,
}

impl TvShowService {
    pub fn new(repository: Arc<dyn TvShowRepository>, proxy: Arc<CatalogProxy>) -> Self {
        Self { repository, proxy }
    }

    pub async fn list(&self, title: Option<&str>) -> AppResult<Vec<TvShow>> {
        let context = self
            .proxy
            .intercept("tv_show.list", Role::Reader, &Principal::system())
            .await?;

        let pattern = title.map(|value| format!("%{}%", value.trim()));
        let result = self.repository.list(pattern.as_deref()).await;

        self.proxy
            .finish(&context, &result, 200, "tv shows listed")
            .await;
        result
    }

    pub async fn get(&self, id: i64) -> AppResult<TvShowWithSeasons> {
        let context = self
            .proxy
            .intercept("tv_show.get", Role::Reader, &Principal::system())
            .await?;

        let result: AppResult<TvShowWithSeasons> = async {
            self.repository
                .find_with_seasons(id)
                .await?
                .ok_or_else(|| AppError::NotFound(format!("TvShow {} was not found", id)))
        }
        .await;

        self.proxy.finish(&context, &result, 200, "tv show retrieved").await;
        result
    }

    pub async fn create(&self, input: CreateTvShowInput) -> AppResult<TvShow> {
        let context = self
            .proxy
            .intercept("tv_show.create", Role::Admin, &Principal::system())
            .await?;

        let result: AppResult<TvShow> = async {
            input.validate()?;
            self.repository.create(&input).await
        }
        .await;

        self.proxy.finish(&context, &result, 201, "tv show created").await;
        result
    }

    pub async fn update(&self, id: i64, input: UpdateTvShowInput) -> AppResult<TvShow> {
        let context = self
            .proxy
            .intercept("tv_show.update", Role::Admin, &Principal::system())
            .await?;

        let result: AppResult<TvShow> = async {
            input.validate()?;
            self.repository
                .update(id, &input)
                .await?
                .ok_or_else(|| AppError::NotFound(format!("TvShow {} was not found", id)))
        }
        .await;

        self.proxy.finish(&context, &result, 200, "tv show updated").await;
        result
    }

    pub async fn delete(&self, id: i64) -> AppResult<()> {
        let context = self
            .proxy
            .intercept("tv_show.delete", Role::Admin, &Principal::system())
            .await?;

        let result: AppResult<()> = async {
            match self.repository.delete(id).await? {
                true => Ok(()),
                false => Err(AppError::NotFound(format!("TvShow {} was not found", id))),
            }
        }
        .await;

        self.proxy.finish(&context, &result, 200, "tv show deleted").await;
        result
    }

    pub async fn create_with_season(
        &self,
        show: CreateTvShowInput,
        season: CreateSeasonInput,
    ) -> AppResult<TxOutcome> {
        let context = self
            .proxy
            .intercept("tv_show.create_with_season", Role::Admin, &Principal::system())
            .await?;

        let result = self.repository.create_with_season(&show, &season).await;

        self.proxy
            .finish(
                &context,
                &result,
                201,
                "atomic tv show and season operation finished",
            )
            .await;
        result
    }
}
