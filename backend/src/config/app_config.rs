use std::env;

use crate::errors::{AppError, AppResult};

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub database_url: String,
    pub port: u16,
    pub cors_origin: String,
    pub elasticsearch_url: String,
    pub elasticsearch_index: String,
    pub auth0_domain: String,
    pub auth0_audience: String,
    pub admin_emails: Vec<String>,
    pub admin_subs: Vec<String>,
}

impl AppConfig {
    pub fn from_env() -> AppResult<Self> {
        let database_url = env::var("DATABASE_URL")
            .map_err(|_| AppError::Internal("DATABASE_URL is required".to_string()))?;

        let port = env::var("BACKEND_PORT")
            .ok()
            .and_then(|value| value.parse::<u16>().ok())
            .unwrap_or(8080);

        let cors_origin = env::var("CORS_ORIGIN")
            .unwrap_or_else(|_| "http://localhost:5173".to_string());

        let elasticsearch_url = env::var("ELASTICSEARCH_URL")
            .unwrap_or_else(|_| "http://localhost:9200".to_string());

        let elasticsearch_index = env::var("ELASTICSEARCH_INDEX")
            .unwrap_or_else(|_| "netflix-audit-events".to_string());

        let auth0_domain = env::var("AUTH0_DOMAIN")
            .unwrap_or_else(|_| "dev-1bp38rx3st3opd1l.us.auth0.com".to_string());
        let auth0_audience = env::var("AUTH0_AUDIENCE")
            .unwrap_or_else(|_| "https://netflix-espe/api".to_string());
        let admin_emails = env::var("ADMIN_EMAILS")
            .unwrap_or_default()
            .split(',')
            .map(|value| value.trim().to_lowercase())
            .filter(|value| !value.is_empty())
            .collect();
        let admin_subs = env::var("ADMIN_SUBS")
            .unwrap_or_default()
            .split(',')
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .collect();

        Ok(Self {
            database_url,
            port,
            cors_origin,
            elasticsearch_url,
            elasticsearch_index,
            auth0_domain,
            auth0_audience,
            admin_emails,
            admin_subs,
        })
    }

    pub fn bind_addr(&self) -> String {
        format!("0.0.0.0:{}", self.port)
    }
}
