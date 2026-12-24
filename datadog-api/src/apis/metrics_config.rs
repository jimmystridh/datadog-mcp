//! Metric tag inventory, volumes, cardinality, tag configurations (Metrics without
//! Limits), and derived metrics.

use super::request::{endpoint, json_api_document, QueryParams};
use crate::{DatadogClient, Result};
use serde_json::Value;

const METRICS: &str = "/api/v2/metrics";
const DERIVED_METRICS: &str = "/api/v2/metrics/derived-metrics";

#[derive(Clone)]
pub struct MetricsConfigApi {
    client: DatadogClient,
}

impl MetricsConfigApi {
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn list_tags(&self, metric_name: &str, params: &QueryParams) -> Result<Value> {
        self.client
            .get_with_query(&metric_path(metric_name, "all-tags")?, params)
            .await
    }

    pub async fn get_volumes(&self, metric_name: &str, params: &QueryParams) -> Result<Value> {
        self.client
            .get_with_query(&metric_path(metric_name, "volumes")?, params)
            .await
    }

    pub async fn get_tag_cardinalities(&self, metric_name: &str) -> Result<Value> {
        self.client
            .get(&metric_path(metric_name, "tag-cardinalities")?)
            .await
    }

    pub async fn estimate_output_series(
        &self,
        metric_name: &str,
        params: &QueryParams,
    ) -> Result<Value> {
        self.client
            .get_with_query(&metric_path(metric_name, "estimate")?, params)
            .await
    }

    pub async fn get_tag_configuration(&self, metric_name: &str) -> Result<Value> {
        self.client.get(&metric_path(metric_name, "tags")?).await
    }

    pub async fn create_tag_configuration(
        &self,
        metric_name: &str,
        attributes: &Value,
    ) -> Result<Value> {
        let body = json_api_document("manage_tags", Some(metric_name), attributes)?;
        self.client
            .post(&metric_path(metric_name, "tags")?, &body)
            .await
    }

    pub async fn update_tag_configuration(
        &self,
        metric_name: &str,
        attributes: &Value,
    ) -> Result<Value> {
        let body = json_api_document("manage_tags", Some(metric_name), attributes)?;
        self.client
            .patch(&metric_path(metric_name, "tags")?, &body)
            .await
    }

    pub async fn delete_tag_configuration(&self, metric_name: &str) -> Result<()> {
        self.client.delete(&metric_path(metric_name, "tags")?).await
    }

    pub async fn get_derived_metric(&self, metric_name: &str) -> Result<Value> {
        self.client
            .get(&endpoint(DERIVED_METRICS, &[metric_name])?)
            .await
    }

    pub async fn create_derived_metric(
        &self,
        metric_name: &str,
        attributes: &Value,
    ) -> Result<Value> {
        let body = json_api_document("derived_metrics", Some(metric_name), attributes)?;
        self.client.post(DERIVED_METRICS, &body).await
    }

    pub async fn update_derived_metric(
        &self,
        metric_name: &str,
        attributes: &Value,
    ) -> Result<Value> {
        let body = json_api_document("derived_metrics", Some(metric_name), attributes)?;
        self.client
            .put(&endpoint(DERIVED_METRICS, &[metric_name])?, &body)
            .await
    }

    pub async fn delete_derived_metric(&self, metric_name: &str) -> Result<()> {
        self.client
            .delete(&endpoint(DERIVED_METRICS, &[metric_name])?)
            .await
    }
}

fn metric_path(metric_name: &str, resource: &str) -> Result<String> {
    Ok(format!("{}/{resource}", endpoint(METRICS, &[metric_name])?))
}
