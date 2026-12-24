//! Inputs for Workflow Automation, reference tables, feature flags, and experiments.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ListWorkflowsInput {
    #[schemars(description = "Match workflow names containing this text")]
    pub query: Option<String>,
    #[schemars(description = "Include unpublished drafts")]
    pub include_unpublished: Option<bool>,
    #[schemars(description = "Workflows per page")]
    pub limit: Option<u32>,
    #[schemars(description = "Zero-based page number")]
    pub page: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ExecuteWorkflowInput {
    #[schemars(description = "Workflow ID")]
    pub workflow_id: String,
    #[schemars(description = "Input parameters for the workflow's trigger, as a JSON object")]
    pub payload: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ListWorkflowInstancesInput {
    #[schemars(description = "Workflow ID")]
    pub workflow_id: String,
    #[schemars(description = "Executions per page")]
    pub page_size: Option<u32>,
    #[schemars(description = "Zero-based page number")]
    pub page_number: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct WorkflowInstanceInput {
    #[schemars(description = "Workflow ID")]
    pub workflow_id: String,
    #[schemars(description = "Workflow execution (instance) ID")]
    pub instance_id: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ListReferenceTablesInput {
    #[schemars(description = "Match table names containing this text")]
    pub name_contains: Option<String>,
    #[schemars(description = "Only tables with this status")]
    pub status: Option<String>,
    #[schemars(description = "Maximum tables to return")]
    pub limit: Option<u32>,
    #[schemars(description = "Number of tables to skip")]
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ListReferenceTableRowsInput {
    #[schemars(description = "Reference table ID")]
    pub table_id: String,
    #[schemars(description = "Maximum rows to return")]
    pub limit: Option<u32>,
    #[schemars(description = "Continuation token from a previous response")]
    pub continuation_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetReferenceTableRowsInput {
    #[schemars(description = "Reference table ID")]
    pub table_id: String,
    #[schemars(description = "Primary-key values of the rows to fetch")]
    pub row_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UpsertReferenceTableRowsInput {
    #[schemars(description = "Reference table ID")]
    pub table_id: String,
    #[schemars(
        description = "Rows to insert or overwrite, each {\"id\": \"<primary key>\", \"values\": {\"column\": value, ...}}"
    )]
    pub rows: Vec<Value>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ListFeatureFlagsInput {
    #[schemars(description = "Match flag names or keys containing this text")]
    pub search: Option<String>,
    #[schemars(description = "Exact flag key")]
    pub key: Option<String>,
    #[schemars(description = "List archived (true) or active (false) flags")]
    pub is_archived: Option<bool>,
    #[schemars(description = "Maximum flags to return")]
    pub limit: Option<u32>,
    #[schemars(description = "Number of flags to skip")]
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ListFeatureFlagEnvironmentsInput {
    #[schemars(description = "Match environment names")]
    pub name: Option<String>,
    #[schemars(description = "Maximum environments to return")]
    pub limit: Option<u32>,
    #[schemars(description = "Number of environments to skip")]
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UpdateFeatureFlagAllocationsInput {
    #[schemars(description = "Feature flag ID")]
    pub flag_id: String,
    #[schemars(description = "Feature flag environment ID")]
    pub environment_id: String,
    #[schemars(
        description = "The complete new allocation list for this environment (targeting rules, variant weights, rollout); it replaces the current allocations"
    )]
    pub allocations: Vec<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SetFeatureFlagEnvironmentStateInput {
    #[schemars(description = "Feature flag ID")]
    pub flag_id: String,
    #[schemars(description = "Feature flag environment ID")]
    pub environment_id: String,
    #[schemars(description = "true enables the flag in the environment, false disables it")]
    pub enabled: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ListExperimentsInput {
    #[schemars(description = "Match experiment names containing this text")]
    pub search: Option<String>,
    #[schemars(description = "Only experiments with this status, e.g. running or concluded")]
    pub status: Option<String>,
    #[schemars(description = "Maximum experiments to return")]
    pub limit: Option<u32>,
    #[schemars(description = "Number of experiments to skip")]
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ConcludeExperimentInput {
    #[schemars(description = "Experiment ID")]
    pub experiment_id: String,
    #[schemars(description = "Key of the winning variant")]
    pub winning_variant: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CancelExperimentInput {
    #[schemars(description = "Experiment ID")]
    pub experiment_id: String,
    #[schemars(description = "Why the experiment is cancelled")]
    pub reason: String,
}
