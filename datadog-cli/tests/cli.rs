use clap::Parser;
use datadog_api::DatadogConfig;
use datadog_cli::{commands::Call, run, Cli, TopCommand};
use datadog_mcp::{output::OutputFormat, state::ServerState};
use serde_json::{json, Value};
use wiremock::matchers::{body_partial_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn ddog(server: &MockServer, args: &[&str]) -> datadog_cli::render::Rendered {
    let cli = Cli::try_parse_from(std::iter::once("ddog").chain(args.iter().copied()))
        .expect("arguments parse");
    let base_url = server.uri();
    run(cli, move |options| {
        let config = DatadogConfig::new("api".into(), "app".into()).with_base_url(base_url);
        ServerState::new_with_options(config, OutputFormat::Json, options)
    })
    .await
    .expect("command runs")
}

fn curated(args: &[&str]) -> Call {
    let cli = Cli::try_parse_from(std::iter::once("ddog").chain(args.iter().copied()))
        .expect("arguments parse");
    match cli.command {
        TopCommand::Curated(command) => command.into_call(1_800_000_000).expect("call builds"),
        other => panic!("expected a curated command, got {other:?}"),
    }
}

#[test]
fn curated_commands_translate_flags_into_tool_arguments() {
    let call = curated(&["logs", "service:web", "-f", "1h", "-n", "5"]);
    assert_eq!(call.tool, "search_logs");
    assert_eq!(
        Value::Object(call.arguments),
        json!({"query": "service:web", "from_time": "now-1h", "to_time": "now", "limit": 5})
    );

    let call = curated(&[
        "spans-agg",
        "env:prod",
        "-c",
        "pc95:@duration",
        "-b",
        "service",
        "--interval",
        "5m",
    ]);
    assert_eq!(call.tool, "aggregate_spans");
    assert_eq!(
        call.arguments["compute"],
        json!([{"aggregation": "pc95", "metric": "@duration", "type": "timeseries", "interval": "5m"}])
    );
    assert_eq!(
        call.arguments["group_by"],
        json!([{"facet": "service", "limit": 10}])
    );

    let call = curated(&["errors", "service:checkout", "-f", "2h"]);
    assert_eq!(call.arguments["from_timestamp"], 1_800_000_000 - 7200);
    assert_eq!(call.arguments["persona"], "all");

    let call = curated(&["monitor", "42", "--state", "alert", "--state", "no_data"]);
    assert_eq!(call.arguments["group_states"], json!(["alert", "no data"]));

    let call = curated(&[
        "downtime-create",
        "env:staging",
        "host:web-1",
        "--for",
        "2h",
    ]);
    assert_eq!(
        call.arguments["scope"],
        json!(["env:staging", "host:web-1"])
    );
    assert_eq!(call.arguments["end"], 1_800_000_000 + 7200);

    let cli = Cli::try_parse_from(["ddog", "downtime-create", "env:staging"]).unwrap();
    let TopCommand::Curated(command) = cli.command else {
        unreachable!()
    };
    assert!(command.into_call(0).is_err());
}

#[tokio::test]
async fn curated_search_prints_toon_and_selects_parts_of_the_response() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v2/spans/events/search"))
        .and(body_partial_json(json!({"data": {"attributes": {
            "filter": {"query": "service:web", "from": "now-30m", "to": "now"},
            "page": {"limit": 2},
        }}})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id": "s1", "attributes": {"service": "web"}}, {"id": "s2", "attributes": {"service": "web"}}],
            "meta": {"page": {"after": "next-page"}},
        })))
        .expect(3)
        .mount(&server)
        .await;

    let toon = ddog(&server, &["spans", "service:web", "-f", "30m", "-n", "2"]).await;
    assert_eq!(toon.exit_code, 0);
    assert!(
        toon.stdout.contains("summary: Retrieved 2 spans"),
        "{}",
        toon.stdout
    );
    assert!(toon.stdout.contains("next_cursor: next-page"));

    let cursor = ddog(
        &server,
        &[
            "--select",
            "/next_cursor",
            "spans",
            "service:web",
            "-f",
            "30m",
            "-n",
            "2",
        ],
    )
    .await;
    assert_eq!(cursor.stdout, "next-page");

    let json = ddog(
        &server,
        &[
            "--format",
            "json",
            "-d",
            "--select",
            "/data/1/id",
            "spans",
            "service:web",
            "-f",
            "30m",
            "-n",
            "2",
        ],
    )
    .await;
    assert_eq!(json.stdout, "s2");
}

#[tokio::test]
async fn generic_tool_command_reaches_any_tool_by_name() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v2/rum/events/search"))
        .and(body_partial_json(json!({
            "filter": {"query": "@type:error"}, "page": {"limit": 5}
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": [{"id": "r1"}]})))
        .expect(2)
        .mount(&server)
        .await;

    let pairs = ddog(
        &server,
        &[
            "tool",
            "search_rum_events",
            "-a",
            "query=@type:error",
            "-a",
            "limit:=5",
        ],
    )
    .await;
    assert_eq!(pairs.exit_code, 0, "{pairs:?}");

    let json = ddog(
        &server,
        &[
            "tool",
            "search_rum_events",
            r#"{"query":"@type:error","limit":5}"#,
        ],
    )
    .await;
    assert!(json.stdout.contains("result_count: 1"));

    let invalid =
        Cli::try_parse_from(["ddog", "tool", "search_rum_events", "-a", "limit:=five"]).unwrap();
    let base_url = server.uri();
    let error = run(invalid, move |options| {
        let config = DatadogConfig::new("api".into(), "app".into()).with_base_url(base_url);
        ServerState::new_with_options(config, OutputFormat::Json, options)
    })
    .await
    .unwrap_err();
    assert!(error.to_string().contains("expects JSON"));
}

#[tokio::test]
async fn writes_need_allow_write_and_errors_exit_nonzero() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/api/v1/downtime/77"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    let blocked = ddog(&server, &["downtime-cancel", "77"]).await;
    assert_eq!(blocked.exit_code, 1);
    assert!(blocked.stdout.is_empty());
    assert!(blocked.stderr.unwrap().contains("--allow-write"));

    let allowed = ddog(&server, &["--allow-write", "downtime-cancel", "77"]).await;
    assert_eq!(allowed.exit_code, 0, "{allowed:?}");

    Mock::given(method("GET"))
        .and(path("/api/v2/incidents/missing"))
        .respond_with(ResponseTemplate::new(404).set_body_string("not found"))
        .mount(&server)
        .await;
    let missing = ddog(&server, &["incident", "missing"]).await;
    assert_eq!(missing.exit_code, 1);
    assert!(missing.stderr.unwrap().contains("404"));
}

#[tokio::test]
async fn tools_and_schema_describe_the_catalog_without_credentials() {
    let server = MockServer::start().await;
    let apm = ddog(&server, &["--format", "json", "tools", "--toolset", "apm"]).await;
    let listing: Value = serde_json::from_str(&apm.stdout).unwrap();
    assert_eq!(listing["tool_count"], 9);
    assert!(listing["tools"]
        .as_array()
        .unwrap()
        .iter()
        .any(|tool| tool["name"] == "get_trace" && tool["permission"] == "read"));

    let writes = ddog(
        &server,
        &["--format", "json", "tools", "retention", "--writes"],
    )
    .await;
    let listing: Value = serde_json::from_str(&writes.stdout).unwrap();
    assert!(listing["tools"]
        .as_array()
        .unwrap()
        .iter()
        .all(|tool| tool["permission"] == "write"));

    let schema = ddog(&server, &["--format", "json", "schema", "search_spans"]).await;
    let schema: Value = serde_json::from_str(&schema.stdout).unwrap();
    assert!(schema["input_schema"]["properties"]["query"].is_object());
    assert!(server.received_requests().await.unwrap().is_empty());
}
