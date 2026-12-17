use async_trait::async_trait;
use chrono::Utc;
use sqlx::PgPool;

use crate::errors::AppResult;
use crate::models::season::{CreateSeasonInput, Season, UpdateSeasonInput};
use crate::repositories::season_repository::SeasonRepository;

pub struct PostgresSeasonRepository {
    pool: PgPool,
}

impl PostgresSeasonRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SeasonRepository for PostgresSeasonRepository {
    async fn list(&self, limit: i64, offset: i64) -> AppResult<Vec<Season>> {
        Ok(sqlx::query_as::<_, Season>(
            "SELECT id, created_date, modified_date, original_title, release_date, \
             runtime, season_number, title, tv_show_id FROM season \
             ORDER BY id LIMIT $1 OFFSET $2",
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?)
    }

    async fn count(&self) -> AppResult<i64> {
        Ok(sqlx::query_scalar::<_, i64>("SELECT count(*) FROM season")
            .fetch_one(&self.pool)
            .await?)
    }

    async fn list_by_show(&self, show_id: i64) -> AppResult<Vec<Season>> {
        Ok(sqlx::query_as::<_, Season>(
            "SELECT id, created_date, modified_date, original_title, release_date, \
             runtime, season_number, title, tv_show_id FROM season \
             WHERE tv_show_id = $1 ORDER BY season_number NULLS LAST, id",
        )
        .bind(show_id)
        .fetch_all(&self.pool)
        .await?)
    }

    async fn find_by_id(&self, id: i64) -> AppResult<Option<Season>> {
        Ok(sqlx::query_as::<_, Season>(
            "SELECT id, created_date, modified_date, original_title, release_date, \
             runtime, season_number, title, tv_show_id FROM season WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?)
    }

    async fn create(&self, input: &CreateSeasonInput) -> AppResult<Season> {
        let now = Utc::now();
        Ok(sqlx::query_as::<_, Season>(
            "INSERT INTO season (created_date, modified_date, original_title, \
             release_date, runtime, season_number, title, tv_show_id) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
             RETURNING id, created_date, modified_date, original_title, \
             release_date, runtime, season_number, title, tv_show_id",
        )
        .bind(now)
        .bind(now)
        .bind(input.original_title.as_deref())
        .bind(input.release_date)
        .bind(input.runtime)
        .bind(input.season_number)
        .bind(input.title.as_str())
        .bind(input.tv_show_id)
        .fetch_one(&self.pool)
        .await?)
    }

    async fn update(&self, id: i64, input: &UpdateSeasonInput) -> AppResult<Option<Season>> {
        let now = Utc::now();
        Ok(sqlx::query_as::<_, Season>(
            "UPDATE season SET modified_date = $1, original_title = $2, release_date = $3, \
             runtime = $4, season_number = $5, title = $6, tv_show_id = $7 WHERE id = $8 \
             RETURNING id, created_date, modified_date, original_title, \
             release_date, runtime, season_number, title, tv_show_id",
        )
        .bind(now)
        .bind(input.original_title.as_deref())
        .bind(input.release_date)
        .bind(input.runtime)
        .bind(input.season_number)
        .bind(input.title.as_str())
        .bind(input.tv_show_id)
        .bind(id)
        .fetch_optional(&self.pool)
        .await?)
    }

    async fn delete(&self, id: i64) -> AppResult<bool> {
        let rows = sqlx::query("DELETE FROM season WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?
            .rows_affected();

        Ok(rows > 0)
    }
}
