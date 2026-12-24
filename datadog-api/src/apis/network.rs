//! Network Device Monitoring and Cloud Network Monitoring aggregates.

use super::request::{endpoint, QueryParams};
use crate::{DatadogClient, Result};
use serde_json::Value;

/// Which Cloud Network Monitoring aggregate to query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkAggregate {
    Connections,
    Dns,
}

#[derive(Clone)]
pub struct NetworkApi {
    client: DatadogClient,
}

impl NetworkApi {
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn list_devices(&self, params: &QueryParams) -> Result<Value> {
        self.client
            .get_with_query("/api/v2/ndm/devices", params)
            .await
    }

    pub async fn get_device(&self, device_id: &str) -> Result<Value> {
        self.client
            .get(&endpoint("/api/v2/ndm/devices", &[device_id])?)
            .await
    }

    pub async fn list_interfaces(&self, params: &QueryParams) -> Result<Value> {
        self.client
            .get_with_query("/api/v2/ndm/interfaces", params)
            .await
    }

    pub async fn aggregate(&self, kind: NetworkAggregate, params: &QueryParams) -> Result<Value> {
        let path = match kind {
            NetworkAggregate::Connections => "/api/v2/network/connections/aggregate",
            NetworkAggregate::Dns => "/api/v2/network/dns/aggregate",
        };
        self.client.get_with_query(path, params).await
    }
}
