//! CI Visibility, Test Optimization, flaky tests, DORA metrics, code coverage, and
//! deployment gates.

use super::request::{endpoint, require_object, EventAggregation, EventSearch, QueryParams};
use crate::{DatadogClient, Error, Result};
use serde_json::{json, Value};

const FLAKY_TESTS: &str = "/api/v2/test/flaky-test-management/tests";
const DEPLOYMENT_GATES: &str = "/api/v2/deployment_gates";

/// Which CI Visibility event stream to query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CiEventKind {
    Pipelines,
    Tests,
}

impl CiEventKind {
    const fn segment(self) -> &'static str {
        match self {
            Self::Pipelines => "pipelines",
            Self::Tests => "tests",
        }
    }
}

/// The repository scope of a code coverage summary.
#[derive(Debug, Clone)]
pub enum CoverageScope {
    Branch(String),
    Commit(String),
    PullRequest(i64),
}

#[derive(Clone)]
pub struct SoftwareDeliveryApi {
    client: DatadogClient,
}

impl SoftwareDeliveryApi {
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn search_ci_events(&self, kind: CiEventKind, search: &EventSearch) -> Result<Value> {
        let path = format!("/api/v2/ci/{}/events/search", kind.segment());
        self.client.post_search(&path, &search.body()).await
    }

    pub async fn aggregate_ci_events(
        &self,
        kind: CiEventKind,
        aggregation: &EventAggregation,
    ) -> Result<Value> {
        let path = format!("/api/v2/ci/{}/analytics/aggregate", kind.segment());
        self.client.post_search(&path, &aggregation.body()).await
    }

    pub async fn search_flaky_tests(
        &self,
        query: &str,
        limit: u32,
        cursor: Option<&str>,
        include_history: bool,
    ) -> Result<Value> {
        let mut page = json!({ "limit": limit });
        if let Some(cursor) = cursor {
            page["cursor"] = json!(cursor);
        }
        let query = if query.trim().is_empty() { "*" } else { query };
        let body = json!({"data": {"type": "search_flaky_tests_request", "attributes": {
            "filter": { "query": query, "include_history": include_history },
            "page": page,
        }}});
        self.client.post_search(FLAKY_TESTS, &body).await
    }

    pub async fn update_flaky_tests(&self, tests: &[Value]) -> Result<Value> {
        if tests.is_empty() {
            return Err(Error::ConfigError(
                "at least one test update is required".into(),
            ));
        }
        for test in tests {
            require_object(test, "flaky test update")?;
        }
        let body = json!({"data": {
            "type": "update_flaky_test_state_request", "attributes": { "tests": tests }
        }});
        self.client.patch(FLAKY_TESTS, &body).await
    }

    pub async fn search_dora_deployments(&self, filter: &Value) -> Result<Value> {
        require_object(filter, "DORA deployment filter")?;
        let body = json!({"data": {"type": "dora_deployments_list_request", "attributes": filter}});
        self.client
            .post_search("/api/v2/dora/deployments", &body)
            .await
    }

    pub async fn get_coverage_summary(
        &self,
        repository_url: &str,
        scope: &CoverageScope,
    ) -> Result<Value> {
        let (path, request_type, mut attributes) = match scope {
            CoverageScope::Branch(branch) => (
                "branch",
                "ci_app_coverage_branch_summary_request",
                json!({ "branch": branch }),
            ),
            CoverageScope::Commit(sha) => (
                "commit",
                "ci_app_coverage_commit_summary_request",
                json!({ "commit_sha": sha }),
            ),
            CoverageScope::PullRequest(number) => (
                "pr",
                "ci_app_coverage_pr_summary_request",
                json!({ "pr_number": number }),
            ),
        };
        attributes["repository_url"] = json!(repository_url);
        let body = json!({"data": {"type": request_type, "attributes": attributes}});
        self.client
            .post_search(&format!("/api/v2/code-coverage/{path}/summary"), &body)
            .await
    }

    pub async fn get_coverage_files(&self, attributes: &Value) -> Result<Value> {
        require_object(attributes, "coverage filter")?;
        let body =
            json!({"data": {"type": "ci_app_coverage_files_request", "attributes": attributes}});
        self.client
            .post_search("/api/v2/code-coverage/files", &body)
            .await
    }

    pub async fn get_test_optimization_settings(
        &self,
        repository_id: &str,
        service_name: &str,
        environment: Option<&str>,
    ) -> Result<Value> {
        let mut attributes =
            json!({ "repository_id": repository_id, "service_name": service_name });
        if let Some(environment) = environment {
            attributes["env"] = json!(environment);
        }
        let body = json!({"data": {
            "type": "test_optimization_get_service_settings_request", "attributes": attributes
        }});
        self.client
            .post_search("/api/v2/ci/test-optimization/settings/service", &body)
            .await
    }

    pub async fn get_flaky_tests_policies(&self, repository_id: &str) -> Result<Value> {
        let body = json!({"data": {
            "type": "test_optimization_get_flaky_tests_management_policies_request",
            "attributes": { "repository_id": repository_id },
        }});
        self.client
            .post_search("/api/v2/ci/test-optimization/settings/policies", &body)
            .await
    }

    pub async fn list_deployment_gates(&self, params: &QueryParams) -> Result<Value> {
        self.client.get_with_query(DEPLOYMENT_GATES, params).await
    }

    pub async fn get_deployment_gate(&self, gate_id: &str) -> Result<Value> {
        self.client
            .get(&endpoint(DEPLOYMENT_GATES, &[gate_id])?)
            .await
    }

    pub async fn list_deployment_gate_evaluations(&self, params: &QueryParams) -> Result<Value> {
        self.client
            .get_with_query("/api/v2/deployment_gates/evaluations", params)
            .await
    }
}
