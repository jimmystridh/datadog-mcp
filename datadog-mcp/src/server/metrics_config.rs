use super::DatadogMcpServer;
use crate::tool_inputs::*;
use crate::tools;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData},
    tool, tool_router,
};

#[rustfmt::skip]
#[tool_router(router = metrics_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "List the tag keys (and optionally values) reported for a metric, to discover what a metric can be filtered and grouped by", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_metric_tags(&self, Parameters(input): Parameters<MetricTagsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_metric_tags(self.state.tool_context(), input))
    }

    #[tool(description = "Get a metric's indexed and ingested series volume", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_metric_volume(&self, Parameters(input): Parameters<MetricVolumeInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_metric_volume(self.state.tool_context(), input))
    }

    #[tool(description = "Show which tag keys drive a metric's cardinality", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_metric_tag_cardinalities(&self, Parameters(input): Parameters<MetricNameInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_metric_tag_cardinalities(self.state.tool_context(), input))
    }

    #[tool(description = "Estimate the indexed series count a proposed Metrics without Limits tag configuration would produce", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn estimate_metric_cardinality(&self, Parameters(input): Parameters<EstimateMetricCardinalityInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::estimate_metric_cardinality(self.state.tool_context(), input))
    }

    #[tool(description = "Get a metric's Metrics without Limits tag configuration (indexed tag allowlist or denylist)", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_metric_tag_configuration(&self, Parameters(input): Parameters<MetricNameInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_metric_tag_configuration(self.state.tool_context(), input))
    }

    #[tool(description = "Create, update, or delete a metric's Metrics without Limits tag configuration. This changes which tags are queryable and what is billed", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = true))]
    pub async fn manage_metric_tag_configuration(&self, Parameters(input): Parameters<ManageMetricTagsInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::manage_metric_tag_configuration(self.state.tool_context(), input))
    }

    #[tool(description = "Get a derived metric's formula and queries", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_derived_metric(&self, Parameters(input): Parameters<MetricNameInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_derived_metric(self.state.tool_context(), input))
    }

    #[tool(description = "Create a derived metric computed from a formula over existing metric queries", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn create_derived_metric(&self, Parameters(input): Parameters<DerivedMetricInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::create_derived_metric(self.state.tool_context(), input))
    }

    #[tool(description = "Replace a derived metric's definition", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn update_derived_metric(&self, Parameters(input): Parameters<DerivedMetricInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::update_derived_metric(self.state.tool_context(), input))
    }

    #[tool(description = "Delete a derived metric", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_derived_metric(&self, Parameters(input): Parameters<MetricNameInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::delete_derived_metric(self.state.tool_context(), input))
    }
}
