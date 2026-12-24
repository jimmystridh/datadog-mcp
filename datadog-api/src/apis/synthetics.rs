use super::request::endpoint;
use crate::{
    client::DatadogClient,
    models::{
        SyntheticsDeleteTestsRequest, SyntheticsDeleteTestsResponse, SyntheticsLocationsResponse,
        SyntheticsTestCreateRequest, SyntheticsTestResponse, SyntheticsTestsResponse,
        SyntheticsTriggerRequest, SyntheticsTriggerResponse, SyntheticsTriggerTest,
    },
    Error, Result, SyntheticsTestDocument,
};

/// API client for Datadog synthetics endpoints.
pub struct SyntheticsApi {
    client: DatadogClient,
}

impl SyntheticsApi {
    /// Creates a new API client.
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn list_tests(&self) -> Result<SyntheticsTestsResponse> {
        self.client.get("/api/v1/synthetics/tests").await
    }

    pub async fn get_test(&self, public_id: &str) -> Result<SyntheticsTestDocument> {
        self.client
            .get(&endpoint("/api/v1/synthetics/tests", &[public_id])?)
            .await
    }

    pub async fn list_locations(&self) -> Result<SyntheticsLocationsResponse> {
        self.client.get("/api/v1/synthetics/locations").await
    }

    pub async fn create_test(
        &self,
        request: &SyntheticsTestCreateRequest,
    ) -> Result<SyntheticsTestResponse> {
        self.client
            .post("/api/v1/synthetics/tests/api", request)
            .await
    }

    /// Updates a test through the endpoint of its `type`: `api`, `browser` or `mobile`.
    pub async fn update_test(
        &self,
        public_id: &str,
        request: &SyntheticsTestDocument,
    ) -> Result<SyntheticsTestDocument> {
        let test_type = request
            .test_type()
            .filter(|test_type| matches!(*test_type, "api" | "browser" | "mobile"))
            .ok_or_else(|| {
                Error::ConfigError(
                    "only a Synthetics test of type api, browser or mobile can be updated".into(),
                )
            })?;
        self.client
            .put(
                &endpoint("/api/v1/synthetics/tests", &[test_type, public_id])?,
                request,
            )
            .await
    }

    pub async fn trigger_tests(&self, test_ids: Vec<String>) -> Result<SyntheticsTriggerResponse> {
        let request = SyntheticsTriggerRequest {
            tests: test_ids
                .into_iter()
                .map(|id| SyntheticsTriggerTest { public_id: id })
                .collect(),
        };

        self.client
            .post("/api/v1/synthetics/tests/trigger", &request)
            .await
    }

    pub async fn delete_tests(
        &self,
        request: &SyntheticsDeleteTestsRequest,
    ) -> Result<SyntheticsDeleteTestsResponse> {
        self.client
            .post("/api/v1/synthetics/tests/delete", request)
            .await
    }
}
