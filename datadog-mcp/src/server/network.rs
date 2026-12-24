use super::DatadogMcpServer;
use crate::tool_inputs::*;
use crate::tools;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData},
    tool, tool_router,
};

#[rustfmt::skip]
#[tool_router(router = networks_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "Search Network Device Monitoring devices (routers, switches, firewalls) by tag", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_ndm_devices(&self, Parameters(input): Parameters<SearchNdmDevicesInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_ndm_devices(self.state.tool_context(), input))
    }

    #[tool(description = "Get one network device's details", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_ndm_device(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_ndm_device(self.state.tool_context(), input))
    }

    #[tool(description = "List a network device's interfaces with status and optional IP addresses", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_ndm_interfaces(&self, Parameters(input): Parameters<SearchNdmInterfacesInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_ndm_interfaces(self.state.tool_context(), input))
    }

    #[tool(description = "Aggregate Cloud Network Monitoring connections (bytes, packets, retransmits, latency) grouped by tags such as client_service and server_service", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_network_connections(&self, Parameters(input): Parameters<NetworkAggregateInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_network_connections(self.state.tool_context(), input))
    }

    #[tool(description = "Aggregate DNS traffic (queries, failures, latency) grouped by tags such as network.dns_query", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_network_dns(&self, Parameters(input): Parameters<NetworkAggregateInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_network_dns(self.state.tool_context(), input))
    }
}

#[rustfmt::skip]
#[tool_router(router = observability_pipelines_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "List Observability Pipelines", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn list_observability_pipelines(&self, Parameters(input): Parameters<NumberedPageInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::list_observability_pipelines(self.state.tool_context(), input))
    }

    #[tool(description = "Get one Observability Pipeline's configuration (sources, processors, destinations)", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_observability_pipeline(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_observability_pipeline(self.state.tool_context(), input))
    }

    #[tool(description = "Validate an Observability Pipeline {name, config} without deploying it", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn validate_observability_pipeline(&self, Parameters(input): Parameters<AttributesInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::validate_observability_pipeline(self.state.tool_context(), input))
    }

    #[tool(description = "Create an Observability Pipeline from {name, config: {sources, processors, destinations}}", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn create_observability_pipeline(&self, Parameters(input): Parameters<AttributesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::create_observability_pipeline(self.state.tool_context(), input))
    }

    #[tool(description = "Replace an Observability Pipeline's name and config; deployed workers pick up the change", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn update_observability_pipeline(&self, Parameters(input): Parameters<UpdateAttributesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::update_observability_pipeline(self.state.tool_context(), input))
    }

    #[tool(description = "Delete an Observability Pipeline", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_observability_pipeline(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::delete_observability_pipeline(self.state.tool_context(), input))
    }
}

#[rustfmt::skip]
#[tool_router(router = analytics_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "Run a read-only DDSQL query across Datadog data (spans, logs, RUM, metrics, infrastructure tables). If the result reports the query is still running, call fetch_ddsql_query with its query_id", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn run_ddsql_query(&self, Parameters(input): Parameters<RunDdsqlQueryInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::run_ddsql_query(self.state.tool_context(), input))
    }

    #[tool(description = "Fetch the results of a DDSQL query that was still running", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn fetch_ddsql_query(&self, Parameters(input): Parameters<FetchDdsqlQueryInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::fetch_ddsql_query(self.state.tool_context(), input))
    }

    #[tool(description = "Run a Product Analytics scalar or timeseries query", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn query_product_analytics(&self, Parameters(input): Parameters<QueryProductAnalyticsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::query_product_analytics(self.state.tool_context(), input))
    }

    #[tool(description = "Search Cloud Cost Management savings recommendations (Datadog preview API)", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_cost_recommendations(&self, Parameters(input): Parameters<SearchCostRecommendationsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_cost_recommendations(self.state.tool_context(), input))
    }
}
