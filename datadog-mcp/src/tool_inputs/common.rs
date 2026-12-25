//! Input shapes shared by the event-search, aggregation, and JSON:API resource tools.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SearchOrder {
    #[default]
    NewestFirst,
    OldestFirst,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct EventSearchInput {
    #[schemars(
        description = "Search query in Datadog search syntax, e.g. service:web env:prod @http.status_code:>=500; defaults to *"
    )]
    pub query: Option<String>,
    #[schemars(
        description = "Start of the window: date math such as now-15m or now-1d, ISO-8601, or Unix milliseconds"
    )]
    pub from: Option<String>,
    #[schemars(description = "End of the window; defaults to now")]
    pub to: Option<String>,
    #[schemars(description = "Maximum records to return, 1–1000; default 25")]
    pub limit: Option<u32>,
    #[schemars(description = "next_cursor from a previous response to fetch the following page")]
    pub cursor: Option<String>,
    #[schemars(description = "Sort by timestamp; defaults to newest_first")]
    pub order: Option<SearchOrder>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct EventAggregateInput {
    #[schemars(description = "Search query selecting the events to aggregate; defaults to *")]
    pub query: Option<String>,
    #[schemars(
        description = "Start of the window: date math such as now-1h, ISO-8601, or Unix milliseconds"
    )]
    pub from: Option<String>,
    #[schemars(description = "End of the window; defaults to now")]
    pub to: Option<String>,
    #[schemars(
        description = "Aggregations; defaults to [{\"aggregation\":\"count\"}]. Example: [{\"aggregation\":\"pc95\",\"metric\":\"@duration\",\"type\":\"timeseries\",\"interval\":\"5m\"}]. aggregation is one of count, cardinality, sum, min, max, avg, median, pc75, pc90, pc95, pc98, pc99"
    )]
    pub compute: Option<Vec<Value>>,
    #[schemars(
        description = "Facets to group by, e.g. [{\"facet\":\"service\",\"limit\":10,\"sort\":{\"type\":\"measure\",\"aggregation\":\"count\",\"order\":\"desc\"}}]"
    )]
    pub group_by: Option<Vec<Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct IdInput {
    #[schemars(description = "Resource ID")]
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AttributesInput {
    #[schemars(
        description = "Resource attributes as a JSON object, exactly as Datadog's API documents them for this resource"
    )]
    pub attributes: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UpsertAttributesInput {
    #[schemars(description = "ID of the resource to update; omit to create a new one")]
    pub id: Option<String>,
    #[schemars(
        description = "Resource attributes as a JSON object, exactly as Datadog's API documents them for this resource"
    )]
    pub attributes: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UpdateAttributesInput {
    #[schemars(description = "ID of the resource to update")]
    pub id: String,
    #[schemars(
        description = "Resource attributes as a JSON object, exactly as Datadog's API documents them for this resource"
    )]
    pub attributes: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DefinitionInput {
    #[schemars(description = "Full request body as a JSON object, as Datadog's API documents it")]
    pub definition: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UpsertDefinitionInput {
    #[schemars(description = "ID (or index name) of the resource to replace; omit to create")]
    pub id: Option<String>,
    #[schemars(
        description = "Full resource definition as a JSON object; an update replaces the existing definition"
    )]
    pub definition: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct MoveInput {
    #[schemars(description = "ID (or index name) of the resource to move")]
    pub id: String,
    #[schemars(description = "New zero-based position in the evaluation order")]
    pub position: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ReorderInput {
    #[schemars(description = "Every resource ID, in the new evaluation order")]
    pub ids: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct NumberedPageInput {
    #[schemars(description = "Results per page")]
    pub page_size: Option<u32>,
    #[schemars(description = "Page number")]
    pub page_number: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct OffsetPageInput {
    #[schemars(description = "Maximum results to return")]
    pub limit: Option<u32>,
    #[schemars(description = "Number of results to skip")]
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UnixWindowInput {
    #[schemars(description = "Start time in Unix seconds (not milliseconds)")]
    pub from_timestamp: i64,
    #[schemars(description = "End time in Unix seconds (not milliseconds)")]
    pub to_timestamp: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct OptionalIdInput {
    #[schemars(description = "Resource ID to fetch; omit to list every resource")]
    pub id: Option<String>,
}
