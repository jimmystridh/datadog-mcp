use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct MetricNameInput {
    #[schemars(description = "Metric name, e.g. trace.http.request.hits")]
    pub metric_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct MetricTagsInput {
    #[schemars(description = "Metric name")]
    pub metric_name: String,
    #[schemars(description = "Look-back window in seconds; Datadog defaults to 4 hours")]
    pub window_seconds: Option<u64>,
    #[schemars(description = "Include values for each tag key")]
    pub include_tag_values: Option<bool>,
    #[schemars(description = "Only consider series matching these tags, e.g. env:prod")]
    pub filter_tags: Option<String>,
    #[schemars(description = "Maximum tag keys to return")]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct MetricVolumeInput {
    #[schemars(description = "Metric name")]
    pub metric_name: String,
    #[schemars(description = "Look-back window in seconds")]
    pub window_seconds: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct EstimateMetricCardinalityInput {
    #[schemars(description = "Metric name")]
    pub metric_name: String,
    #[schemars(
        description = "Tag keys a proposed configuration would keep (or exclude), e.g. [\"env\",\"service\"]"
    )]
    pub groups: Option<Vec<String>>,
    #[schemars(description = "Treat groups as tags to exclude instead of tags to keep")]
    pub exclude_tags_mode: Option<bool>,
    #[schemars(description = "Hours ago the estimate window starts")]
    pub hours_ago: Option<u32>,
    #[schemars(description = "Number of aggregations the configuration keeps (1–9)")]
    pub num_aggregations: Option<u32>,
    #[schemars(description = "Estimate a distribution metric with percentiles enabled")]
    pub pct: Option<bool>,
    #[schemars(description = "Length of the estimate window in hours")]
    pub timespan_hours: Option<u32>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TagConfigurationAction {
    Create,
    Update,
    Delete,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ManageMetricTagsInput {
    #[schemars(description = "Metric name")]
    pub metric_name: String,
    pub action: TagConfigurationAction,
    #[schemars(
        description = "For create and update: {tags: [...], metric_type, include_percentiles, aggregations, exclude_tags_mode}. Preview the effect with estimate_metric_cardinality first"
    )]
    pub attributes: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DerivedMetricInput {
    #[schemars(description = "Derived metric name")]
    pub metric_name: String,
    #[schemars(
        description = "Derived metric attributes: formula and the queries it references, as Datadog's derived-metrics API documents them"
    )]
    pub attributes: Value,
}
