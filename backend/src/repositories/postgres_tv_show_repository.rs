use async_trait::async_trait;
use chrono::Utc;
use sqlx::PgPool;

use crate::errors::AppResult;
use crate::models::season::{CreateSeasonInput, Season};
use crate::models::tv_show::{
    CreateTvShowInput, TvShow, TvShowWithSeasons, TxOutcome, UpdateTvShowInput,
};
use crate::repositories::tv_show_repository::TvShowRepository;

pub struct PostgresTvShowRepository {
    pool: PgPool,
}

impl PostgresTvShowRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TvShowRepository for PostgresTvShowRepository {
    async fn list(&self, title_pattern: Option<&str>) -> AppResult<Vec<TvShow>> {
        Ok(sqlx::query_as::<_, TvShow>(
            "SELECT id, created_date, modified_date, available_globally, locale, \
             original_title, release_date, title FROM tv_show \
             WHERE ($1::text IS NULL OR title ILIKE $1) ORDER BY id",
        )
        .bind(title_pattern)
        .fetch_all(&self.pool)
        .await?)
    }

    async fn find_by_id(&self, id: i64) -> AppResult<Option<TvShow>> {
        Ok(sqlx::query_as::<_, TvShow>(
            "SELECT id, created_date, modified_date, available_globally, locale, \
             original_title, release_date, title FROM tv_show WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?)
    }

    async fn find_with_seasons(&self, id: i64) -> AppResult<Option<TvShowWithSeasons>> {
        let tv_show = match self.find_by_id(id).await? {
            Some(show) => show,
            None => return Ok(None),
        };

        let seasons = sqlx::query_as::<_, Season>(
            "SELECT id, created_date, modified_date, original_title, release_date, \
             runtime, season_number, title, tv_show_id FROM season \
             WHERE tv_show_id = $1 ORDER BY season_number NULLS LAST, id",
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await?;

        Ok(Some(TvShowWithSeasons { tv_show, seasons }))
    }

    async fn create(&self, input: &CreateTvShowInput) -> AppResult<TvShow> {
        let now = Utc::now();
        Ok(sqlx::query_as::<_, TvShow>(
            "INSERT INTO tv_show (created_date, modified_date, available_globally, locale, \
             original_title, release_date, title) \
             VALUES ($1, $2, $3, $4, $5, $6, $7) \
             RETURNING id, created_date, modified_date, available_globally, locale, \
             original_title, release_date, title",
        )
        .bind(now)
        .bind(now)
        .bind(input.available_globally)
        .bind(input.locale.as_deref())
        .bind(input.original_title.as_deref())
        .bind(input.release_date)
        .bind(input.title.as_str())
        .fetch_one(&self.pool)
        .await?)
    }

    async fn update(&self, id: i64, input: &UpdateTvShowInput) -> AppResult<Option<TvShow>> {
        let now = Utc::now();
        Ok(sqlx::query_as::<_, TvShow>(
            "UPDATE tv_show SET modified_date = $1, available_globally = $2, locale = $3, \
             original_title = $4, release_date = $5, title = $6 WHERE id = $7 \
             RETURNING id, created_date, modified_date, available_globally, locale, \
             original_title, release_date, title",
        )
        .bind(now)
        .bind(input.available_globally)
        .bind(input.locale.as_deref())
        .bind(input.original_title.as_deref())
        .bind(input.release_date)
        .bind(input.title.as_str())
        .bind(id)
        .fetch_optional(&self.pool)
        .await?)
    }

    async fn delete(&self, id: i64) -> AppResult<bool> {
        let rows = sqlx::query("DELETE FROM tv_show WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?
            .rows_affected();

        Ok(rows > 0)
    }

    async fn create_with_season(
        &self,
        show_input: &CreateTvShowInput,
        season_input: &CreateSeasonInput,
    ) -> AppResult<TxOutcome> {
        let mut tx = self.pool.begin().await?;
        let now = Utc::now();

        let tx_result: AppResult<(TvShow, Season)> = async {
            show_input.validate()?;
            season_input.validate()?;

            let show = sqlx::query_as::<_, TvShow>(
                "INSERT INTO tv_show (created_date, modified_date, available_globally, locale, \
                 original_title, release_date, title) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7) \
                 RETURNING id, created_date, modified_date, available_globally, locale, \
                 original_title, release_date, title",
            )
            .bind(now)
            .bind(now)
            .bind(show_input.available_globally)
            .bind(show_input.locale.as_deref())
            .bind(show_input.original_title.as_deref())
            .bind(show_input.release_date)
            .bind(show_input.title.as_str())
            .fetch_one(&mut *tx)
            .await?;

            let season = sqlx::query_as::<_, Season>(
                "INSERT INTO season (created_date, modified_date, original_title, \
                 release_date, runtime, season_number, title, tv_show_id) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
                 RETURNING id, created_date, modified_date, original_title, \
                 release_date, runtime, season_number, title, tv_show_id",
            )
            .bind(now)
            .bind(now)
            .bind(season_input.original_title.as_deref())
            .bind(season_input.release_date)
            .bind(season_input.runtime)
            .bind(season_input.season_number)
            .bind(season_input.title.as_str())
            .bind(show.id)
            .fetch_one(&mut *tx)
            .await?;

            Ok((show, season))
        }
        .await;

        match tx_result {
            Ok((show, season)) => {
                tx.commit().await?;
                Ok(TxOutcome {
                    outcome: "COMMIT",
                    tv_show: show,
                    season,
                })
            }
            Err(error) => {
                let _ = tx.rollback().await;
                Err(error)
            }
        }
    }
}
