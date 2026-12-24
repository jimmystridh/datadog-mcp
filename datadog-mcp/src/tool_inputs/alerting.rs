use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SearchMonitorGroupsInput {
    #[schemars(
        description = "Monitor group search query, e.g. status:alert tag:env:prod or a monitor name; empty matches every group"
    )]
    pub query: Option<String>,
    #[schemars(description = "Zero-based page number")]
    pub page: Option<u32>,
    #[schemars(description = "Groups per page, up to 100; default 30")]
    pub per_page: Option<u32>,
    #[schemars(
        description = "Comma-separated sort fields with direction, e.g. status,desc or name,asc"
    )]
    pub sort: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SearchSlosInput {
    #[schemars(
        description = "SLO search query, e.g. service:checkout team:payments or free text matching names"
    )]
    pub query: Option<String>,
    #[schemars(description = "SLOs per page; default 10")]
    pub page_size: Option<u32>,
    #[schemars(description = "Zero-based page number")]
    pub page_number: Option<u32>,
}
