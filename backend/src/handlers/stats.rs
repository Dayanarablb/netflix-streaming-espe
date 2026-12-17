use std::sync::Arc;
use axum::extract::State;
use axum::{Extension, Json};
use crate::errors::AppResult;
use crate::middleware::auth::AuthenticatedUser;
use crate::models::stats::ViewSummaryStats;
use crate::state::AppState;

pub async fn view_summary(State(state): State<Arc<AppState>>, Extension(user): Extension<AuthenticatedUser>) -> AppResult<Json<ViewSummaryStats>> {
    Ok(Json(state.stats.view_summary(&user.0).await?))
}
