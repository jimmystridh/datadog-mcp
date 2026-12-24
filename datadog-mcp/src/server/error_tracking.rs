use super::DatadogMcpServer;
use crate::tool_inputs::*;
use crate::tools;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData},
    tool, tool_router,
};

#[rustfmt::skip]
#[tool_router(router = error_tracking_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "Search Error Tracking issues (grouped errors from APM, logs, or RUM) ranked by occurrences, first seen, impact, or priority; requires track or persona", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_error_tracking_issues(&self, Parameters(input): Parameters<SearchErrorTrackingIssuesInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_error_tracking_issues(self.state.tool_context(), input))
    }

    #[tool(description = "Get one Error Tracking issue: error type and message, stack trace, first/last seen, versions, and state", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_error_tracking_issue(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_error_tracking_issue(self.state.tool_context(), input))
    }

    #[tool(description = "Change an Error Tracking issue's state (open, acknowledged, resolved, ignored, excluded) and/or assignee", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn update_error_tracking_issue(&self, Parameters(input): Parameters<UpdateErrorTrackingIssueInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::update_error_tracking_issue(self.state.tool_context(), input))
    }
}
