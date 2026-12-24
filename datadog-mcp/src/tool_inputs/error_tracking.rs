use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorTrackingTrack {
    Trace,
    Logs,
    Rum,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorTrackingPersona {
    All,
    Browser,
    Mobile,
    Backend,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorTrackingOrder {
    TotalCount,
    FirstSeen,
    ImpactedSessions,
    Priority,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorTrackingState {
    Open,
    Acknowledged,
    Resolved,
    Ignored,
    Excluded,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SearchErrorTrackingIssuesInput {
    #[schemars(
        description = "Error search query, e.g. service:checkout env:prod @error.type:TimeoutError; defaults to *"
    )]
    pub query: Option<String>,
    #[schemars(description = "Start time in Unix seconds (not milliseconds)")]
    pub from_timestamp: i64,
    #[schemars(description = "End time in Unix seconds (not milliseconds)")]
    pub to_timestamp: i64,
    #[schemars(description = "Error source: trace (APM), logs, or rum")]
    pub track: Option<ErrorTrackingTrack>,
    #[schemars(description = "Platform persona when track is omitted")]
    pub persona: Option<ErrorTrackingPersona>,
    #[schemars(description = "Ranking; Datadog defaults to total_count")]
    pub order_by: Option<ErrorTrackingOrder>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UpdateErrorTrackingIssueInput {
    #[schemars(description = "Error Tracking issue ID")]
    pub issue_id: String,
    #[schemars(description = "New issue state")]
    pub state: Option<ErrorTrackingState>,
    #[schemars(description = "User UUID to assign the issue to")]
    pub assignee_id: Option<String>,
    #[schemars(description = "Remove the current assignee")]
    pub unassign: Option<bool>,
}
