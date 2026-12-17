use async_trait::async_trait;
use sqlx::PgPool;

use crate::errors::AppResult;
use crate::models::stats::{SummaryRow, TopTitle, ViewSummaryStats};
use crate::repositories::view_summary_repository::ViewSummaryRepository;

pub struct PostgresViewSummaryRepository {
    pool: PgPool,
}

impl PostgresViewSummaryRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ViewSummaryRepository for PostgresViewSummaryRepository {
    async fn get_stats(&self) -> AppResult<ViewSummaryStats> {
        let summary = sqlx::query_as::<_, SummaryRow>(
            "SELECT count(*) AS total_records, \
             coalesce(sum(views), 0)::bigint AS total_views, \
             coalesce(sum(hours_viewed), 0)::bigint AS total_hours_viewed \
             FROM view_summary",
        )
        .fetch_one(&self.pool)
        .await?;

        let top_titles = sqlx::query_as::<_, TopTitle>(
            "SELECT coalesce(m.title, s.title, 'Unknown') AS title, \
             CASE WHEN m.id IS NOT NULL THEN 'MOVIE' \
                  WHEN s.id IS NOT NULL THEN 'SEASON' \
                  ELSE 'UNKNOWN' END AS kind, \
             coalesce(sum(v.views), 0)::bigint AS views, \
             coalesce(sum(v.hours_viewed), 0)::bigint AS hours_viewed, \
             max(v.view_rank) AS best_rank \
             FROM view_summary v \
             LEFT JOIN movie m ON m.id = v.movie_id \
             LEFT JOIN season s ON s.id = v.season_id \
             GROUP BY m.id, m.title, s.id, s.title \
             ORDER BY views DESC LIMIT 10",
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(ViewSummaryStats {
            total_records: summary.total_records,
            total_views: summary.total_views,
            total_hours_viewed: summary.total_hours_viewed,
            top_titles,
        })
    }
}
