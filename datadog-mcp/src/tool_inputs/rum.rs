use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SearchRumOperationsInput {
    #[schemars(description = "Match operation names containing this text")]
    pub query: Option<String>,
    #[schemars(description = "Only operations of this RUM application ID")]
    pub application_id: Option<String>,
    #[schemars(description = "Only operations owned by this team")]
    pub team: Option<String>,
    #[schemars(description = "Maximum operations to return")]
    pub limit: Option<u32>,
    #[schemars(description = "Number of operations to skip")]
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UpsertRumMetricInput {
    #[schemars(description = "Metric name; created when it does not exist yet, otherwise updated")]
    pub metric_id: String,
    #[schemars(
        description = "Metric attributes: {event_type: session|view|action|error|resource|long_task|vital, compute: {aggregation_type: count|distribution, path}, filter: {query}, group_by: [{path, tag_name}], uniqueness}"
    )]
    pub attributes: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RumApplicationInput {
    #[schemars(description = "RUM application ID (from search_rum_applications)")]
    pub application_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UpsertRumRetentionFilterInput {
    #[schemars(description = "RUM application ID")]
    pub application_id: String,
    #[schemars(description = "Retention filter ID to update; omit to create")]
    pub filter_id: Option<String>,
    #[schemars(
        description = "Filter attributes: {name, event_type: session|view|action|error|resource|long_task|vital, query, sample_rate (0–100), enabled}"
    )]
    pub attributes: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RumRetentionFilterInput {
    #[schemars(description = "RUM application ID")]
    pub application_id: String,
    #[schemars(description = "Retention filter ID")]
    pub filter_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ReorderRumRetentionFiltersInput {
    #[schemars(description = "RUM application ID")]
    pub application_id: String,
    #[schemars(description = "Every retention filter ID of the application, in the new order")]
    pub filter_ids: Vec<String>,
}
