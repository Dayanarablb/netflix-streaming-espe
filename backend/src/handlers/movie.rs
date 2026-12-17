use std::sync::Arc;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use serde::Deserialize;
use crate::errors::AppResult;
use crate::middleware::auth::AuthenticatedUser;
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

pub async fn list(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Query(query): Query<MovieQuery>) -> AppResult<Json<Paginated<Movie>>> {
    Ok(Json(state.movies.list(&user.0, query.title.as_deref(), &query.pagination).await?))
}
pub async fn get(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Path(id): Path<i64>) -> AppResult<Json<Movie>> {
    Ok(Json(state.movies.get(&user.0, id).await?))
}
pub async fn create(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Json(input): Json<CreateMovieInput>) -> AppResult<(StatusCode, Json<Movie>)> {
    let movie = state.movies.create(&user.0, input).await?;
    Ok((StatusCode::CREATED, Json(movie)))
}
pub async fn update(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Path(id): Path<i64>, Json(input): Json<UpdateMovieInput>) -> AppResult<Json<Movie>> {
    Ok(Json(state.movies.update(&user.0, id, input).await?))
}
pub async fn delete(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>, Path(id): Path<i64>) -> AppResult<StatusCode> {
    state.movies.delete(&user.0, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
