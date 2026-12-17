use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::errors::{AppError, AppResult};

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct Movie {
    pub id: i64,
    pub created_date: DateTime<Utc>,
    pub modified_date: DateTime<Utc>,
    pub available_globally: Option<bool>,
    pub locale: Option<String>,
    pub original_title: Option<String>,
    pub release_date: Option<NaiveDate>,
    pub runtime: Option<i64>,
    pub title: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CreateMovieInput {
    pub title: String,
    #[serde(default)]
    pub original_title: Option<String>,
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default)]
    pub release_date: Option<NaiveDate>,
    #[serde(default)]
    pub runtime: Option<i64>,
    #[serde(default)]
    pub available_globally: Option<bool>,
}

impl CreateMovieInput {
    pub fn validate(&self) -> AppResult<()> {
        validate_fields(&self.title, self.runtime)
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct UpdateMovieInput {
    pub title: String,
    #[serde(default)]
    pub original_title: Option<String>,
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default)]
    pub release_date: Option<NaiveDate>,
    #[serde(default)]
    pub runtime: Option<i64>,
    #[serde(default)]
    pub available_globally: Option<bool>,
}

impl UpdateMovieInput {
    pub fn validate(&self) -> AppResult<()> {
        validate_fields(&self.title, self.runtime)
    }
}

fn validate_fields(title: &str, runtime: Option<i64>) -> AppResult<()> {
    if title.trim().is_empty() {
        return Err(AppError::BadRequest("title must not be empty".to_string()));
    }

    if let Some(value) = runtime {
        if value <= 0 {
            return Err(AppError::BadRequest(
                "runtime must be greater than zero".to_string(),
            ));
        }
    }

    Ok(())
}
