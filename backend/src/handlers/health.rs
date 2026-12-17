use std::sync::Arc;

use axum::extract::State;
use axum::http::Uri;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::errors::{AppError, AppResult};
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: &'static str,
    pub database: &'static str,
    pub timestamp: DateTime<Utc>,
}

pub async fn health(State(state): State<Arc<AppState>>) -> AppResult<Json<HealthResponse>> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.pool)
        .await
        .map_err(AppError::from)?;

    Ok(Json(HealthResponse {
        status: "ok",
        service: "netflix-espe-backend",
        database: "ok",
        timestamp: Utc::now(),
    }))
}

pub async fn not_found(uri: Uri) -> AppError {
    AppError::NotFound(format!("Route {} was not found", uri.path()))
}
