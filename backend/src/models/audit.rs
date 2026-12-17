use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Reader,
    Admin,
}

impl Role {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Reader => "reader",
            Self::Admin => "admin",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Principal {
    pub user: String,
    pub role: Role,
}

impl Principal {
    #[allow(dead_code)]
    pub fn system() -> Self {
        Self {
            user: "system".to_string(),
            role: Role::Admin,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct AuditEvent {
    pub timestamp: DateTime<Utc>,
    pub level: &'static str,
    pub service: &'static str,
    pub operation: String,
    pub request_id: String,
    pub user: String,
    pub role: String,
    pub outcome: String,
    pub http_status: u16,
    pub duration_ms: u128,
    pub message: String,
}
