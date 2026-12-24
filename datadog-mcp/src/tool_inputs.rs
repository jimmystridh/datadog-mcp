//! Typed input schemas for MCP tools
//!
//! Defines strongly-typed input structures for each tool with JSON Schema
//! generation support via `schemars`. These types are used by the MCP
//! protocol to validate tool arguments from clients.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

mod alerting;
mod apm;
mod automation;
mod cases;
mod common;
mod error_tracking;
mod logs_config;
mod metrics_config;
mod network;
mod notebooks;
mod platform;
mod rum;
mod security;
mod software_delivery;

pub use alerting::*;
pub use apm::*;
pub use automation::*;
pub use cases::*;
pub use common::*;
pub use error_tracking::*;
pub use logs_config::*;
pub use metrics_config::*;
pub use network::*;
pub use notebooks::*;
pub use platform::*;
pub use rum::*;
pub use security::*;
pub use software_delivery::*;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DatabaseSampleType {
    Activity,
    Plan,
    Deadlocks,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DatabaseQueryAggregator {
    Sum,
    Avg,
    Min,
    Max,
    Last,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SearchDatabaseQuerySamplesInput {
    #[schemars(
        description = "DBM search filter, e.g. env:prod @database_instance:server @sqlserver.session_id:85 or @db.query_signature:signature. Empty matches all. Uses the separate databasequery index, not ordinary logs."
    )]
    pub query: String,
    #[schemars(description = "Start time in Unix seconds (not milliseconds)")]
    pub from_timestamp: i64,
    #[schemars(description = "End time in Unix seconds (not milliseconds)")]
    pub to_timestamp: i64,
    #[schemars(
        description = "activity for active-session/query snapshots (default); plan for explain-plan samples; deadlocks for SQL Server deadlock events including XML graphs, victims, survivors, and lock resources"
    )]
    pub sample_type: Option<DatabaseSampleType>,
    #[schemars(
        description = "Maximum newest records to return, 1–1000; default 100. One bounded page; narrow filters or time range for more."
    )]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SearchDatabaseDeadlocksInput {
    #[schemars(
        description = "DBM search filter, e.g. @database_instance:server env:test, @victims.spid:118, @survivors.spid:101, or @resources.object_name:*KBETBNT2. Empty matches all deadlocks. The dbm_type:deadlocks filter is applied automatically."
    )]
    pub query: String,
    #[schemars(description = "Start time in Unix seconds (not milliseconds)")]
    pub from_timestamp: i64,
    #[schemars(description = "End time in Unix seconds (not milliseconds)")]
    pub to_timestamp: i64,
    #[schemars(
        description = "Maximum newest deadlock events to return, 1–1000; default 100. One bounded page; narrow filters or time range for more."
    )]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetDatabaseQueryMetricsInput {
    #[schemars(
        description = "DBM metric query grouped by query_signature and database_instance, e.g. sum:sqlserver.queries.time{env:prod} by {query_signature,database_instance}. Discover engine-specific metrics with search_metrics."
    )]
    pub query: String,
    #[schemars(description = "Start time in Unix seconds (not milliseconds)")]
    pub from_timestamp: i64,
    #[schemars(description = "End time in Unix seconds (not milliseconds)")]
    pub to_timestamp: i64,
    #[schemars(
        description = "Aggregation over the time window; defaults to sum for total duration or execution count"
    )]
    pub aggregator: Option<DatabaseQueryAggregator>,
    #[schemars(
        description = "Maximum query groups ranked by descending metric value, 1–1000; default 100"
    )]
    pub limit: Option<u32>,
}

// Re-export IDs for external use
#[allow(unused_imports)]
pub use crate::ids::{
    DashboardId, DowntimeId, IncidentId, MonitorId, NotebookId, SloId, SyntheticsTestId, TeamId,
    UserId,
};

// ============================================================================
// METRICS & MONITORING TOOL INPUTS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetMetricsInput {
    #[schemars(description = "Metric query")]
    pub query: String,
    #[schemars(description = "Start timestamp (Unix epoch)")]
    pub from_timestamp: i64,
    #[schemars(description = "End timestamp (Unix epoch)")]
    pub to_timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SearchMetricsInput {
    #[schemars(description = "Case-insensitive substring to match against active metric names")]
    pub query: String,
    #[schemars(
        description = "Only include metrics active since this Unix timestamp; defaults to 24 hours ago"
    )]
    pub from_timestamp: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetMetricMetadataInput {
    #[schemars(description = "Name of the metric")]
    pub metric_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetMonitorInput {
    #[schemars(description = "Monitor ID")]
    pub monitor_id: MonitorId,
    #[schemars(
        description = "Group states to return. Defaults to [\"all\"]. Pass [] to omit group state details"
    )]
    pub group_states: Option<Vec<MonitorGroupStateFilter>>,
    #[schemars(description = "Include active matching downtimes. Defaults to true")]
    pub with_downtimes: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ResolveMonitorGroupInput {
    #[schemars(description = "Monitor ID")]
    pub monitor_id: MonitorId,
    #[schemars(
        description = "Exact group key from get_monitor.data.state.groups; ALL_GROUPS is rejected"
    )]
    pub group_name: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
pub enum MonitorGroupStateFilter {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "alert")]
    Alert,
    #[serde(rename = "warn")]
    Warn,
    #[serde(rename = "no data", alias = "no_data")]
    NoData,
}

impl MonitorGroupStateFilter {
    pub const fn as_query_value(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Alert => "alert",
            Self::Warn => "warn",
            Self::NoData => "no data",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CreateMonitorInput {
    #[schemars(description = "Monitor name")]
    pub name: String,
    #[schemars(description = "Monitor type")]
    pub monitor_type: String,
    #[schemars(description = "Monitor query")]
    pub query: String,
    #[schemars(description = "Monitor message")]
    pub message: Option<String>,
    #[schemars(description = "Tags applied to the monitor")]
    pub tags: Option<Vec<String>>,
    #[schemars(description = "Monitor options")]
    pub options: Option<MonitorOptions>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UpdateMonitorInput {
    #[schemars(description = "Monitor ID")]
    pub monitor_id: MonitorId,
    #[schemars(description = "Monitor name")]
    pub name: Option<String>,
    #[schemars(description = "Monitor query")]
    pub query: Option<String>,
    #[schemars(description = "Monitor message")]
    pub message: Option<String>,
    #[schemars(description = "Tags applied to the monitor")]
    pub tags: Option<Vec<String>>,
    #[schemars(
        description = "Monitor options. Omitted and null fields keep the monitor's current setting"
    )]
    pub options: Option<MonitorOptions>,
    #[schemars(
        description = "Dotted option paths to remove from the monitor, for example [\"thresholds.warning\"]. Applied after options; null in options never clears a setting"
    )]
    pub clear_options: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DeleteMonitorInput {
    #[schemars(description = "Monitor ID to delete")]
    pub monitor_id: MonitorId,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SearchMonitorsInput {
    #[schemars(description = "Search query (same as Datadog monitor manage page query parameter)")]
    pub query: String,
    #[schemars(description = "Page number to start from")]
    pub page: Option<i64>,
    #[schemars(description = "Number of monitors to return per page")]
    pub per_page: Option<i64>,
    #[schemars(description = "Sort order, e.g. 'name,asc' or 'status,desc'")]
    pub sort: Option<String>,
}

// ============================================================================
// SLACK INTEGRATION TOOL INPUTS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SlackAccountInput {
    #[schemars(description = "Datadog Slack account/workspace configuration name")]
    pub account_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SlackChannelInput {
    #[schemars(description = "Datadog Slack account/workspace configuration name")]
    pub account_name: String,
    #[schemars(description = "Configured Slack channel name, with or without a leading #")]
    pub channel_name: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SlackChannelDisplayInput {
    #[schemars(description = "Show the monitor notification message body")]
    pub message: Option<bool>,
    #[schemars(description = "Show interactive monitor mute buttons")]
    pub mute_buttons: Option<bool>,
    #[schemars(description = "Show notified recipient handles")]
    pub notified: Option<bool>,
    #[schemars(description = "Show the alert graph snapshot")]
    pub snapshot: Option<bool>,
    #[schemars(description = "Show tags and alert scope")]
    pub tags: Option<bool>,
}

impl SlackChannelDisplayInput {
    pub const fn is_empty(&self) -> bool {
        self.message.is_none()
            && self.mute_buttons.is_none()
            && self.notified.is_none()
            && self.snapshot.is_none()
            && self.tags.is_none()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CreateSlackChannelInput {
    #[schemars(description = "Datadog Slack account/workspace configuration name")]
    pub account_name: String,
    #[schemars(description = "Slack channel name, usually beginning with #")]
    pub channel_name: String,
    #[schemars(description = "Optional alert-message display settings for this channel")]
    pub display: Option<SlackChannelDisplayInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UpdateSlackChannelInput {
    #[schemars(description = "Datadog Slack account/workspace configuration name")]
    pub account_name: String,
    #[schemars(description = "Current configured Slack channel name")]
    pub channel_name: String,
    #[schemars(description = "Optional replacement Slack channel name")]
    pub new_channel_name: Option<String>,
    #[schemars(description = "Optional alert-message display settings to update")]
    pub display: Option<SlackChannelDisplayInput>,
}

// ============================================================================
// DASHBOARD TOOL INPUTS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetDashboardInput {
    #[schemars(description = "Dashboard ID")]
    pub dashboard_id: DashboardId,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CreateDashboardInput {
    #[schemars(description = "Dashboard title")]
    pub title: String,
    #[schemars(description = "Dashboard layout type")]
    pub layout_type: String,
    #[schemars(description = "Dashboard widgets")]
    pub widgets: Vec<serde_json::Value>,
    #[schemars(description = "Dashboard description")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UpdateDashboardInput {
    #[schemars(description = "Dashboard ID")]
    pub dashboard_id: DashboardId,
    #[schemars(description = "Dashboard title")]
    pub title: Option<String>,
    #[schemars(description = "Dashboard widgets")]
    pub widgets: Option<Vec<serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DeleteDashboardInput {
    #[schemars(description = "Dashboard ID")]
    pub dashboard_id: DashboardId,
}

// ============================================================================
// LOGS & EVENTS TOOL INPUTS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SearchLogsInput {
    #[schemars(description = "Log search query")]
    pub query: String,
    #[schemars(description = "Start time")]
    pub from_time: String,
    #[schemars(description = "End time")]
    pub to_time: String,
    #[schemars(description = "Result limit")]
    pub limit: Option<i32>,
    #[schemars(description = "Cursor returned by the previous log search page")]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetEventsInput {
    #[schemars(description = "Start timestamp")]
    pub start: i64,
    #[schemars(description = "End timestamp")]
    pub end: i64,
    #[schemars(description = "Event priority filter")]
    pub priority: Option<String>,
    #[schemars(description = "Event sources filter")]
    pub sources: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetEventInput {
    #[schemars(description = "Event ID")]
    pub event_id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CreateEventInput {
    #[schemars(description = "Event title")]
    pub title: String,
    #[schemars(description = "Event text/body")]
    pub text: String,
    #[schemars(description = "Optional tags")]
    pub tags: Option<Vec<String>>,
    #[schemars(description = "Optional alert type (error, warning, info, success, etc.)")]
    pub alert_type: Option<String>,
    #[schemars(description = "Optional priority (normal or low)")]
    pub priority: Option<String>,
    #[schemars(description = "Optional host name")]
    pub host: Option<String>,
    #[schemars(description = "Optional source type name")]
    pub source_type_name: Option<String>,
    #[schemars(description = "Optional aggregation key")]
    pub aggregation_key: Option<String>,
    #[schemars(description = "Optional POSIX timestamp (seconds)")]
    pub date_happened: Option<i64>,
    #[schemars(description = "Optional device name")]
    pub device_name: Option<String>,
    #[schemars(description = "Optional related event ID")]
    pub related_event_id: Option<i64>,
}

// ============================================================================
// INFRASTRUCTURE & TAGS TOOL INPUTS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetTagsInput {
    #[schemars(description = "Tag source filter")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CreateDowntimeInput {
    #[schemars(description = "Downtime scope")]
    pub scope: Vec<String>,
    #[schemars(description = "Start timestamp")]
    pub start: Option<i64>,
    #[schemars(description = "End timestamp")]
    pub end: Option<i64>,
    #[schemars(description = "Downtime message")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CancelDowntimeInput {
    #[schemars(description = "Downtime ID to cancel")]
    pub downtime_id: DowntimeId,
}

// ============================================================================
// INCIDENTS TOOL INPUTS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetIncidentsInput {
    #[schemars(description = "Page size for pagination")]
    pub page_size: Option<i32>,
    #[schemars(description = "Offset returned by the previous incidents page")]
    pub page_offset: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DirectoryPageInput {
    #[schemars(description = "One-based page number")]
    pub page_number: Option<i64>,
    #[schemars(description = "Number of entries per page (1-100)")]
    pub page_size: Option<i64>,
}

// ============================================================================
// SYNTHETICS TOOL INPUTS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CreateSyntheticsTestInput {
    #[schemars(description = "Name of the Synthetics test")]
    pub name: String,
    #[schemars(description = "Type of test (currently only 'api' is supported for HTTP checks)")]
    pub test_type: String,
    #[schemars(description = "URL to monitor")]
    pub url: String,
    #[schemars(description = "List of location IDs (e.g., ['aws:eu-central-1'])")]
    pub locations: Vec<String>,
    #[schemars(description = "Optional notification message")]
    pub message: Option<String>,
    #[schemars(description = "Optional list of tags")]
    pub tags: Option<Vec<String>>,
    #[schemars(description = "Test frequency in seconds (default: 300)")]
    pub tick_every: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct TriggerSyntheticsTestsInput {
    #[schemars(description = "List of Synthetics test public IDs to trigger")]
    pub test_ids: Vec<SyntheticsTestId>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DeleteSyntheticsTestsInput {
    #[schemars(description = "List of Synthetics test public IDs to delete")]
    pub test_ids: Vec<SyntheticsTestId>,
    #[schemars(description = "Delete the tests even if referenced by other resources")]
    pub force_delete_dependencies: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UpdateSyntheticsTestInput {
    #[schemars(description = "Public ID of the test to update")]
    pub public_id: SyntheticsTestId,
    #[schemars(description = "Optional new name")]
    pub name: Option<String>,
    #[schemars(description = "Optional new URL")]
    pub url: Option<String>,
    #[schemars(description = "Optional new locations")]
    pub locations: Option<Vec<String>>,
    #[schemars(description = "Optional new message")]
    pub message: Option<String>,
    #[schemars(description = "Optional new tags")]
    pub tags: Option<Vec<String>>,
    #[schemars(description = "Test frequency in seconds")]
    pub tick_every: Option<i32>,
}

// ============================================================================
// KUBERNETES TOOL INPUTS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetKubernetesDeploymentsInput {
    #[schemars(description = "Optional Kubernetes namespace filter")]
    pub namespace: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum BrowserCookieSourceInput {
    Chrome,
    Edge,
    Firefox,
    Safari,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WorkloadScalingSortBy {
    ClusterId,
    ClusterName,
    EstimatedSavings,
    CpuIdle,
    MemoryUnused,
    Name,
    Namespace,
    CpuUsage,
    MemoryUsage,
    CpuRequests,
    MemoryRequests,
    CpuLimits,
    MemoryLimits,
    IdleCostMonthly,
    TotalCostMonthly,
    IsReadyToAutoscale,
    IsClusterReady,
}

impl WorkloadScalingSortBy {
    pub const fn as_query_value(self) -> &'static str {
        match self {
            Self::ClusterId => "cluster_id",
            Self::ClusterName => "cluster_name",
            Self::EstimatedSavings => "estimated_savings",
            Self::CpuIdle => "cpu_idle",
            Self::MemoryUnused => "memory_unused",
            Self::Name => "name",
            Self::Namespace => "namespace",
            Self::CpuUsage => "cpu_usage",
            Self::MemoryUsage => "memory_usage",
            Self::CpuRequests => "cpu_requests",
            Self::MemoryRequests => "memory_requests",
            Self::CpuLimits => "cpu_limits",
            Self::MemoryLimits => "memory_limits",
            Self::IdleCostMonthly => "idle_cost_monthly",
            Self::TotalCostMonthly => "total_cost_monthly",
            Self::IsReadyToAutoscale => "is_ready_to_autoscale",
            Self::IsClusterReady => "is_cluster_ready",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum SortOrderInput {
    Asc,
    Desc,
}

impl SortOrderInput {
    pub const fn as_query_value(self) -> &'static str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetWorkloadScalingRecommendationsInput {
    #[schemars(
        description = "Optional Datadog workload query filter, for example kube_cluster_name:administration-stage-aks"
    )]
    pub query_filter: Option<String>,
    #[schemars(description = "Zero-based page number; defaults to 0")]
    pub page: Option<u32>,
    #[schemars(description = "Results per page from 1 to 100; defaults to 25")]
    pub page_size: Option<u32>,
    #[schemars(description = "Sort field; defaults to estimated_savings")]
    pub sort_by: Option<WorkloadScalingSortBy>,
    #[schemars(description = "Sort order; defaults to desc")]
    pub sort_order: Option<SortOrderInput>,
    #[schemars(description = "Local browser containing the Datadog login; defaults to chrome")]
    pub browser: Option<BrowserCookieSourceInput>,
    #[schemars(
        description = "Optional browser profile directory name such as Default or Profile 1; filesystem paths are rejected"
    )]
    pub browser_profile: Option<String>,
    #[schemars(
        description = "Refresh browser cookies instead of using the in-memory 15-minute cache; defaults to false"
    )]
    pub refresh_browser_session: Option<bool>,
}

// ============================================================================
// UTILITIES TOOL INPUTS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AnalyzeDataInput {
    #[schemars(description = "File path to analyze")]
    pub filepath: String,
    #[schemars(description = "Analysis type: summary, stats, or trends")]
    pub analysis_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CleanupCacheInput {
    #[schemars(description = "Delete files older than this many hours")]
    pub older_than_hours: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct MonitorOptions {
    #[schemars(description = "Alerting thresholds")]
    pub thresholds: Option<MonitorThresholds>,
    #[schemars(description = "Notify when no data is received")]
    pub notify_no_data: Option<bool>,
    #[schemars(description = "Minutes without data before notifying")]
    pub no_data_timeframe: Option<i64>,
    #[schemars(description = "Evaluation delay in seconds")]
    pub evaluation_delay: Option<i64>,
    #[schemars(description = "Minutes before renotifying while the monitor remains triggered")]
    pub renotify_interval: Option<i64>,
    #[schemars(description = "Message sent when the monitor renotifies")]
    pub escalation_message: Option<String>,
    #[schemars(description = "Include triggering tags in notifications")]
    pub include_tags: Option<bool>,
    #[schemars(description = "Require a full evaluation window before evaluating")]
    pub require_full_window: Option<bool>,
    #[schemars(description = "Seconds to wait before evaluating a newly seen group")]
    pub new_group_delay: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct MonitorThresholds {
    pub critical: Option<f64>,
    pub warning: Option<f64>,
    #[serde(rename = "ok")]
    pub ok: Option<f64>,
    #[schemars(description = "Value the monitor must cross back over to leave Alert")]
    pub critical_recovery: Option<f64>,
    #[schemars(description = "Value the monitor must cross back over to leave Warn")]
    pub warning_recovery: Option<f64>,
}

impl From<MonitorThresholds> for datadog_api::models::MonitorThresholds {
    fn from(src: MonitorThresholds) -> Self {
        datadog_api::models::MonitorThresholds {
            critical: src.critical,
            warning: src.warning,
            ok: src.ok,
            critical_recovery: src.critical_recovery,
            warning_recovery: src.warning_recovery,
            ..Default::default()
        }
    }
}

impl From<MonitorOptions> for datadog_api::models::MonitorOptions {
    fn from(src: MonitorOptions) -> Self {
        datadog_api::models::MonitorOptions {
            thresholds: src.thresholds.map(|t| t.into()),
            notify_no_data: src.notify_no_data,
            no_data_timeframe: src.no_data_timeframe,
            evaluation_delay: src.evaluation_delay,
            renotify_interval: src.renotify_interval,
            escalation_message: src.escalation_message,
            include_tags: src.include_tags,
            require_full_window: src.require_full_window,
            new_group_delay: src.new_group_delay,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use schemars::schema_for;

    #[test]
    fn test_get_metrics_input_serialization() {
        let input = GetMetricsInput {
            query: "avg:system.cpu.user{*}".to_string(),
            from_timestamp: 1700000000,
            to_timestamp: 1700003600,
        };

        let json = serde_json::to_string(&input).unwrap();
        let deserialized: GetMetricsInput = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.query, "avg:system.cpu.user{*}");
        assert_eq!(deserialized.from_timestamp, 1700000000);
        assert_eq!(deserialized.to_timestamp, 1700003600);
    }

    #[test]
    fn test_get_monitor_input_is_backward_compatible() {
        let input: GetMonitorInput = serde_json::from_str(r#"{"monitor_id":42}"#).unwrap();

        assert_eq!(input.monitor_id.0, 42);
        assert!(input.group_states.is_none());
        assert!(input.with_downtimes.is_none());
    }

    #[test]
    fn test_get_monitor_input_accepts_group_state_filters() {
        let input: GetMonitorInput = serde_json::from_str(
            r#"{"monitor_id":42,"group_states":["alert","no_data"],"with_downtimes":false}"#,
        )
        .unwrap();

        let filters = input.group_states.unwrap();
        assert_eq!(filters.len(), 2);
        assert_eq!(filters[0].as_query_value(), "alert");
        assert_eq!(filters[1].as_query_value(), "no data");
        assert_eq!(input.with_downtimes, Some(false));
    }

    #[test]
    fn test_resolve_monitor_group_input_serialization() {
        let input: ResolveMonitorGroupInput = serde_json::from_str(
            r#"{"monitor_id":42,"group_name":"env:prod,database_instance:old"}"#,
        )
        .unwrap();

        assert_eq!(input.monitor_id.0, 42);
        assert_eq!(input.group_name, "env:prod,database_instance:old");
    }

    #[test]
    fn slack_channel_inputs_preserve_partial_display_updates() {
        let input: UpdateSlackChannelInput = serde_json::from_str(
            r##"{
                "account_name":"Spiris",
                "channel_name":"#alerts",
                "display":{"mute_buttons":false,"snapshot":true}
            }"##,
        )
        .unwrap();

        let display = input.display.unwrap();
        assert_eq!(display.mute_buttons, Some(false));
        assert_eq!(display.snapshot, Some(true));
        assert_eq!(display.message, None);
        assert!(!display.is_empty());
    }

    #[test]
    fn workload_scaling_input_accepts_browser_profile_and_filters() {
        let input: GetWorkloadScalingRecommendationsInput = serde_json::from_str(
            r#"{
                "query_filter":"kube_cluster_name:administration-stage-aks",
                "page_size":10,
                "sort_by":"cpu_idle",
                "sort_order":"asc",
                "browser":"chrome",
                "browser_profile":"Profile 1",
                "refresh_browser_session":true
            }"#,
        )
        .unwrap();

        assert_eq!(input.page_size, Some(10));
        assert_eq!(input.sort_by.unwrap().as_query_value(), "cpu_idle");
        assert_eq!(input.sort_order.unwrap().as_query_value(), "asc");
        assert!(matches!(
            input.browser,
            Some(BrowserCookieSourceInput::Chrome)
        ));
        assert_eq!(input.browser_profile.as_deref(), Some("Profile 1"));
        assert_eq!(input.refresh_browser_session, Some(true));
    }

    #[test]
    fn test_create_monitor_input_with_options() {
        let json = r#"{
            "name": "CPU Alert",
            "monitor_type": "metric alert",
            "query": "avg:system.cpu.user{*} > 80",
            "message": "CPU is high!",
            "tags": ["service:api", "team:platform"],
            "options": {
                "notify_no_data": true,
                "no_data_timeframe": 10,
                "evaluation_delay": 120,
                "renotify_interval": 60,
                "include_tags": true,
                "require_full_window": false,
                "new_group_delay": 300
            }
        }"#;

        let input: CreateMonitorInput = serde_json::from_str(json).unwrap();

        assert_eq!(input.name, "CPU Alert");
        assert_eq!(input.monitor_type, "metric alert");
        assert_eq!(input.tags.unwrap(), ["service:api", "team:platform"]);

        let options: datadog_api::models::MonitorOptions = input.options.unwrap().into();
        assert_eq!(options.no_data_timeframe, Some(10));
        assert_eq!(options.evaluation_delay, Some(120));
        assert_eq!(options.renotify_interval, Some(60));
        assert_eq!(options.include_tags, Some(true));
        assert_eq!(options.require_full_window, Some(false));
        assert_eq!(options.new_group_delay, Some(300));
    }

    #[test]
    fn test_create_monitor_input_minimal() {
        let json = r#"{
            "name": "Test Monitor",
            "monitor_type": "metric alert",
            "query": "avg:test{*}"
        }"#;

        let input: CreateMonitorInput = serde_json::from_str(json).unwrap();

        assert_eq!(input.name, "Test Monitor");
        assert!(input.message.is_none());
        assert!(input.tags.is_none());
        assert!(input.options.is_none());
    }

    #[test]
    fn test_update_monitor_input_recovery_thresholds_and_clear_options() {
        let json = r#"{
            "monitor_id": 12345,
            "options": {"thresholds": {"critical": 4, "critical_recovery": 2}},
            "clear_options": ["thresholds.warning"]
        }"#;

        let input: UpdateMonitorInput = serde_json::from_str(json).unwrap();

        let options: datadog_api::models::MonitorOptions = input.options.unwrap().into();
        let thresholds = options.thresholds.unwrap();
        assert_eq!(thresholds.critical_recovery, Some(2.0));
        assert_eq!(thresholds.warning_recovery, None);
        assert_eq!(input.clear_options.unwrap(), ["thresholds.warning"]);
    }

    #[test]
    fn test_search_logs_input_with_limit() {
        let input = SearchLogsInput {
            query: "service:api status:error".to_string(),
            from_time: "now-15m".to_string(),
            to_time: "now".to_string(),
            limit: Some(100),
            cursor: None,
        };

        let json = serde_json::to_string(&input).unwrap();
        assert!(json.contains("\"limit\":100"));
    }

    #[test]
    fn test_create_synthetics_test_input() {
        let input = CreateSyntheticsTestInput {
            name: "API Health Check".to_string(),
            test_type: "api".to_string(),
            url: "https://api.example.com/health".to_string(),
            locations: vec!["aws:eu-central-1".to_string()],
            message: Some("API is down".to_string()),
            tags: Some(vec!["env:prod".to_string()]),
            tick_every: Some(300),
        };

        let json = serde_json::to_string(&input).unwrap();
        let deserialized: CreateSyntheticsTestInput = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.locations.len(), 1);
        assert_eq!(deserialized.tick_every, Some(300));
    }

    #[test]
    fn test_update_synthetics_test_partial() {
        let json = r#"{
            "public_id": "abc-123-xyz",
            "name": "Updated Name"
        }"#;

        let input: UpdateSyntheticsTestInput = serde_json::from_str(json).unwrap();

        assert_eq!(input.public_id.0, "abc-123-xyz");
        assert_eq!(input.name, Some("Updated Name".to_string()));
        assert!(input.url.is_none());
        assert!(input.locations.is_none());
    }

    #[test]
    fn test_create_downtime_input() {
        let input = CreateDowntimeInput {
            scope: vec!["env:staging".to_string(), "service:api".to_string()],
            start: Some(1700000000),
            end: Some(1700003600),
            message: Some("Maintenance window".to_string()),
        };

        let json = serde_json::to_string(&input).unwrap();
        assert!(json.contains("\"scope\":["));
        assert!(json.contains("env:staging"));
    }

    #[test]
    fn test_schema_generation() {
        let schema = schema_for!(CreateMonitorInput);
        let json = serde_json::to_string_pretty(&schema).unwrap();

        assert!(json.contains("\"name\""));
        assert!(json.contains("\"monitor_type\""));
        assert!(json.contains("\"query\""));
    }

    #[test]
    fn test_get_kubernetes_deployments_input() {
        let with_ns = GetKubernetesDeploymentsInput {
            namespace: Some("production".to_string()),
        };
        let without_ns = GetKubernetesDeploymentsInput { namespace: None };

        assert!(with_ns.namespace.is_some());
        assert!(without_ns.namespace.is_none());
    }

    #[test]
    fn test_analyze_data_input() {
        let input = AnalyzeDataInput {
            filepath: "/tmp/data.json".to_string(),
            analysis_type: Some("summary".to_string()),
        };

        let json = serde_json::to_string(&input).unwrap();
        let deserialized: AnalyzeDataInput = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.filepath, "/tmp/data.json");
        assert_eq!(deserialized.analysis_type, Some("summary".to_string()));
    }
}
