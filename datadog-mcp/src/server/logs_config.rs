use super::DatadogMcpServer;
use crate::tool_inputs::*;
use crate::tools;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData},
    tool, tool_router,
};

#[rustfmt::skip]
#[tool_router(router = logs_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "Aggregate logs into counts, statistics, or timeseries grouped by facets (e.g. error count by service, p99 @duration over time). Complements search_logs for analytics questions.", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn aggregate_logs(&self, Parameters(input): Parameters<AggregateLogsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::aggregate_logs(self.state.tool_context(), input))
    }

    #[tool(description = "List log pipelines with their processors, in evaluation order", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn list_log_pipelines(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::list_log_pipelines(self.state.tool_context()))
    }

    #[tool(description = "Get one log pipeline's full configuration", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_log_pipeline(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_log_pipeline(self.state.tool_context(), input))
    }

    #[tool(description = "Create a log pipeline, or replace one when id is given. definition: {name, is_enabled, filter {query}, processors [...]}; an update replaces the whole pipeline, so start from get_log_pipeline", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = true))]
    pub async fn upsert_log_pipeline(&self, Parameters(input): Parameters<UpsertDefinitionInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::upsert_log_pipeline(self.state.tool_context(), input))
    }

    #[tool(description = "Permanently delete a log pipeline", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_log_pipeline(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::delete_log_pipeline(self.state.tool_context(), input))
    }

    #[tool(description = "Move a log pipeline to a zero-based position in the evaluation order", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn move_log_pipeline(&self, Parameters(input): Parameters<MoveInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::move_log_pipeline(self.state.tool_context(), input))
    }

    #[tool(description = "List log indexes with filters, retention, and daily quotas", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn list_log_indexes(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::list_log_indexes(self.state.tool_context()))
    }

    #[tool(description = "Get one log index by name", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_log_index(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_log_index(self.state.tool_context(), input))
    }

    #[tool(description = "Create a log index, or replace the index named by id. definition: {name, filter {query}, num_retention_days, daily_limit, exclusion_filters [...]}", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = true))]
    pub async fn upsert_log_index(&self, Parameters(input): Parameters<UpsertDefinitionInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::upsert_log_index(self.state.tool_context(), input))
    }

    #[tool(description = "Permanently delete a log index by name", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_log_index(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::delete_log_index(self.state.tool_context(), input))
    }

    #[tool(description = "Move a log index to a zero-based position in the routing order", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn move_log_index(&self, Parameters(input): Parameters<MoveInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::move_log_index(self.state.tool_context(), input))
    }

    #[tool(description = "List log archives and their destinations", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn list_log_archives(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::list_log_archives(self.state.tool_context()))
    }

    #[tool(description = "Get one log archive's configuration", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_log_archive(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_log_archive(self.state.tool_context(), input))
    }

    #[tool(description = "Create a log archive, or replace one when id is given. attributes: {name, query, destination {type: s3|gcs|azure, ...}, include_tags, rehydration_tags}", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = true))]
    pub async fn upsert_log_archive(&self, Parameters(input): Parameters<UpsertAttributesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::upsert_log_archive(self.state.tool_context(), input))
    }

    #[tool(description = "Delete a log archive configuration; archived data is not removed", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_log_archive(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::delete_log_archive(self.state.tool_context(), input))
    }

    #[tool(description = "Move a log archive to a zero-based position in the archive order", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn move_log_archive(&self, Parameters(input): Parameters<MoveInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::move_log_archive(self.state.tool_context(), input))
    }
}
