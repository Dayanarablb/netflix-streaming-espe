use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Pagination {
    #[serde(default)]
    pub page: Option<String>,
    #[serde(default)]
    pub per_page: Option<String>,
}

impl Pagination {
    pub fn normalized(&self) -> (i64, i64) {
        let page = self
            .page
            .as_deref()
            .and_then(|value| value.parse::<i64>().ok())
            .unwrap_or(1)
            .max(1);

        let per_page = self
            .per_page
            .as_deref()
            .and_then(|value| value.parse::<i64>().ok())
            .unwrap_or(20)
            .clamp(1, 100);

        (page, per_page)
    }

    pub fn offset(&self, per_page: i64) -> i64 {
        (self.normalized().0 - 1) * per_page
    }
}

#[derive(Debug, Serialize)]
pub struct Paginated<T> {
    pub items: Vec<T>,
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
}
