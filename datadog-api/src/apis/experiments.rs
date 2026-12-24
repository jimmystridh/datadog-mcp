//! Experiments: lifecycle, results, and diagnostics.

use super::request::{endpoint, json_api_document, QueryParams};
use crate::{DatadogClient, Result};
use serde_json::{json, Value};

const EXPERIMENTS: &str = "/api/v2/experiments";

#[derive(Clone)]
pub struct ExperimentsApi {
    client: DatadogClient,
}

impl ExperimentsApi {
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn list_experiments(&self, params: &QueryParams) -> Result<Value> {
        self.client.get_with_query(EXPERIMENTS, params).await
    }

    pub async fn get_experiment(&self, experiment_id: &str) -> Result<Value> {
        self.client
            .get(&endpoint(EXPERIMENTS, &[experiment_id])?)
            .await
    }

    pub async fn get_results(&self, experiment_id: &str) -> Result<Value> {
        self.client
            .get(&experiment_path(experiment_id, "results")?)
            .await
    }

    pub async fn get_diagnostics(&self, experiment_id: &str) -> Result<Value> {
        self.client
            .get(&experiment_path(experiment_id, "diagnostics")?)
            .await
    }

    pub async fn create_experiment(&self, attributes: &Value) -> Result<Value> {
        let body = json_api_document("experiments", None, attributes)?;
        self.client.post(EXPERIMENTS, &body).await
    }

    pub async fn start(&self, experiment_id: &str) -> Result<Value> {
        let body = json!({"data": {"id": experiment_id, "type": "start-experiment-request"}});
        self.client
            .post(&experiment_path(experiment_id, "start")?, &body)
            .await
    }

    pub async fn conclude(&self, experiment_id: &str, winning_variant: &str) -> Result<Value> {
        let body = json!({"data": {
            "id": experiment_id, "type": "conclude-experiment-request",
            "attributes": { "decision_variant_key": winning_variant },
        }});
        self.client
            .post(&experiment_path(experiment_id, "conclude")?, &body)
            .await
    }

    pub async fn cancel(&self, experiment_id: &str, reason: &str) -> Result<Value> {
        let body = json!({"data": {
            "id": experiment_id, "type": "cancel-experiment-request",
            "attributes": { "reason": reason },
        }});
        self.client
            .post(&experiment_path(experiment_id, "cancel")?, &body)
            .await
    }
}

fn experiment_path(experiment_id: &str, action: &str) -> Result<String> {
    Ok(format!(
        "{}/{action}",
        endpoint(EXPERIMENTS, &[experiment_id])?
    ))
}
