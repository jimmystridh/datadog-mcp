//! An in-process MCP session, so every command goes through the same tool router,
//! input validation, write gate, and toolset selection as the MCP server.

use anyhow::{Context, Result};
use datadog_mcp::{server::DatadogMcpServer, state::ServerState};
use rmcp::{
    model::{CallToolRequestParams, CallToolResult, JsonObject, Tool},
    service::RunningService,
    RoleClient, ServiceExt,
};

const PIPE_BUFFER_BYTES: usize = 64 * 1024;

pub struct Session {
    client: RunningService<RoleClient, ()>,
}

impl Session {
    pub async fn start(state: ServerState) -> Result<Self> {
        let (server_io, client_io) = tokio::io::duplex(PIPE_BUFFER_BYTES);
        let server = DatadogMcpServer::new(state);
        tokio::spawn(async move {
            if let Ok(running) = server.serve(server_io).await {
                let _ = running.waiting().await;
            }
        });
        let client =
            ().serve(client_io)
                .await
                .context("failed to start the in-process MCP session")?;
        Ok(Self { client })
    }

    pub async fn tools(&self) -> Result<Vec<Tool>> {
        Ok(self.client.peer().list_all_tools().await?)
    }

    pub async fn call(&self, tool: &str, arguments: JsonObject) -> Result<CallToolResult> {
        self.client
            .call_tool(CallToolRequestParams::new(tool.to_string()).with_arguments(arguments))
            .await
            .map_err(|error| anyhow::anyhow!("{tool}: {error}"))
    }

    pub async fn close(self) {
        let _ = self.client.cancel().await;
    }
}
