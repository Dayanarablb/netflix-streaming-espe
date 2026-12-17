use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;

use crate::errors::AppResult;
use crate::models::season::CreateSeasonInput;
use crate::models::tv_show::{
    CreateTvShowInput, TvShow, TvShowWithSeasons, TxOutcome, UpdateTvShowInput,
};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct TvShowQuery {
    #[serde(default)]
    pub title: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateWithSeasonRequest {
    pub tv_show: CreateTvShowInput,
    pub season: CreateSeasonInput,
}

pub async fn list(
    State(state): State<Arc<AppState>>,
    Query(query): Query<TvShowQuery>,
) -> AppResult<Json<Vec<TvShow>>> {
    Ok(Json(state.tv_shows.list(query.title.as_deref()).await?))
}

pub async fn get(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> AppResult<Json<TvShowWithSeasons>> {
    Ok(Json(state.tv_shows.get(id).await?))
}

pub async fn create(
    State(state): State<Arc<AppState>>,
    Json(input): Json<CreateTvShowInput>,
) -> AppResult<(StatusCode, Json<TvShow>)> {
    let tv_show = state.tv_shows.create(input).await?;
    Ok((StatusCode::CREATED, Json(tv_show)))
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
    Json(input): Json<UpdateTvShowInput>,
) -> AppResult<Json<TvShow>> {
    Ok(Json(state.tv_shows.update(id, input).await?))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    state.tv_shows.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn create_with_season(
    State(state): State<Arc<AppState>>,
    Json(input): Json<CreateWithSeasonRequest>,
) -> AppResult<(StatusCode, Json<TxOutcome>)> {
    let outcome = state
        .tv_shows
        .create_with_season(input.tv_show, input.season)
        .await?;

    Ok((StatusCode::CREATED, Json(outcome)))
}
