use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::errors::{AppError, AppResult};
use crate::models::season::Season;

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct TvShow {
    pub id: i64,
    pub created_date: DateTime<Utc>,
    pub modified_date: DateTime<Utc>,
    pub available_globally: Option<bool>,
    pub locale: Option<String>,
    pub original_title: Option<String>,
    pub release_date: Option<NaiveDate>,
    pub title: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct TvShowWithSeasons {
    pub tv_show: TvShow,
    pub seasons: Vec<Season>,
}

#[derive(Clone, Debug, Serialize)]
pub struct TxOutcome {
    pub outcome: &'static str,
    pub tv_show: TvShow,
    pub season: Season,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CreateTvShowInput {
    pub title: String,
    #[serde(default)]
    pub original_title: Option<String>,
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default)]
    pub release_date: Option<NaiveDate>,
    #[serde(default)]
    pub available_globally: Option<bool>,
}

impl CreateTvShowInput {
    pub fn validate(&self) -> AppResult<()> {
        validate_title(&self.title)
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct UpdateTvShowInput {
    pub title: String,
    #[serde(default)]
    pub original_title: Option<String>,
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default)]
    pub release_date: Option<NaiveDate>,
    #[serde(default)]
    pub available_globally: Option<bool>,
}

impl UpdateTvShowInput {
    pub fn validate(&self) -> AppResult<()> {
        validate_title(&self.title)
    }
}

fn validate_title(title: &str) -> AppResult<()> {
    if title.trim().is_empty() {
        return Err(AppError::BadRequest("title must not be empty".to_string()));
    }

    Ok(())
}
