use crate::{
    client::DatadogClient,
    models::{Monitor, MonitorCreateRequest, MonitorSearchResponse, MonitorUpdateRequest},
    Result,
};
use serde::Serialize;
use std::collections::BTreeMap;

const LEGACY_BULK_RESOLVE_ENDPOINT: &str = "/monitor/bulk_resolve";

#[derive(Serialize)]
struct ResolveMonitorGroupsRequest {
    resolve: Vec<BTreeMap<String, String>>,
}

/// Optional detail filters for retrieving a monitor.
#[derive(Debug, Default, Serialize)]
pub struct GetMonitorOptions<'a> {
    /// Comma-separated Datadog group states such as `all` or `alert,no data`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_states: Option<&'a str>,
    /// Whether active matching downtimes should be included in the response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_downtimes: Option<bool>,
}

/// API client for Datadog monitors endpoints.
pub struct MonitorsApi {
    client: DatadogClient,
}

impl MonitorsApi {
    /// Creates a new monitors API client.
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn list_monitors(&self) -> Result<Vec<Monitor>> {
        self.client.get("/api/v1/monitor").await
    }

    pub async fn list_monitors_with_page_size(&self, page_size: i32) -> Result<Vec<Monitor>> {
        #[derive(Serialize)]
        struct QueryParams {
            page_size: i32,
        }

        let params = QueryParams { page_size };

        self.client.get_with_query("/api/v1/monitor", &params).await
    }

    pub async fn search_monitors(
        &self,
        query: &str,
        page: Option<i64>,
        per_page: Option<i64>,
        sort: Option<&str>,
    ) -> Result<MonitorSearchResponse> {
        #[derive(Serialize)]
        struct QueryParams<'a> {
            query: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            page: Option<i64>,
            #[serde(skip_serializing_if = "Option::is_none")]
            per_page: Option<i64>,
            #[serde(skip_serializing_if = "Option::is_none")]
            sort: Option<&'a str>,
        }

        let params = QueryParams {
            query,
            page,
            per_page,
            sort,
        };

        self.client
            .get_with_query("/api/v1/monitor/search", &params)
            .await
    }

    pub async fn get_monitor(&self, monitor_id: i64) -> Result<Monitor> {
        let endpoint = format!("/api/v1/monitor/{}", monitor_id);
        self.client.get(&endpoint).await
    }

    /// Gets a monitor with optional group-state and downtime details.
    pub async fn get_monitor_with_options(
        &self,
        monitor_id: i64,
        options: &GetMonitorOptions<'_>,
    ) -> Result<Monitor> {
        let endpoint = format!("/api/v1/monitor/{}", monitor_id);
        self.client.get_with_query(&endpoint, options).await
    }

    pub async fn create_monitor(&self, monitor: &MonitorCreateRequest) -> Result<Monitor> {
        self.client.post("/api/v1/monitor", monitor).await
    }

    pub async fn update_monitor(
        &self,
        monitor_id: i64,
        update: &MonitorUpdateRequest,
    ) -> Result<Monitor> {
        self.update_monitor_clearing(monitor_id, update, &[]).await
    }

    /// Updates a monitor like [`Self::update_monitor`], then removes each dotted option path
    /// (for example `thresholds.warning`) from the merged options. A null in `update` keeps the
    /// current setting, so removal has to be requested explicitly.
    pub async fn update_monitor_clearing(
        &self,
        monitor_id: i64,
        update: &MonitorUpdateRequest,
        clear_options: &[String],
    ) -> Result<Monitor> {
        let endpoint = format!("/api/v1/monitor/{}", monitor_id);
        let mut body = serde_json::to_value(update)?;
        body.as_object_mut()
            .expect("monitor update is an object")
            .retain(|_, value| !value.is_null());
        if body.get("options").is_some() || !clear_options.is_empty() {
            let patch = body
                .get("options")
                .cloned()
                .unwrap_or_else(|| serde_json::json!({}));
            let current: serde_json::Value = self.client.get(&endpoint).await?;
            let mut options = current
                .get("options")
                .cloned()
                .filter(serde_json::Value::is_object)
                .ok_or_else(|| {
                    crate::Error::InvalidResponse("Monitor response is missing options".into())
                })?;
            merge_monitor_options(&mut options, &patch, false);
            for path in clear_options {
                remove_option_path(&mut options, path);
            }
            body["options"] = options;
        }
        self.client.put(&endpoint, &body).await
    }

    /// Resolves one exact monitor group through Datadog's legacy, undocumented endpoint.
    ///
    /// This operation is not part of Datadog's current public OpenAPI contract and may change
    /// without notice. Prefer it only for groups whose triggering source has stopped reporting.
    pub async fn resolve_monitor_group(
        &self,
        monitor_id: i64,
        group_name: &str,
    ) -> Result<Vec<Monitor>> {
        let group = BTreeMap::from([(monitor_id.to_string(), group_name.to_string())]);
        let request = ResolveMonitorGroupsRequest {
            resolve: vec![group],
        };

        self.client
            .post(LEGACY_BULK_RESOLVE_ENDPOINT, &request)
            .await
    }

    pub async fn delete_monitor(&self, monitor_id: i64) -> Result<()> {
        let endpoint = format!("/api/v1/monitor/{}", monitor_id);
        self.client.delete(&endpoint).await
    }
}

/// Merges `patch` into `current`. A null keeps the current setting, except in `silenced`, where
/// it is a mute without an end.
fn merge_monitor_options(
    current: &mut serde_json::Value,
    patch: &serde_json::Value,
    null_is_a_value: bool,
) {
    if let (Some(current), Some(patch)) = (current.as_object_mut(), patch.as_object()) {
        for (key, value) in patch {
            if value.is_null() && !null_is_a_value {
                continue;
            }
            if value.is_object() {
                let target = current
                    .entry(key.clone())
                    .or_insert_with(|| serde_json::json!({}));
                if !target.is_object() {
                    *target = serde_json::json!({});
                }
                merge_monitor_options(target, value, key == "silenced");
            } else {
                current.insert(key.clone(), value.clone());
            }
        }
    }
}

fn remove_option_path(options: &mut serde_json::Value, path: &str) {
    let mut segments = path.split('.').peekable();
    let mut node = options;
    while let Some(segment) = segments.next() {
        let Some(object) = node.as_object_mut() else {
            return;
        };
        if segments.peek().is_none() {
            object.remove(segment);
            return;
        }
        let Some(child) = object.get_mut(segment) else {
            return;
        };
        node = child;
    }
}
