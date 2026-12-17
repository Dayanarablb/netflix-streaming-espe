use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use reqwest::Client;

use crate::models::audit::AuditEvent;

use super::catalog_proxy::AuditSink;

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

pub struct ElasticsearchAuditSink {
    client: Client,
    index: String,
    base_url: String,
}

impl ElasticsearchAuditSink {
    pub fn new(base_url: String, index: String) -> Self {
        Self {
            client: Client::builder()
                .timeout(Duration::from_secs(2))
                .build()
                .unwrap_or_else(|_| Client::new()),
            index,
            base_url: base_url.trim_end_matches('/').to_string(),
        }
    }

    pub async fn ensure_index(&self) {
        let url = format!("{}/{}", self.base_url, self.index);
        let body = serde_json::json!({
            "mappings": {
                "properties": {
                    "timestamp": { "type": "date" },
                    "operation": { "type": "keyword" },
                    "request_id": { "type": "keyword" },
                    "role": { "type": "keyword" },
                    "outcome": { "type": "keyword" },
                    "http_status": { "type": "integer" },
                    "duration_ms": { "type": "long" },
                    "message": { "type": "text" },
                    "service": { "type": "keyword" },
                    "user": { "type": "keyword" },
                    "level": { "type": "keyword" }
                }
            }
        });

        match self.client.put(&url).json(&body).send().await {
            Ok(response) if response.status().is_success() || response.status().as_u16() == 400 => {}
            Ok(response) => {
                tracing::warn!(status = %response.status(), index = %self.index, "elasticsearch index setup returned non-ok status");
            }
            Err(error) => {
                tracing::warn!(error = %error, "elasticsearch unavailable during index setup; audit will stay non-blocking");
            }
        }
    }
}

#[async_trait]
impl AuditSink for ElasticsearchAuditSink {
    async fn emit(&self, event: AuditEvent) {
        let url = format!("{}/{}/_doc", self.base_url, self.index);
        let result = self.client.post(&url).json(&event).send().await;

        match result {
            Ok(response) if response.status().is_success() => {}
            Ok(response) => {
                tracing::warn!(
                    status = %response.status(),
                    operation = %event.operation,
                    "failed to index audit event in elasticsearch"
                );
            }
            Err(error) => {
                tracing::warn!(error = %error, "elasticsearch unavailable; audit event was not indexed");
            }
        }
    }
}

pub struct CompositeAuditSink {
    sinks: Vec<Arc<dyn AuditSink>>,
}

impl CompositeAuditSink {
    pub fn new(sinks: Vec<Arc<dyn AuditSink>>) -> Self {
        Self { sinks }
    }
}

#[async_trait]
impl AuditSink for CompositeAuditSink {
    async fn emit(&self, event: AuditEvent) {
        for sink in &self.sinks {
            sink.emit(event.clone()).await;
        }
    }
}
