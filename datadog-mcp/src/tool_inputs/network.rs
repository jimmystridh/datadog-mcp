use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SearchNdmDevicesInput {
    #[schemars(description = "Only devices with this tag, e.g. device_vendor:cisco")]
    pub tag: Option<String>,
    #[schemars(description = "Sort field, e.g. name or status")]
    pub sort: Option<String>,
    #[schemars(description = "Devices per page")]
    pub page_size: Option<u32>,
    #[schemars(description = "Zero-based page number")]
    pub page_number: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SearchNdmInterfacesInput {
    #[schemars(description = "Network device ID, e.g. default:10.0.0.1")]
    pub device_id: String,
    #[schemars(description = "Include interface IP addresses")]
    pub include_ip_addresses: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct NetworkAggregateInput {
    #[schemars(description = "Start Unix timestamp in seconds; defaults to 15 minutes before to")]
    pub from: Option<i64>,
    #[schemars(description = "End Unix timestamp in seconds; defaults to now")]
    pub to: Option<i64>,
    #[schemars(
        description = "Comma-separated grouping tags, e.g. client_service,server_service (connections) or network.dns_query (DNS)"
    )]
    pub group_by: Option<String>,
    #[schemars(description = "Comma-separated tags to filter by, e.g. env:prod")]
    pub tags: Option<String>,
    #[schemars(description = "Additional search query")]
    pub query: Option<String>,
    #[schemars(description = "Maximum aggregated rows to return")]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RunDdsqlQueryInput {
    #[schemars(
        description = "DDSQL query, e.g. SELECT service, count(*) FROM spans WHERE env = 'prod' GROUP BY service"
    )]
    pub query: String,
    #[schemars(description = "Start of the queried time window in Unix seconds")]
    pub from_timestamp: i64,
    #[schemars(description = "End of the queried time window in Unix seconds")]
    pub to_timestamp: i64,
    #[schemars(description = "Maximum rows to return")]
    pub row_limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct FetchDdsqlQueryInput {
    #[schemars(description = "query_id from a run_ddsql_query response that was still running")]
    pub query_id: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProductAnalyticsShape {
    Scalar,
    Timeseries,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct QueryProductAnalyticsInput {
    #[schemars(description = "scalar for one value per group, timeseries for values over time")]
    pub shape: ProductAnalyticsShape,
    #[schemars(
        description = "Product Analytics formula query object (data source, search, compute, group_by) as Datadog's analytics API documents it"
    )]
    pub query: Value,
    #[schemars(description = "Start time in Unix seconds")]
    pub from_timestamp: i64,
    #[schemars(description = "End time in Unix seconds")]
    pub to_timestamp: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SearchCostRecommendationsInput {
    #[schemars(
        description = "Recommendation filter, e.g. @resource_type:aws_ec2_instance @recommendation_type:downsize"
    )]
    pub filter: Option<String>,
    #[schemars(description = "Recommendations per page")]
    pub page_size: Option<u32>,
    #[schemars(description = "Page token from a previous response")]
    pub page_token: Option<String>,
}
