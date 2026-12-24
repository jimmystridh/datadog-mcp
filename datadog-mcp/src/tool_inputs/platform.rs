use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SearchIncidentsInput {
    #[schemars(
        description = "Incident search query, e.g. state:(active OR stable) severity:(SEV-1 OR SEV-2) or a free-text title match"
    )]
    pub query: String,
    #[schemars(description = "Return newest incidents first (default true)")]
    pub newest_first: Option<bool>,
    #[schemars(description = "Results per page; default 10")]
    pub page_size: Option<u32>,
    #[schemars(description = "Number of incidents to skip")]
    pub page_offset: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SearchHostsInput {
    #[schemars(
        description = "Filter hosts by name, alias, or tag, e.g. env:prod or web-01; empty lists all hosts"
    )]
    pub filter: Option<String>,
    #[schemars(description = "Sort field, e.g. cpu, iowait, load, apps, name, status")]
    pub sort_field: Option<String>,
    #[schemars(description = "Sort direction: asc or desc")]
    pub sort_dir: Option<String>,
    #[schemars(description = "Index of the first host to return")]
    pub start: Option<u32>,
    #[schemars(description = "Maximum hosts to return, up to 1000; default 100")]
    pub count: Option<u32>,
    #[schemars(description = "Only hosts reporting since this Unix timestamp (seconds)")]
    pub from: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SearchProcessesInput {
    #[schemars(description = "Process command-line substring to search for")]
    pub search: Option<String>,
    #[schemars(description = "Comma-separated tags to filter by, e.g. host:web-01,env:prod")]
    pub tags: Option<String>,
    #[schemars(
        description = "Start Unix timestamp in seconds; defaults to 15 minutes before to (data is kept 36 hours)"
    )]
    pub from: Option<i64>,
    #[schemars(description = "End Unix timestamp in seconds; defaults to now")]
    pub to: Option<i64>,
    #[schemars(description = "Maximum processes to return, up to 10000; default 1000")]
    pub limit: Option<u32>,
    #[schemars(description = "next_cursor from a previous response")]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SearchCatalogEntitiesInput {
    #[schemars(description = "Filter by entity name")]
    pub name: Option<String>,
    #[schemars(
        description = "Filter by kind: service, datastore, queue, system, api, or a custom kind"
    )]
    pub kind: Option<String>,
    #[schemars(description = "Filter by owning team handle")]
    pub owner: Option<String>,
    #[schemars(description = "Filter by entity reference, e.g. service:checkout")]
    pub reference: Option<String>,
    #[schemars(
        description = "Comma-separated related data to include: schema, raw_schema, oncall, incident, relation"
    )]
    pub include: Option<String>,
    #[schemars(description = "Maximum entities to return; default 100")]
    pub limit: Option<u32>,
    #[schemars(description = "Number of entities to skip")]
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SearchUsersInput {
    #[schemars(description = "Match users by email, name, or handle substring")]
    pub filter: Option<String>,
    #[schemars(description = "Filter by status: Active, Pending, or Disabled (comma-separated)")]
    pub status: Option<String>,
    #[schemars(description = "Results per page; default 10")]
    pub page_size: Option<u32>,
    #[schemars(description = "Zero-based page number")]
    pub page_number: Option<u32>,
}
