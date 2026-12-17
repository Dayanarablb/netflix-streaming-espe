use std::sync::Arc;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use serde::Deserialize;
use crate::errors::AppResult;
use crate::middleware::auth::AuthenticatedUser;
use crate::models::season::CreateSeasonInput;
use crate::models::tv_show::{CreateTvShowInput, TvShow, TvShowWithSeasons, TxOutcome, UpdateTvShowInput};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct TvShowQuery { #[serde(default)] pub title: Option<String> }
#[derive(Debug, Deserialize)]
pub struct CreateWithSeasonRequest { pub tv_show: CreateTvShowInput, pub season: CreateSeasonInput }

pub async fn list(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Query(query): Query<TvShowQuery>) -> AppResult<Json<Vec<TvShow>>> {
    Ok(Json(state.tv_shows.list(&user.0, query.title.as_deref()).await?))
}
pub async fn get(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Path(id): Path<i64>) -> AppResult<Json<TvShowWithSeasons>> {
    Ok(Json(state.tv_shows.get(&user.0, id).await?))
}
pub async fn create(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Json(input): Json<CreateTvShowInput>) -> AppResult<(StatusCode, Json<TvShow>)> {
    let tv_show = state.tv_shows.create(&user.0, input).await?;
    Ok((StatusCode::CREATED, Json(tv_show)))
}
pub async fn update(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Path(id): Path<i64>, Json(input): Json<UpdateTvShowInput>) -> AppResult<Json<TvShow>> {
    Ok(Json(state.tv_shows.update(&user.0, id, input).await?))
}
pub async fn delete(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Path(id): Path<i64>) -> AppResult<StatusCode> {
    state.tv_shows.delete(&user.0, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
pub async fn create_with_season(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Json(input): Json<CreateWithSeasonRequest>) -> AppResult<(StatusCode, Json<TxOutcome>)> {
    let outcome = state.tv_shows.create_with_season(&user.0, input.tv_show, input.season).await?;
    Ok((StatusCode::CREATED, Json(outcome)))
}
