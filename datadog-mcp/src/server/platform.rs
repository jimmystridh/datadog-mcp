use super::DatadogMcpServer;
use crate::tool_inputs::*;
use crate::tools;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData},
    tool, tool_router,
};

#[rustfmt::skip]
#[tool_router(router = platform_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "Search the v2 event stream (alerts, deployments, configuration changes, custom events) with event search syntax, e.g. source:kubernetes status:error; newest first", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_events(&self, Parameters(input): Parameters<EventSearchInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_events(self.state.tool_context(), input))
    }

    #[tool(description = "Get one incident's details (title, severity, state, commander, impacts, fields) by incident ID or public number", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_incident(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_incident(self.state.tool_context(), input))
    }

    #[tool(description = "Search incidents by state, severity, or text, e.g. state:active severity:SEV-1", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_incidents(&self, Parameters(input): Parameters<SearchIncidentsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_incidents(self.state.tool_context(), input))
    }

    #[tool(description = "Search monitored hosts by name or tag with sorting and paging, including metrics, apps, and mute state", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_hosts(&self, Parameters(input): Parameters<SearchHostsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_hosts(self.state.tool_context(), input))
    }

    #[tool(description = "Search Live Processes by command line and tags (36-hour retention)", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_processes(&self, Parameters(input): Parameters<SearchProcessesInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_processes(self.state.tool_context(), input))
    }

    #[tool(description = "Search the Software Catalog for services, datastores, queues, systems, and APIs with ownership, on-call, and dependency relations", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_catalog_entities(&self, Parameters(input): Parameters<SearchCatalogEntitiesInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_catalog_entities(self.state.tool_context(), input))
    }

    #[tool(description = "Find users by email, name, or handle", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_users(&self, Parameters(input): Parameters<SearchUsersInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_users(self.state.tool_context(), input))
    }

    #[tool(description = "Search Audit Trail events (who changed what, API key usage, logins), e.g. @evt.name:Monitor @action:modified; defaults to the last day", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_audit_events(&self, Parameters(input): Parameters<EventSearchInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_audit_events(self.state.tool_context(), input))
    }
}
