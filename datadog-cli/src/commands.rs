//! Curated commands. Each one maps its flags onto the arguments of one MCP tool.

use crate::time::{date_math, unix_seconds};
use anyhow::{bail, Result};
use clap::{Args, Subcommand, ValueEnum};
use serde_json::{json, Map, Value};

/// A resolved tool invocation.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    pub tool: &'static str,
    pub arguments: Map<String, Value>,
}

impl Call {
    fn new(tool: &'static str, arguments: Value) -> Self {
        let arguments = match arguments {
            Value::Object(map) => map.into_iter().filter(|(_, v)| !v.is_null()).collect(),
            _ => Map::new(),
        };
        Self { tool, arguments }
    }

    fn bare(tool: &'static str) -> Self {
        Self::new(tool, json!({}))
    }
}

#[derive(Args, Debug, Clone, Default)]
pub struct Window {
    /// Start: 15m, 2h, 7d, now-1h, 2026-10-29T10:00:00Z, or Unix seconds
    #[arg(short = 'f', long)]
    pub from: Option<String>,
    /// End, in the same forms; defaults to now
    #[arg(short = 't', long)]
    pub to: Option<String>,
}

impl Window {
    fn date_math(&self, default_from: &str) -> (String, String) {
        (
            date_math(self.from.as_deref().unwrap_or(default_from)),
            date_math(self.to.as_deref().unwrap_or("now")),
        )
    }

    fn unix(&self, default_from: &str, now: i64) -> Result<(i64, i64)> {
        Ok((
            unix_seconds(self.from.as_deref().unwrap_or(default_from), now)?,
            unix_seconds(self.to.as_deref().unwrap_or("now"), now)?,
        ))
    }
}

#[derive(Args, Debug, Clone, Default)]
pub struct Search {
    /// Datadog search query, e.g. 'service:web status:error'; defaults to *
    pub query: Option<String>,
    #[command(flatten)]
    pub window: Window,
    /// Maximum records, 1–1000
    #[arg(short = 'n', long)]
    pub limit: Option<u32>,
    /// next_cursor from the previous page
    #[arg(long)]
    pub cursor: Option<String>,
    /// Oldest records first instead of newest
    #[arg(long)]
    pub oldest_first: bool,
}

impl Search {
    fn event_search(&self, tool: &'static str, default_from: &str) -> Call {
        let (from, to) = self.window.date_math(default_from);
        Call::new(
            tool,
            json!({
                "query": self.query, "from": from, "to": to, "limit": self.limit,
                "cursor": self.cursor,
                "order": if self.oldest_first { "oldest_first" } else { "newest_first" },
            }),
        )
    }
}

#[derive(Args, Debug, Clone, Default)]
pub struct Aggregate {
    /// Search query selecting what to aggregate; defaults to *
    pub query: Option<String>,
    #[command(flatten)]
    pub window: Window,
    /// Facet to group by (repeatable), e.g. --by service --by @http.status_code
    #[arg(short = 'b', long = "by")]
    pub group_by: Vec<String>,
    /// Aggregation, optionally on a measure (repeatable): count, cardinality:@usr.id, pc95:@duration
    #[arg(short = 'c', long)]
    pub compute: Vec<String>,
    /// Return a timeseries with buckets of this size, e.g. 5m
    #[arg(long)]
    pub interval: Option<String>,
    /// Groups to keep per facet; default 10
    #[arg(long)]
    pub top: Option<u32>,
}

impl Aggregate {
    fn arguments(&self, default_from: &str) -> Value {
        let (from, to) = self.window.date_math(default_from);
        let compute: Vec<Value> = self
            .compute
            .iter()
            .map(|spec| {
                let (aggregation, metric) = match spec.split_once(':') {
                    Some((aggregation, metric)) => (aggregation, Some(metric)),
                    None => (spec.as_str(), None),
                };
                let mut entry = json!({ "aggregation": aggregation });
                if let Some(metric) = metric {
                    entry["metric"] = json!(metric);
                }
                if let Some(interval) = &self.interval {
                    entry["type"] = json!("timeseries");
                    entry["interval"] = json!(interval);
                }
                entry
            })
            .collect();
        let compute = if compute.is_empty() && self.interval.is_some() {
            vec![json!({"aggregation": "count", "type": "timeseries", "interval": self.interval})]
        } else {
            compute
        };
        let group_by: Vec<Value> = self
            .group_by
            .iter()
            .map(|facet| json!({ "facet": facet, "limit": self.top.unwrap_or(10) }))
            .collect();
        json!({
            "query": self.query, "from": from, "to": to,
            "compute": (!compute.is_empty()).then_some(compute),
            "group_by": (!group_by.is_empty()).then_some(group_by),
        })
    }
}

#[derive(Args, Debug, Clone)]
pub struct LogsAggregate {
    #[command(flatten)]
    pub aggregate: Aggregate,
    /// Log index to include (repeatable); defaults to every index
    #[arg(long = "index")]
    pub indexes: Vec<String>,
}

#[derive(Args, Debug, Clone)]
pub struct IdArg {
    /// Resource ID
    pub id: String,
}

#[derive(Args, Debug, Clone, Default)]
pub struct QueryArg {
    /// Search text or query
    pub query: Option<String>,
    /// Maximum results
    #[arg(short = 'n', long)]
    pub limit: Option<u32>,
}

#[derive(Args, Debug, Clone)]
pub struct TraceArgs {
    /// Trace ID, decimal or hexadecimal
    pub trace_id: String,
    /// How far back to look; defaults to 1d
    #[arg(short = 'f', long)]
    pub from: Option<String>,
    /// Maximum spans; default 1000
    #[arg(short = 'n', long)]
    pub limit: Option<u32>,
}

#[derive(Args, Debug, Clone)]
pub struct EnvArg {
    /// Environment, e.g. prod; * for every environment
    #[arg(default_value = "*")]
    pub environment: String,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Track {
    Trace,
    Logs,
    Rum,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum IssueOrder {
    TotalCount,
    FirstSeen,
    ImpactedSessions,
    Priority,
}

#[derive(Args, Debug, Clone)]
pub struct ErrorsArgs {
    /// Error query, e.g. 'service:checkout env:prod'
    pub query: Option<String>,
    #[command(flatten)]
    pub window: Window,
    /// Error source; without it every platform is searched
    #[arg(long, value_enum)]
    pub track: Option<Track>,
    /// Ranking
    #[arg(long, value_enum)]
    pub order: Option<IssueOrder>,
}

#[derive(Args, Debug, Clone)]
pub struct FlakyArgs {
    /// Flaky test query, e.g. '@test.service:web flaky_test_state:active'
    pub query: Option<String>,
    #[arg(short = 'n', long)]
    pub limit: Option<u32>,
    #[arg(long)]
    pub cursor: Option<String>,
    /// Include each test's state history
    #[arg(long)]
    pub history: bool,
}

#[derive(Args, Debug, Clone)]
pub struct MetricArgs {
    /// Metric query, e.g. 'avg:system.cpu.user{env:prod} by {host}'
    pub query: String,
    #[command(flatten)]
    pub window: Window,
}

#[derive(Args, Debug, Clone)]
pub struct MetricsArgs {
    /// Substring of the metric names to find
    pub pattern: String,
    /// Only metrics reporting since then; defaults to 1d
    #[arg(long)]
    pub since: Option<String>,
}

#[derive(Args, Debug, Clone)]
pub struct NameArg {
    /// Metric name
    pub name: String,
}

#[derive(Args, Debug, Clone)]
pub struct MetricTagsArgs {
    /// Metric name
    pub name: String,
    /// Include each tag key's values
    #[arg(long)]
    pub values: bool,
    /// Only series matching these tags, e.g. env:prod
    #[arg(long)]
    pub filter: Option<String>,
}

#[derive(Args, Debug, Clone, Default)]
pub struct MonitorsArgs {
    /// Monitor search, e.g. 'status:alert tag:env:prod' or a name
    pub query: Option<String>,
    #[arg(long)]
    pub page: Option<i64>,
    #[arg(long)]
    pub per_page: Option<i64>,
    /// Sort, e.g. name,asc or status,desc
    #[arg(long)]
    pub sort: Option<String>,
}

#[derive(Args, Debug, Clone)]
pub struct MonitorArgs {
    /// Monitor ID
    pub id: i64,
    /// Group states to include: all, alert, warn, no_data (repeatable); default all
    #[arg(long = "state")]
    pub states: Vec<String>,
    /// Leave out matching downtimes
    #[arg(long)]
    pub no_downtimes: bool,
}

#[derive(Args, Debug, Clone, Default)]
pub struct IncidentsArgs {
    /// Incident query; defaults to 'state:(active OR stable)'
    pub query: Option<String>,
    #[arg(short = 'n', long)]
    pub limit: Option<u32>,
    /// Oldest incidents first
    #[arg(long)]
    pub oldest_first: bool,
}

#[derive(Args, Debug, Clone, Default)]
pub struct HostsArgs {
    /// Host name, alias, or tag filter, e.g. env:prod
    pub filter: Option<String>,
    /// Maximum hosts; default 100
    #[arg(short = 'n', long)]
    pub count: Option<u32>,
    /// Sort field, e.g. cpu, load, name
    #[arg(long)]
    pub sort: Option<String>,
}

#[derive(Args, Debug, Clone, Default)]
pub struct ProcessesArgs {
    /// Command-line substring
    pub search: Option<String>,
    /// Comma-separated tags, e.g. host:web-01
    #[arg(long)]
    pub tags: Option<String>,
    #[arg(short = 'n', long)]
    pub limit: Option<u32>,
}

#[derive(Args, Debug, Clone, Default)]
pub struct NamespaceArg {
    /// Kubernetes namespace
    pub namespace: Option<String>,
}

#[derive(Args, Debug, Clone, Default)]
pub struct CatalogArgs {
    /// Entity name
    pub name: Option<String>,
    /// Kind: service, datastore, queue, system, api
    #[arg(long)]
    pub kind: Option<String>,
    /// Owning team handle
    #[arg(long)]
    pub owner: Option<String>,
    #[arg(short = 'n', long)]
    pub limit: Option<u32>,
}

#[derive(Args, Debug, Clone)]
pub struct DbmTopArgs {
    /// DBM metric query grouped by query_signature, e.g.
    /// 'sum:sqlserver.queries.time{env:prod} by {query_signature,database_instance}'
    pub query: String,
    #[command(flatten)]
    pub window: Window,
    #[arg(short = 'n', long)]
    pub limit: Option<u32>,
}

#[derive(Args, Debug, Clone)]
pub struct DbmSamplesArgs {
    /// DBM sample filter, e.g. 'env:prod @db.query_signature:abc'
    pub query: Option<String>,
    #[command(flatten)]
    pub window: Window,
    /// Explain-plan samples instead of activity snapshots
    #[arg(long)]
    pub plans: bool,
    #[arg(short = 'n', long)]
    pub limit: Option<u32>,
}

#[derive(Args, Debug, Clone)]
pub struct DeadlocksArgs {
    /// Deadlock filter, e.g. '@database_instance:sql01 env:prod'
    pub query: Option<String>,
    #[command(flatten)]
    pub window: Window,
    #[arg(short = 'n', long)]
    pub limit: Option<u32>,
}

#[derive(Args, Debug, Clone)]
pub struct SqlArgs {
    /// DDSQL query, e.g. "SELECT service, count(*) FROM spans GROUP BY service"
    pub query: String,
    #[command(flatten)]
    pub window: Window,
    /// Maximum rows
    #[arg(short = 'n', long)]
    pub rows: Option<u32>,
}

#[derive(Args, Debug, Clone)]
pub struct DowntimeCreateArgs {
    /// Scope tags (repeatable or space-separated), e.g. env:staging host:web-01
    #[arg(required = true)]
    pub scope: Vec<String>,
    /// Start time; defaults to now
    #[arg(long)]
    pub start: Option<String>,
    /// Duration from the start, e.g. 2h
    #[arg(long = "for", conflicts_with = "end")]
    pub duration: Option<String>,
    /// End time
    #[arg(long)]
    pub end: Option<String>,
    /// Message shown on muted notifications
    #[arg(short = 'm', long)]
    pub message: Option<String>,
}

#[derive(Args, Debug, Clone)]
pub struct MonitorResolveArgs {
    /// Monitor ID
    pub id: i64,
    /// Exact group key from `ddog monitor <id>`, e.g. 'host:web-01,env:prod'
    pub group: String,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Command {
    /// Check that the API and application keys work
    Validate,

    // Logs, APM, RUM, and other event streams
    /// Search logs (default window 15m)
    Logs(Search),
    /// Aggregate logs: counts, percentiles, or timeseries by facet
    LogsAgg(LogsAggregate),
    /// Search APM spans (default window 15m)
    Spans(Search),
    /// Aggregate APM spans, e.g. -c pc95:@duration -b service
    SpansAgg(Aggregate),
    /// Every indexed span of one trace, oldest first
    Trace(TraceArgs),
    /// APM services reporting in an environment
    ApmServices(EnvArg),
    /// Search RUM events (default window 15m)
    Rum(Search),
    /// Aggregate RUM events
    RumAgg(Aggregate),
    /// RUM applications and their IDs
    RumApps,
    /// Search the event stream (default window 1h)
    Events(Search),
    /// Search Audit Trail (default window 1d)
    Audit(Search),
    /// Search security signals (default window 1d)
    Signals(Search),
    /// Search CI pipeline events (default window 1d)
    Pipelines(Search),
    /// Search CI test events (default window 1d)
    CiTests(Search),
    /// Search flaky tests
    Flaky(FlakyArgs),
    /// Error Tracking issues (default window 1d)
    Errors(ErrorsArgs),
    /// One Error Tracking issue
    Error(IdArg),

    // Metrics
    /// Query a metric timeseries (default window 1h)
    Metric(MetricArgs),
    /// Find metric names containing a substring
    Metrics(MetricsArgs),
    /// A metric's type, unit, and description
    MetricMeta(NameArg),
    /// Tag keys (and optionally values) reported for a metric
    MetricTags(MetricTagsArgs),

    // Monitors, SLOs, incidents
    /// Search monitors
    Monitors(MonitorsArgs),
    /// One monitor with its group states and downtimes
    Monitor(MonitorArgs),
    /// Search monitor groups across all monitors, e.g. 'status:alert'
    MonitorGroups(MonitorsArgs),
    /// Search SLOs
    Slos(QueryArg),
    /// Scheduled downtimes
    Downtimes,
    /// Search incidents (default: active and stable)
    Incidents(IncidentsArgs),
    /// One incident
    Incident(IdArg),

    // Infrastructure
    /// Search hosts by name or tag
    Hosts(HostsArgs),
    /// Search Live Processes
    Processes(ProcessesArgs),
    /// Kubernetes deployments with their state
    K8sDeployments(NamespaceArg),
    /// Search the Software Catalog
    Catalog(CatalogArgs),

    // Database Monitoring
    /// Rank query signatures by a DBM metric (default window 1h)
    DbmTop(DbmTopArgs),
    /// Database activity or explain-plan samples (default window 15m)
    DbmSamples(DbmSamplesArgs),
    /// SQL Server deadlock graphs (default window 1d)
    Deadlocks(DeadlocksArgs),

    // Resources
    /// List dashboards
    Dashboards,
    /// One dashboard definition
    Dashboard(IdArg),
    /// Search notebooks
    Notebooks(QueryArg),
    /// List Synthetic tests
    Synthetics,
    /// Search security findings
    Findings(QueryArg),
    /// Search cases
    Cases(QueryArg),
    /// One case by ID or key
    Case(IdArg),
    /// Search users by email, name, or handle
    Users(QueryArg),
    /// List teams
    Teams,
    /// List Workflow Automation workflows
    Workflows(QueryArg),
    /// Run a DDSQL query (default window 1h)
    Sql(SqlArgs),

    // Writes (need --allow-write)
    /// Schedule a downtime [write]
    DowntimeCreate(DowntimeCreateArgs),
    /// Cancel a downtime [write]
    DowntimeCancel(IdArg),
    /// Resolve one triggered monitor group [write]
    MonitorResolve(MonitorResolveArgs),
}

impl Command {
    pub fn into_call(self, now: i64) -> Result<Call> {
        Ok(match self {
            Self::Validate => Call::bare("validate_api_key"),
            Self::Logs(search) => {
                let (from, to) = search.window.date_math("15m");
                Call::new(
                    "search_logs",
                    json!({
                        "query": search.query.unwrap_or_else(|| "*".into()),
                        "from_time": from, "to_time": to,
                        "limit": search.limit.unwrap_or(50), "cursor": search.cursor,
                    }),
                )
            }
            Self::LogsAgg(args) => {
                let mut arguments = args.aggregate.arguments("15m");
                if !args.indexes.is_empty() {
                    arguments["indexes"] = json!(args.indexes);
                }
                Call::new("aggregate_logs", arguments)
            }
            Self::Spans(search) => search.event_search("search_spans", "15m"),
            Self::SpansAgg(aggregate) => Call::new("aggregate_spans", aggregate.arguments("15m")),
            Self::Trace(args) => Call::new(
                "get_trace",
                json!({
                    "trace_id": args.trace_id,
                    "from": date_math(args.from.as_deref().unwrap_or("1d")),
                    "limit": args.limit,
                }),
            ),
            Self::ApmServices(args) => Call::new(
                "get_apm_services",
                json!({ "environment": args.environment }),
            ),
            Self::Rum(search) => search.event_search("search_rum_events", "15m"),
            Self::RumAgg(aggregate) => {
                Call::new("aggregate_rum_events", aggregate.arguments("15m"))
            }
            Self::RumApps => Call::bare("search_rum_applications"),
            Self::Events(search) => search.event_search("search_events", "1h"),
            Self::Audit(search) => search.event_search("search_audit_events", "1d"),
            Self::Signals(search) => search.event_search("search_security_signals", "1d"),
            Self::Pipelines(search) => search.event_search("search_ci_pipeline_events", "1d"),
            Self::CiTests(search) => search.event_search("search_ci_test_events", "1d"),
            Self::Flaky(args) => Call::new(
                "search_flaky_tests",
                json!({
                    "query": args.query, "limit": args.limit, "cursor": args.cursor,
                    "include_history": args.history,
                }),
            ),
            Self::Errors(args) => {
                let (from, to) = args.window.unix("1d", now)?;
                let track = args.track.map(|track| match track {
                    Track::Trace => "trace",
                    Track::Logs => "logs",
                    Track::Rum => "rum",
                });
                let order = args.order.map(|order| match order {
                    IssueOrder::TotalCount => "total_count",
                    IssueOrder::FirstSeen => "first_seen",
                    IssueOrder::ImpactedSessions => "impacted_sessions",
                    IssueOrder::Priority => "priority",
                });
                Call::new(
                    "search_error_tracking_issues",
                    json!({
                        "query": args.query, "from_timestamp": from, "to_timestamp": to,
                        "track": track, "persona": track.is_none().then_some("all"),
                        "order_by": order,
                    }),
                )
            }
            Self::Error(arg) => Call::new("get_error_tracking_issue", json!({ "id": arg.id })),
            Self::Metric(args) => {
                let (from, to) = args.window.unix("1h", now)?;
                Call::new(
                    "get_metrics",
                    json!({ "query": args.query, "from_timestamp": from, "to_timestamp": to }),
                )
            }
            Self::Metrics(args) => Call::new(
                "search_metrics",
                json!({
                    "query": args.pattern,
                    "from_timestamp": unix_seconds(args.since.as_deref().unwrap_or("1d"), now)?,
                }),
            ),
            Self::MetricMeta(arg) => {
                Call::new("get_metric_metadata", json!({ "metric_name": arg.name }))
            }
            Self::MetricTags(args) => Call::new(
                "get_metric_tags",
                json!({
                    "metric_name": args.name, "include_tag_values": args.values,
                    "filter_tags": args.filter,
                }),
            ),
            Self::Monitors(args) => Call::new(
                "search_monitors",
                json!({
                    "query": args.query.unwrap_or_default(), "page": args.page,
                    "per_page": args.per_page, "sort": args.sort,
                }),
            ),
            Self::Monitor(args) => {
                let states: Vec<String> = args
                    .states
                    .iter()
                    .map(|state| state.replace('_', " "))
                    .collect();
                Call::new(
                    "get_monitor",
                    json!({
                        "monitor_id": args.id,
                        "group_states": (!states.is_empty()).then_some(states),
                        "with_downtimes": !args.no_downtimes,
                    }),
                )
            }
            Self::MonitorGroups(args) => Call::new(
                "search_monitor_groups",
                json!({
                    "query": args.query, "page": args.page, "per_page": args.per_page,
                    "sort": args.sort,
                }),
            ),
            Self::Slos(arg) => Call::new(
                "search_slos",
                json!({ "query": arg.query, "page_size": arg.limit }),
            ),
            Self::Downtimes => Call::bare("get_downtimes"),
            Self::Incidents(args) => Call::new(
                "search_incidents",
                json!({
                    "query": args.query.unwrap_or_else(|| "state:(active OR stable)".into()),
                    "newest_first": !args.oldest_first, "page_size": args.limit,
                }),
            ),
            Self::Incident(arg) => Call::new("get_incident", json!({ "id": arg.id })),
            Self::Hosts(args) => Call::new(
                "search_hosts",
                json!({ "filter": args.filter, "count": args.count, "sort_field": args.sort }),
            ),
            Self::Processes(args) => Call::new(
                "search_processes",
                json!({ "search": args.search, "tags": args.tags, "limit": args.limit }),
            ),
            Self::K8sDeployments(arg) => Call::new(
                "get_kubernetes_deployments",
                json!({ "namespace": arg.namespace }),
            ),
            Self::Catalog(args) => Call::new(
                "search_catalog_entities",
                json!({
                    "name": args.name, "kind": args.kind, "owner": args.owner,
                    "limit": args.limit,
                }),
            ),
            Self::DbmTop(args) => {
                let (from, to) = args.window.unix("1h", now)?;
                Call::new(
                    "get_database_query_metrics",
                    json!({
                        "query": args.query, "from_timestamp": from, "to_timestamp": to,
                        "limit": args.limit,
                    }),
                )
            }
            Self::DbmSamples(args) => {
                let (from, to) = args.window.unix("15m", now)?;
                Call::new(
                    "search_database_query_samples",
                    json!({
                        "query": args.query.unwrap_or_default(),
                        "from_timestamp": from, "to_timestamp": to,
                        "sample_type": if args.plans { "plan" } else { "activity" },
                        "limit": args.limit,
                    }),
                )
            }
            Self::Deadlocks(args) => {
                let (from, to) = args.window.unix("1d", now)?;
                Call::new(
                    "search_database_deadlocks",
                    json!({
                        "query": args.query.unwrap_or_default(),
                        "from_timestamp": from, "to_timestamp": to, "limit": args.limit,
                    }),
                )
            }
            Self::Dashboards => Call::bare("get_dashboards"),
            Self::Dashboard(arg) => Call::new("get_dashboard", json!({ "dashboard_id": arg.id })),
            Self::Notebooks(arg) => Call::new(
                "search_notebooks",
                json!({ "query": arg.query, "count": arg.limit }),
            ),
            Self::Synthetics => Call::bare("get_synthetics_tests"),
            Self::Findings(arg) => Call::new(
                "search_security_findings",
                json!({ "filter": arg.query, "limit": arg.limit }),
            ),
            Self::Cases(arg) => Call::new(
                "search_cases",
                json!({ "filter": arg.query, "page_size": arg.limit }),
            ),
            Self::Case(arg) => Call::new("get_case", json!({ "id": arg.id })),
            Self::Users(arg) => Call::new(
                "search_users",
                json!({ "filter": arg.query, "page_size": arg.limit }),
            ),
            Self::Teams => Call::bare("get_teams"),
            Self::Workflows(arg) => Call::new(
                "list_workflows",
                json!({ "query": arg.query, "limit": arg.limit }),
            ),
            Self::Sql(args) => {
                let (from, to) = args.window.unix("1h", now)?;
                Call::new(
                    "run_ddsql_query",
                    json!({
                        "query": args.query, "from_timestamp": from, "to_timestamp": to,
                        "row_limit": args.rows,
                    }),
                )
            }
            Self::DowntimeCreate(args) => {
                let start = match &args.start {
                    Some(start) => unix_seconds(start, now)?,
                    None => now,
                };
                let end = match (&args.duration, &args.end) {
                    (Some(duration), _) => start + (now - unix_seconds(duration, now)?),
                    (None, Some(end)) => unix_seconds(end, now)?,
                    (None, None) => bail!("give --for <duration> or --end <time>"),
                };
                if end <= start {
                    bail!("the downtime must end after it starts");
                }
                Call::new(
                    "create_downtime",
                    json!({
                        "scope": args.scope, "start": start, "end": end, "message": args.message,
                    }),
                )
            }
            Self::DowntimeCancel(arg) => {
                let id: i64 = arg
                    .id
                    .parse()
                    .map_err(|_| anyhow::anyhow!("downtime IDs are numeric"))?;
                Call::new("cancel_downtime", json!({ "downtime_id": id }))
            }
            Self::MonitorResolve(args) => Call::new(
                "resolve_monitor_group",
                json!({ "monitor_id": args.id, "group_name": args.group }),
            ),
        })
    }
}
