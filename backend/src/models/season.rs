use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::errors::{AppError, AppResult};

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct Season {
    pub id: i64,
    pub created_date: DateTime<Utc>,
    pub modified_date: DateTime<Utc>,
    pub original_title: Option<String>,
    pub release_date: Option<NaiveDate>,
    pub runtime: Option<i64>,
    pub season_number: Option<i32>,
    pub title: String,
    pub tv_show_id: Option<i64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CreateSeasonInput {
    pub title: String,
    pub season_number: Option<i32>,
    #[serde(default)]
    pub tv_show_id: Option<i64>,
    #[serde(default)]
    pub original_title: Option<String>,
    #[serde(default)]
    pub release_date: Option<NaiveDate>,
    #[serde(default)]
    pub runtime: Option<i64>,
}

impl CreateSeasonInput {
    pub fn validate(&self) -> AppResult<()> {
        validate_fields(&self.title, self.season_number)
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct UpdateSeasonInput {
    pub title: String,
    pub season_number: Option<i32>,
    pub tv_show_id: Option<i64>,
    #[serde(default)]
    pub original_title: Option<String>,
    #[serde(default)]
    pub release_date: Option<NaiveDate>,
    #[serde(default)]
    pub runtime: Option<i64>,
}

impl UpdateSeasonInput {
    pub fn validate(&self) -> AppResult<()> {
        validate_fields(&self.title, self.season_number)?;

        match self.tv_show_id {
            Some(id) if id > 0 => Ok(()),
            _ => Err(AppError::BadRequest("tv_show_id must be positive".to_string())),
        }
    }
}

fn validate_fields(title: &str, season_number: Option<i32>) -> AppResult<()> {
    if title.trim().is_empty() {
        return Err(AppError::BadRequest("title must not be empty".to_string()));
    }

    match season_number {
        Some(number) if number > 0 => Ok(()),
        _ => Err(AppError::BadRequest(
            "season_number must be greater than zero".to_string(),
        )),
    }
}
