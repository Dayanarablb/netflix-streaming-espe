use async_trait::async_trait;

use crate::errors::AppResult;
use crate::models::movie::{CreateMovieInput, Movie, UpdateMovieInput};

// DIP: los servicios dependen de este trait y no de la implementación PostgreSQL.
#[async_trait]
pub trait MovieRepository: Send + Sync {
    async fn list(&self, title_pattern: Option<&str>, limit: i64, offset: i64) -> AppResult<Vec<Movie>>;
    async fn count(&self, title_pattern: Option<&str>) -> AppResult<i64>;
    async fn find_by_id(&self, id: i64) -> AppResult<Option<Movie>>;
    async fn create(&self, input: &CreateMovieInput) -> AppResult<Movie>;
    async fn update(&self, id: i64, input: &UpdateMovieInput) -> AppResult<Option<Movie>>;
    async fn delete(&self, id: i64) -> AppResult<bool>;
}
