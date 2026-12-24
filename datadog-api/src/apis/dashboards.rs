use super::request::endpoint;
use crate::{client::DatadogClient, models::DashboardListResponse, DashboardDocument, Result};

/// API client for Datadog dashboards endpoints.
pub struct DashboardsApi {
    client: DatadogClient,
}

impl DashboardsApi {
    /// Creates a new dashboards API client.
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn list_dashboards(&self) -> Result<DashboardListResponse> {
        self.client.get("/api/v1/dashboard").await
    }

    pub async fn get_dashboard(&self, dashboard_id: &str) -> Result<DashboardDocument> {
        self.client
            .get(&endpoint("/api/v1/dashboard", &[dashboard_id])?)
            .await
    }

    pub async fn create_dashboard(
        &self,
        dashboard: &DashboardDocument,
    ) -> Result<DashboardDocument> {
        self.client.post("/api/v1/dashboard", dashboard).await
    }

    pub async fn update_dashboard(
        &self,
        dashboard_id: &str,
        dashboard: &DashboardDocument,
    ) -> Result<DashboardDocument> {
        self.client
            .put(&endpoint("/api/v1/dashboard", &[dashboard_id])?, dashboard)
            .await
    }

    pub async fn delete_dashboard(&self, dashboard_id: &str) -> Result<()> {
        self.client
            .delete(&endpoint("/api/v1/dashboard", &[dashboard_id])?)
            .await
    }
}
