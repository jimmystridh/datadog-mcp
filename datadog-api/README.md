# datadog-api

A Rust client library for the Datadog API with type-safe access to monitors, dashboards, metrics, logs, synthetics, and more.

Requires Rust 1.100 or newer.

[![Crates.io](https://img.shields.io/crates/v/datadog-api.svg)](https://crates.io/crates/datadog-api)
[![Documentation](https://docs.rs/datadog-api/badge.svg)](https://docs.rs/datadog-api)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](../LICENSE)

## Features

- **17 API modules** covering monitors, Slack channel configuration, dashboards, metrics, logs, synthetics, events, infrastructure, downtimes, incidents, SLOs, security, notebooks, teams, users, and APM spans/services
- **Method-aware retry** for read-only requests with exponential jitter and Datadog rate-limit reset support; writes are not retried
- **Rate limiting** with client-side token bucket
- **Conditional requests** with ETag/If-Modified-Since support
- **Type-safe timestamps** with `TimestampSecs`, `TimestampMillis`, `TimestampNanos`
- **Secure credential storage** via system keyring (macOS Keychain, Windows Credential Manager, Secret Service)
- **All Datadog sites** supported (US1, US3, US5, EU, AP1, AP2, UK1, US1-FED, US2-FED)

## Installation

```toml
[dependencies]
datadog-api = "0.2"
```

To disable keyring support (for environments without a system keyring):

```toml
[dependencies]
datadog-api = { version = "0.2", default-features = false }
```

## Quick Start

```rust
use datadog_api::{DatadogClient, DatadogConfig};
use datadog_api::apis::MonitorsApi;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load config from environment variables
    let config = DatadogConfig::from_env()?;
    let client = DatadogClient::new(config)?;

    // List all monitors
    let api = MonitorsApi::new(client);
    let monitors = api.list_monitors().await?;

    for monitor in monitors {
        println!("{}: {:?}",
            monitor.id.unwrap_or_default(),
            monitor.name.unwrap_or_default()
        );
    }

    Ok(())
}
```

## Configuration

### Environment Variables

```bash
export DD_API_KEY="your_api_key"
export DD_APP_KEY="your_app_key"
export DD_SITE="datadoghq.eu"  # Optional, defaults to datadoghq.com
```

### Programmatic Configuration

```rust
use datadog_api::{DatadogConfig, DatadogClient, HttpConfig, RetryConfig};

let mut config = DatadogConfig::new(
    "your_api_key".to_string(),
    "your_app_key".to_string(),
)
.with_site("datadoghq.eu".to_string());
config.retry_config = RetryConfig {
    max_retries: 3,
    initial_backoff_ms: 100,
    max_backoff_ms: 10000,
    backoff_multiplier: 2.0,
};
config.http_config = HttpConfig {
    timeout_secs: 30,
    pool_max_idle_per_host: 10,
    pool_idle_timeout_secs: 90,
    tcp_keepalive_secs: Some(60),
    total_timeout_secs: 90,
    max_response_bytes: 10 * 1024 * 1024,
};

let client = DatadogClient::new(config)?;
```

### Credential Sources

The library loads credentials in this order:

1. **Environment**: `DD_API_KEY`, `DD_APP_KEY`, `DD_SITE`
2. **Keyring** (if `keyring` feature enabled): System credential storage
3. **File**: `~/.datadog-mcp/credentials.json` (mode `0600` required on Unix)

```rust
// Try all sources
let config = DatadogConfig::from_env_or_file()?;

// Or load from specific source
let config = DatadogConfig::from_env()?;  // Environment only
```

## API Modules

```rust
use datadog_api::apis::*;

let client = DatadogClient::new(config)?;

// Monitoring
let monitors = MonitorsApi::new(client.clone());
let dashboards = DashboardsApi::new(client.clone());
let slos = SLOsApi::new(client.clone());
let slack = SlackApi::new(client.clone());

// Metrics & Logs
let metrics = MetricsApi::new(client.clone());
let logs = LogsApi::new(client.clone());
let events = EventsApi::new(client.clone());

// Infrastructure
let infra = InfrastructureApi::new(client.clone());
let downtimes = DowntimesApi::new(client.clone());

// Testing
let synthetics = SyntheticsApi::new(client.clone());

// Security & Incidents
let security = SecurityApi::new(client.clone());
let incidents = IncidentsApi::new(client.clone());

// Organization
let teams = TeamsApi::new(client.clone());
let users = UsersApi::new(client.clone());
let notebooks = NotebooksApi::new(client.clone());

// APM
let apm = TracesApi::new(client.clone());

// JSON-returning clients for the wider platform
let spans = ApmApi::new(client.clone());
let logs_config = LogsConfigApi::new(client.clone());
let rum = RumApi::new(client.clone());
let errors = ErrorTrackingApi::new(client.clone());
let platform = PlatformApi::new(client.clone()); // v2 events, incidents, hosts, catalog, audit
let alerting = AlertingApi::new(client.clone());
let metrics_config = MetricsConfigApi::new(client.clone());
let delivery = SoftwareDeliveryApi::new(client.clone());
let cases = CasesApi::new(client.clone());
let workflows = WorkflowsApi::new(client.clone());
let tables = ReferenceTablesApi::new(client.clone());
let flags = FeatureFlagsApi::new(client.clone());
let experiments = ExperimentsApi::new(client.clone());
let network = NetworkApi::new(client.clone());
let pipelines = ObservabilityPipelinesApi::new(client.clone());
let analytics = AnalyticsApi::new(client.clone()); // DDSQL, Product Analytics, cost
```

Event-platform searches and aggregations share `EventSearch` and `EventAggregation`:

```rust
let search = EventSearch::new("service:web status:error", "now-1h", "now", 50, None, true)?;
let spans_page = ApmApi::new(client.clone()).search_spans(&search).await?;
```

## Error Handling

```rust
use datadog_api::Error;

match api.get_monitor(12345).await {
    Ok(monitor) => println!("Found: {:?}", monitor.name),
    Err(e) => {
        if e.is_not_found() {
            println!("Monitor doesn't exist");
        } else if e.is_unauthorized() {
            println!("Check your API keys");
        } else if e.is_rate_limited() {
            println!("Too many requests, will retry");
        } else if e.is_retryable() {
            println!("Transient error, retry later");
        } else {
            println!("Error: {}", e);
        }
    }
}
```

## Timestamps

Type-safe timestamp handling to avoid unit confusion:

```rust
use datadog_api::{TimestampSecs, TimestampMillis};

// Current time
let now = TimestampSecs::now();

// Relative times
let yesterday = TimestampSecs::days_ago(1);
let last_hour = TimestampSecs::hours_ago(1);

// Convert between units
let millis: TimestampMillis = now.into();

// Use in queries
let metrics = api.query_metrics(
    yesterday.as_secs(),
    now.as_secs(),
    "avg:system.cpu.user{*}"
).await?;
```

## Conditional Requests

Reduce bandwidth with ETag caching:

```rust
use datadog_api::CacheInfo;

// First request
let response = client.get_cached::<Monitor>("/api/v1/monitor/123", None).await?;
let cache_info = response.as_ref().map(|r| &r.cache_info);

// Subsequent request - returns None if unchanged (304)
let response = client.get_cached::<Monitor>("/api/v1/monitor/123", cache_info).await?;
match response {
    Some(r) => println!("Data changed: {:?}", r.data),
    None => println!("Not modified, use cached version"),
}
```

## Supported Datadog Sites

| Site | Domain | Usage |
|------|--------|-------|
| US1 (default) | `datadoghq.com` | Most users |
| US3 | `us3.datadoghq.com` | US region 3 |
| US5 | `us5.datadoghq.com` | US region 5 |
| EU | `datadoghq.eu` | European Union |
| AP1 | `ap1.datadoghq.com` | Asia Pacific |
| AP2 | `ap2.datadoghq.com` | Australia |
| UK1 | `uk1.datadoghq.com` | United Kingdom |
| US1-FED | `ddog-gov.com` | US Government |
| US2-FED | `us2.ddog-gov.com` | US Government |

## License

MIT - See [LICENSE](../LICENSE) for details.

## Related

- [datadog-mcp](../) - MCP server that uses this library to connect AI assistants to Datadog
