# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- 155 tools covering the public-API parts of Datadog's official MCP server, grouped into 17 new
  toolsets: APM spans and traces, log analytics and configuration, RUM, Error Tracking, security
  signals, rules, findings, and WAF, CI and Test Optimization, DORA, code coverage, deployment gates,
  Case Management, Workflow Automation, reference tables, feature flags, experiments, network
  monitoring, Observability Pipelines, DDSQL, Product Analytics, Cloud Cost recommendations, metric
  tag management, derived metrics, notebooks, and v2 events, incidents, hosts, processes, catalog,
  users, and Audit Trail.
- `--toolsets` registers only the named toolsets (default `all`).
- `ddog`, a command-line client that runs every tool from the shell through an in-process MCP
  session, with curated commands, TOON or JSON output, `--data-only` / `--select` output trimming,
  and an agent skill in `skills/ddog`. `scripts/install-macos.sh` installs and signs it.

### Changed

- Updated all Rust dependencies and GitHub Actions to their latest releases.
- Migrated to RMCP 3.1 and its current MCP protocol negotiation, content model, and generated server metadata.
- Migrated to keyring 4.1's default cross-platform credential store and removed native D-Bus build dependencies.
- Replaced the unmaintained `dotenv` crate with the maintained `dotenvy` fork.
- Declared Rust 1.100 as the minimum supported version and added a committed lockfile for reproducible application builds.
- Bumped the workspace to 0.2.0 for corrected API contracts and safer MCP defaults.
- Switched metric queries to `/api/v2/query/timeseries`, Teams to `/api/v2/team`, and Users to `/api/v2/users`.
- Replaced unsupported trace endpoints with indexed span search plus current APM service and dependency endpoints.
- Made the MCP server read-only by default; Datadog mutations now require `--allow-write`.

### Improved

- `update_monitor` can set `critical_recovery` and `warning_recovery` thresholds and remove options
  with the new `clear_options` argument (dotted paths such as `thresholds.warning`). Null and omitted
  option fields still keep the monitor's current setting.
- Added Slack integration channel CRUD and a monitor notification audit that correlates configured
  channels with static and dynamic `@slack-…` handles. Slack mutations use the existing
  `--allow-write` safety gate; workspace OAuth installation remains outside the API surface.
- Added `get_database_query_metrics` and `search_database_query_samples` using Datadog's documented
  Database Monitoring APIs, including ranked query metrics, active-session attributes, SQL statements,
  and explain-plan samples without browser authentication. Added region-aware app origins, bounded
  results, timestamp validation, full attribute preservation, and actionable DBM permission errors.
- Made partial monitor updates omit unspecified fields and merge option patches with current
  options, preserving tags, notification settings, nested thresholds, and unknown options.

- Added a read-only Kubernetes workload-scaling recommendations tool for Datadog's UI-only report,
  with local browser-cookie authentication through `cookie-scoop`, explicit browser/profile
  selection, bounded responses, redirect blocking, and an in-memory cookie cache.
- Deferred credential loading and Datadog connectivity checks until the first tool call so MCP
  initialization cannot be blocked by an OS keyring prompt or network timeout.
- Added a macOS installation script that signs replacement binaries with a persistent identity,
  allowing Keychain's **Always Allow** authorization to survive upgrades.
- Reused RMCP's cached tool router and removed the redundant custom initialization handler.
- Fixed active metric discovery by sending Datadog's required `from` timestamp and filtering metric names locally.
- Accepted nullable metric units and empty scale factors returned by the Datadog timeseries API.
- Compiled credential-redaction expressions once using Regex 1.13's `regex!` macro.
- Marked authentication headers as sensitive and zeroized temporary credential payloads.
- Removed unused direct dependencies and replaced Chrono usage with standard or project-native timestamp APIs where formatting was unnecessary.
- Fixed tests that did not compile without the optional TOON feature and added minimal-feature validation to CI.
- Added MCP structured content, inline bounded results, cursor/offset pagination, and correct `isError` tool results.
- Made `get_monitor` return group states, transition timestamps, active matching downtimes, and complete monitor options by default, with filters for narrower responses.
- Added a write-gated, exact-group `resolve_monitor_group` tool around Datadog's legacy endpoint, with broad-target rejection and before/after verification.
- Made dashboard and Synthetics updates preserve fields unknown to this client.
- Made response caching opt-in, excluded sensitive domains, confined cache reads, and added retention/size limits.
- Added method-aware retries with jitter, rate-limit reset handling, total deadlines, and no automatic write retries.
- Bounded decoded HTTP response bodies before JSON deserialization, with a configurable 10 MiB default.
- Added dependency auditing, formatting, MSRV checks, Dependabot, tag/version release validation, and immutable GitHub Action pins.

### Security

- Updated `rmcp` to 3.17.0, `serde_json` to 1.0.157, `tokio` to 1.55.0, and the transitive `url`,
  `quinn-proto`, `quinn-udp`, and `rustix` to releases without known vulnerabilities.
- Updated `cookie-scoop` to 0.3.0, whose bundled SQLite fixes RUSTSEC-2026-0459.
- The dependency audit ignores four unmaintained packages without known vulnerabilities; `deny.toml` gives
  the reasons.

### Fixed

- Grouping logs, spans, RUM events, and CI events by an aggregation works with the example in the tool
  description. Datadog requires `"type": "measure"` in such a sort; it is now in the example and added
  when missing.
- Stopped sending the API and application keys to another host when Datadog's response is a redirect.
  Only redirects within the same origin are followed; any other is returned as an API error.
- Retries of read-only requests wait as long as `Retry-After` says, also for a 503. When Datadog asks for a
  longer wait than the overall deadline leaves (90 seconds by default), its answer is returned at once
  instead of a deadline error.
- Kept key material out of error text: malformed credentials are reported by position only, and the
  configured keys are removed from API error messages.
- `update_monitor` keeps a mute without an end (`silenced: {"*": null}`).
- Security rules are read from the top level of each rule, so `get_security_rules` reports names,
  messages, and enabled counts again.
- DDSQL time windows use `from_timestamp` and `to_timestamp`.
- Synthetics updates use the endpoint of the test's type, the greater-than operator is sent as
  `moreThan`, and a test created without a message sends the required empty one.
- Host metadata reads Datadog's `cpuCores`.
- Requests leave out unset monitor options, thresholds, log search pages, and downtime fields instead
  of sending them as null.
- Unassigning a case no longer sends `attributes`.
- Moving a log index, pipeline, or archive stops when the current order has an ID that is not a string,
  instead of writing back an order without it.
- Reference table rows without `values` are rejected before the request.
- Dashboard, metric, and Synthetics IDs are percent-encoded; empty Slack names and the IDs `.` and
  `..` are rejected.
- The rate limiter counts fractions of a millisecond, no longer overflows at very high rates, and
  `available_tokens` includes the time since the last request.

## [0.1.0] - 2025-01-02

### Added

#### datadog-api Library
- Complete Rust client for Datadog API with 16 API modules:
  - Monitors, Dashboards, Metrics, Logs, Events
  - Synthetics, Downtimes, Incidents, SLOs
  - Infrastructure, Security, Notebooks
  - Teams, Users, Traces
- Automatic retry with exponential backoff for transient failures
- Client-side rate limiting with token bucket algorithm
- Conditional requests with ETag/If-Modified-Since support
- Type-safe ID newtypes (MonitorId, DashboardId, etc.)
- Type-safe timestamps (TimestampSecs, TimestampMillis, TimestampNanos)
- Typed widget definitions for dashboards
- Secure credential storage via system keyring (macOS Keychain, Windows Credential Manager, Secret Service)
- Support for all Datadog regions (US1, US3, US5, EU, AP1, US1-FED)
- Configurable HTTP connection pool settings
- Comprehensive error handling with `is_retryable()`, `is_not_found()`, etc.

#### datadog-mcp Server
- 35+ MCP tools for interacting with Datadog:
  - Metrics & monitoring: get_metrics, search_metrics, get_monitors, create_monitor, etc.
  - Dashboards: get_dashboards, create_dashboard, update_dashboard, etc.
  - Logs & events: search_logs, get_events
  - Synthetics: create_synthetics_test, trigger_synthetics_tests, etc.
  - Infrastructure: get_infrastructure, get_tags, get_kubernetes_deployments
  - Downtimes: create_downtime, cancel_downtime
  - And more: incidents, SLOs, notebooks, teams, users
- TOON output format for 30-60% token reduction vs JSON
- Local caching of API responses
- Input validation and sanitization
- Response size limits with warnings
- Comprehensive error codes for MCP protocol

### Security
- Credentials zeroed from memory on drop (zeroize)
- Cache files created with 0o600 permissions on Unix
- API keys redacted from logs
- Error responses sanitized to prevent credential leakage

### Testing
- 199 tests across both crates
- Property-based tests with proptest
- HTTP mock tests with wiremock for all API endpoints
- Criterion benchmarks for serialization performance

### Documentation
- Comprehensive README with quick start guide
- API library documentation with examples
- Security documentation (SECURITY.md)
- Architecture documentation in lib.rs

[0.1.0]: https://github.com/jimmystridh/datadog-mcp/releases/tag/v0.1.0
