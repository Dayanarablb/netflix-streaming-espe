use serde::Serialize;
use sqlx::FromRow;

#[derive(Clone, Debug, FromRow, Serialize)]
pub struct TopTitle {
    pub title: String,
    pub kind: String,
    pub views: i64,
    pub hours_viewed: i64,
    pub best_rank: Option<i32>,
}

#[derive(Clone, Debug, FromRow)]
pub struct SummaryRow {
    pub total_records: i64,
    pub total_views: i64,
    pub total_hours_viewed: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct ViewSummaryStats {
    pub total_records: i64,
    pub total_views: i64,
    pub total_hours_viewed: i64,
    pub top_titles: Vec<TopTitle>,
}
