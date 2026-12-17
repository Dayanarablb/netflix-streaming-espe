use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;

use crate::errors::AppResult;
use crate::models::movie::{CreateMovieInput, Movie, UpdateMovieInput};
use crate::models::pagination::{Paginated, Pagination};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct MovieQuery {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default, flatten)]
    pub pagination: Pagination,
}

pub async fn list(
    State(state): State<Arc<AppState>>,
    Query(query): Query<MovieQuery>,
) -> AppResult<Json<Paginated<Movie>>> {
    Ok(Json(
        state
            .movies
            .list(query.title.as_deref(), &query.pagination)
            .await?,
    ))
}

pub async fn get(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> AppResult<Json<Movie>> {
    Ok(Json(state.movies.get(id).await?))
}

pub async fn create(
    State(state): State<Arc<AppState>>,
    Json(input): Json<CreateMovieInput>,
) -> AppResult<(StatusCode, Json<Movie>)> {
    let movie = state.movies.create(input).await?;
    Ok((StatusCode::CREATED, Json(movie)))
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
    Json(input): Json<UpdateMovieInput>,
) -> AppResult<Json<Movie>> {
    Ok(Json(state.movies.update(id, input).await?))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    state.movies.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
