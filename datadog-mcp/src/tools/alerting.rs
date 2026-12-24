//! Monitor validation, monitor group search, and SLO search tools

use super::support::{query_params, retrieved};
use crate::response::{CachePolicy, ToolOutput};
use crate::state::ToolContext;
use crate::tool_inputs::{DefinitionInput, SearchMonitorGroupsInput, SearchSlosInput};
use serde_json::json;

pub async fn validate_monitor(
    ctx: ToolContext,
    input: DefinitionInput,
) -> anyhow::Result<ToolOutput> {
    let data = ctx
        .alerting_api()
        .validate_monitor(&input.definition)
        .await?;
    ToolOutput::from_data(
        &data,
        "Monitor definition is valid",
        json!({ "valid": true }),
        CachePolicy::Never,
    )
}

pub async fn search_monitor_groups(
    ctx: ToolContext,
    input: SearchMonitorGroupsInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "query" => input.query,
        "page" => input.page,
        "per_page" => input.per_page,
        "sort" => input.sort,
    );
    retrieved(
        ctx.alerting_api().search_monitor_groups(&params).await,
        "monitor group search results",
    )
}

pub async fn search_slos(ctx: ToolContext, input: SearchSlosInput) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "query" => input.query,
        "page[size]" => input.page_size,
        "page[number]" => input.page_number,
    );
    retrieved(
        ctx.alerting_api().search_slos(&params).await,
        "SLO search results",
    )
}
