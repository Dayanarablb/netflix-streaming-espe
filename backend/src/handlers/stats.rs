use std::sync::Arc;

use axum::extract::State;
use axum::Json;

use crate::errors::AppResult;
use crate::models::stats::ViewSummaryStats;
use crate::state::AppState;

pub async fn view_summary(State(state): State<Arc<AppState>>) -> AppResult<Json<ViewSummaryStats>> {
    Ok(Json(state.stats.view_summary().await?))
}
