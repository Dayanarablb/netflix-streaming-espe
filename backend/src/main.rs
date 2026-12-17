mod config;
mod errors;
mod handlers;
mod middleware;
mod models;
mod observability;
mod repositories;
mod services;
mod state;

use std::net::SocketAddr;
use std::sync::Arc;

use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::HeaderValue;
use axum::routing::{get, post};
use axum::Router;
use config::AppConfig;
use errors::AppResult;
use repositories::{
    PostgresMovieRepository, PostgresSeasonRepository, PostgresTvShowRepository,
    PostgresViewSummaryRepository,
};
use services::{
    AuditSink, CatalogProxy, CompositeAuditSink, ElasticsearchAuditSink, LoggingAuditSink,
    MovieService, SeasonService, StatsService, TvShowService,
};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

#[tokio::main]
async fn main() -> AppResult<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let config = AppConfig::from_env()?;
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await
        .map_err(errors::AppError::from)?;

    let movie_repository: Arc<dyn repositories::movie_repository::MovieRepository> =
        Arc::new(PostgresMovieRepository::new(pool.clone()));
    let tv_show_repository: Arc<dyn repositories::tv_show_repository::TvShowRepository> =
        Arc::new(PostgresTvShowRepository::new(pool.clone()));
    let season_repository: Arc<dyn repositories::season_repository::SeasonRepository> =
        Arc::new(PostgresSeasonRepository::new(pool.clone()));
    let summary_repository: Arc<dyn repositories::view_summary_repository::ViewSummaryRepository> =
        Arc::new(PostgresViewSummaryRepository::new(pool.clone()));

    let logging_sink: Arc<dyn AuditSink> = Arc::new(LoggingAuditSink);
    let elastic_sink = Arc::new(ElasticsearchAuditSink::new(
        config.elasticsearch_url.clone(),
        config.elasticsearch_index.clone(),
    ));
    elastic_sink.ensure_index().await;
    let elastic: Arc<dyn AuditSink> = elastic_sink;

    let audit: Arc<dyn AuditSink> = Arc::new(CompositeAuditSink::new(vec![logging_sink, elastic]));
    let proxy = Arc::new(CatalogProxy::new(audit));

    let state = Arc::new(state::AppState {
        pool: pool.clone(),
        movies: Arc::new(MovieService::new(movie_repository, proxy.clone())),
        tv_shows: Arc::new(TvShowService::new(tv_show_repository.clone(), proxy.clone())),
        seasons: Arc::new(SeasonService::new(
            season_repository,
            tv_show_repository,
            proxy.clone(),
        )),
        stats: Arc::new(StatsService::new(summary_repository, proxy)),
    });

    let cors = CorsLayer::new()
        .allow_origin(
            HeaderValue::from_str(&config.cors_origin)
                .unwrap_or_else(|_| HeaderValue::from_static("http://localhost:5173")),
        )
        .allow_methods([
            axum::http::Method::GET,
            axum::http::Method::POST,
            axum::http::Method::PUT,
            axum::http::Method::DELETE,
            axum::http::Method::OPTIONS,
        ])
        .allow_headers([AUTHORIZATION, CONTENT_TYPE]);

    let app = Router::new()
        .route("/health", get(handlers::health::health))
        .route(
            "/api/movies",
            get(handlers::movie::list).post(handlers::movie::create),
        )
        .route(
            "/api/movies/{id}",
            get(handlers::movie::get)
                .put(handlers::movie::update)
                .delete(handlers::movie::delete),
        )
        .route(
            "/api/tv-shows",
            get(handlers::tv_show::list).post(handlers::tv_show::create),
        )
        .route(
            "/api/tv-shows/with-season",
            post(handlers::tv_show::create_with_season),
        )
        .route(
            "/api/tv-shows/{id}",
            get(handlers::tv_show::get)
                .put(handlers::tv_show::update)
                .delete(handlers::tv_show::delete),
        )
        .route(
            "/api/tv-shows/{show_id}/seasons",
            get(handlers::season::list_by_show),
        )
        .route(
            "/api/seasons",
            get(handlers::season::list).post(handlers::season::create),
        )
        .route(
            "/api/seasons/{id}",
            get(handlers::season::get)
                .put(handlers::season::update)
                .delete(handlers::season::delete),
        )
        .route("/api/stats/view-summary", get(handlers::stats::view_summary))
        .fallback(handlers::health::not_found)
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state);

    let addr: SocketAddr = config
        .bind_addr()
        .parse()
        .map_err(|_| errors::AppError::Internal("invalid bind address".to_string()))?;

    tracing::info!(%addr, "netflix-espe backend listening");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|err| errors::AppError::Internal(err.to_string()))?;

    axum::serve(listener, app)
        .await
        .map_err(|err| errors::AppError::Internal(err.to_string()))
}
