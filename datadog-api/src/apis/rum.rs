//! RUM event search and aggregation, applications, operations, metrics, and retention filters.

use super::request::{
    endpoint, json_api_document, json_api_references, EventAggregation, EventSearch, QueryParams,
};
use crate::{DatadogClient, Result};
use serde_json::Value;

const OPERATIONS: &str = "/api/v2/rum/operations";
const METRICS: &str = "/api/v2/rum/config/metrics";
const APPLICATIONS: &str = "/api/v2/rum/applications";

#[derive(Clone)]
pub struct RumApi {
    client: DatadogClient,
}

impl RumApi {
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn search_events(&self, search: &EventSearch) -> Result<Value> {
        self.client
            .post_search("/api/v2/rum/events/search", &search.body())
            .await
    }

    pub async fn aggregate_events(&self, aggregation: &EventAggregation) -> Result<Value> {
        self.client
            .post_search("/api/v2/rum/analytics/aggregate", &aggregation.body())
            .await
    }

    pub async fn list_applications(&self) -> Result<Value> {
        self.client.get(APPLICATIONS).await
    }

    pub async fn search_operations(&self, params: &QueryParams) -> Result<Value> {
        self.client
            .get_with_query("/api/v2/rum/operations/search", params)
            .await
    }

    pub async fn create_operation(&self, attributes: &Value) -> Result<Value> {
        let body = json_api_document("operations", None, attributes)?;
        self.client.post(OPERATIONS, &body).await
    }

    pub async fn update_operation(&self, operation_id: &str, attributes: &Value) -> Result<Value> {
        let body = json_api_document("operations", Some(operation_id), attributes)?;
        self.client
            .put(&endpoint(OPERATIONS, &[operation_id])?, &body)
            .await
    }

    pub async fn delete_operation(&self, operation_id: &str) -> Result<()> {
        self.client
            .delete(&endpoint(OPERATIONS, &[operation_id])?)
            .await
    }

    pub async fn list_metrics(&self) -> Result<Value> {
        self.client.get(METRICS).await
    }

    pub async fn get_metric(&self, metric_id: &str) -> Result<Value> {
        self.client.get(&endpoint(METRICS, &[metric_id])?).await
    }

    /// Creates a RUM-based metric; `metric_id` is the new metric's name.
    pub async fn create_metric(&self, metric_id: &str, attributes: &Value) -> Result<Value> {
        let body = json_api_document("rum_metrics", Some(metric_id), attributes)?;
        self.client.post(METRICS, &body).await
    }

    pub async fn update_metric(&self, metric_id: &str, attributes: &Value) -> Result<Value> {
        let body = json_api_document("rum_metrics", Some(metric_id), attributes)?;
        self.client
            .patch(&endpoint(METRICS, &[metric_id])?, &body)
            .await
    }

    pub async fn delete_metric(&self, metric_id: &str) -> Result<()> {
        self.client.delete(&endpoint(METRICS, &[metric_id])?).await
    }

    pub async fn list_retention_filters(&self, application_id: &str) -> Result<Value> {
        self.client
            .get(&retention_filters(application_id, None)?)
            .await
    }

    pub async fn create_retention_filter(
        &self,
        application_id: &str,
        attributes: &Value,
    ) -> Result<Value> {
        let body = json_api_document("retention_filters", None, attributes)?;
        self.client
            .post(&retention_filters(application_id, None)?, &body)
            .await
    }

    pub async fn update_retention_filter(
        &self,
        application_id: &str,
        filter_id: &str,
        attributes: &Value,
    ) -> Result<Value> {
        let body = json_api_document("retention_filters", Some(filter_id), attributes)?;
        self.client
            .patch(&retention_filters(application_id, Some(filter_id))?, &body)
            .await
    }

    pub async fn delete_retention_filter(
        &self,
        application_id: &str,
        filter_id: &str,
    ) -> Result<()> {
        self.client
            .delete(&retention_filters(application_id, Some(filter_id))?)
            .await
    }

    pub async fn reorder_retention_filters(
        &self,
        application_id: &str,
        filter_ids: &[String],
    ) -> Result<Value> {
        let body = json_api_references("retention_filters", filter_ids)?;
        let path = format!(
            "{}/relationships/retention_filters",
            endpoint(APPLICATIONS, &[application_id])?
        );
        self.client.patch(&path, &body).await
    }
}

fn retention_filters(application_id: &str, filter_id: Option<&str>) -> Result<String> {
    let base = format!(
        "{}/retention_filters",
        endpoint(APPLICATIONS, &[application_id])?
    );
    match filter_id {
        Some(filter_id) => endpoint(&base, &[filter_id]),
        None => Ok(base),
    }
}
