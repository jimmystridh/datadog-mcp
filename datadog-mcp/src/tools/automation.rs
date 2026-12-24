//! Workflow Automation, reference table, feature flag, and experiment tools

use super::support::{changed, deleted, query_params, require_text, retrieved};
use crate::response::ToolOutput;
use crate::state::ToolContext;
use crate::tool_inputs::{
    AttributesInput, CancelExperimentInput, ConcludeExperimentInput, ExecuteWorkflowInput,
    GetReferenceTableRowsInput, IdInput, ListExperimentsInput, ListFeatureFlagEnvironmentsInput,
    ListFeatureFlagsInput, ListReferenceTableRowsInput, ListReferenceTablesInput,
    ListWorkflowInstancesInput, ListWorkflowsInput, SetFeatureFlagEnvironmentStateInput,
    UpdateAttributesInput, UpdateFeatureFlagAllocationsInput, UpsertReferenceTableRowsInput,
    WorkflowInstanceInput,
};
use serde_json::json;

pub async fn list_workflows(
    ctx: ToolContext,
    input: ListWorkflowsInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "filter[query]" => input.query,
        "filter[includeUnpublished]" => input.include_unpublished,
        "limit" => input.limit,
        "page" => input.page,
    );
    retrieved(
        ctx.workflows_api().list_workflows(&params).await,
        "workflows",
    )
}

pub async fn get_workflow(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.workflows_api().get_workflow(&input.id).await,
        "workflow",
    )
}

pub async fn create_workflow(
    ctx: ToolContext,
    input: AttributesInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.workflows_api().create_workflow(&input.attributes).await,
        "Created workflow",
    )
}

pub async fn update_workflow(
    ctx: ToolContext,
    input: UpdateAttributesInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.workflows_api()
            .update_workflow(&input.id, &input.attributes)
            .await,
        format!("Updated workflow {}", input.id),
    )
}

pub async fn delete_workflow(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    deleted(
        ctx.workflows_api().delete_workflow(&input.id).await,
        format!("Deleted workflow {}", input.id),
    )
}

pub async fn execute_workflow(
    ctx: ToolContext,
    input: ExecuteWorkflowInput,
) -> anyhow::Result<ToolOutput> {
    let payload = input.payload.unwrap_or_else(|| json!({}));
    changed(
        ctx.workflows_api()
            .execute_workflow(&input.workflow_id, &payload)
            .await,
        format!("Started workflow {}", input.workflow_id),
    )
}

pub async fn list_workflow_instances(
    ctx: ToolContext,
    input: ListWorkflowInstancesInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "page[size]" => input.page_size,
        "page[number]" => input.page_number,
    );
    retrieved(
        ctx.workflows_api()
            .list_instances(&input.workflow_id, &params)
            .await,
        "workflow executions",
    )
}

pub async fn get_workflow_instance(
    ctx: ToolContext,
    input: WorkflowInstanceInput,
) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.workflows_api()
            .get_instance(&input.workflow_id, &input.instance_id)
            .await,
        "workflow execution",
    )
}

pub async fn cancel_workflow_instance(
    ctx: ToolContext,
    input: WorkflowInstanceInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.workflows_api()
            .cancel_instance(&input.workflow_id, &input.instance_id)
            .await,
        format!("Cancelled workflow execution {}", input.instance_id),
    )
}

pub async fn list_reference_tables(
    ctx: ToolContext,
    input: ListReferenceTablesInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "filter[table_name][contains]" => input.name_contains,
        "filter[status]" => input.status,
        "page[limit]" => input.limit,
        "page[offset]" => input.offset,
    );
    retrieved(
        ctx.reference_tables_api().list_tables(&params).await,
        "reference tables",
    )
}

pub async fn get_reference_table(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.reference_tables_api().get_table(&input.id).await,
        "reference table",
    )
}

pub async fn list_reference_table_rows(
    ctx: ToolContext,
    input: ListReferenceTableRowsInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "page[limit]" => input.limit,
        "page[continuation_token]" => input.continuation_token,
    );
    retrieved(
        ctx.reference_tables_api()
            .list_rows(&input.table_id, &params)
            .await,
        "reference table rows",
    )
}

pub async fn get_reference_table_rows(
    ctx: ToolContext,
    input: GetReferenceTableRowsInput,
) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.reference_tables_api()
            .get_rows(&input.table_id, &input.row_ids)
            .await,
        "reference table rows",
    )
}

pub async fn create_reference_table(
    ctx: ToolContext,
    input: AttributesInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.reference_tables_api()
            .create_table(&input.attributes)
            .await,
        "Created reference table",
    )
}

pub async fn upsert_reference_table_rows(
    ctx: ToolContext,
    input: UpsertReferenceTableRowsInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.reference_tables_api()
            .upsert_rows(&input.table_id, &input.rows)
            .await,
        format!("Wrote {} reference table rows", input.rows.len()),
    )
}

pub async fn list_feature_flags(
    ctx: ToolContext,
    input: ListFeatureFlagsInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "search" => input.search,
        "key" => input.key,
        "is_archived" => input.is_archived,
        "limit" => input.limit,
        "offset" => input.offset,
    );
    retrieved(
        ctx.feature_flags_api().list_flags(&params).await,
        "feature flags",
    )
}

pub async fn get_feature_flag(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.feature_flags_api().get_flag(&input.id).await,
        "feature flag",
    )
}

pub async fn create_feature_flag(
    ctx: ToolContext,
    input: AttributesInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.feature_flags_api().create_flag(&input.attributes).await,
        "Created feature flag",
    )
}

pub async fn list_feature_flag_environments(
    ctx: ToolContext,
    input: ListFeatureFlagEnvironmentsInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "name" => input.name,
        "limit" => input.limit,
        "offset" => input.offset,
    );
    retrieved(
        ctx.feature_flags_api().list_environments(&params).await,
        "feature flag environments",
    )
}

pub async fn update_feature_flag_allocations(
    ctx: ToolContext,
    input: UpdateFeatureFlagAllocationsInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.feature_flags_api()
            .update_allocations(&input.flag_id, &input.environment_id, &input.allocations)
            .await,
        format!(
            "Replaced allocations of flag {} in environment {}",
            input.flag_id, input.environment_id
        ),
    )
}

pub async fn set_feature_flag_environment_state(
    ctx: ToolContext,
    input: SetFeatureFlagEnvironmentStateInput,
) -> anyhow::Result<ToolOutput> {
    let state = if input.enabled { "Enabled" } else { "Disabled" };
    changed(
        ctx.feature_flags_api()
            .set_environment_enabled(&input.flag_id, &input.environment_id, input.enabled)
            .await,
        format!(
            "{state} flag {} in environment {}",
            input.flag_id, input.environment_id
        ),
    )
}

pub async fn list_experiments(
    ctx: ToolContext,
    input: ListExperimentsInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "search" => input.search,
        "status" => input.status,
        "page[limit]" => input.limit,
        "page[offset]" => input.offset,
    );
    retrieved(
        ctx.experiments_api().list_experiments(&params).await,
        "experiments",
    )
}

pub async fn get_experiment(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.experiments_api().get_experiment(&input.id).await,
        "experiment",
    )
}

pub async fn get_experiment_results(
    ctx: ToolContext,
    input: IdInput,
) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.experiments_api().get_results(&input.id).await,
        "experiment results",
    )
}

pub async fn get_experiment_diagnostics(
    ctx: ToolContext,
    input: IdInput,
) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.experiments_api().get_diagnostics(&input.id).await,
        "experiment diagnostics",
    )
}

pub async fn create_experiment(
    ctx: ToolContext,
    input: AttributesInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.experiments_api()
            .create_experiment(&input.attributes)
            .await,
        "Created experiment",
    )
}

pub async fn start_experiment(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.experiments_api().start(&input.id).await,
        format!("Started experiment {}", input.id),
    )
}

pub async fn conclude_experiment(
    ctx: ToolContext,
    input: ConcludeExperimentInput,
) -> anyhow::Result<ToolOutput> {
    require_text(&input.winning_variant, "winning_variant")?;
    changed(
        ctx.experiments_api()
            .conclude(&input.experiment_id, &input.winning_variant)
            .await,
        format!(
            "Concluded experiment {} with variant {}",
            input.experiment_id, input.winning_variant
        ),
    )
}

pub async fn cancel_experiment(
    ctx: ToolContext,
    input: CancelExperimentInput,
) -> anyhow::Result<ToolOutput> {
    require_text(&input.reason, "reason")?;
    changed(
        ctx.experiments_api()
            .cancel(&input.experiment_id, &input.reason)
            .await,
        format!("Cancelled experiment {}", input.experiment_id),
    )
}
