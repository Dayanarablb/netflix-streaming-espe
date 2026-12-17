use std::sync::Arc;

use sqlx::PgPool;

use crate::services::{AuditSink, AuthService, MovieService, SeasonService, StatsService, TvShowService};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub movies: Arc<MovieService>,
    pub tv_shows: Arc<TvShowService>,
    pub seasons: Arc<SeasonService>,
    pub stats: Arc<StatsService>,
    pub auth: Arc<AuthService>,
    pub audit: Arc<dyn AuditSink>,
}
