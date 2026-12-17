use async_trait::async_trait;
use chrono::Utc;
use sqlx::PgPool;

use crate::errors::AppResult;
use crate::models::movie::{CreateMovieInput, Movie, UpdateMovieInput};
use crate::repositories::movie_repository::MovieRepository;

pub struct PostgresMovieRepository {
    pool: PgPool,
}

impl PostgresMovieRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl MovieRepository for PostgresMovieRepository {
    async fn list(&self, title_pattern: Option<&str>, limit: i64, offset: i64) -> AppResult<Vec<Movie>> {
        Ok(sqlx::query_as::<_, Movie>(
            "SELECT id, created_date, modified_date, available_globally, locale, \
             original_title, release_date, runtime, title \
             FROM movie \
             WHERE ($1::text IS NULL OR title ILIKE $1) \
             ORDER BY id LIMIT $2 OFFSET $3",
        )
        .bind(title_pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?)
    }

    async fn count(&self, title_pattern: Option<&str>) -> AppResult<i64> {
        Ok(sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM movie WHERE ($1::text IS NULL OR title ILIKE $1)",
        )
        .bind(title_pattern)
        .fetch_one(&self.pool)
        .await?)
    }

    async fn find_by_id(&self, id: i64) -> AppResult<Option<Movie>> {
        Ok(sqlx::query_as::<_, Movie>(
            "SELECT id, created_date, modified_date, available_globally, locale, \
             original_title, release_date, runtime, title FROM movie WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?)
    }

    async fn create(&self, input: &CreateMovieInput) -> AppResult<Movie> {
        let now = Utc::now();
        Ok(sqlx::query_as::<_, Movie>(
            "INSERT INTO movie (created_date, modified_date, available_globally, locale, \
             original_title, release_date, runtime, title) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
             RETURNING id, created_date, modified_date, available_globally, locale, \
             original_title, release_date, runtime, title",
        )
        .bind(now)
        .bind(now)
        .bind(input.available_globally)
        .bind(input.locale.as_deref())
        .bind(input.original_title.as_deref())
        .bind(input.release_date)
        .bind(input.runtime)
        .bind(input.title.as_str())
        .fetch_one(&self.pool)
        .await?)
    }

    async fn update(&self, id: i64, input: &UpdateMovieInput) -> AppResult<Option<Movie>> {
        let now = Utc::now();
        Ok(sqlx::query_as::<_, Movie>(
            "UPDATE movie SET modified_date = $1, available_globally = $2, locale = $3, \
             original_title = $4, release_date = $5, runtime = $6, title = $7 \
             WHERE id = $8 \
             RETURNING id, created_date, modified_date, available_globally, locale, \
             original_title, release_date, runtime, title",
        )
        .bind(now)
        .bind(input.available_globally)
        .bind(input.locale.as_deref())
        .bind(input.original_title.as_deref())
        .bind(input.release_date)
        .bind(input.runtime)
        .bind(input.title.as_str())
        .bind(id)
        .fetch_optional(&self.pool)
        .await?)
    }

    async fn delete(&self, id: i64) -> AppResult<bool> {
        let rows = sqlx::query("DELETE FROM movie WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?
            .rows_affected();

        Ok(rows > 0)
    }
}
