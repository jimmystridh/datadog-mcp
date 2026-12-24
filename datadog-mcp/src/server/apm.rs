use super::DatadogMcpServer;
use crate::tool_inputs::*;
use crate::tools;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData},
    tool, tool_router,
};

#[rustfmt::skip]
#[tool_router(router = apm_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "Search indexed APM spans with span search syntax (service:web resource_name:\"GET /users\" @http.status_code:500 status:error). Returns full span attributes, newest first; follow next_cursor for more.", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_spans(&self, Parameters(input): Parameters<EventSearchInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_spans(self.state.tool_context(), input))
    }

    #[tool(description = "Aggregate APM spans into counts, percentiles, or timeseries grouped by facets such as service or resource_name (e.g. p95 @duration by service)", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn aggregate_spans(&self, Parameters(input): Parameters<EventAggregateInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::aggregate_spans(self.state.tool_context(), input))
    }

    #[tool(description = "Fetch every indexed span of one APM trace by trace ID, oldest first, to reconstruct the call tree from parent_id relationships", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_trace(&self, Parameters(input): Parameters<GetTraceInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_trace(self.state.tool_context(), input))
    }

    #[tool(description = "List APM services reporting in an environment", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_apm_services(&self, Parameters(input): Parameters<GetApmServicesInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_apm_services(self.state.tool_context(), input))
    }

    #[tool(description = "List APM retention filters in execution order", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn list_apm_retention_filters(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::list_apm_retention_filters(self.state.tool_context()))
    }

    #[tool(description = "Get one APM retention filter by ID", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_apm_retention_filter(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_apm_retention_filter(self.state.tool_context(), input))
    }

    #[tool(description = "Create an APM retention filter, or replace one when id is given. Attributes: name, enabled, filter {query}, filter_type spans-sampling-processor, rate (0–1), optional trace_rate", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = true))]
    pub async fn upsert_apm_retention_filter(&self, Parameters(input): Parameters<UpsertAttributesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::upsert_apm_retention_filter(self.state.tool_context(), input))
    }

    #[tool(description = "Delete an APM retention filter", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_apm_retention_filter(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::delete_apm_retention_filter(self.state.tool_context(), input))
    }

    #[tool(description = "Set the execution order of APM retention filters; ids must list every filter in the desired order", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn reorder_apm_retention_filters(&self, Parameters(input): Parameters<ReorderInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::reorder_apm_retention_filters(self.state.tool_context(), input))
    }
}
