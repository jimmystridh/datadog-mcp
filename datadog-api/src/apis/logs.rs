use super::request::EventAggregation;
use crate::{
    client::DatadogClient,
    models::{LogsSearchRequest, LogsSearchResponse},
    Result,
};

/// API client for Datadog logs endpoints.
pub struct LogsApi {
    client: DatadogClient,
}

impl LogsApi {
    /// Creates a new API client.
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn search_logs(&self, request: &LogsSearchRequest) -> Result<LogsSearchResponse> {
        self.client
            .post_search("/api/v2/logs/events/search", request)
            .await
    }

    /// Aggregate logs into counts, statistics, or timeseries buckets.
    pub async fn aggregate_logs(
        &self,
        aggregation: &EventAggregation,
        indexes: &[String],
    ) -> Result<serde_json::Value> {
        let mut body = aggregation.body();
        if !indexes.is_empty() {
            body["filter"]["indexes"] = serde_json::json!(indexes);
        }
        self.client
            .post_search("/api/v2/logs/analytics/aggregate", &body)
            .await
    }
}
