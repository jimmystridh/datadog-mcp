use super::DatadogMcpServer;
use crate::tool_inputs::*;
use crate::tools;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData},
    tool, tool_router,
};

#[rustfmt::skip]
#[tool_router(router = cases_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "Search Case Management cases by status, priority, project, or text", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_cases(&self, Parameters(input): Parameters<SearchCasesInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_cases(self.state.tool_context(), input))
    }

    #[tool(description = "Get one case by UUID or key, with status, priority, assignee, and attributes", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_case(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_case(self.state.tool_context(), input))
    }

    #[tool(description = "Create a case in a project", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn create_case(&self, Parameters(input): Parameters<CreateCaseInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::create_case(self.state.tool_context(), input))
    }

    #[tool(description = "Update a case's title, description, priority, status, or assignee; each given field is applied in turn", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn update_case(&self, Parameters(input): Parameters<UpdateCaseInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::update_case(self.state.tool_context(), input))
    }

    #[tool(description = "Add a markdown comment to a case", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn add_case_comment(&self, Parameters(input): Parameters<AddCaseCommentInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::add_case_comment(self.state.tool_context(), input))
    }

    #[tool(description = "List Case Management projects", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn list_case_projects(&self) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::list_case_projects(self.state.tool_context()))
    }

    #[tool(description = "Get one Case Management project", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_case_project(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_case_project(self.state.tool_context(), input))
    }

    #[tool(description = "Create a Case Management project", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn create_case_project(&self, Parameters(input): Parameters<CreateCaseProjectInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::create_case_project(self.state.tool_context(), input))
    }

    #[tool(description = "List the links of a case, incident, or page", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_case_links(&self, Parameters(input): Parameters<GetCaseLinksInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_case_links(self.state.tool_context(), input))
    }

    #[tool(description = "Create a directional link from a case to another case, incident, or page (blocks, causes, duplicates, ...)", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn link_cases(&self, Parameters(input): Parameters<LinkCasesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::link_cases(self.state.tool_context(), input))
    }

    #[tool(description = "Remove a case link by link ID", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn unlink_cases(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::unlink_cases(self.state.tool_context(), input))
    }
}
