use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;

use crate::errors::AppResult;
use crate::models::pagination::{Paginated, Pagination};
use crate::models::season::{CreateSeasonInput, Season, UpdateSeasonInput};
use crate::state::AppState;

pub async fn list(
    State(state): State<Arc<AppState>>,
    Query(pagination): Query<Pagination>,
) -> AppResult<Json<Paginated<Season>>> {
    Ok(Json(state.seasons.list(&pagination).await?))
}

pub async fn list_by_show(
    State(state): State<Arc<AppState>>,
    Path(show_id): Path<i64>,
) -> AppResult<Json<Vec<Season>>> {
    Ok(Json(state.seasons.list_by_show(show_id).await?))
}

pub async fn get(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> AppResult<Json<Season>> {
    Ok(Json(state.seasons.get(id).await?))
}

pub async fn create(
    State(state): State<Arc<AppState>>,
    Json(input): Json<CreateSeasonInput>,
) -> AppResult<(StatusCode, Json<Season>)> {
    let season = state.seasons.create(input).await?;
    Ok((StatusCode::CREATED, Json(season)))
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
    Json(input): Json<UpdateSeasonInput>,
) -> AppResult<Json<Season>> {
    Ok(Json(state.seasons.update(id, input).await?))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    state.seasons.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
