use super::DatadogMcpServer;
use crate::tool_inputs::*;
use crate::tools;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData},
    tool, tool_router,
};

#[rustfmt::skip]
#[tool_router(router = notebooks_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "Search notebooks by name, author, or template status", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_notebooks(&self, Parameters(input): Parameters<SearchNotebooksInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_notebooks(self.state.tool_context(), input))
    }

    #[tool(description = "Get a notebook with all of its cells by numeric notebook ID", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_notebook(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_notebook(self.state.tool_context(), input))
    }

    #[tool(description = "Create a notebook. attributes: {name, cells: [{type: notebook_cells, attributes: {definition: {type: markdown|timeseries|toplist|log_stream|..., ...}}}], time: {live_span: 1h}, status: published}", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn create_notebook(&self, Parameters(input): Parameters<AttributesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::create_notebook(self.state.tool_context(), input))
    }

    #[tool(description = "Replace a notebook's name, cells, and time; send every cell to keep (start from get_notebook), since omitted cells are removed", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn update_notebook(&self, Parameters(input): Parameters<UpdateAttributesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::update_notebook(self.state.tool_context(), input))
    }

    #[tool(description = "Permanently delete a notebook", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_notebook(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::delete_notebook(self.state.tool_context(), input))
    }
}
