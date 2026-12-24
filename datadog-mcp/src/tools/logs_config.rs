//! Log analytics and log pipeline, index, and archive configuration tools

use super::support::{aggregated, changed, deleted, event_aggregation, retrieved};
use crate::response::ToolOutput;
use crate::state::ToolContext;
use crate::tool_inputs::{
    AggregateLogsInput, IdInput, MoveInput, UpsertAttributesInput, UpsertDefinitionInput,
};

pub async fn aggregate_logs(
    ctx: ToolContext,
    input: AggregateLogsInput,
) -> anyhow::Result<ToolOutput> {
    let aggregation = event_aggregation(input.aggregate, "now-15m")?;
    let indexes = input.indexes.unwrap_or_default();
    aggregated(
        ctx.logs_api().aggregate_logs(&aggregation, &indexes).await,
        "logs",
    )
}

pub async fn list_log_pipelines(ctx: ToolContext) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.logs_config_api().list_pipelines().await,
        "log pipelines",
    )
}

pub async fn get_log_pipeline(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.logs_config_api().get_pipeline(&input.id).await,
        "log pipeline",
    )
}

pub async fn upsert_log_pipeline(
    ctx: ToolContext,
    input: UpsertDefinitionInput,
) -> anyhow::Result<ToolOutput> {
    let api = ctx.logs_config_api();
    match input.id {
        Some(id) => changed(
            api.update_pipeline(&id, &input.definition).await,
            format!("Replaced log pipeline {id}"),
        ),
        None => changed(
            api.create_pipeline(&input.definition).await,
            "Created log pipeline",
        ),
    }
}

pub async fn delete_log_pipeline(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    deleted(
        ctx.logs_config_api().delete_pipeline(&input.id).await,
        format!("Deleted log pipeline {}", input.id),
    )
}

pub async fn move_log_pipeline(ctx: ToolContext, input: MoveInput) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.logs_config_api()
            .move_pipeline(&input.id, input.position)
            .await,
        format!(
            "Moved log pipeline {} to position {}",
            input.id, input.position
        ),
    )
}

pub async fn list_log_indexes(ctx: ToolContext) -> anyhow::Result<ToolOutput> {
    retrieved(ctx.logs_config_api().list_indexes().await, "log indexes")
}

pub async fn get_log_index(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.logs_config_api().get_index(&input.id).await,
        "log index",
    )
}

pub async fn upsert_log_index(
    ctx: ToolContext,
    input: UpsertDefinitionInput,
) -> anyhow::Result<ToolOutput> {
    let api = ctx.logs_config_api();
    match input.id {
        Some(name) => changed(
            api.update_index(&name, &input.definition).await,
            format!("Replaced log index {name}"),
        ),
        None => changed(
            api.create_index(&input.definition).await,
            "Created log index",
        ),
    }
}

pub async fn delete_log_index(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    deleted(
        ctx.logs_config_api().delete_index(&input.id).await,
        format!("Deleted log index {}", input.id),
    )
}

pub async fn move_log_index(ctx: ToolContext, input: MoveInput) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.logs_config_api()
            .move_index(&input.id, input.position)
            .await,
        format!(
            "Moved log index {} to position {}",
            input.id, input.position
        ),
    )
}

pub async fn list_log_archives(ctx: ToolContext) -> anyhow::Result<ToolOutput> {
    retrieved(ctx.logs_config_api().list_archives().await, "log archives")
}

pub async fn get_log_archive(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.logs_config_api().get_archive(&input.id).await,
        "log archive",
    )
}

pub async fn upsert_log_archive(
    ctx: ToolContext,
    input: UpsertAttributesInput,
) -> anyhow::Result<ToolOutput> {
    let api = ctx.logs_config_api();
    match input.id {
        Some(id) => changed(
            api.update_archive(&id, &input.attributes).await,
            format!("Replaced log archive {id}"),
        ),
        None => changed(
            api.create_archive(&input.attributes).await,
            "Created log archive",
        ),
    }
}

pub async fn delete_log_archive(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    deleted(
        ctx.logs_config_api().delete_archive(&input.id).await,
        format!("Deleted log archive {}", input.id),
    )
}

pub async fn move_log_archive(ctx: ToolContext, input: MoveInput) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.logs_config_api()
            .move_archive(&input.id, input.position)
            .await,
        format!(
            "Moved log archive {} to position {}",
            input.id, input.position
        ),
    )
}
