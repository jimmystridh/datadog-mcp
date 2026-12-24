//! Workflow Automation workflows and their executions.

use super::request::{endpoint, json_api_document, require_object, QueryParams};
use crate::{DatadogClient, Result};
use serde_json::{json, Value};

const WORKFLOWS: &str = "/api/v2/workflows";

#[derive(Clone)]
pub struct WorkflowsApi {
    client: DatadogClient,
}

impl WorkflowsApi {
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn list_workflows(&self, params: &QueryParams) -> Result<Value> {
        self.client.get_with_query(WORKFLOWS, params).await
    }

    pub async fn get_workflow(&self, workflow_id: &str) -> Result<Value> {
        self.client.get(&endpoint(WORKFLOWS, &[workflow_id])?).await
    }

    pub async fn create_workflow(&self, attributes: &Value) -> Result<Value> {
        let body = json_api_document("workflows", None, attributes)?;
        self.client.post(WORKFLOWS, &body).await
    }

    pub async fn update_workflow(&self, workflow_id: &str, attributes: &Value) -> Result<Value> {
        let body = json_api_document("workflows", Some(workflow_id), attributes)?;
        self.client
            .patch(&endpoint(WORKFLOWS, &[workflow_id])?, &body)
            .await
    }

    pub async fn delete_workflow(&self, workflow_id: &str) -> Result<()> {
        self.client
            .delete(&endpoint(WORKFLOWS, &[workflow_id])?)
            .await
    }

    pub async fn execute_workflow(&self, workflow_id: &str, payload: &Value) -> Result<Value> {
        require_object(payload, "workflow payload")?;
        self.client
            .post(
                &instances(workflow_id, None)?,
                &json!({ "meta": { "payload": payload } }),
            )
            .await
    }

    pub async fn list_instances(&self, workflow_id: &str, params: &QueryParams) -> Result<Value> {
        self.client
            .get_with_query(&instances(workflow_id, None)?, params)
            .await
    }

    pub async fn get_instance(&self, workflow_id: &str, instance_id: &str) -> Result<Value> {
        self.client
            .get(&instances(workflow_id, Some(instance_id))?)
            .await
    }

    pub async fn cancel_instance(&self, workflow_id: &str, instance_id: &str) -> Result<Value> {
        self.client
            .put(
                &format!("{}/cancel", instances(workflow_id, Some(instance_id))?),
                &json!({}),
            )
            .await
    }
}

fn instances(workflow_id: &str, instance_id: Option<&str>) -> Result<String> {
    let base = format!("{}/instances", endpoint(WORKFLOWS, &[workflow_id])?);
    match instance_id {
        Some(instance_id) => endpoint(&base, &[instance_id]),
        None => Ok(base),
    }
}
