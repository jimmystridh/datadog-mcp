//! DDSQL queries, Product Analytics queries, and Cloud Cost recommendations.

use super::request::{require_object, QueryParams};
use crate::{DatadogClient, Error, Result};
use serde_json::{json, Value};

/// Whether a Product Analytics query returns one value per group or a timeseries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnalyticsShape {
    Scalar,
    Timeseries,
}

#[derive(Clone)]
pub struct AnalyticsApi {
    client: DatadogClient,
}

impl AnalyticsApi {
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    /// Runs a DDSQL query over a time window given in Unix milliseconds.
    pub async fn run_ddsql(
        &self,
        query: &str,
        from_ms: i64,
        to_ms: i64,
        row_limit: Option<u32>,
    ) -> Result<Value> {
        if query.trim().is_empty() {
            return Err(Error::ConfigError("DDSQL query must not be empty".into()));
        }
        if to_ms <= from_ms {
            return Err(Error::ConfigError(
                "DDSQL time window requires from < to".into(),
            ));
        }
        let mut attributes = json!({
            "query": query,
            "time": { "from_timestamp": from_ms, "to_timestamp": to_ms }
        });
        if let Some(row_limit) = row_limit {
            attributes["row_limit"] = json!(row_limit);
        }
        let body = json!({"data": {"type": "ddsql_query_request", "attributes": attributes}});
        self.client
            .post_search("/api/v2/ddsql/query/tabular", &body)
            .await
    }

    /// Fetches the results of a DDSQL query that was still running.
    pub async fn fetch_ddsql(&self, query_id: &str) -> Result<Value> {
        let body = json!({"data": {
            "type": "ddsql_query_fetch_request", "attributes": { "query_id": query_id }
        }});
        self.client
            .post_search("/api/v2/ddsql/query/tabular/fetch", &body)
            .await
    }

    pub async fn query_product_analytics(
        &self,
        shape: AnalyticsShape,
        query: &Value,
        from_ms: i64,
        to_ms: i64,
    ) -> Result<Value> {
        require_object(query, "Product Analytics query")?;
        let path = match shape {
            AnalyticsShape::Scalar => "/api/v2/product-analytics/analytics/scalar",
            AnalyticsShape::Timeseries => "/api/v2/product-analytics/analytics/timeseries",
        };
        let body = json!({"data": {"type": "formula_analytics_extended_request", "attributes": {
            "query": query, "from": from_ms, "to": to_ms
        }}});
        self.client.post_search(path, &body).await
    }

    pub async fn search_cost_recommendations(
        &self,
        filter: Option<&str>,
        params: &QueryParams,
    ) -> Result<Value> {
        let mut attributes = json!({});
        if let Some(filter) = filter {
            attributes["filter"] = json!(filter);
        }
        let body = json!({"data": {"type": "recommendations_filter", "attributes": attributes}});
        self.client
            .post_search_with_query("/api/v2/cost/recommendations", params, &body)
            .await
    }
}
