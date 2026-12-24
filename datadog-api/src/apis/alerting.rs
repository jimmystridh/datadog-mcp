//! Monitor validation, monitor group search, and SLO search.

use super::request::{require_object, QueryParams};
use crate::{DatadogClient, Result};
use serde_json::Value;

#[derive(Clone)]
pub struct AlertingApi {
    client: DatadogClient,
}

impl AlertingApi {
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    /// Validates a monitor definition without creating it; Datadog answers 400 with reasons.
    pub async fn validate_monitor(&self, monitor: &Value) -> Result<Value> {
        require_object(monitor, "monitor definition")?;
        self.client
            .post_search("/api/v1/monitor/validate", monitor)
            .await
    }

    pub async fn search_monitor_groups(&self, params: &QueryParams) -> Result<Value> {
        self.client
            .get_with_query("/api/v1/monitor/groups/search", params)
            .await
    }

    pub async fn search_slos(&self, params: &QueryParams) -> Result<Value> {
        self.client
            .get_with_query("/api/v1/slo/search", params)
            .await
    }
}
