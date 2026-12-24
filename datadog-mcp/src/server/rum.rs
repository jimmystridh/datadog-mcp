use super::DatadogMcpServer;
use crate::tool_inputs::*;
use crate::tools;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData},
    tool, tool_router,
};

#[rustfmt::skip]
#[tool_router(router = rum_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "Search RUM events (sessions, views, actions, errors, resources, long tasks, vitals), e.g. @type:error @application.id:<id> @view.url_path:/checkout; newest first", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_rum_events(&self, Parameters(input): Parameters<EventSearchInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_rum_events(self.state.tool_context(), input))
    }

    #[tool(description = "Aggregate RUM events into counts, percentiles, or timeseries, e.g. p75 @view.largest_contentful_paint by @view.url_path", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn aggregate_rum_events(&self, Parameters(input): Parameters<EventAggregateInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::aggregate_rum_events(self.state.tool_context(), input))
    }

    #[tool(description = "List RUM applications with their IDs and types", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_rum_applications(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_rum_applications(self.state.tool_context()))
    }

    #[tool(description = "List RUM operations (user journeys tracked for success, failure, and abandonment)", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_rum_operations(&self, Parameters(input): Parameters<SearchRumOperationsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_rum_operations(self.state.tool_context(), input))
    }

    #[tool(description = "Create a UI-configured RUM operation, or replace one when id is given", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = true))]
    pub async fn upsert_rum_operation(&self, Parameters(input): Parameters<UpsertAttributesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::upsert_rum_operation(self.state.tool_context(), input))
    }

    #[tool(description = "Delete a UI-configured RUM operation", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_rum_operation(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::delete_rum_operation(self.state.tool_context(), input))
    }

    #[tool(description = "List custom RUM-based metrics", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_rum_metrics(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_rum_metrics(self.state.tool_context()))
    }

    #[tool(description = "Create a RUM-based metric, or update it when a metric with that name exists", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn upsert_rum_metric(&self, Parameters(input): Parameters<UpsertRumMetricInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::upsert_rum_metric(self.state.tool_context(), input))
    }

    #[tool(description = "Delete a RUM-based metric", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_rum_metric(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::delete_rum_metric(self.state.tool_context(), input))
    }

    #[tool(description = "List a RUM application's retention filters in evaluation order", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_rum_retention_filters(&self, Parameters(input): Parameters<RumApplicationInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_rum_retention_filters(self.state.tool_context(), input))
    }

    #[tool(description = "Create a RUM retention filter, or update one when filter_id is given. Changes which sessions are retained", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = true))]
    pub async fn upsert_rum_retention_filter(&self, Parameters(input): Parameters<UpsertRumRetentionFilterInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::upsert_rum_retention_filter(self.state.tool_context(), input))
    }

    #[tool(description = "Delete a RUM retention filter", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_rum_retention_filter(&self, Parameters(input): Parameters<RumRetentionFilterInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::delete_rum_retention_filter(self.state.tool_context(), input))
    }

    #[tool(description = "Set the evaluation order of a RUM application's retention filters", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn reorder_rum_retention_filters(&self, Parameters(input): Parameters<ReorderRumRetentionFiltersInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::reorder_rum_retention_filters(self.state.tool_context(), input))
    }
}
