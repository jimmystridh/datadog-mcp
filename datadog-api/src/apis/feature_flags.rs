//! Feature flags, environments, and per-environment allocations.

use super::request::{endpoint, json_api_document, require_object, QueryParams};
use crate::{DatadogClient, Result};
use serde_json::{json, Value};

const FLAGS: &str = "/api/v2/feature-flags";

#[derive(Clone)]
pub struct FeatureFlagsApi {
    client: DatadogClient,
}

impl FeatureFlagsApi {
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn list_flags(&self, params: &QueryParams) -> Result<Value> {
        self.client.get_with_query(FLAGS, params).await
    }

    pub async fn get_flag(&self, flag_id: &str) -> Result<Value> {
        self.client.get(&endpoint(FLAGS, &[flag_id])?).await
    }

    pub async fn create_flag(&self, attributes: &Value) -> Result<Value> {
        let body = json_api_document("feature-flags", None, attributes)?;
        self.client.post(FLAGS, &body).await
    }

    pub async fn list_environments(&self, params: &QueryParams) -> Result<Value> {
        self.client
            .get_with_query("/api/v2/feature-flags/environments", params)
            .await
    }

    /// Replaces a flag's allocations in one environment.
    pub async fn update_allocations(
        &self,
        flag_id: &str,
        environment_id: &str,
        allocations: &[Value],
    ) -> Result<Value> {
        let mut data = Vec::with_capacity(allocations.len());
        for allocation in allocations {
            require_object(allocation, "allocation")?;
            data.push(json!({ "type": "allocations", "attributes": allocation }));
        }
        self.client
            .put(
                &format!("{}/allocations", flag_environment(flag_id, environment_id)?),
                &json!({ "data": data }),
            )
            .await
    }

    pub async fn set_environment_enabled(
        &self,
        flag_id: &str,
        environment_id: &str,
        enabled: bool,
    ) -> Result<Value> {
        let action = if enabled { "enable" } else { "disable" };
        self.client
            .post(
                &format!("{}/{action}", flag_environment(flag_id, environment_id)?),
                &json!({}),
            )
            .await
    }
}

fn flag_environment(flag_id: &str, environment_id: &str) -> Result<String> {
    let flag = endpoint(FLAGS, &[flag_id])?;
    endpoint(&format!("{flag}/environments"), &[environment_id])
}
