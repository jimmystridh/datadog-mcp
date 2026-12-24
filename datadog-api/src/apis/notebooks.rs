use super::request::{endpoint, json_api_document, QueryParams};
use crate::{client::DatadogClient, models::NotebooksResponse, Result};
use serde_json::Value;

const NOTEBOOKS: &str = "/api/v1/notebooks";

/// API client for Datadog notebooks endpoints.
pub struct NotebooksApi {
    client: DatadogClient,
}

impl NotebooksApi {
    /// Creates a new API client.
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn list_notebooks(&self) -> Result<NotebooksResponse> {
        self.client.get(NOTEBOOKS).await
    }

    pub async fn search_notebooks(&self, params: &QueryParams) -> Result<Value> {
        self.client.get_with_query(NOTEBOOKS, params).await
    }

    pub async fn get_notebook(&self, notebook_id: &str) -> Result<Value> {
        self.client.get(&endpoint(NOTEBOOKS, &[notebook_id])?).await
    }

    pub async fn create_notebook(&self, attributes: &Value) -> Result<Value> {
        let body = json_api_document("notebooks", None, attributes)?;
        self.client.post(NOTEBOOKS, &body).await
    }

    pub async fn update_notebook(&self, notebook_id: &str, attributes: &Value) -> Result<Value> {
        let body = json_api_document("notebooks", None, attributes)?;
        self.client
            .put(&endpoint(NOTEBOOKS, &[notebook_id])?, &body)
            .await
    }

    pub async fn delete_notebook(&self, notebook_id: &str) -> Result<()> {
        self.client
            .delete(&endpoint(NOTEBOOKS, &[notebook_id])?)
            .await
    }
}
