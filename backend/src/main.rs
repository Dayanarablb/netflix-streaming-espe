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
use axum::routing::get;
use axum::Router;
use config::AppConfig;
use errors::AppResult;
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

    let state = Arc::new(state::AppState { pool });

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
