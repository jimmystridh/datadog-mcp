//! MCP Server implementation for Datadog
//!
//! This module defines the MCP server that exposes Datadog tools. The original
//! tools live in this file's `#[tool_router]` block; each additional toolset has
//! its own named router in a submodule, and `new` merges the enabled ones.

use crate::state::ServerState;
use crate::tool_inputs::*;
use crate::tools;
use rmcp::{
    handler::server::{tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ErrorData},
    tool, tool_handler, tool_router, ServerHandler,
};
use std::sync::Arc;

/// Helper macro to reduce boilerplate in tool implementations.
/// Handles the common pattern of: call tool function -> format response -> return success
macro_rules! tool_call {
    ($self:ident, $func:expr) => {{
        match $self.state.initialize_tool_context().await {
            Ok(context) => Ok($crate::response::render_tool_result($func.await, &context).await),
            Err(error) => Ok($crate::response::render_tool_error(
                error,
                $self.state.output_format(),
            )),
        }
    }};
}

macro_rules! write_tool_call {
    ($self:ident, $func:expr) => {{
        if !$self.state.access_mode().allows_writes() {
            let error = anyhow::anyhow!(
                "this tool is disabled because the server is running in read-only mode; restart with --allow-write to enable Datadog mutations"
            );
            Ok($crate::response::render_tool_error(error, $self.state.output_format()))
        } else {
            tool_call!($self, $func)
        }
    }};
}

mod alerting;
mod apm;
mod automation;
mod cases;
mod error_tracking;
mod logs_config;
mod metrics_config;
mod network;
mod notebooks;
mod platform;
mod rum;
mod security;
mod software_delivery;

#[derive(Clone)]
pub struct DatadogMcpServer {
    pub state: Arc<ServerState>,
    tool_router: ToolRouter<Self>,
}

#[rustfmt::skip]
#[tool_router]
impl DatadogMcpServer {
    pub fn new(state: ServerState) -> Self {
        let tool_router = Self::toolset_routers()
            .into_iter()
            .filter(|(toolset, _)| state.toolsets().includes(toolset))
            .fold(ToolRouter::new(), |merged, (_, router)| merged + router);
        Self {
            state: Arc::new(state),
            tool_router,
        }
    }

    // ============================================================================
    // VALIDATION
    // ============================================================================

    #[tool(description = "Validate Datadog API credentials", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn validate_api_key(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::validate_api_key(self.state.tool_context()))
    }

    // ============================================================================
    // METRICS
    // ============================================================================

    #[tool(description = "Search Database Monitoring active-session/query samples, explain-plan samples, or SQL Server deadlock events (sample_type: deadlocks). Returns full event attributes, including SQL statements, session details, and XML deadlock graphs when collected. For deadlock investigations prefer search_database_deadlocks. Uses API keys and the databasequery index; requires an unscoped application key. Results are newest first, one bounded page, and historical rather than a live SQL connection.", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_database_query_samples(
        &self,
        Parameters(input): Parameters<SearchDatabaseQuerySamplesInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_database_query_samples(self.state.tool_context(), input))
    }

    #[tool(description = "Search SQL Server Database Monitoring deadlock events and retrieve their full XML graphs, victims, survivors, SQL statements, query signatures, isolation levels, and lock resources when collected. Filter with @database_instance:<server>, env:<environment>, or victim/survivor attributes. Uses API keys, the databasequery index, and dbm_type:deadlocks; requires an unscoped application key and deadlock collection enabled. Returns one bounded page, newest first; narrow filters or time range for more. Empty results do not establish whether collection is enabled or a graph was retained outside the search window.", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_database_deadlocks(
        &self,
        Parameters(input): Parameters<SearchDatabaseDeadlocksInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_database_deadlocks(self.state.tool_context(), input))
    }

    #[tool(description = "Rank Database Monitoring query signatures by total duration, executions, or another DBM metric over a time window. Uses the scalar metrics API; returned group and number columns share row indices. Filter database_instance and group by query_signature, then use search_database_query_samples to retrieve SQL statements and session details for a signature.", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_database_query_metrics(
        &self,
        Parameters(input): Parameters<GetDatabaseQueryMetricsInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_database_query_metrics(self.state.tool_context(), input))
    }

    #[tool(description = "Query Datadog metrics time series data", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_metrics(
        &self,
        Parameters(input): Parameters<GetMetricsInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::get_metrics(
                self.state.tool_context(),
                input.query,
                input.from_timestamp,
                input.to_timestamp,
            )
        )
    }

    #[tool(description = "Search for metrics by name pattern", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_metrics(
        &self,
        Parameters(input): Parameters<SearchMetricsInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::search_metrics(self.state.tool_context(), input.query, input.from_timestamp,)
        )
    }

    #[tool(description = "Get metadata for a specific metric", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_metric_metadata(
        &self,
        Parameters(input): Parameters<GetMetricMetadataInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::get_metric_metadata(self.state.tool_context(), input.metric_name)
        )
    }

    // ============================================================================
    // MONITORS
    // ============================================================================

    #[tool(description = "Get all Datadog monitors", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_monitors(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_monitors(self.state.tool_context()))
    }

    #[tool(description = "Search Datadog monitors", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_monitors(
        &self,
        Parameters(input): Parameters<SearchMonitorsInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::search_monitors(
                self.state.tool_context(),
                input.query,
                input.page,
                input.per_page,
                input.sort,
            )
        )
    }

    #[tool(description = "Get a monitor by ID, including all group states and active matching downtimes by default", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_monitor(
        &self,
        Parameters(input): Parameters<GetMonitorInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::get_monitor(
                self.state.tool_context(),
                input.monitor_id,
                input.group_states,
                input.with_downtimes,
            )
        )
    }

    #[tool(description = "Create a new Datadog monitor", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn create_monitor(
        &self,
        Parameters(input): Parameters<CreateMonitorInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::create_monitor(
                self.state.tool_context(),
                input.name,
                input.monitor_type,
                input.query,
                input.message,
                input.tags,
                input.options,
            )
        )
    }

    #[tool(description = "Update an existing Datadog monitor", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn update_monitor(
        &self,
        Parameters(input): Parameters<UpdateMonitorInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::update_monitor(self.state.tool_context(), input)
        )
    }

    #[tool(description = "Resolve one exact triggered monitor group through Datadog's legacy undocumented endpoint; may emit a recovery notification", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn resolve_monitor_group(
        &self,
        Parameters(input): Parameters<ResolveMonitorGroupInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::resolve_monitor_group(
                self.state.tool_context(),
                input.monitor_id,
                input.group_name,
            )
        )
    }

    #[tool(description = "Delete a monitor", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_monitor(
        &self,
        Parameters(input): Parameters<DeleteMonitorInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::delete_monitor(self.state.tool_context(), input.monitor_id)
        )
    }

    // ============================================================================
    // DASHBOARDS
    // ============================================================================

    #[tool(description = "Get all Datadog dashboards", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_dashboards(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_dashboards(self.state.tool_context()))
    }

    #[tool(description = "Get specific dashboard by ID", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_dashboard(
        &self,
        Parameters(input): Parameters<GetDashboardInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::get_dashboard(self.state.tool_context(), input.dashboard_id)
        )
    }

    #[tool(description = "Create a new dashboard", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn create_dashboard(
        &self,
        Parameters(input): Parameters<CreateDashboardInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::create_dashboard(
                self.state.tool_context(),
                input.title,
                input.layout_type,
                input.widgets,
                input.description,
            )
        )
    }

    #[tool(description = "Update an existing dashboard", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn update_dashboard(
        &self,
        Parameters(input): Parameters<UpdateDashboardInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::update_dashboard(
                self.state.tool_context(),
                input.dashboard_id,
                input.title,
                input.widgets,
            )
        )
    }

    #[tool(description = "Delete a dashboard", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_dashboard(
        &self,
        Parameters(input): Parameters<DeleteDashboardInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::delete_dashboard(self.state.tool_context(), input.dashboard_id)
        )
    }

    // ============================================================================
    // LOGS & EVENTS
    // ============================================================================

    #[tool(description = "Search Datadog logs", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_logs(
        &self,
        Parameters(input): Parameters<SearchLogsInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::search_logs(
                self.state.tool_context(),
                input.query,
                input.from_time,
                input.to_time,
                input.limit,
                input.cursor,
            )
        )
    }

    #[tool(description = "Get Datadog events", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_events(
        &self,
        Parameters(input): Parameters<GetEventsInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::get_events(
                self.state.tool_context(),
                input.start,
                input.end,
                input.priority,
                input.sources,
            )
        )
    }

    #[tool(description = "Create a Datadog event", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn create_event(
        &self,
        Parameters(input): Parameters<CreateEventInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::create_event(
                self.state.tool_context(),
                input.title,
                input.text,
                input.tags,
                input.alert_type,
                input.priority,
                input.host,
                input.source_type_name,
                input.aggregation_key,
                input.date_happened,
                input.device_name,
                input.related_event_id,
            )
        )
    }

    #[tool(description = "Get Datadog event by ID", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_event(
        &self,
        Parameters(input): Parameters<GetEventInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::get_event(self.state.tool_context(), input.event_id)
        )
    }

    // ============================================================================
    // INFRASTRUCTURE
    // ============================================================================

    #[tool(description = "Get infrastructure and hosts information", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_infrastructure(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_infrastructure(self.state.tool_context()))
    }

    #[tool(description = "Get host tags", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_tags(
        &self,
        Parameters(input): Parameters<GetTagsInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::get_tags(self.state.tool_context(), input.source)
        )
    }

    #[tool(description = "Get Kubernetes deployments with their current state", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_kubernetes_deployments(
        &self,
        Parameters(input): Parameters<GetKubernetesDeploymentsInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::get_kubernetes_deployments(self.state.tool_context(), input.namespace)
        )
    }

    #[tool(description = "Get Kubernetes workload-scaling recommendations through a local Datadog browser session. This uses an undocumented read-only UI endpoint because Datadog does not expose the report through its public API", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_workload_scaling_recommendations(
        &self,
        Parameters(input): Parameters<GetWorkloadScalingRecommendationsInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::get_workload_scaling_recommendations(self.state.tool_context(), input)
        )
    }

    // ============================================================================
    // DOWNTIMES
    // ============================================================================

    #[tool(description = "Get scheduled downtimes", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_downtimes(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_downtimes(self.state.tool_context()))
    }

    #[tool(description = "Create a scheduled downtime", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn create_downtime(
        &self,
        Parameters(input): Parameters<CreateDowntimeInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::create_downtime(
                self.state.tool_context(),
                input.scope,
                input.start,
                input.end,
                input.message,
            )
        )
    }

    #[tool(description = "Cancel a scheduled downtime", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn cancel_downtime(
        &self,
        Parameters(input): Parameters<CancelDowntimeInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::cancel_downtime(self.state.tool_context(), input.downtime_id)
        )
    }

    // ============================================================================
    // SYNTHETICS
    // ============================================================================

    #[tool(description = "Get all Synthetics tests", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_synthetics_tests(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_synthetics_tests(self.state.tool_context()))
    }

    #[tool(description = "Get all available Synthetics testing locations", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_synthetics_locations(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::get_synthetics_locations(self.state.tool_context())
        )
    }

    #[tool(description = "Create a Synthetic API test (HTTP check)", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn create_synthetics_test(
        &self,
        Parameters(input): Parameters<CreateSyntheticsTestInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::create_synthetics_test(
                self.state.tool_context(),
                input.name,
                input.test_type,
                input.url,
                input.locations,
                input.message,
                input.tags,
                input.tick_every,
            )
        )
    }

    #[tool(description = "Update an existing Synthetics test", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn update_synthetics_test(
        &self,
        Parameters(input): Parameters<UpdateSyntheticsTestInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::update_synthetics_test(
                self.state.tool_context(),
                input.public_id,
                input.name,
                input.url,
                input.locations,
                input.message,
                input.tags,
                input.tick_every,
            )
        )
    }

    #[tool(description = "Trigger Synthetics tests on-demand", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn trigger_synthetics_tests(
        &self,
        Parameters(input): Parameters<TriggerSyntheticsTestsInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::trigger_synthetics_tests(self.state.tool_context(), input.test_ids)
        )
    }

    #[tool(description = "Delete Synthetics tests", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_synthetics_tests(
        &self,
        Parameters(input): Parameters<DeleteSyntheticsTestsInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::delete_synthetics_tests(
                self.state.tool_context(),
                input.test_ids,
                input.force_delete_dependencies,
            )
        )
    }

    // ============================================================================
    // SECURITY & INCIDENTS
    // ============================================================================

    #[tool(description = "Get security monitoring rules", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_security_rules(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_security_rules(self.state.tool_context()))
    }

    #[tool(description = "Get incidents with pagination support", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_incidents(
        &self,
        Parameters(input): Parameters<GetIncidentsInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::get_incidents(
                self.state.tool_context(),
                input.page_size,
                input.page_offset,
            )
        )
    }

    // ============================================================================
    // SLOS & NOTEBOOKS
    // ============================================================================

    #[tool(description = "Get Service Level Objectives", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_slos(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_slos(self.state.tool_context()))
    }

    #[tool(description = "Get Datadog notebooks", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_notebooks(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_notebooks(self.state.tool_context()))
    }

    // ============================================================================
    // SLACK INTEGRATION
    // ============================================================================

    #[tool(description = "List channels configured for an installed Datadog Slack account/workspace", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_slack_channels(
        &self,
        Parameters(input): Parameters<SlackAccountInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::get_slack_channels(self.state.tool_context(), input.account_name)
        )
    }

    #[tool(description = "Get one configured Datadog Slack channel and its alert display settings", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_slack_channel(
        &self,
        Parameters(input): Parameters<SlackChannelInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::get_slack_channel(
                self.state.tool_context(),
                input.account_name,
                input.channel_name,
            )
        )
    }

    #[tool(description = "Add a Slack channel to an installed Datadog Slack account/workspace for monitor and event notifications", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn create_slack_channel(
        &self,
        Parameters(input): Parameters<CreateSlackChannelInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::create_slack_channel(
                self.state.tool_context(),
                input.account_name,
                input.channel_name,
                input.display,
            )
        )
    }

    #[tool(description = "Update a configured Datadog Slack channel name or alert display settings", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn update_slack_channel(
        &self,
        Parameters(input): Parameters<UpdateSlackChannelInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::update_slack_channel(
                self.state.tool_context(),
                input.account_name,
                input.channel_name,
                input.new_channel_name,
                input.display,
            )
        )
    }

    #[tool(description = "Remove a channel from an installed Datadog Slack account/workspace; monitors referencing its handle are not modified", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_slack_channel(
        &self,
        Parameters(input): Parameters<SlackChannelInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::delete_slack_channel(
                self.state.tool_context(),
                input.account_name,
                input.channel_name,
            )
        )
    }

    #[tool(description = "Audit monitor @slack handles against channels configured for one Datadog Slack account/workspace", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn audit_slack_monitor_notifications(
        &self,
        Parameters(input): Parameters<SlackAccountInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::audit_slack_monitor_notifications(
                self.state.tool_context(),
                input.account_name,
            )
        )
    }

    // ============================================================================
    // TEAMS & USERS
    // ============================================================================

    #[tool(description = "Get teams", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_teams(
        &self,
        Parameters(input): Parameters<DirectoryPageInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::get_teams(
                self.state.tool_context(),
                input.page_number,
                input.page_size,
            )
        )
    }

    #[tool(description = "Get users", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_users(
        &self,
        Parameters(input): Parameters<DirectoryPageInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::get_users(
                self.state.tool_context(),
                input.page_number,
                input.page_size,
            )
        )
    }

    // ============================================================================
    // UTILITIES
    // ============================================================================

    #[tool(description = "Analyze stored Datadog data (summary, stats, or trends)", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = false))]
    pub async fn analyze_data(
        &self,
        Parameters(input): Parameters<AnalyzeDataInput>,
    ) -> Result<CallToolResult, ErrorData> {
        tool_call!(
            self,
            tools::analyze_data(
                self.state.tool_context(),
                input.filepath,
                input.analysis_type
            )
        )
    }

    #[tool(description = "Clean up old cache files", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = false))]
    pub async fn cleanup_cache(
        &self,
        Parameters(input): Parameters<CleanupCacheInput>,
    ) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(
            self,
            tools::cleanup_cache_tool(self.state.tool_context(), input.older_than_hours)
        )
    }
}

impl DatadogMcpServer {
    fn toolset_routers() -> Vec<(&'static str, ToolRouter<Self>)> {
        vec![
            ("core", Self::tool_router()),
            ("core", Self::platform_router()),
            ("alerting", Self::alerting_router()),
            ("apm", Self::apm_router()),
            ("error-tracking", Self::error_tracking_router()),
            ("logs", Self::logs_router()),
            ("metrics", Self::metrics_router()),
            ("notebooks", Self::notebooks_router()),
            ("rum", Self::rum_router()),
            ("security", Self::security_router()),
            ("software-delivery", Self::software_delivery_router()),
            ("cases", Self::cases_router()),
            ("workflows", Self::workflows_router()),
            ("reference-tables", Self::reference_tables_router()),
            ("feature-flags", Self::feature_flags_router()),
            ("experiments", Self::experiments_router()),
            ("networks", Self::networks_router()),
            (
                "observability-pipelines",
                Self::observability_pipelines_router(),
            ),
            ("analytics", Self::analytics_router()),
        ]
    }
}

// ============================================================================
// SERVER HANDLER
// ============================================================================

#[tool_handler(
    router = self.tool_router,
    name = "datadog-mcp",
    instructions = "This server provides comprehensive access to Datadog's monitoring and observability platform. Use the available tools to query metrics, manage monitors and dashboards, search logs, retrieve infrastructure information, manage incidents, and more."
)]
impl ServerHandler for DatadogMcpServer {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::OutputFormat;
    use crate::state::{ServerOptions, Toolsets};
    use datadog_api::DatadogConfig;
    use rmcp::model::ProtocolVersion;
    use wiremock::{
        matchers::{method, path},
        Mock, MockServer, ResponseTemplate,
    };

    #[tokio::test]
    async fn server_info_uses_current_package_and_protocol() {
        let config = DatadogConfig::new("api-key".into(), "app-key".into());
        let state = ServerState::new(config, OutputFormat::Json).unwrap();
        let server = DatadogMcpServer::new(state);

        let info = server.get_info();

        assert_eq!(info.server_info.name, "datadog-mcp");
        assert_eq!(info.server_info.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(info.protocol_version, ProtocolVersion::LATEST);
        assert!(info.capabilities.tools.is_some());
        assert!(info.instructions.is_some());
        assert_eq!(server.tool_router.list_all().len(), 205);
    }

    #[tokio::test]
    async fn toolset_selection_limits_registered_tools() {
        let options = ServerOptions {
            toolsets: Toolsets::parse("core,apm").unwrap(),
            ..ServerOptions::default()
        };
        let server = DatadogMcpServer::new(ServerState::deferred(OutputFormat::Json, options));

        assert!(server.tool_router.get("get_monitor").is_some());
        assert!(server.tool_router.get("search_events").is_some());
        assert!(server.tool_router.get("search_spans").is_some());
        assert!(server.tool_router.get("search_rum_events").is_none());
        assert!(server.tool_router.get("list_log_pipelines").is_none());
    }

    #[tokio::test]
    async fn deferred_server_metadata_and_read_only_rejections_do_not_load_credentials() {
        let state = ServerState::deferred(OutputFormat::Json, Default::default());
        let server = DatadogMcpServer::new(state);

        let _ = server.get_info();
        let result = server
            .create_monitor(Parameters(CreateMonitorInput {
                name: "Blocked".to_string(),
                monitor_type: "metric alert".to_string(),
                query: "avg(last_5m):avg:system.cpu.user{*} > 90".to_string(),
                message: None,
                tags: None,
                options: None,
            }))
            .await
            .unwrap();

        assert_eq!(result.is_error, Some(true));
        assert!(!server.state.is_context_initialized());
    }

    #[tokio::test]
    async fn write_tools_are_annotated_and_blocked_by_default() {
        let config = DatadogConfig::new("api-key".into(), "app-key".into());
        let state = ServerState::new(config, OutputFormat::Json).unwrap();
        let server = DatadogMcpServer::new(state);

        let write_tools = [
            "create_monitor",
            "update_monitor",
            "resolve_monitor_group",
            "delete_monitor",
            "create_dashboard",
            "update_dashboard",
            "delete_dashboard",
            "create_event",
            "create_downtime",
            "cancel_downtime",
            "create_synthetics_test",
            "update_synthetics_test",
            "trigger_synthetics_tests",
            "delete_synthetics_tests",
            "create_slack_channel",
            "update_slack_channel",
            "delete_slack_channel",
            "cleanup_cache",
            "add_case_comment",
            "cancel_experiment",
            "cancel_workflow_instance",
            "conclude_experiment",
            "create_case",
            "create_case_project",
            "create_derived_metric",
            "create_experiment",
            "create_feature_flag",
            "create_notebook",
            "create_observability_pipeline",
            "create_reference_table",
            "create_workflow",
            "delete_apm_retention_filter",
            "delete_derived_metric",
            "delete_log_archive",
            "delete_log_index",
            "delete_log_pipeline",
            "delete_notebook",
            "delete_observability_pipeline",
            "delete_rum_metric",
            "delete_rum_operation",
            "delete_rum_retention_filter",
            "delete_security_detection_rule",
            "delete_security_suppression",
            "delete_waf_custom_rule",
            "delete_waf_exclusion_filter",
            "delete_workflow",
            "execute_workflow",
            "link_cases",
            "manage_metric_tag_configuration",
            "move_log_archive",
            "move_log_index",
            "move_log_pipeline",
            "mute_security_findings",
            "reorder_apm_retention_filters",
            "reorder_rum_retention_filters",
            "set_feature_flag_environment_state",
            "start_experiment",
            "triage_security_signals",
            "unlink_cases",
            "update_case",
            "update_derived_metric",
            "update_error_tracking_issue",
            "update_feature_flag_allocations",
            "update_flaky_test_states",
            "update_notebook",
            "update_observability_pipeline",
            "update_workflow",
            "upsert_apm_retention_filter",
            "upsert_log_archive",
            "upsert_log_index",
            "upsert_log_pipeline",
            "upsert_reference_table_rows",
            "upsert_rum_metric",
            "upsert_rum_operation",
            "upsert_rum_retention_filter",
            "upsert_security_detection_rule",
            "upsert_security_suppression",
            "upsert_waf_custom_rule",
            "upsert_waf_exclusion_filter",
        ];
        for tool in server.tool_router.list_all() {
            let annotations = tool
                .annotations
                .as_ref()
                .unwrap_or_else(|| panic!("{} has no annotations", tool.name));
            assert_eq!(
                annotations.read_only_hint,
                Some(!write_tools.contains(&tool.name.as_ref())),
                "unexpected access annotation for {}",
                tool.name
            );
        }

        let create_monitor = server.tool_router.get("create_monitor").unwrap();
        assert_eq!(
            create_monitor
                .annotations
                .as_ref()
                .unwrap()
                .destructive_hint,
            Some(false)
        );

        let resolve_monitor_group = server.tool_router.get("resolve_monitor_group").unwrap();
        let annotations = resolve_monitor_group.annotations.as_ref().unwrap();
        assert_eq!(annotations.destructive_hint, Some(true));
        assert_eq!(annotations.idempotent_hint, Some(true));

        let result = server
            .create_monitor(Parameters(CreateMonitorInput {
                name: "Blocked".to_string(),
                monitor_type: "metric alert".to_string(),
                query: "avg(last_5m):avg:system.cpu.user{*} > 90".to_string(),
                message: None,
                tags: None,
                options: None,
            }))
            .await
            .unwrap();
        assert_eq!(result.is_error, Some(true));
        assert_eq!(result.structured_content.unwrap()["status"], "error");

        let result = server
            .resolve_monitor_group(Parameters(ResolveMonitorGroupInput {
                monitor_id: crate::ids::MonitorId(42),
                group_name: "env:prod,database_instance:old".to_string(),
            }))
            .await
            .unwrap();
        assert_eq!(result.is_error, Some(true));
        assert_eq!(result.structured_content.unwrap()["status"], "error");
    }

    #[tokio::test]
    async fn datadog_api_failures_are_tool_errors() {
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/monitor/42"))
            .respond_with(ResponseTemplate::new(404).set_body_string("not found"))
            .mount(&mock_server)
            .await;

        let config =
            DatadogConfig::new("api-key".into(), "app-key".into()).with_base_url(mock_server.uri());
        let state = ServerState::new(config, OutputFormat::Json).unwrap();
        let server = DatadogMcpServer::new(state);
        let result = server
            .get_monitor(Parameters(GetMonitorInput {
                monitor_id: crate::ids::MonitorId(42),
                group_states: None,
                with_downtimes: None,
            }))
            .await
            .unwrap();

        assert_eq!(result.is_error, Some(true));
        assert_eq!(result.structured_content.unwrap()["status"], "error");
    }
}
