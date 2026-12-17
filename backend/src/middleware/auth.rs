use std::sync::Arc;
use std::time::Instant;

use axum::body::Body;
use axum::extract::State;
use axum::http::{Method, Request};
use axum::middleware::Next;
use axum::response::Response;
use chrono::Utc;
use uuid::Uuid;

use crate::errors::AppError;
use crate::models::audit::{AuditEvent, Principal, Role};
use crate::state::AppState;

#[derive(Clone)]
pub struct AuthenticatedUser(pub Principal);

pub async fn require_jwt(
    State(state): State<Arc<AppState>>,
    mut req: Request<Body>,
    next: Next,
) -> Result<Response, AppError> {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let operation = format!("http.{} {}", method, path);
    let auth_header = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.to_string());

    let started = Instant::now();
    let principal = match state.auth.authenticate(auth_header.as_deref()).await {
        Ok(p) => p,
        Err(err) => {
            emit_auth_event(&state, &operation, "anonymous", "none", "denied", err.status().as_u16(), err.public_message().to_string(), started).await;
            return Err(err);
        }
    };

    let required_admin = matches!(method, Method::POST | Method::PUT | Method::DELETE);
    if required_admin && principal.role != Role::Admin {
        let err = AppError::Forbidden("Admin role required for write operations".to_string());
        emit_auth_event(&state, &operation, &principal.user, principal.role.as_str(), "denied", 403, err.public_message().to_string(), started).await;
        return Err(err);
    }

    req.extensions_mut().insert(AuthenticatedUser(principal));
    Ok(next.run(req).await)
}

async fn emit_auth_event(
    state: &Arc<AppState>,
    operation: &str,
    user: &str,
    role: &str,
    outcome: &str,
    http_status: u16,
    message: String,
    started: Instant,
) {
    let event = AuditEvent {
        timestamp: Utc::now(),
        level: "INFO",
        service: "netflix-espe-backend",
        operation: operation.to_string(),
        request_id: Uuid::new_v4().to_string(),
        user: user.to_string(),
        role: role.to_string(),
        outcome: outcome.to_string(),
        http_status,
        duration_ms: started.elapsed().as_millis(),
        message,
    };
    state.audit.emit(event).await;
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.public_message())
    }
}
