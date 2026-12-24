use super::DatadogMcpServer;
use crate::tool_inputs::*;
use crate::tools;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData},
    tool, tool_router,
};

#[rustfmt::skip]
#[tool_router(router = software_delivery_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "Search CI Visibility pipeline, stage, and job events, e.g. @ci.pipeline.name:deploy @ci.status:error @git.branch:main; defaults to the last day", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_ci_pipeline_events(&self, Parameters(input): Parameters<EventSearchInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_ci_pipeline_events(self.state.tool_context(), input))
    }

    #[tool(description = "Aggregate CI pipeline events, e.g. failure count or p90 @duration by @ci.pipeline.name", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn aggregate_ci_pipeline_events(&self, Parameters(input): Parameters<EventAggregateInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::aggregate_ci_pipeline_events(self.state.tool_context(), input))
    }

    #[tool(description = "Search Test Optimization test events, e.g. @test.service:web @test.status:fail @git.branch:main; defaults to the last day", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_ci_test_events(&self, Parameters(input): Parameters<EventSearchInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_ci_test_events(self.state.tool_context(), input))
    }

    #[tool(description = "Aggregate test events, e.g. failure count by @test.suite or p95 @duration by @test.name", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn aggregate_ci_test_events(&self, Parameters(input): Parameters<EventAggregateInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::aggregate_ci_test_events(self.state.tool_context(), input))
    }

    #[tool(description = "Search flaky tests with failure rates, state, and triage details", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_flaky_tests(&self, Parameters(input): Parameters<SearchFlakyTestsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_flaky_tests(self.state.tool_context(), input))
    }

    #[tool(description = "Quarantine, disable, fix, or reactivate flaky tests", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn update_flaky_test_states(&self, Parameters(input): Parameters<UpdateFlakyTestStatesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::update_flaky_test_states(self.state.tool_context(), input))
    }

    #[tool(description = "Search DORA deployment events by service and environment", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_dora_deployments(&self, Parameters(input): Parameters<SearchDoraDeploymentsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_dora_deployments(self.state.tool_context(), input))
    }

    #[tool(description = "Get the code coverage summary of a branch, commit, or pull request", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_code_coverage_summary(&self, Parameters(input): Parameters<GetCodeCoverageSummaryInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_code_coverage_summary(self.state.tool_context(), input))
    }

    #[tool(description = "Get per-file code coverage for a branch, commit, or pull request", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_code_coverage_files(&self, Parameters(input): Parameters<GetCodeCoverageFilesInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_code_coverage_files(self.state.tool_context(), input))
    }

    #[tool(description = "Show which Test Optimization features (auto test retries, Test Impact Analysis, Early Flake Detection) a service has enabled", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_test_optimization_settings(&self, Parameters(input): Parameters<GetTestOptimizationSettingsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_test_optimization_settings(self.state.tool_context(), input))
    }

    #[tool(description = "Show a repository's flaky test management policies", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_flaky_tests_management_policies(&self, Parameters(input): Parameters<RepositoryInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_flaky_tests_management_policies(self.state.tool_context(), input))
    }

    #[tool(description = "List deployment gates by service or environment (Datadog preview API)", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_deployment_gates(&self, Parameters(input): Parameters<SearchDeploymentGatesInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_deployment_gates(self.state.tool_context(), input))
    }

    #[tool(description = "Get one deployment gate's rules and settings (Datadog preview API)", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_deployment_gate(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_deployment_gate(self.state.tool_context(), input))
    }

    #[tool(description = "Search deployment gate evaluations by service, environment, status, or gate (Datadog preview API)", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_deployment_gate_evaluations(&self, Parameters(input): Parameters<SearchDeploymentGateEvaluationsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_deployment_gate_evaluations(self.state.tool_context(), input))
    }
}
