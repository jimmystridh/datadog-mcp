//! RUM event, application, operation, metric, and retention-filter tools

use super::support::{
    aggregated, changed, deleted, event_aggregation, event_search, query_params, retrieved,
};
use crate::response::ToolOutput;
use crate::state::ToolContext;
use crate::tool_inputs::{
    EventAggregateInput, EventSearchInput, IdInput, ReorderRumRetentionFiltersInput,
    RumApplicationInput, RumRetentionFilterInput, SearchRumOperationsInput, UpsertAttributesInput,
    UpsertRumMetricInput, UpsertRumRetentionFilterInput,
};

pub async fn search_rum_events(
    ctx: ToolContext,
    input: EventSearchInput,
) -> anyhow::Result<ToolOutput> {
    let search = event_search(input, "now-15m")?;
    retrieved(ctx.rum_api().search_events(&search).await, "RUM events")
}

pub async fn aggregate_rum_events(
    ctx: ToolContext,
    input: EventAggregateInput,
) -> anyhow::Result<ToolOutput> {
    let aggregation = event_aggregation(input, "now-15m")?;
    aggregated(
        ctx.rum_api().aggregate_events(&aggregation).await,
        "RUM events",
    )
}

pub async fn search_rum_applications(ctx: ToolContext) -> anyhow::Result<ToolOutput> {
    retrieved(ctx.rum_api().list_applications().await, "RUM applications")
}

pub async fn search_rum_operations(
    ctx: ToolContext,
    input: SearchRumOperationsInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "query" => input.query,
        "application_id" => input.application_id,
        "team" => input.team,
        "page[limit]" => input.limit,
        "page[offset]" => input.offset,
    );
    retrieved(
        ctx.rum_api().search_operations(&params).await,
        "RUM operations",
    )
}

pub async fn upsert_rum_operation(
    ctx: ToolContext,
    input: UpsertAttributesInput,
) -> anyhow::Result<ToolOutput> {
    let api = ctx.rum_api();
    match input.id {
        Some(id) => changed(
            api.update_operation(&id, &input.attributes).await,
            format!("Replaced RUM operation {id}"),
        ),
        None => changed(
            api.create_operation(&input.attributes).await,
            "Created RUM operation",
        ),
    }
}

pub async fn delete_rum_operation(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    deleted(
        ctx.rum_api().delete_operation(&input.id).await,
        format!("Deleted RUM operation {}", input.id),
    )
}

pub async fn search_rum_metrics(ctx: ToolContext) -> anyhow::Result<ToolOutput> {
    retrieved(ctx.rum_api().list_metrics().await, "RUM-based metrics")
}

pub async fn upsert_rum_metric(
    ctx: ToolContext,
    input: UpsertRumMetricInput,
) -> anyhow::Result<ToolOutput> {
    let api = ctx.rum_api();
    let id = &input.metric_id;
    match api.get_metric(id).await {
        Ok(_) => changed(
            api.update_metric(id, &input.attributes).await,
            format!("Updated RUM-based metric {id}"),
        ),
        Err(error) if error.is_not_found() => changed(
            api.create_metric(id, &input.attributes).await,
            format!("Created RUM-based metric {id}"),
        ),
        Err(error) => Err(error.into()),
    }
}

pub async fn delete_rum_metric(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    deleted(
        ctx.rum_api().delete_metric(&input.id).await,
        format!("Deleted RUM-based metric {}", input.id),
    )
}

pub async fn search_rum_retention_filters(
    ctx: ToolContext,
    input: RumApplicationInput,
) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.rum_api()
            .list_retention_filters(&input.application_id)
            .await,
        "RUM retention filters",
    )
}

pub async fn upsert_rum_retention_filter(
    ctx: ToolContext,
    input: UpsertRumRetentionFilterInput,
) -> anyhow::Result<ToolOutput> {
    let api = ctx.rum_api();
    let application = &input.application_id;
    match input.filter_id {
        Some(filter_id) => changed(
            api.update_retention_filter(application, &filter_id, &input.attributes)
                .await,
            format!("Updated RUM retention filter {filter_id}"),
        ),
        None => changed(
            api.create_retention_filter(application, &input.attributes)
                .await,
            "Created RUM retention filter",
        ),
    }
}

pub async fn delete_rum_retention_filter(
    ctx: ToolContext,
    input: RumRetentionFilterInput,
) -> anyhow::Result<ToolOutput> {
    deleted(
        ctx.rum_api()
            .delete_retention_filter(&input.application_id, &input.filter_id)
            .await,
        format!("Deleted RUM retention filter {}", input.filter_id),
    )
}

pub async fn reorder_rum_retention_filters(
    ctx: ToolContext,
    input: ReorderRumRetentionFiltersInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.rum_api()
            .reorder_retention_filters(&input.application_id, &input.filter_ids)
            .await,
        format!("Reordered {} RUM retention filters", input.filter_ids.len()),
    )
}
