use std::sync::Arc;

use crate::models::audit::{Principal, Role};
use crate::models::stats::ViewSummaryStats;
use crate::repositories::view_summary_repository::ViewSummaryRepository;
use crate::services::catalog_proxy::CatalogProxy;

pub struct StatsService {
    repository: Arc<dyn ViewSummaryRepository>,
    proxy: Arc<CatalogProxy>,
}

impl StatsService {
    pub fn new(repository: Arc<dyn ViewSummaryRepository>, proxy: Arc<CatalogProxy>) -> Self {
        Self { repository, proxy }
    }

    pub async fn view_summary(&self) -> crate::errors::AppResult<ViewSummaryStats> {
        let context = self
            .proxy
            .intercept("stats.view_summary", Role::Reader, &Principal::system())
            .await?;

        let result = self.repository.get_stats().await;

        self.proxy
            .finish(&context, &result, 200, "view summary retrieved")
            .await;
        result
    }
}
