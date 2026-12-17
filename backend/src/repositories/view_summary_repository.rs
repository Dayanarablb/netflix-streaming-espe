use async_trait::async_trait;

use crate::errors::AppResult;
use crate::models::stats::ViewSummaryStats;

#[async_trait]
pub trait ViewSummaryRepository: Send + Sync {
    async fn get_stats(&self) -> AppResult<ViewSummaryStats>;
}
