//! APM span search and aggregation, service discovery, and retention filters.

use super::request::{
    endpoint, json_api_document, json_api_references, EventAggregation, EventSearch,
};
use crate::{DatadogClient, Result};
use serde_json::{json, Value};

const RETENTION_FILTERS: &str = "/api/v2/apm/config/retention-filters";
const RETENTION_FILTER_TYPE: &str = "apm_retention_filter";

#[derive(Clone)]
pub struct ApmApi {
    client: DatadogClient,
}

impl ApmApi {
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn search_spans(&self, search: &EventSearch) -> Result<Value> {
        let body = json!({"data": {"type": "search_request", "attributes": search.body()}});
        self.client
            .post_search("/api/v2/spans/events/search", &body)
            .await
    }

    pub async fn aggregate_spans(&self, aggregation: &EventAggregation) -> Result<Value> {
        let body = json!({"data": {"type": "aggregate_request", "attributes": aggregation.body()}});
        self.client
            .post_search("/api/v2/spans/analytics/aggregate", &body)
            .await
    }

    pub async fn list_services(&self, environment: &str) -> Result<Value> {
        self.client
            .get_with_query("/api/v2/apm/services", &[("filter[env]", environment)])
            .await
    }

    pub async fn list_retention_filters(&self) -> Result<Value> {
        self.client.get(RETENTION_FILTERS).await
    }

    pub async fn get_retention_filter(&self, filter_id: &str) -> Result<Value> {
        self.client
            .get(&endpoint(RETENTION_FILTERS, &[filter_id])?)
            .await
    }

    pub async fn create_retention_filter(&self, attributes: &Value) -> Result<Value> {
        let body = json_api_document(RETENTION_FILTER_TYPE, None, attributes)?;
        self.client.post(RETENTION_FILTERS, &body).await
    }

    pub async fn update_retention_filter(
        &self,
        filter_id: &str,
        attributes: &Value,
    ) -> Result<Value> {
        let body = json_api_document(RETENTION_FILTER_TYPE, Some(filter_id), attributes)?;
        self.client
            .put(&endpoint(RETENTION_FILTERS, &[filter_id])?, &body)
            .await
    }

    pub async fn delete_retention_filter(&self, filter_id: &str) -> Result<()> {
        self.client
            .delete(&endpoint(RETENTION_FILTERS, &[filter_id])?)
            .await
    }

    pub async fn reorder_retention_filters(&self, filter_ids: &[String]) -> Result<Value> {
        let body = json_api_references(RETENTION_FILTER_TYPE, filter_ids)?;
        self.client
            .put(
                "/api/v2/apm/config/retention-filters-execution-order",
                &body,
            )
            .await
    }
}
