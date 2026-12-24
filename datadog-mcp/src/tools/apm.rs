//! APM span, trace, service, and retention-filter tools

use super::support::{aggregated, changed, deleted, event_aggregation, event_search, retrieved};
use crate::response::ToolOutput;
use crate::state::ToolContext;
use crate::tool_inputs::{
    EventAggregateInput, EventSearchInput, GetApmServicesInput, GetTraceInput, IdInput,
    ReorderInput, SearchOrder, UpsertAttributesInput,
};

pub async fn search_spans(ctx: ToolContext, input: EventSearchInput) -> anyhow::Result<ToolOutput> {
    let search = event_search(input, "now-15m")?;
    retrieved(ctx.apm_api().search_spans(&search).await, "spans")
}

pub async fn aggregate_spans(
    ctx: ToolContext,
    input: EventAggregateInput,
) -> anyhow::Result<ToolOutput> {
    let aggregation = event_aggregation(input, "now-15m")?;
    aggregated(ctx.apm_api().aggregate_spans(&aggregation).await, "spans")
}

pub async fn get_trace(ctx: ToolContext, input: GetTraceInput) -> anyhow::Result<ToolOutput> {
    let trace_id = input.trace_id.trim();
    if trace_id.is_empty() || !trace_id.chars().all(|c| c.is_ascii_hexdigit()) {
        anyhow::bail!("trace_id must be a decimal or hexadecimal trace ID");
    }
    let search = event_search(
        EventSearchInput {
            query: Some(format!("trace_id:{trace_id}")),
            from: input.from,
            to: input.to,
            limit: Some(input.limit.unwrap_or(1000)),
            cursor: None,
            order: Some(SearchOrder::OldestFirst),
        },
        "now-24h",
    )?;
    retrieved(
        ctx.apm_api().search_spans(&search).await,
        &format!("spans in trace {trace_id}"),
    )
}

pub async fn get_apm_services(
    ctx: ToolContext,
    input: GetApmServicesInput,
) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.apm_api().list_services(&input.environment).await,
        "APM services",
    )
}

pub async fn list_apm_retention_filters(ctx: ToolContext) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.apm_api().list_retention_filters().await,
        "APM retention filters",
    )
}

pub async fn get_apm_retention_filter(
    ctx: ToolContext,
    input: IdInput,
) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.apm_api().get_retention_filter(&input.id).await,
        "APM retention filter",
    )
}

pub async fn upsert_apm_retention_filter(
    ctx: ToolContext,
    input: UpsertAttributesInput,
) -> anyhow::Result<ToolOutput> {
    let api = ctx.apm_api();
    match input.id {
        Some(id) => changed(
            api.update_retention_filter(&id, &input.attributes).await,
            format!("Updated APM retention filter {id}"),
        ),
        None => changed(
            api.create_retention_filter(&input.attributes).await,
            "Created APM retention filter",
        ),
    }
}

pub async fn delete_apm_retention_filter(
    ctx: ToolContext,
    input: IdInput,
) -> anyhow::Result<ToolOutput> {
    deleted(
        ctx.apm_api().delete_retention_filter(&input.id).await,
        format!("Deleted APM retention filter {}", input.id),
    )
}

pub async fn reorder_apm_retention_filters(
    ctx: ToolContext,
    input: ReorderInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.apm_api().reorder_retention_filters(&input.ids).await,
        format!("Reordered {} APM retention filters", input.ids.len()),
    )
}
