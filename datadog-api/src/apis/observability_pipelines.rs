//! Observability Pipelines configuration.

use super::request::{endpoint, json_api_document, QueryParams};
use crate::{DatadogClient, Result};
use serde_json::Value;

const PIPELINES: &str = "/api/v2/obs-pipelines/pipelines";

#[derive(Clone)]
pub struct ObservabilityPipelinesApi {
    client: DatadogClient,
}

impl ObservabilityPipelinesApi {
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn list_pipelines(&self, params: &QueryParams) -> Result<Value> {
        self.client.get_with_query(PIPELINES, params).await
    }

    pub async fn get_pipeline(&self, pipeline_id: &str) -> Result<Value> {
        self.client.get(&endpoint(PIPELINES, &[pipeline_id])?).await
    }

    /// Checks a `{name, config}` definition without deploying it.
    pub async fn validate_pipeline(&self, attributes: &Value) -> Result<Value> {
        let body = json_api_document("pipelines", None, attributes)?;
        self.client
            .post_search("/api/v2/obs-pipelines/pipelines/validate", &body)
            .await
    }

    pub async fn create_pipeline(&self, attributes: &Value) -> Result<Value> {
        let body = json_api_document("pipelines", None, attributes)?;
        self.client.post(PIPELINES, &body).await
    }

    pub async fn update_pipeline(&self, pipeline_id: &str, attributes: &Value) -> Result<Value> {
        let body = json_api_document("pipelines", Some(pipeline_id), attributes)?;
        self.client
            .put(&endpoint(PIPELINES, &[pipeline_id])?, &body)
            .await
    }

    pub async fn delete_pipeline(&self, pipeline_id: &str) -> Result<()> {
        self.client
            .delete(&endpoint(PIPELINES, &[pipeline_id])?)
            .await
    }
}
