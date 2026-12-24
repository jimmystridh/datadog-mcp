use super::DatadogMcpServer;
use crate::tool_inputs::*;
use crate::tools;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData},
    tool, tool_router,
};

#[rustfmt::skip]
#[tool_router(router = alerting_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "Validate a monitor definition ({type, query, name, message, options, ...}) without creating it; returns Datadog's validation errors as a tool error when invalid", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn validate_monitor(&self, Parameters(input): Parameters<DefinitionInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::validate_monitor(self.state.tool_context(), input))
    }

    #[tool(description = "Search monitor groups across all monitors by status, tag, or name, with per-group state and last-triggered times", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_monitor_groups(&self, Parameters(input): Parameters<SearchMonitorGroupsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_monitor_groups(self.state.tool_context(), input))
    }

    #[tool(description = "Search SLOs by name, tag, or type, including status, error budget, and targets", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_slos(&self, Parameters(input): Parameters<SearchSlosInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_slos(self.state.tool_context(), input))
    }
}
