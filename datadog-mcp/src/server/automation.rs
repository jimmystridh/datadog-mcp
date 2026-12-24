use super::DatadogMcpServer;
use crate::tool_inputs::*;
use crate::tools;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData},
    tool, tool_router,
};

#[rustfmt::skip]
#[tool_router(router = workflows_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "List Workflow Automation workflows", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn list_workflows(&self, Parameters(input): Parameters<ListWorkflowsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::list_workflows(self.state.tool_context(), input))
    }

    #[tool(description = "Get a workflow with its full spec (triggers, steps, connections)", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_workflow(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_workflow(self.state.tool_context(), input))
    }

    #[tool(description = "Create a workflow. attributes: {name, description, spec: {triggers, steps, connectionEnvs, ...}, published (default false), tags}", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn create_workflow(&self, Parameters(input): Parameters<AttributesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::create_workflow(self.state.tool_context(), input))
    }

    #[tool(description = "Update a workflow's attributes; set published true or false to publish or unpublish it", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn update_workflow(&self, Parameters(input): Parameters<UpdateAttributesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::update_workflow(self.state.tool_context(), input))
    }

    #[tool(description = "Permanently delete a workflow", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_workflow(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::delete_workflow(self.state.tool_context(), input))
    }

    #[tool(description = "Start a run of a published workflow that has an API trigger; its steps may change external systems", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = true))]
    pub async fn execute_workflow(&self, Parameters(input): Parameters<ExecuteWorkflowInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::execute_workflow(self.state.tool_context(), input))
    }

    #[tool(description = "List a workflow's executions", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn list_workflow_instances(&self, Parameters(input): Parameters<ListWorkflowInstancesInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::list_workflow_instances(self.state.tool_context(), input))
    }

    #[tool(description = "Get one workflow execution with step results", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_workflow_instance(&self, Parameters(input): Parameters<WorkflowInstanceInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_workflow_instance(self.state.tool_context(), input))
    }

    #[tool(description = "Cancel a running workflow execution", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn cancel_workflow_instance(&self, Parameters(input): Parameters<WorkflowInstanceInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::cancel_workflow_instance(self.state.tool_context(), input))
    }
}

#[rustfmt::skip]
#[tool_router(router = reference_tables_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "List reference tables with their schema, source, and status", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn list_reference_tables(&self, Parameters(input): Parameters<ListReferenceTablesInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::list_reference_tables(self.state.tool_context(), input))
    }

    #[tool(description = "Get one reference table's definition", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_reference_table(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_reference_table(self.state.tool_context(), input))
    }

    #[tool(description = "Page through a reference table's rows", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn list_reference_table_rows(&self, Parameters(input): Parameters<ListReferenceTableRowsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::list_reference_table_rows(self.state.tool_context(), input))
    }

    #[tool(description = "Get reference table rows by primary key", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_reference_table_rows(&self, Parameters(input): Parameters<GetReferenceTableRowsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_reference_table_rows(self.state.tool_context(), input))
    }

    #[tool(description = "Create a reference table. attributes: {table_name, description, source: LOCAL_FILE|S3|GCS|AZURE, schema: {primary_keys, fields}, file_metadata, tags}", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn create_reference_table(&self, Parameters(input): Parameters<AttributesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::create_reference_table(self.state.tool_context(), input))
    }

    #[tool(description = "Insert or overwrite reference table rows by primary key", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn upsert_reference_table_rows(&self, Parameters(input): Parameters<UpsertReferenceTableRowsInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::upsert_reference_table_rows(self.state.tool_context(), input))
    }
}

#[rustfmt::skip]
#[tool_router(router = feature_flags_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "List feature flags with their variants and status", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn list_feature_flags(&self, Parameters(input): Parameters<ListFeatureFlagsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::list_feature_flags(self.state.tool_context(), input))
    }

    #[tool(description = "Get one feature flag with per-environment state", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_feature_flag(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_feature_flag(self.state.tool_context(), input))
    }

    #[tool(description = "Create a feature flag. attributes: {key, name, description, value_type: BOOLEAN|INTEGER|NUMERIC|STRING|JSON, variants: [{key, name, value}], default_variant_key, tags}", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn create_feature_flag(&self, Parameters(input): Parameters<AttributesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::create_feature_flag(self.state.tool_context(), input))
    }

    #[tool(description = "List feature flag environments", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn list_feature_flag_environments(&self, Parameters(input): Parameters<ListFeatureFlagEnvironmentsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::list_feature_flag_environments(self.state.tool_context(), input))
    }

    #[tool(description = "Replace a feature flag's targeting allocations in one environment; this changes what live users receive", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn update_feature_flag_allocations(&self, Parameters(input): Parameters<UpdateFeatureFlagAllocationsInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::update_feature_flag_allocations(self.state.tool_context(), input))
    }

    #[tool(description = "Enable or disable a feature flag in one environment; this changes what live users receive", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn set_feature_flag_environment_state(&self, Parameters(input): Parameters<SetFeatureFlagEnvironmentStateInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::set_feature_flag_environment_state(self.state.tool_context(), input))
    }
}

#[rustfmt::skip]
#[tool_router(router = experiments_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "List experiments with status and dates", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn list_experiments(&self, Parameters(input): Parameters<ListExperimentsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::list_experiments(self.state.tool_context(), input))
    }

    #[tool(description = "Get one experiment's configuration, variants, and metrics", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_experiment(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_experiment(self.state.tool_context(), input))
    }

    #[tool(description = "Get an experiment's per-variant, per-metric results and verdicts", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_experiment_results(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_experiment_results(self.state.tool_context(), input))
    }

    #[tool(description = "Get an experiment's sample-ratio-mismatch and data-health diagnostics", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_experiment_diagnostics(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_experiment_diagnostics(self.state.tool_context(), input))
    }

    #[tool(description = "Create an experiment. attributes: {name, hypothesis, variants, decision_metrics, subject_type_id, datadog_flag_configuration, ...}", annotations(read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = true))]
    pub async fn create_experiment(&self, Parameters(input): Parameters<AttributesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::create_experiment(self.state.tool_context(), input))
    }

    #[tool(description = "Start an experiment after Datadog's readiness checks", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = true))]
    pub async fn start_experiment(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::start_experiment(self.state.tool_context(), input))
    }

    #[tool(description = "Conclude an experiment with a winning variant", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = true))]
    pub async fn conclude_experiment(&self, Parameters(input): Parameters<ConcludeExperimentInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::conclude_experiment(self.state.tool_context(), input))
    }

    #[tool(description = "Cancel an experiment with a reason", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = true))]
    pub async fn cancel_experiment(&self, Parameters(input): Parameters<CancelExperimentInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::cancel_experiment(self.state.tool_context(), input))
    }
}
