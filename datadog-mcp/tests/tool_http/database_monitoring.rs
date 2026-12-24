use super::*;
use datadog_mcp::tool_inputs::{
    DatabaseSampleType, GetDatabaseQueryMetricsInput, SearchDatabaseDeadlocksInput,
    SearchDatabaseQuerySamplesInput,
};

#[tokio::test]
async fn database_samples_return_full_details_without_disk_cache() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/logs-analytics/list"))
        .and(query_param("type", "databasequery"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"result":{"events":[{
                "event":{"custom":{"db":{"statement":"SELECT 1"},"sqlserver":{"session_id":"85"}}}
            }]}})),
        )
        .mount(&server)
        .await;
    let ctx = mock_context(&server).await;
    let out = call_tool!(
        ctx,
        tools::search_database_query_samples(
            ctx.clone(),
            SearchDatabaseQuerySamplesInput {
                query: "env:prod".into(),
                from_timestamp: 0,
                to_timestamp: 1,
                sample_type: None,
                limit: Some(1),
            }
        )
    );
    assert_success(&out);
    assert_eq!(out["sample_count"], 1);
    assert_eq!(out["sample_type"], "activity");
    assert_eq!(out["possibly_truncated"], true);
    assert_eq!(
        out["data"]["result"]["events"][0]["event"]["custom"]["sqlserver"]["session_id"],
        "85"
    );
    assert!(out["filepath"].is_null());
}

#[tokio::test]
async fn database_query_metrics_preserve_aligned_columns_and_defaults() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).and(path("/api/v2/query/scalar"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data":{"attributes":{"columns":[
            {"type":"group","values":[["query_signature:abc"]]}, {"type":"number","values":[1.0]}
        ]}}})))
        .mount(&server).await;
    let ctx = mock_context(&server).await;
    let out = call_tool!(
        ctx,
        tools::get_database_query_metrics(
            ctx.clone(),
            GetDatabaseQueryMetricsInput {
                query: "sum:sqlserver.queries.time{*} by {query_signature}".into(),
                from_timestamp: 0,
                to_timestamp: 1,
                aggregator: None,
                limit: None,
            }
        )
    );
    assert_success(&out);
    assert_eq!(out["aggregator"], "sum");
    assert_eq!(out["limit"], 100);
    assert_eq!(
        out["data"]["data"]["attributes"]["columns"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(out["filepath"].is_null());
}

#[tokio::test]
async fn database_deadlock_tools_return_graphs_without_caching() {
    let server = MockServer::start().await;
    let response = json!({"result":{"events":[{"event":{"custom":{
        "xml":"<deadlock><victim-list><victimProcess id=\"victim\"/></victim-list></deadlock>",
        "victims":[{"spid":118}],"survivors":[{"spid":101}],
        "resources":[{"owners":[{"spid":101}],"waiters":[{"spid":118}]}]
    }}}],"paging":{"after":"opaque"}}});
    Mock::given(method("POST"))
        .and(path("/api/v1/logs-analytics/list"))
        .and(query_param("type", "databasequery"))
        .and(body_json(json!({"list":{
            "indexes":["databasequery"],"limit":100,
            "search":{"query":"(@database_instance:test env:test) AND dbm_type:deadlocks"},
            "sorts":[{"time":{"order":"desc"}}],"time":{"from":0,"to":1000}
        }})))
        .respond_with(ResponseTemplate::new(200).set_body_json(&response))
        .expect(2)
        .mount(&server)
        .await;
    let ctx = mock_context(&server).await;
    let dedicated = call_tool!(
        ctx,
        tools::search_database_deadlocks(
            ctx.clone(),
            SearchDatabaseDeadlocksInput {
                query: "@database_instance:test env:test".into(),
                from_timestamp: 0,
                to_timestamp: 1,
                limit: None,
            }
        )
    );
    let generic = call_tool!(
        ctx,
        tools::search_database_query_samples(
            ctx.clone(),
            SearchDatabaseQuerySamplesInput {
                query: "@database_instance:test env:test".into(),
                from_timestamp: 0,
                to_timestamp: 1,
                sample_type: Some(DatabaseSampleType::Deadlocks),
                limit: None,
            }
        )
    );
    for out in [dedicated, generic] {
        assert_success(&out);
        assert_eq!(out["deadlock_count"], 1);
        assert_eq!(out["sample_type"], "deadlocks");
        assert_eq!(out["limit"], 100);
        assert_eq!(out["possibly_truncated"], false);
        assert_eq!(out["data"], response);
        assert!(out["filepath"].is_null());
    }
}

#[tokio::test]
async fn database_deadlocks_distinguish_empty_results_from_errors() {
    let server = MockServer::start().await;
    let ctx = mock_context(&server).await;
    for (status, response, expected_error) in [
        (200, json!({"result":{"events":[]}}), false),
        (200, json!({"result":{}}), true),
        (403, json!({"errors":["Forbidden"]}), true),
    ] {
        server.reset().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(status).set_body_json(response))
            .mount(&server)
            .await;
        let result = render_tool_result(
            tools::search_database_deadlocks(
                ctx.clone(),
                SearchDatabaseDeadlocksInput {
                    query: "".into(),
                    from_timestamp: 0,
                    to_timestamp: 1,
                    limit: Some(1),
                },
            )
            .await,
            &ctx,
        )
        .await;
        assert_eq!(result.is_error.unwrap_or(false), expected_error);
        let out = result.structured_content.unwrap();
        if !expected_error {
            assert_eq!(out["deadlock_count"], 0);
            assert_eq!(out["possibly_truncated"], false);
        } else if status == 403 {
            assert!(out.to_string().contains("unscoped application key"));
        }
    }
    server.reset().await;
    for (from, to, limit) in [
        (-1, 1, 1),
        (1, 1, 1),
        (2, 1, 1),
        (0, i64::MAX, 1),
        (0, 1, 0),
        (0, 1, 1001),
    ] {
        let result = render_tool_result(
            tools::search_database_deadlocks(
                ctx.clone(),
                SearchDatabaseDeadlocksInput {
                    query: "".into(),
                    from_timestamp: from,
                    to_timestamp: to,
                    limit: Some(limit),
                },
            )
            .await,
            &ctx,
        )
        .await;
        assert_eq!(result.is_error, Some(true));
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn database_invalid_time_is_an_mcp_error() {
    let server = MockServer::start().await;
    let ctx = mock_context(&server).await;
    let result = render_tool_result(
        tools::search_database_query_samples(
            ctx.clone(),
            SearchDatabaseQuerySamplesInput {
                query: "".into(),
                from_timestamp: 2,
                to_timestamp: 1,
                sample_type: None,
                limit: None,
            },
        )
        .await,
        &ctx,
    )
    .await;
    assert_eq!(result.is_error, Some(true));
    assert!(server.received_requests().await.unwrap().is_empty());
}
