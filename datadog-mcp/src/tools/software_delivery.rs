//! CI Visibility, Test Optimization, DORA, code coverage, and deployment gate tools

use super::support::{
    aggregated, changed, event_aggregation, event_search, query_params, retrieved,
};
use crate::response::ToolOutput;
use crate::state::ToolContext;
use crate::tool_inputs::{
    EventAggregateInput, EventSearchInput, GetCodeCoverageFilesInput, GetCodeCoverageSummaryInput,
    GetTestOptimizationSettingsInput, IdInput, RepositoryInput,
    SearchDeploymentGateEvaluationsInput, SearchDeploymentGatesInput, SearchDoraDeploymentsInput,
    SearchFlakyTestsInput, UpdateFlakyTestStatesInput,
};
use datadog_api::apis::software_delivery::{CiEventKind, CoverageScope};
use serde_json::{json, Value};

pub async fn search_ci_pipeline_events(
    ctx: ToolContext,
    input: EventSearchInput,
) -> anyhow::Result<ToolOutput> {
    let search = event_search(input, "now-1d")?;
    retrieved(
        ctx.software_delivery_api()
            .search_ci_events(CiEventKind::Pipelines, &search)
            .await,
        "CI pipeline events",
    )
}

pub async fn aggregate_ci_pipeline_events(
    ctx: ToolContext,
    input: EventAggregateInput,
) -> anyhow::Result<ToolOutput> {
    let aggregation = event_aggregation(input, "now-1d")?;
    aggregated(
        ctx.software_delivery_api()
            .aggregate_ci_events(CiEventKind::Pipelines, &aggregation)
            .await,
        "CI pipeline events",
    )
}

pub async fn search_ci_test_events(
    ctx: ToolContext,
    input: EventSearchInput,
) -> anyhow::Result<ToolOutput> {
    let search = event_search(input, "now-1d")?;
    retrieved(
        ctx.software_delivery_api()
            .search_ci_events(CiEventKind::Tests, &search)
            .await,
        "CI test events",
    )
}

pub async fn aggregate_ci_test_events(
    ctx: ToolContext,
    input: EventAggregateInput,
) -> anyhow::Result<ToolOutput> {
    let aggregation = event_aggregation(input, "now-1d")?;
    aggregated(
        ctx.software_delivery_api()
            .aggregate_ci_events(CiEventKind::Tests, &aggregation)
            .await,
        "CI test events",
    )
}

pub async fn search_flaky_tests(
    ctx: ToolContext,
    input: SearchFlakyTestsInput,
) -> anyhow::Result<ToolOutput> {
    let limit = input.limit.unwrap_or(25);
    if !(1..=1000).contains(&limit) {
        anyhow::bail!("limit must be between 1 and 1000");
    }
    retrieved(
        ctx.software_delivery_api()
            .search_flaky_tests(
                input.query.as_deref().unwrap_or("*"),
                limit,
                input.cursor.as_deref(),
                input.include_history.unwrap_or(false),
            )
            .await,
        "flaky tests",
    )
}

pub async fn update_flaky_test_states(
    ctx: ToolContext,
    input: UpdateFlakyTestStatesInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.software_delivery_api()
            .update_flaky_tests(&input.tests)
            .await,
        format!("Updated {} flaky test states", input.tests.len()),
    )
}

pub async fn search_dora_deployments(
    ctx: ToolContext,
    input: SearchDoraDeploymentsInput,
) -> anyhow::Result<ToolOutput> {
    let mut filter = json!({ "limit": input.limit.unwrap_or(10) });
    for (key, value) in [
        ("query", input.query),
        ("from", input.from),
        ("to", input.to),
        ("sort", input.sort),
    ] {
        if let Some(value) = value {
            filter[key] = json!(value);
        }
    }
    retrieved(
        ctx.software_delivery_api()
            .search_dora_deployments(&filter)
            .await,
        "DORA deployments",
    )
}

pub async fn get_code_coverage_summary(
    ctx: ToolContext,
    input: GetCodeCoverageSummaryInput,
) -> anyhow::Result<ToolOutput> {
    let scope = match (input.branch, input.commit_sha, input.pr_number) {
        (Some(branch), None, None) => CoverageScope::Branch(branch),
        (None, Some(sha), None) => CoverageScope::Commit(sha),
        (None, None, Some(number)) => CoverageScope::PullRequest(number),
        _ => anyhow::bail!("give exactly one of branch, commit_sha, or pr_number"),
    };
    retrieved(
        ctx.software_delivery_api()
            .get_coverage_summary(&input.repository_url, &scope)
            .await,
        "code coverage summary",
    )
}

pub async fn get_code_coverage_files(
    ctx: ToolContext,
    input: GetCodeCoverageFilesInput,
) -> anyhow::Result<ToolOutput> {
    let mut attributes = json!({ "repository_url": input.repository_url });
    let optional: [(&str, Option<Value>); 6] = [
        ("branch", input.branch.map(Value::from)),
        ("commit_sha", input.commit_sha.map(Value::from)),
        ("pr_number", input.pr_number.map(Value::from)),
        ("changed_only", input.changed_only.map(Value::from)),
        ("service", input.service.map(Value::from)),
        ("codeowner", input.codeowner.map(Value::from)),
    ];
    for (key, value) in optional {
        if let Some(value) = value {
            attributes[key] = value;
        }
    }
    retrieved(
        ctx.software_delivery_api()
            .get_coverage_files(&attributes)
            .await,
        "code coverage files",
    )
}

pub async fn get_test_optimization_settings(
    ctx: ToolContext,
    input: GetTestOptimizationSettingsInput,
) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.software_delivery_api()
            .get_test_optimization_settings(
                &input.repository_id,
                &input.service_name,
                input.environment.as_deref(),
            )
            .await,
        "Test Optimization settings",
    )
}

pub async fn get_flaky_tests_management_policies(
    ctx: ToolContext,
    input: RepositoryInput,
) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.software_delivery_api()
            .get_flaky_tests_policies(&input.repository_id)
            .await,
        "flaky test management policies",
    )
}

pub async fn search_deployment_gates(
    ctx: ToolContext,
    input: SearchDeploymentGatesInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "filter[service]" => input.service,
        "filter[env]" => input.env,
        "filter[identifier]" => input.identifier,
        "page[size]" => input.page_size,
        "page[cursor]" => input.cursor,
    );
    retrieved(
        ctx.software_delivery_api()
            .list_deployment_gates(&params)
            .await,
        "deployment gates",
    )
}

pub async fn get_deployment_gate(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.software_delivery_api()
            .get_deployment_gate(&input.id)
            .await,
        "deployment gate",
    )
}

pub async fn search_deployment_gate_evaluations(
    ctx: ToolContext,
    input: SearchDeploymentGateEvaluationsInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "filter[from]" => input.from,
        "filter[to]" => input.to,
        "filter[service]" => input.service,
        "filter[env]" => input.env,
        "filter[status]" => input.status,
        "filter[gate_id]" => input.gate_id,
        "page[size]" => input.page_size,
        "page[cursor]" => input.cursor,
    );
    retrieved(
        ctx.software_delivery_api()
            .list_deployment_gate_evaluations(&params)
            .await,
        "deployment gate evaluations",
    )
}
