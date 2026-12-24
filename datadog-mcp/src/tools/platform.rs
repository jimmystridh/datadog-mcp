//! Cross-product lookup tools: v2 events, incidents, hosts, processes, catalog, users, audit

use super::support::{event_search, query_params, retrieved};
use crate::response::{CachePolicy, ToolOutput};
use crate::state::ToolContext;
use crate::tool_inputs::{
    EventSearchInput, IdInput, SearchCatalogEntitiesInput, SearchHostsInput, SearchIncidentsInput,
    SearchProcessesInput, SearchUsersInput,
};
use serde_json::json;

pub async fn search_events(
    ctx: ToolContext,
    input: EventSearchInput,
) -> anyhow::Result<ToolOutput> {
    let search = event_search(input, "now-1h")?;
    retrieved(ctx.platform_api().search_events(&search).await, "events")
}

pub async fn get_incident(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    retrieved(ctx.platform_api().get_incident(&input.id).await, "incident")
}

pub async fn search_incidents(
    ctx: ToolContext,
    input: SearchIncidentsInput,
) -> anyhow::Result<ToolOutput> {
    let sort = if input.newest_first.unwrap_or(true) {
        "-created"
    } else {
        "created"
    };
    let params = query_params!(
        "query" => Some(input.query),
        "sort" => Some(sort),
        "page[size]" => input.page_size,
        "page[offset]" => input.page_offset,
    );
    retrieved(
        ctx.platform_api().search_incidents(&params).await,
        "incident search results",
    )
}

pub async fn search_hosts(ctx: ToolContext, input: SearchHostsInput) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "filter" => input.filter,
        "sort_field" => input.sort_field,
        "sort_dir" => input.sort_dir,
        "start" => input.start,
        "count" => Some(input.count.unwrap_or(100)),
        "from" => input.from,
    );
    let data = ctx.platform_api().search_hosts(&params).await?;
    let hosts = data["host_list"].as_array().map_or(0, Vec::len);
    ToolOutput::from_data(
        &data,
        format!("Retrieved {hosts} hosts"),
        json!({ "result_count": hosts, "total_matching": data["total_matching"] }),
        CachePolicy::Never,
    )
}

pub async fn search_processes(
    ctx: ToolContext,
    input: SearchProcessesInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "search" => input.search,
        "tags" => input.tags,
        "from" => input.from,
        "to" => input.to,
        "page[limit]" => Some(input.limit.unwrap_or(1000)),
        "page[cursor]" => input.cursor,
    );
    retrieved(
        ctx.platform_api().search_processes(&params).await,
        "processes",
    )
}

pub async fn search_catalog_entities(
    ctx: ToolContext,
    input: SearchCatalogEntitiesInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "filter[name]" => input.name,
        "filter[kind]" => input.kind,
        "filter[owner]" => input.owner,
        "filter[ref]" => input.reference,
        "include" => input.include,
        "page[limit]" => Some(input.limit.unwrap_or(100)),
        "page[offset]" => input.offset,
    );
    retrieved(
        ctx.platform_api().list_catalog_entities(&params).await,
        "catalog entities",
    )
}

pub async fn search_users(ctx: ToolContext, input: SearchUsersInput) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "filter" => input.filter,
        "filter[status]" => input.status,
        "page[size]" => input.page_size,
        "page[number]" => input.page_number,
    );
    retrieved(ctx.platform_api().search_users(&params).await, "users")
}

pub async fn search_audit_events(
    ctx: ToolContext,
    input: EventSearchInput,
) -> anyhow::Result<ToolOutput> {
    let search = event_search(input, "now-1d")?;
    retrieved(
        ctx.platform_api().search_audit_events(&search).await,
        "Audit Trail events",
    )
}
