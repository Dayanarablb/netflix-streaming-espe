use std::sync::Arc;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use crate::errors::AppResult;
use crate::middleware::auth::AuthenticatedUser;
use crate::models::pagination::{Paginated, Pagination};
use crate::models::season::{CreateSeasonInput, Season, UpdateSeasonInput};
use crate::state::AppState;

pub async fn list(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Query(pagination): Query<Pagination>) -> AppResult<Json<Paginated<Season>>> {
    Ok(Json(state.seasons.list(&user.0, &pagination).await?))
}
pub async fn list_by_show(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Path(show_id): Path<i64>) -> AppResult<Json<Vec<Season>>> {
    Ok(Json(state.seasons.list_by_show(&user.0, show_id).await?))
}
pub async fn get(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Path(id): Path<i64>) -> AppResult<Json<Season>> {
    Ok(Json(state.seasons.get(&user.0, id).await?))
}
pub async fn create(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Json(input): Json<CreateSeasonInput>) -> AppResult<(StatusCode, Json<Season>)> {
    let season = state.seasons.create(&user.0, input).await?;
    Ok((StatusCode::CREATED, Json(season)))
}
pub async fn update(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Path(id): Path<i64>, Json(input): Json<UpdateSeasonInput>) -> AppResult<Json<Season>> {
    Ok(Json(state.seasons.update(&user.0, id, input).await?))
}
pub async fn delete(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Path(id): Path<i64>) -> AppResult<StatusCode> {
    state.seasons.delete(&user.0, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
