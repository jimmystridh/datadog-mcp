//! Cross-product lookups: v2 events, incidents, hosts, processes, the software catalog,
//! users, and Audit Trail.

use super::request::{endpoint, EventSearch, QueryParams};
use crate::{DatadogClient, Result};
use serde_json::Value;

#[derive(Clone)]
pub struct PlatformApi {
    client: DatadogClient,
}

impl PlatformApi {
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn search_events(&self, search: &EventSearch) -> Result<Value> {
        self.client
            .post_search("/api/v2/events/search", &search.body())
            .await
    }

    pub async fn get_incident(&self, incident_id: &str) -> Result<Value> {
        self.client
            .get(&endpoint("/api/v2/incidents", &[incident_id])?)
            .await
    }

    pub async fn search_incidents(&self, params: &QueryParams) -> Result<Value> {
        self.client
            .get_with_query("/api/v2/incidents/search", params)
            .await
    }

    pub async fn search_hosts(&self, params: &QueryParams) -> Result<Value> {
        self.client.get_with_query("/api/v1/hosts", params).await
    }

    pub async fn search_processes(&self, params: &QueryParams) -> Result<Value> {
        self.client
            .get_with_query("/api/v2/processes", params)
            .await
    }

    pub async fn list_catalog_entities(&self, params: &QueryParams) -> Result<Value> {
        self.client
            .get_with_query("/api/v2/catalog/entity", params)
            .await
    }

    pub async fn search_users(&self, params: &QueryParams) -> Result<Value> {
        self.client.get_with_query("/api/v2/users", params).await
    }

    pub async fn search_audit_events(&self, search: &EventSearch) -> Result<Value> {
        self.client
            .post_search("/api/v2/audit/events/search", &search.body())
            .await
    }
}
