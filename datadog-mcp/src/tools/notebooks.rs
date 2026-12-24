//! Notebook tools

use super::support::{changed, deleted, query_params, retrieved};
use crate::response::ToolOutput;
use crate::state::ToolContext;
use crate::tool_inputs::{AttributesInput, IdInput, SearchNotebooksInput, UpdateAttributesInput};
use serde_json::json;
use tracing::info;

pub async fn get_notebooks(ctx: ToolContext) -> anyhow::Result<ToolOutput> {
    info!("Getting Datadog notebooks");

    let api = ctx.notebooks_api();
    let result = api.list_notebooks().await;

    tool_response_with_fields!(
        result,
        cache("notebooks"),
        data,
        {
            let notebooks = data.data.as_ref().map(|n| n.len()).unwrap_or(0);
            format!("Retrieved {} notebooks", notebooks)
        },
        {
            let notebooks = data.data.as_ref().map(|n| n.len()).unwrap_or(0);
            json!({
                "total_notebooks": notebooks,
            })
        }
    )
}

pub async fn search_notebooks(
    ctx: ToolContext,
    input: SearchNotebooksInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "query" => input.query,
        "author_handle" => input.author_handle,
        "include_cells" => Some(input.include_cells.unwrap_or(false)),
        "is_template" => input.is_template,
        "count" => input.count,
        "start" => input.start,
    );
    retrieved(
        ctx.notebooks_api().search_notebooks(&params).await,
        "notebooks",
    )
}

pub async fn get_notebook(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.notebooks_api().get_notebook(&input.id).await,
        "notebook",
    )
}

pub async fn create_notebook(
    ctx: ToolContext,
    input: AttributesInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.notebooks_api().create_notebook(&input.attributes).await,
        "Created notebook",
    )
}

pub async fn update_notebook(
    ctx: ToolContext,
    input: UpdateAttributesInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.notebooks_api()
            .update_notebook(&input.id, &input.attributes)
            .await,
        format!("Replaced notebook {}", input.id),
    )
}

pub async fn delete_notebook(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    deleted(
        ctx.notebooks_api().delete_notebook(&input.id).await,
        format!("Deleted notebook {}", input.id),
    )
}
