use std::sync::Arc;

use crate::errors::{AppError, AppResult};
use crate::models::audit::{Principal, Role};
use crate::models::pagination::Pagination;
use crate::models::season::{CreateSeasonInput, Season, UpdateSeasonInput};
use crate::repositories::season_repository::SeasonRepository;
use crate::repositories::tv_show_repository::TvShowRepository;
use crate::services::catalog_proxy::CatalogProxy;

pub struct SeasonService {
    repository: Arc<dyn SeasonRepository>,
    tv_shows: Arc<dyn TvShowRepository>,
    proxy: Arc<CatalogProxy>,
}

impl SeasonService {
    pub fn new(
        repository: Arc<dyn SeasonRepository>,
        tv_shows: Arc<dyn TvShowRepository>,
        proxy: Arc<CatalogProxy>,
    ) -> Self {
        Self {
            repository,
            tv_shows,
            proxy,
        }
    }

    pub async fn list(&self, pagination: &Pagination) -> AppResult<crate::models::pagination::Paginated<Season>> {
        let context = self
            .proxy
            .intercept("season.list", Role::Reader, &Principal::system())
            .await?;

        let (page, per_page) = pagination.normalized();
        let result = async {
            let items = self
                .repository
                .list(per_page, pagination.offset(per_page))
                .await?;
            let total = self.repository.count().await?;

            Ok(crate::models::pagination::Paginated {
                items,
                page,
                per_page,
                total,
            })
        }
        .await;

        self.proxy.finish(&context, &result, 200, "seasons listed").await;
        result
    }

    pub async fn list_by_show(&self, show_id: i64) -> AppResult<Vec<Season>> {
        let context = self
            .proxy
            .intercept("season.list_by_show", Role::Reader, &Principal::system())
            .await?;

        let result: AppResult<Vec<Season>> = async {
            self.tv_shows
                .find_by_id(show_id)
                .await?
                .ok_or_else(|| AppError::NotFound(format!("TvShow {} was not found", show_id)))?;

            self.repository.list_by_show(show_id).await
        }
        .await;

        self.proxy
            .finish(&context, &result, 200, "seasons listed by show")
            .await;
        result
    }

    pub async fn get(&self, id: i64) -> AppResult<Season> {
        let context = self
            .proxy
            .intercept("season.get", Role::Reader, &Principal::system())
            .await?;

        let result: AppResult<Season> = async {
            self.repository
                .find_by_id(id)
                .await?
                .ok_or_else(|| AppError::NotFound(format!("Season {} was not found", id)))
        }
        .await;

        self.proxy.finish(&context, &result, 200, "season retrieved").await;
        result
    }

    pub async fn create(&self, input: CreateSeasonInput) -> AppResult<Season> {
        let context = self
            .proxy
            .intercept("season.create", Role::Admin, &Principal::system())
            .await?;

        let result: AppResult<Season> = async {
            input.validate()?;

            match input.tv_show_id {
                Some(id) if id > 0 => {}
                _ => {
                    return Err(AppError::BadRequest(
                        "tv_show_id must be positive".to_string(),
                    ));
                }
            }

            self.repository.create(&input).await
        }
        .await;

        self.proxy.finish(&context, &result, 201, "season created").await;
        result
    }

    pub async fn update(&self, id: i64, input: UpdateSeasonInput) -> AppResult<Season> {
        let context = self
            .proxy
            .intercept("season.update", Role::Admin, &Principal::system())
            .await?;

        let result: AppResult<Season> = async {
            input.validate()?;
            self.repository
                .update(id, &input)
                .await?
                .ok_or_else(|| AppError::NotFound(format!("Season {} was not found", id)))
        }
        .await;

        self.proxy.finish(&context, &result, 200, "season updated").await;
        result
    }

    pub async fn delete(&self, id: i64) -> AppResult<()> {
        let context = self
            .proxy
            .intercept("season.delete", Role::Admin, &Principal::system())
            .await?;

        let result: AppResult<()> = async {
            let deleted = self.repository.delete(id).await?;

            if !deleted {
                return Err(AppError::NotFound(format!("Season {} was not found", id)));
            }

            Ok(())
        }
        .await;

        self.proxy.finish(&context, &result, 200, "season deleted").await;
        result
    }
}
