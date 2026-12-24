use super::*;
use serde::de::DeserializeOwned;
use serde_json::Value;
use wiremock::matchers::{header, query_param_is_missing};

fn input<T: DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).expect("test input matches the tool schema")
}

/// Mounts one expected request, runs the tool, and checks it succeeded and hit the route.
macro_rules! routes {
    ($server:ident, $ctx:ident, [$(($method:literal, $route:literal, $call:expr)),* $(,)?]) => {{
        $(
            $server.reset().await;
            Mock::given(method($method))
                .and(path($route))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
                .expect(1)
                .mount(&$server)
                .await;
            let out = call_tool!($ctx, $call);
            assert_eq!(out["status"], "success", "{} {}: {}", $method, $route, out);
            $server.verify().await;
        )*
    }};
}

#[tokio::test]
async fn observability_tools_route_to_documented_endpoints() {
    let server = MockServer::start().await;
    let ctx = mock_context(&server).await;
    let c = || ctx.clone();
    routes!(
        server,
        ctx,
        [
            (
                "POST",
                "/api/v2/spans/events/search",
                tools::search_spans(c(), input(json!({})))
            ),
            (
                "POST",
                "/api/v2/spans/analytics/aggregate",
                tools::aggregate_spans(c(), input(json!({})))
            ),
            (
                "POST",
                "/api/v2/spans/events/search",
                tools::get_trace(c(), input(json!({"trace_id": "abc123"})))
            ),
            (
                "GET",
                "/api/v2/apm/services",
                tools::get_apm_services(c(), input(json!({"environment": "prod"})))
            ),
            (
                "GET",
                "/api/v2/apm/config/retention-filters",
                tools::list_apm_retention_filters(c())
            ),
            (
                "GET",
                "/api/v2/apm/config/retention-filters/f1",
                tools::get_apm_retention_filter(c(), input(json!({"id": "f1"})))
            ),
            (
                "POST",
                "/api/v2/apm/config/retention-filters",
                tools::upsert_apm_retention_filter(c(), input(json!({"attributes": {}})))
            ),
            (
                "PUT",
                "/api/v2/apm/config/retention-filters/f1",
                tools::upsert_apm_retention_filter(
                    c(),
                    input(json!({"id": "f1", "attributes": {}}))
                )
            ),
            (
                "DELETE",
                "/api/v2/apm/config/retention-filters/f1",
                tools::delete_apm_retention_filter(c(), input(json!({"id": "f1"})))
            ),
            (
                "PUT",
                "/api/v2/apm/config/retention-filters-execution-order",
                tools::reorder_apm_retention_filters(c(), input(json!({"ids": ["a", "b"]})))
            ),
            (
                "POST",
                "/api/v2/logs/analytics/aggregate",
                tools::aggregate_logs(c(), input(json!({"indexes": ["main"]})))
            ),
            (
                "GET",
                "/api/v1/logs/config/pipelines",
                tools::list_log_pipelines(c())
            ),
            (
                "GET",
                "/api/v1/logs/config/pipelines/p1",
                tools::get_log_pipeline(c(), input(json!({"id": "p1"})))
            ),
            (
                "POST",
                "/api/v1/logs/config/pipelines",
                tools::upsert_log_pipeline(c(), input(json!({"definition": {"name": "p"}})))
            ),
            (
                "PUT",
                "/api/v1/logs/config/pipelines/p1",
                tools::upsert_log_pipeline(
                    c(),
                    input(json!({"id": "p1", "definition": {"name": "p"}}))
                )
            ),
            (
                "DELETE",
                "/api/v1/logs/config/pipelines/p1",
                tools::delete_log_pipeline(c(), input(json!({"id": "p1"})))
            ),
            (
                "GET",
                "/api/v1/logs/config/indexes",
                tools::list_log_indexes(c())
            ),
            (
                "GET",
                "/api/v1/logs/config/indexes/main",
                tools::get_log_index(c(), input(json!({"id": "main"})))
            ),
            (
                "POST",
                "/api/v1/logs/config/indexes",
                tools::upsert_log_index(c(), input(json!({"definition": {"name": "main"}})))
            ),
            (
                "PUT",
                "/api/v1/logs/config/indexes/main",
                tools::upsert_log_index(c(), input(json!({"id": "main", "definition": {}})))
            ),
            (
                "DELETE",
                "/api/v1/logs/config/indexes/main",
                tools::delete_log_index(c(), input(json!({"id": "main"})))
            ),
            (
                "GET",
                "/api/v2/logs/config/archives",
                tools::list_log_archives(c())
            ),
            (
                "GET",
                "/api/v2/logs/config/archives/a1",
                tools::get_log_archive(c(), input(json!({"id": "a1"})))
            ),
            (
                "POST",
                "/api/v2/logs/config/archives",
                tools::upsert_log_archive(c(), input(json!({"attributes": {}})))
            ),
            (
                "PUT",
                "/api/v2/logs/config/archives/a1",
                tools::upsert_log_archive(c(), input(json!({"id": "a1", "attributes": {}})))
            ),
            (
                "DELETE",
                "/api/v2/logs/config/archives/a1",
                tools::delete_log_archive(c(), input(json!({"id": "a1"})))
            ),
            (
                "POST",
                "/api/v2/rum/events/search",
                tools::search_rum_events(c(), input(json!({})))
            ),
            (
                "POST",
                "/api/v2/rum/analytics/aggregate",
                tools::aggregate_rum_events(c(), input(json!({})))
            ),
            (
                "GET",
                "/api/v2/rum/applications",
                tools::search_rum_applications(c())
            ),
            (
                "GET",
                "/api/v2/rum/operations/search",
                tools::search_rum_operations(c(), input(json!({"query": "checkout"})))
            ),
            (
                "POST",
                "/api/v2/rum/operations",
                tools::upsert_rum_operation(c(), input(json!({"attributes": {}})))
            ),
            (
                "PUT",
                "/api/v2/rum/operations/o1",
                tools::upsert_rum_operation(c(), input(json!({"id": "o1", "attributes": {}})))
            ),
            (
                "DELETE",
                "/api/v2/rum/operations/o1",
                tools::delete_rum_operation(c(), input(json!({"id": "o1"})))
            ),
            (
                "GET",
                "/api/v2/rum/config/metrics",
                tools::search_rum_metrics(c())
            ),
            (
                "DELETE",
                "/api/v2/rum/config/metrics/m1",
                tools::delete_rum_metric(c(), input(json!({"id": "m1"})))
            ),
            (
                "GET",
                "/api/v2/rum/applications/app/retention_filters",
                tools::search_rum_retention_filters(c(), input(json!({"application_id": "app"})))
            ),
            (
                "POST",
                "/api/v2/rum/applications/app/retention_filters",
                tools::upsert_rum_retention_filter(
                    c(),
                    input(json!({"application_id": "app", "attributes": {}}))
                )
            ),
            (
                "PATCH",
                "/api/v2/rum/applications/app/retention_filters/rf1",
                tools::upsert_rum_retention_filter(
                    c(),
                    input(json!({"application_id": "app", "filter_id": "rf1", "attributes": {}}))
                )
            ),
            (
                "DELETE",
                "/api/v2/rum/applications/app/retention_filters/rf1",
                tools::delete_rum_retention_filter(
                    c(),
                    input(json!({"application_id": "app", "filter_id": "rf1"}))
                )
            ),
            (
                "PATCH",
                "/api/v2/rum/applications/app/relationships/retention_filters",
                tools::reorder_rum_retention_filters(
                    c(),
                    input(json!({"application_id": "app", "filter_ids": ["a"]}))
                )
            ),
            (
                "POST",
                "/api/v2/error-tracking/issues/search",
                tools::search_error_tracking_issues(
                    c(),
                    input(json!({"from_timestamp": 0, "to_timestamp": 1, "track": "trace"}))
                )
            ),
            (
                "GET",
                "/api/v2/error-tracking/issues/e1",
                tools::get_error_tracking_issue(c(), input(json!({"id": "e1"})))
            ),
            (
                "GET",
                "/api/v2/metrics/m/all-tags",
                tools::get_metric_tags(c(), input(json!({"metric_name": "m"})))
            ),
            (
                "GET",
                "/api/v2/metrics/m/volumes",
                tools::get_metric_volume(c(), input(json!({"metric_name": "m"})))
            ),
            (
                "GET",
                "/api/v2/metrics/m/tag-cardinalities",
                tools::get_metric_tag_cardinalities(c(), input(json!({"metric_name": "m"})))
            ),
            (
                "GET",
                "/api/v2/metrics/m/estimate",
                tools::estimate_metric_cardinality(
                    c(),
                    input(json!({"metric_name": "m", "groups": ["env"]}))
                )
            ),
            (
                "GET",
                "/api/v2/metrics/m/tags",
                tools::get_metric_tag_configuration(c(), input(json!({"metric_name": "m"})))
            ),
            (
                "POST",
                "/api/v2/metrics/m/tags",
                tools::manage_metric_tag_configuration(
                    c(),
                    input(
                        json!({"metric_name": "m", "action": "create", "attributes": {"tags": ["env"]}})
                    )
                )
            ),
            (
                "PATCH",
                "/api/v2/metrics/m/tags",
                tools::manage_metric_tag_configuration(
                    c(),
                    input(
                        json!({"metric_name": "m", "action": "update", "attributes": {"tags": ["env"]}})
                    )
                )
            ),
            (
                "DELETE",
                "/api/v2/metrics/m/tags",
                tools::manage_metric_tag_configuration(
                    c(),
                    input(json!({"metric_name": "m", "action": "delete"}))
                )
            ),
            (
                "GET",
                "/api/v2/metrics/derived-metrics/m",
                tools::get_derived_metric(c(), input(json!({"metric_name": "m"})))
            ),
            (
                "POST",
                "/api/v2/metrics/derived-metrics",
                tools::create_derived_metric(
                    c(),
                    input(json!({"metric_name": "m", "attributes": {}}))
                )
            ),
            (
                "PUT",
                "/api/v2/metrics/derived-metrics/m",
                tools::update_derived_metric(
                    c(),
                    input(json!({"metric_name": "m", "attributes": {}}))
                )
            ),
            (
                "DELETE",
                "/api/v2/metrics/derived-metrics/m",
                tools::delete_derived_metric(c(), input(json!({"metric_name": "m"})))
            ),
            (
                "POST",
                "/api/v2/ddsql/query/tabular",
                tools::run_ddsql_query(
                    c(),
                    input(json!({"query": "SELECT 1", "from_timestamp": 0, "to_timestamp": 1}))
                )
            ),
            (
                "POST",
                "/api/v2/ddsql/query/tabular/fetch",
                tools::fetch_ddsql_query(c(), input(json!({"query_id": "q1"})))
            ),
            (
                "POST",
                "/api/v2/product-analytics/analytics/scalar",
                tools::query_product_analytics(
                    c(),
                    input(
                        json!({"shape": "scalar", "query": {}, "from_timestamp": 0, "to_timestamp": 1})
                    )
                )
            ),
            (
                "POST",
                "/api/v2/product-analytics/analytics/timeseries",
                tools::query_product_analytics(
                    c(),
                    input(
                        json!({"shape": "timeseries", "query": {}, "from_timestamp": 0, "to_timestamp": 1})
                    )
                )
            ),
        ]
    );
}

#[tokio::test]
async fn platform_and_alerting_tools_route_to_documented_endpoints() {
    let server = MockServer::start().await;
    let ctx = mock_context(&server).await;
    let c = || ctx.clone();
    routes!(
        server,
        ctx,
        [
            (
                "POST",
                "/api/v2/events/search",
                tools::search_events(c(), input(json!({"query": "source:kubernetes"})))
            ),
            (
                "GET",
                "/api/v2/incidents/i1",
                tools::get_incident(c(), input(json!({"id": "i1"})))
            ),
            (
                "GET",
                "/api/v2/incidents/search",
                tools::search_incidents(c(), input(json!({"query": "state:active"})))
            ),
            (
                "GET",
                "/api/v1/hosts",
                tools::search_hosts(c(), input(json!({"filter": "env:prod"})))
            ),
            (
                "GET",
                "/api/v2/processes",
                tools::search_processes(c(), input(json!({"search": "java"})))
            ),
            (
                "GET",
                "/api/v2/catalog/entity",
                tools::search_catalog_entities(c(), input(json!({"kind": "service"})))
            ),
            (
                "GET",
                "/api/v2/users",
                tools::search_users(c(), input(json!({"filter": "jane"})))
            ),
            (
                "POST",
                "/api/v2/audit/events/search",
                tools::search_audit_events(c(), input(json!({})))
            ),
            (
                "POST",
                "/api/v1/monitor/validate",
                tools::validate_monitor(
                    c(),
                    input(json!({"definition": {"type": "metric alert", "query": "q"}}))
                )
            ),
            (
                "GET",
                "/api/v1/monitor/groups/search",
                tools::search_monitor_groups(c(), input(json!({"query": "status:alert"})))
            ),
            (
                "GET",
                "/api/v1/slo/search",
                tools::search_slos(c(), input(json!({"query": "service:web"})))
            ),
            (
                "GET",
                "/api/v1/notebooks",
                tools::search_notebooks(c(), input(json!({"query": "runbook"})))
            ),
            (
                "GET",
                "/api/v1/notebooks/1",
                tools::get_notebook(c(), input(json!({"id": "1"})))
            ),
            (
                "POST",
                "/api/v1/notebooks",
                tools::create_notebook(
                    c(),
                    input(
                        json!({"attributes": {"name": "n", "cells": [], "time": {"live_span": "1h"}}})
                    )
                )
            ),
            (
                "PUT",
                "/api/v1/notebooks/1",
                tools::update_notebook(
                    c(),
                    input(
                        json!({"id": "1", "attributes": {"name": "n", "cells": [], "time": {"live_span": "1h"}}})
                    )
                )
            ),
            (
                "DELETE",
                "/api/v1/notebooks/1",
                tools::delete_notebook(c(), input(json!({"id": "1"})))
            ),
            (
                "GET",
                "/api/v2/ndm/devices",
                tools::search_ndm_devices(c(), input(json!({})))
            ),
            (
                "GET",
                "/api/v2/ndm/devices/d1",
                tools::get_ndm_device(c(), input(json!({"id": "d1"})))
            ),
            (
                "GET",
                "/api/v2/ndm/interfaces",
                tools::search_ndm_interfaces(c(), input(json!({"device_id": "d1"})))
            ),
            (
                "GET",
                "/api/v2/network/connections/aggregate",
                tools::get_network_connections(c(), input(json!({"group_by": "client_service"})))
            ),
            (
                "GET",
                "/api/v2/network/dns/aggregate",
                tools::get_network_dns(c(), input(json!({})))
            ),
            (
                "GET",
                "/api/v2/obs-pipelines/pipelines",
                tools::list_observability_pipelines(c(), input(json!({})))
            ),
            (
                "GET",
                "/api/v2/obs-pipelines/pipelines/p1",
                tools::get_observability_pipeline(c(), input(json!({"id": "p1"})))
            ),
            (
                "POST",
                "/api/v2/obs-pipelines/pipelines/validate",
                tools::validate_observability_pipeline(
                    c(),
                    input(json!({"attributes": {"name": "p", "config": {}}}))
                )
            ),
            (
                "POST",
                "/api/v2/obs-pipelines/pipelines",
                tools::create_observability_pipeline(
                    c(),
                    input(json!({"attributes": {"name": "p", "config": {}}}))
                )
            ),
            (
                "PUT",
                "/api/v2/obs-pipelines/pipelines/p1",
                tools::update_observability_pipeline(
                    c(),
                    input(json!({"id": "p1", "attributes": {"name": "p", "config": {}}}))
                )
            ),
            (
                "DELETE",
                "/api/v2/obs-pipelines/pipelines/p1",
                tools::delete_observability_pipeline(c(), input(json!({"id": "p1"})))
            ),
        ]
    );
}

#[tokio::test]
async fn security_and_delivery_tools_route_to_documented_endpoints() {
    let server = MockServer::start().await;
    let ctx = mock_context(&server).await;
    let c = || ctx.clone();
    routes!(
        server,
        ctx,
        [
            (
                "POST",
                "/api/v2/security_monitoring/signals/search",
                tools::search_security_signals(c(), input(json!({})))
            ),
            (
                "GET",
                "/api/v2/security_monitoring/signals/s1",
                tools::get_security_signal(c(), input(json!({"id": "s1"})))
            ),
            (
                "GET",
                "/api/v2/security_monitoring/rules/r1",
                tools::get_security_detection_rule(c(), input(json!({"id": "r1"})))
            ),
            (
                "POST",
                "/api/v2/security_monitoring/rules",
                tools::upsert_security_detection_rule(
                    c(),
                    input(json!({"definition": {"name": "r"}}))
                )
            ),
            (
                "PUT",
                "/api/v2/security_monitoring/rules/r1",
                tools::upsert_security_detection_rule(
                    c(),
                    input(json!({"id": "r1", "definition": {"name": "r"}}))
                )
            ),
            (
                "DELETE",
                "/api/v2/security_monitoring/rules/r1",
                tools::delete_security_detection_rule(c(), input(json!({"id": "r1"})))
            ),
            (
                "POST",
                "/api/v2/security_monitoring/rules/validation",
                tools::validate_security_detection_rule(
                    c(),
                    input(json!({"definition": {"name": "r"}}))
                )
            ),
            (
                "GET",
                "/api/v2/security_monitoring/configuration/suppressions",
                tools::list_security_suppressions(c(), input(json!({})))
            ),
            (
                "GET",
                "/api/v2/security_monitoring/configuration/suppressions/x",
                tools::get_security_suppression(c(), input(json!({"id": "x"})))
            ),
            (
                "POST",
                "/api/v2/security_monitoring/configuration/suppressions",
                tools::upsert_security_suppression(c(), input(json!({"attributes": {}})))
            ),
            (
                "PATCH",
                "/api/v2/security_monitoring/configuration/suppressions/x",
                tools::upsert_security_suppression(
                    c(),
                    input(json!({"id": "x", "attributes": {}}))
                )
            ),
            (
                "DELETE",
                "/api/v2/security_monitoring/configuration/suppressions/x",
                tools::delete_security_suppression(c(), input(json!({"id": "x"})))
            ),
            (
                "POST",
                "/api/v2/security/findings/search",
                tools::search_security_findings(c(), input(json!({})))
            ),
            (
                "GET",
                "/api/v2/remote_config/products/asm/waf/custom_rules",
                tools::get_waf_custom_rules(c(), input(json!({})))
            ),
            (
                "GET",
                "/api/v2/remote_config/products/asm/waf/custom_rules/c1",
                tools::get_waf_custom_rules(c(), input(json!({"id": "c1"})))
            ),
            (
                "POST",
                "/api/v2/remote_config/products/asm/waf/custom_rules",
                tools::upsert_waf_custom_rule(c(), input(json!({"attributes": {}})))
            ),
            (
                "PUT",
                "/api/v2/remote_config/products/asm/waf/custom_rules/c1",
                tools::upsert_waf_custom_rule(c(), input(json!({"id": "c1", "attributes": {}})))
            ),
            (
                "DELETE",
                "/api/v2/remote_config/products/asm/waf/custom_rules/c1",
                tools::delete_waf_custom_rule(c(), input(json!({"id": "c1"})))
            ),
            (
                "GET",
                "/api/v2/remote_config/products/asm/waf/exclusion_filters",
                tools::get_waf_exclusion_filters(c(), input(json!({})))
            ),
            (
                "GET",
                "/api/v2/remote_config/products/asm/waf/exclusion_filters/e1",
                tools::get_waf_exclusion_filters(c(), input(json!({"id": "e1"})))
            ),
            (
                "POST",
                "/api/v2/remote_config/products/asm/waf/exclusion_filters",
                tools::upsert_waf_exclusion_filter(c(), input(json!({"attributes": {}})))
            ),
            (
                "PUT",
                "/api/v2/remote_config/products/asm/waf/exclusion_filters/e1",
                tools::upsert_waf_exclusion_filter(
                    c(),
                    input(json!({"id": "e1", "attributes": {}}))
                )
            ),
            (
                "DELETE",
                "/api/v2/remote_config/products/asm/waf/exclusion_filters/e1",
                tools::delete_waf_exclusion_filter(c(), input(json!({"id": "e1"})))
            ),
            (
                "POST",
                "/api/v2/ci/pipelines/events/search",
                tools::search_ci_pipeline_events(c(), input(json!({})))
            ),
            (
                "POST",
                "/api/v2/ci/pipelines/analytics/aggregate",
                tools::aggregate_ci_pipeline_events(c(), input(json!({})))
            ),
            (
                "POST",
                "/api/v2/ci/tests/events/search",
                tools::search_ci_test_events(c(), input(json!({})))
            ),
            (
                "POST",
                "/api/v2/ci/tests/analytics/aggregate",
                tools::aggregate_ci_test_events(c(), input(json!({})))
            ),
            (
                "POST",
                "/api/v2/test/flaky-test-management/tests",
                tools::search_flaky_tests(c(), input(json!({})))
            ),
            (
                "PATCH",
                "/api/v2/test/flaky-test-management/tests",
                tools::update_flaky_test_states(
                    c(),
                    input(json!({"tests": [{"id": "t1", "new_state": "quarantined"}]}))
                )
            ),
            (
                "POST",
                "/api/v2/dora/deployments",
                tools::search_dora_deployments(c(), input(json!({"query": "service:web"})))
            ),
            (
                "POST",
                "/api/v2/code-coverage/branch/summary",
                tools::get_code_coverage_summary(
                    c(),
                    input(json!({"repository_url": "https://github.com/o/r", "branch": "main"}))
                )
            ),
            (
                "POST",
                "/api/v2/code-coverage/pr/summary",
                tools::get_code_coverage_summary(
                    c(),
                    input(json!({"repository_url": "https://github.com/o/r", "pr_number": 7}))
                )
            ),
            (
                "POST",
                "/api/v2/code-coverage/files",
                tools::get_code_coverage_files(
                    c(),
                    input(json!({"repository_url": "https://github.com/o/r", "branch": "main"}))
                )
            ),
            (
                "POST",
                "/api/v2/ci/test-optimization/settings/service",
                tools::get_test_optimization_settings(
                    c(),
                    input(json!({"repository_id": "github.com/o/r", "service_name": "web"}))
                )
            ),
            (
                "POST",
                "/api/v2/ci/test-optimization/settings/policies",
                tools::get_flaky_tests_management_policies(
                    c(),
                    input(json!({"repository_id": "github.com/o/r"}))
                )
            ),
            (
                "GET",
                "/api/v2/deployment_gates",
                tools::search_deployment_gates(c(), input(json!({})))
            ),
            (
                "GET",
                "/api/v2/deployment_gates/g1",
                tools::get_deployment_gate(c(), input(json!({"id": "g1"})))
            ),
            (
                "GET",
                "/api/v2/deployment_gates/evaluations",
                tools::search_deployment_gate_evaluations(c(), input(json!({})))
            ),
            (
                "POST",
                "/api/v2/cost/recommendations",
                tools::search_cost_recommendations(
                    c(),
                    input(json!({"filter": "@resource_type:aws_ec2_instance"}))
                )
            ),
        ]
    );
}

#[tokio::test]
async fn work_management_tools_route_to_documented_endpoints() {
    let server = MockServer::start().await;
    let ctx = mock_context(&server).await;
    let c = || ctx.clone();
    routes!(
        server,
        ctx,
        [
            (
                "GET",
                "/api/v2/cases",
                tools::search_cases(c(), input(json!({"filter": "status:open"})))
            ),
            (
                "GET",
                "/api/v2/cases/c1",
                tools::get_case(c(), input(json!({"id": "c1"})))
            ),
            (
                "POST",
                "/api/v2/cases",
                tools::create_case(
                    c(),
                    input(json!({"title": "t", "type_id": "ty", "project_id": "p1"}))
                )
            ),
            (
                "POST",
                "/api/v2/cases/c1/comment",
                tools::add_case_comment(c(), input(json!({"case_id": "c1", "comment": "hi"})))
            ),
            (
                "GET",
                "/api/v2/cases/projects",
                tools::list_case_projects(c())
            ),
            (
                "GET",
                "/api/v2/cases/projects/p1",
                tools::get_case_project(c(), input(json!({"id": "p1"})))
            ),
            (
                "POST",
                "/api/v2/cases/projects",
                tools::create_case_project(c(), input(json!({"name": "Sec", "key": "SEC"})))
            ),
            (
                "GET",
                "/api/v2/cases/link",
                tools::get_case_links(
                    c(),
                    input(json!({"entity_type": "CASE", "entity_id": "c1"}))
                )
            ),
            (
                "POST",
                "/api/v2/cases/link",
                tools::link_cases(
                    c(),
                    input(
                        json!({"parent_case_id": "c1", "child_entity_id": "c2", "relationship": "BLOCKS"})
                    )
                )
            ),
            (
                "DELETE",
                "/api/v2/cases/link/l1",
                tools::unlink_cases(c(), input(json!({"id": "l1"})))
            ),
            (
                "GET",
                "/api/v2/workflows",
                tools::list_workflows(c(), input(json!({})))
            ),
            (
                "GET",
                "/api/v2/workflows/w1",
                tools::get_workflow(c(), input(json!({"id": "w1"})))
            ),
            (
                "POST",
                "/api/v2/workflows",
                tools::create_workflow(
                    c(),
                    input(json!({"attributes": {"name": "w", "spec": {}}}))
                )
            ),
            (
                "PATCH",
                "/api/v2/workflows/w1",
                tools::update_workflow(
                    c(),
                    input(json!({"id": "w1", "attributes": {"published": true}}))
                )
            ),
            (
                "DELETE",
                "/api/v2/workflows/w1",
                tools::delete_workflow(c(), input(json!({"id": "w1"})))
            ),
            (
                "POST",
                "/api/v2/workflows/w1/instances",
                tools::execute_workflow(c(), input(json!({"workflow_id": "w1"})))
            ),
            (
                "GET",
                "/api/v2/workflows/w1/instances",
                tools::list_workflow_instances(c(), input(json!({"workflow_id": "w1"})))
            ),
            (
                "GET",
                "/api/v2/workflows/w1/instances/i1",
                tools::get_workflow_instance(
                    c(),
                    input(json!({"workflow_id": "w1", "instance_id": "i1"}))
                )
            ),
            (
                "PUT",
                "/api/v2/workflows/w1/instances/i1/cancel",
                tools::cancel_workflow_instance(
                    c(),
                    input(json!({"workflow_id": "w1", "instance_id": "i1"}))
                )
            ),
            (
                "GET",
                "/api/v2/reference-tables/tables",
                tools::list_reference_tables(c(), input(json!({})))
            ),
            (
                "GET",
                "/api/v2/reference-tables/tables/t1",
                tools::get_reference_table(c(), input(json!({"id": "t1"})))
            ),
            (
                "GET",
                "/api/v2/reference-tables/tables/t1/rows/list",
                tools::list_reference_table_rows(c(), input(json!({"table_id": "t1"})))
            ),
            (
                "GET",
                "/api/v2/reference-tables/tables/t1/rows",
                tools::get_reference_table_rows(
                    c(),
                    input(json!({"table_id": "t1", "row_ids": ["a"]}))
                )
            ),
            (
                "POST",
                "/api/v2/reference-tables/tables",
                tools::create_reference_table(
                    c(),
                    input(json!({"attributes": {"table_name": "t"}}))
                )
            ),
            (
                "POST",
                "/api/v2/reference-tables/tables/t1/rows",
                tools::upsert_reference_table_rows(
                    c(),
                    input(json!({"table_id": "t1", "rows": [{"id": "a", "values": {"k": 1}}]}))
                )
            ),
            (
                "GET",
                "/api/v2/feature-flags",
                tools::list_feature_flags(c(), input(json!({})))
            ),
            (
                "GET",
                "/api/v2/feature-flags/f1",
                tools::get_feature_flag(c(), input(json!({"id": "f1"})))
            ),
            (
                "POST",
                "/api/v2/feature-flags",
                tools::create_feature_flag(c(), input(json!({"attributes": {"key": "k"}})))
            ),
            (
                "GET",
                "/api/v2/feature-flags/environments",
                tools::list_feature_flag_environments(c(), input(json!({})))
            ),
            (
                "PUT",
                "/api/v2/feature-flags/f1/environments/e1/allocations",
                tools::update_feature_flag_allocations(
                    c(),
                    input(json!({"flag_id": "f1", "environment_id": "e1", "allocations": [{}]}))
                )
            ),
            (
                "POST",
                "/api/v2/feature-flags/f1/environments/e1/enable",
                tools::set_feature_flag_environment_state(
                    c(),
                    input(json!({"flag_id": "f1", "environment_id": "e1", "enabled": true}))
                )
            ),
            (
                "POST",
                "/api/v2/feature-flags/f1/environments/e1/disable",
                tools::set_feature_flag_environment_state(
                    c(),
                    input(json!({"flag_id": "f1", "environment_id": "e1", "enabled": false}))
                )
            ),
            (
                "GET",
                "/api/v2/experiments",
                tools::list_experiments(c(), input(json!({})))
            ),
            (
                "GET",
                "/api/v2/experiments/x1",
                tools::get_experiment(c(), input(json!({"id": "x1"})))
            ),
            (
                "GET",
                "/api/v2/experiments/x1/results",
                tools::get_experiment_results(c(), input(json!({"id": "x1"})))
            ),
            (
                "GET",
                "/api/v2/experiments/x1/diagnostics",
                tools::get_experiment_diagnostics(c(), input(json!({"id": "x1"})))
            ),
            (
                "POST",
                "/api/v2/experiments",
                tools::create_experiment(c(), input(json!({"attributes": {"name": "x"}})))
            ),
            (
                "POST",
                "/api/v2/experiments/x1/start",
                tools::start_experiment(c(), input(json!({"id": "x1"})))
            ),
            (
                "POST",
                "/api/v2/experiments/x1/conclude",
                tools::conclude_experiment(
                    c(),
                    input(json!({"experiment_id": "x1", "winning_variant": "b"}))
                )
            ),
            (
                "POST",
                "/api/v2/experiments/x1/cancel",
                tools::cancel_experiment(
                    c(),
                    input(json!({"experiment_id": "x1", "reason": "bug"}))
                )
            ),
        ]
    );
}

#[tokio::test]
async fn span_search_wraps_the_event_query_in_a_json_api_document() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v2/spans/events/search"))
        .and(body_json(
            json!({"data": {"type": "search_request", "attributes": {
                "filter": {"query": "trace_id:abc123", "from": "now-24h", "to": "now"},
                "page": {"limit": 1000},
                "sort": "timestamp",
            }}}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "s1"}, {"id": "s2"}], "meta": {"page": {"after": "next"}}
        })))
        .expect(1)
        .mount(&server)
        .await;
    let ctx = mock_context(&server).await;
    let out = call_tool!(
        ctx,
        tools::get_trace(ctx.clone(), input(json!({"trace_id": "abc123"})))
    );
    assert_success(&out);
    assert_eq!(out["result_count"], 2);
    assert_eq!(out["next_cursor"], "next");

    let rejected = call_tool!(
        ctx,
        tools::get_trace(ctx.clone(), input(json!({"trace_id": "x OR service:*"})))
    );
    assert_eq!(rejected["status"], "error");
}

#[tokio::test]
async fn error_tracking_search_converts_seconds_and_includes_issue_details() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v2/error-tracking/issues/search"))
        .and(query_param("include", "issue"))
        .and(body_json(json!({"data": {"type": "search_request", "attributes": {
            "query": "service:web", "from": 1000, "to": 2000, "track": "rum", "order_by": "FIRST_SEEN"
        }}})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;
    let ctx = mock_context(&server).await;
    let out = call_tool!(
        ctx,
        tools::search_error_tracking_issues(
            ctx.clone(),
            input(
                json!({"query": "service:web", "from_timestamp": 1, "to_timestamp": 2,
                "track": "rum", "order_by": "first_seen"})
            )
        )
    );
    assert_success(&out);

    let missing_scope = call_tool!(
        ctx,
        tools::search_error_tracking_issues(
            ctx.clone(),
            input(json!({"from_timestamp": 1, "to_timestamp": 2}))
        )
    );
    assert_eq!(missing_scope["status"], "error");
}

#[tokio::test]
async fn moving_a_log_pipeline_rewrites_the_full_order() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/logs/config/pipeline-order"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"pipeline_ids": ["a", "b", "c"]})),
        )
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api/v1/logs/config/pipeline-order"))
        .and(body_json(json!({"pipeline_ids": ["c", "a", "b"]})))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"pipeline_ids": ["c", "a", "b"]})),
        )
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v2/logs/config/archive-order"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({"data": {"type": "archive_order", "attributes": {"archive_ids": ["x", "y"]}}}),
        ))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api/v2/logs/config/archive-order"))
        .and(body_json(
            json!({"data": {"type": "archive_order", "attributes": {"archive_ids": ["y", "x"]}}}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    let ctx = mock_context(&server).await;
    let moved = call_tool!(
        ctx,
        tools::move_log_pipeline(ctx.clone(), input(json!({"id": "c", "position": 0})))
    );
    assert_success(&moved);
    let archive = call_tool!(
        ctx,
        tools::move_log_archive(ctx.clone(), input(json!({"id": "y", "position": 0})))
    );
    assert_success(&archive);
    let out_of_range = call_tool!(
        ctx,
        tools::move_log_pipeline(ctx.clone(), input(json!({"id": "c", "position": 3})))
    );
    assert_eq!(out_of_range["status"], "error");
}

#[tokio::test]
async fn moving_a_log_index_rewrites_the_full_order() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/logs/config/index-order"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"index_names": ["main", "audit"]})),
        )
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api/v1/logs/config/index-order"))
        .and(body_json(json!({"index_names": ["audit", "main"]})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    let ctx = mock_context(&server).await;
    let out = call_tool!(
        ctx,
        tools::move_log_index(ctx.clone(), input(json!({"id": "audit", "position": 0})))
    );
    assert_success(&out);
}

#[tokio::test]
async fn rum_metric_upsert_creates_missing_metrics_and_updates_existing_ones() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/rum/config/metrics/new.metric"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({"errors": ["Not found"]})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/v2/rum/config/metrics"))
        .and(body_json(json!({"data": {"type": "rum_metrics", "id": "new.metric", "attributes": {"event_type": "view"}}})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": {}})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v2/rum/config/metrics/old.metric"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": {}})))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/api/v2/rum/config/metrics/old.metric"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": {}})))
        .expect(1)
        .mount(&server)
        .await;
    let ctx = mock_context(&server).await;
    for metric in ["new.metric", "old.metric"] {
        let out = call_tool!(
            ctx,
            tools::upsert_rum_metric(
                ctx.clone(),
                input(json!({"metric_id": metric, "attributes": {"event_type": "view"}}))
            )
        );
        assert_success(&out);
    }
}

#[tokio::test]
async fn multi_field_updates_call_each_endpoint() {
    let server = MockServer::start().await;
    for (route, data) in [
        (
            "/api/v2/cases/c1/title",
            json!({"type": "case", "attributes": {"title": "New"}}),
        ),
        (
            "/api/v2/cases/c1/priority",
            json!({"type": "case", "attributes": {"priority": "P1"}}),
        ),
        (
            "/api/v2/cases/c1/status",
            json!({"type": "case", "attributes": {"status": "IN_PROGRESS"}}),
        ),
        ("/api/v2/cases/c1/unassign", json!({"type": "case"})),
    ] {
        Mock::given(method("POST"))
            .and(path(route))
            .and(body_json(json!({"data": data})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": {}})))
            .expect(1)
            .mount(&server)
            .await;
    }
    Mock::given(method("PUT"))
        .and(path("/api/v2/error-tracking/issues/e1/state"))
        .and(body_json(json!({"data": {"id": "e1", "type": "error_tracking_issue", "attributes": {"state": "RESOLVED"}}})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": {}})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api/v2/error-tracking/issues/e1/assignee"))
        .and(body_json(json!({"data": {"id": "u1", "type": "assignee"}})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": {}})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/api/v2/security_monitoring/signals/bulk/state"))
        .and(body_json(json!({"data": [
            {"id": "s1", "type": "signal", "attributes": {"state": "archived", "archive_reason": "false_positive"}},
            {"id": "s2", "type": "signal", "attributes": {"state": "archived", "archive_reason": "false_positive"}},
        ]})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/api/v2/security_monitoring/signals/bulk/assignee"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/api/v2/security/findings/mute"))
        .and(body_json(json!({"data": {
            "type": "mute",
            "attributes": {"mute": {"is_muted": true, "reason": "RISK_ACCEPTED"}},
            "relationships": {"findings": {"data": [{"id": "f1", "type": "findings"}]}},
        }})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": {}})))
        .expect(1)
        .mount(&server)
        .await;
    let ctx = mock_context(&server).await;

    let case = call_tool!(
        ctx,
        tools::update_case(
            ctx.clone(),
            input(json!({"case_id": "c1", "title": "New", "priority": "P1",
                "status": "IN_PROGRESS", "unassign": true}))
        )
    );
    assert_success(&case);
    assert_eq!(case["updates"], 4);

    let issue = call_tool!(
        ctx,
        tools::update_error_tracking_issue(
            ctx.clone(),
            input(json!({"issue_id": "e1", "state": "resolved", "assignee_id": "u1"}))
        )
    );
    assert_success(&issue);

    let signals = call_tool!(
        ctx,
        tools::triage_security_signals(
            ctx.clone(),
            input(json!({"signal_ids": ["s1", "s2"], "state": "archived",
                "archive_reason": "false_positive", "assignee_uuid": "u1"}))
        )
    );
    assert_success(&signals);
    assert_eq!(signals["signal_count"], 2);

    let findings = call_tool!(
        ctx,
        tools::mute_security_findings(
            ctx.clone(),
            input(json!({"finding_ids": ["f1"], "muted": true, "reason": "RISK_ACCEPTED"}))
        )
    );
    assert_success(&findings);
    server.verify().await;
}

#[tokio::test]
async fn preview_endpoints_send_the_unstable_operation_header() {
    let server = MockServer::start().await;
    for route in [
        "/api/v2/deployment_gates",
        "/api/v2/cost/recommendations",
        "/api/v2/incidents/search",
    ] {
        Mock::given(path(route))
            .and(header("dd-operation-unstable", "true"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
            .expect(1)
            .mount(&server)
            .await;
    }
    Mock::given(path("/api/v2/events/search"))
        .and(wiremock::matchers::header_exists("dd-operation-unstable"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;
    Mock::given(path("/api/v2/events/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": []})))
        .mount(&server)
        .await;
    let ctx = mock_context(&server).await;
    for out in [
        call_tool!(
            ctx,
            tools::search_deployment_gates(ctx.clone(), input(json!({})))
        ),
        call_tool!(
            ctx,
            tools::search_cost_recommendations(ctx.clone(), input(json!({})))
        ),
        call_tool!(
            ctx,
            tools::search_incidents(ctx.clone(), input(json!({"query": "state:active"})))
        ),
        call_tool!(ctx, tools::search_events(ctx.clone(), input(json!({})))),
    ] {
        assert_success(&out);
    }
    server.verify().await;
}

#[tokio::test]
async fn resource_ids_are_percent_encoded_and_invalid_inputs_never_reach_datadog() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/cases/a%2Fb"))
        .and(query_param_is_missing("x"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": {}})))
        .expect(1)
        .mount(&server)
        .await;
    let ctx = mock_context(&server).await;
    let encoded = call_tool!(
        ctx,
        tools::get_case(ctx.clone(), input(json!({"id": "a/b"})))
    );
    assert_success(&encoded);
    server.verify().await;
    server.reset().await;

    for out in [
        call_tool!(ctx, tools::get_case(ctx.clone(), input(json!({"id": " "})))),
        call_tool!(
            ctx,
            tools::search_spans(ctx.clone(), input(json!({"limit": 0})))
        ),
        call_tool!(
            ctx,
            tools::search_spans(ctx.clone(), input(json!({"limit": 1001})))
        ),
        call_tool!(
            ctx,
            tools::aggregate_spans(ctx.clone(), input(json!({"compute": [1]})))
        ),
        call_tool!(
            ctx,
            tools::upsert_log_pipeline(ctx.clone(), input(json!({"definition": []})))
        ),
        call_tool!(
            ctx,
            tools::create_notebook(ctx.clone(), input(json!({"attributes": "x"})))
        ),
        call_tool!(
            ctx,
            tools::reorder_apm_retention_filters(ctx.clone(), input(json!({"ids": []})))
        ),
        call_tool!(
            ctx,
            tools::run_ddsql_query(
                ctx.clone(),
                input(json!({"query": "SELECT 1", "from_timestamp": 2, "to_timestamp": 1}))
            )
        ),
        call_tool!(
            ctx,
            tools::update_case(ctx.clone(), input(json!({"case_id": "c1"})))
        ),
        call_tool!(
            ctx,
            tools::update_error_tracking_issue(
                ctx.clone(),
                input(json!({"issue_id": "e1", "assignee_id": "u", "unassign": true}))
            )
        ),
        call_tool!(
            ctx,
            tools::get_code_coverage_summary(
                ctx.clone(),
                input(json!({"repository_url": "u", "branch": "b", "pr_number": 1}))
            )
        ),
        call_tool!(
            ctx,
            tools::manage_metric_tag_configuration(
                ctx.clone(),
                input(json!({"metric_name": "m", "action": "create"}))
            )
        ),
        call_tool!(
            ctx,
            tools::triage_security_signals(ctx.clone(), input(json!({"signal_ids": ["s"]})))
        ),
        call_tool!(
            ctx,
            tools::get_reference_table_rows(
                ctx.clone(),
                input(json!({"table_id": "t", "row_ids": []}))
            )
        ),
    ] {
        assert_eq!(out["status"], "error", "{out}");
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}
