use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SearchFlakyTestsInput {
    #[schemars(
        description = "Flaky test query, e.g. @test.service:web @git.repository.id_v2:github.com/org/repo flaky_test_state:active; defaults to *"
    )]
    pub query: Option<String>,
    #[schemars(description = "Maximum tests to return, 1–1000; default 25")]
    pub limit: Option<u32>,
    #[schemars(description = "next_cursor from a previous response")]
    pub cursor: Option<String>,
    #[schemars(description = "Include each test's state-change history")]
    pub include_history: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UpdateFlakyTestStatesInput {
    #[schemars(
        description = "Test state changes, each {\"id\": \"<flaky test id>\", \"new_state\": \"active|quarantined|disabled|fixed\"}"
    )]
    pub tests: Vec<Value>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SearchDoraDeploymentsInput {
    #[schemars(description = "Deployment query, e.g. service:checkout env:prod")]
    pub query: Option<String>,
    #[schemars(description = "Start time, ISO-8601")]
    pub from: Option<String>,
    #[schemars(description = "End time, ISO-8601")]
    pub to: Option<String>,
    #[schemars(description = "Maximum deployments to return; default 10")]
    pub limit: Option<u32>,
    #[schemars(description = "Sort field, e.g. -started_at")]
    pub sort: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetCodeCoverageSummaryInput {
    #[schemars(description = "Repository URL, e.g. https://github.com/org/repo")]
    pub repository_url: String,
    #[schemars(
        description = "Branch to summarize (give exactly one of branch, commit_sha, pr_number)"
    )]
    pub branch: Option<String>,
    #[schemars(description = "Commit SHA to summarize")]
    pub commit_sha: Option<String>,
    #[schemars(description = "Pull request number to summarize")]
    pub pr_number: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct GetCodeCoverageFilesInput {
    #[schemars(description = "Repository URL, e.g. https://github.com/org/repo")]
    pub repository_url: String,
    #[schemars(description = "Branch to read coverage for")]
    pub branch: Option<String>,
    #[schemars(description = "Commit SHA to read coverage for")]
    pub commit_sha: Option<String>,
    #[schemars(description = "Pull request number to read coverage for")]
    pub pr_number: Option<i64>,
    #[schemars(description = "Only files changed by the commit or pull request")]
    pub changed_only: Option<bool>,
    #[schemars(description = "Only files of this service")]
    pub service: Option<String>,
    #[schemars(description = "Only files owned by this CODEOWNERS entry")]
    pub codeowner: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetTestOptimizationSettingsInput {
    #[schemars(description = "Repository ID, e.g. github.com/org/repo")]
    pub repository_id: String,
    #[schemars(description = "Test service name")]
    pub service_name: String,
    #[schemars(description = "Environment; omit for the service default")]
    pub environment: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RepositoryInput {
    #[schemars(description = "Repository ID, e.g. github.com/org/repo")]
    pub repository_id: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SearchDeploymentGatesInput {
    #[schemars(description = "Only gates for this service")]
    pub service: Option<String>,
    #[schemars(description = "Only gates for this environment")]
    pub env: Option<String>,
    #[schemars(description = "Only gates with this identifier")]
    pub identifier: Option<String>,
    #[schemars(description = "Gates per page")]
    pub page_size: Option<u32>,
    #[schemars(description = "Cursor from a previous response")]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SearchDeploymentGateEvaluationsInput {
    #[schemars(description = "Start time, date math or ISO-8601")]
    pub from: Option<String>,
    #[schemars(description = "End time, date math or ISO-8601")]
    pub to: Option<String>,
    #[schemars(description = "Only evaluations for this service")]
    pub service: Option<String>,
    #[schemars(description = "Only evaluations for this environment")]
    pub env: Option<String>,
    #[schemars(description = "Only evaluations with this status, e.g. pass or fail")]
    pub status: Option<String>,
    #[schemars(description = "Only evaluations of this gate ID")]
    pub gate_id: Option<String>,
    #[schemars(description = "Evaluations per page")]
    pub page_size: Option<u32>,
    #[schemars(description = "Cursor from a previous response")]
    pub cursor: Option<String>,
}
