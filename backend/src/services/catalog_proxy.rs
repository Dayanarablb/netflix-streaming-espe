use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::audit::{AuditEvent, Principal, Role};

// Proxy: intercepta cada operación del catálogo, valida permisos y emite auditoría.
#[async_trait]
pub trait AuditSink: Send + Sync {
    async fn emit(&self, event: AuditEvent);
}

pub struct LoggingAuditSink;

#[async_trait]
impl AuditSink for LoggingAuditSink {
    async fn emit(&self, event: AuditEvent) {
        tracing::info!(
            timestamp = %event.timestamp,
            level = event.level,
            service = event.service,
            operation = %event.operation,
            request_id = %event.request_id,
            user = %event.user,
            role = %event.role,
            outcome = %event.outcome,
            http_status = event.http_status,
            duration_ms = event.duration_ms,
            message = %event.message,
            "catalog audit event"
        );
    }
}

pub struct AuditContext {
    operation: String,
    request_id: String,
    principal: Principal,
    started: Instant,
}

impl AuditContext {
    fn event(&self, outcome: &str, status: u16, message: String) -> AuditEvent {
        AuditEvent {
            timestamp: Utc::now(),
            level: "INFO",
            service: "netflix-espe-backend",
            operation: self.operation.clone(),
            request_id: self.request_id.clone(),
            user: self.principal.user.clone(),
            role: self.principal.role.as_str().to_string(),
            outcome: outcome.to_string(),
            http_status: status,
            duration_ms: self.started.elapsed().as_millis(),
            message,
        }
    }
}

pub struct CatalogProxy {
    audit: Arc<dyn AuditSink>,
}

impl CatalogProxy {
    pub fn new(audit: Arc<dyn AuditSink>) -> Self {
        Self { audit }
    }

    pub async fn intercept(
        &self,
        operation: &str,
        required: Role,
        principal: &Principal,
    ) -> AppResult<AuditContext> {
        if operation.trim().is_empty() {
            return Err(AppError::BadRequest("operation must not be empty".to_string()));
        }

        if required == Role::Admin && principal.role != Role::Admin {
            return Err(AppError::Forbidden("admin role is required".to_string()));
        }

        let context = AuditContext {
            operation: operation.to_string(),
            request_id: Uuid::new_v4().to_string(),
            principal: principal.clone(),
            started: Instant::now(),
        };

        self.audit
            .emit(context.event("started", 0, format!("{} started", operation)))
            .await;

        Ok(context)
    }

    pub async fn finish<T>(
        &self,
        context: &AuditContext,
        result: &AppResult<T>,
        success_status: u16,
        success_message: &str,
    ) {
        match result {
            Ok(_) => {
                self.audit
                    .emit(context.event("success", success_status, success_message.to_string()))
                    .await;
            }
            Err(error) => {
                self.audit
                    .emit(context.event(
                        "failure",
                        error.status().as_u16(),
                        error.public_message().to_string(),
                    ))
                    .await;
            }
        }
    }
}
