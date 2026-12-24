---
name: ddog
description: Datadog CLI (`ddog`) for querying and managing Datadog from the shell. Use when investigating production issues or answering questions with Datadog data — logs, APM spans and traces, metrics, monitors and alerts, incidents, Error Tracking, RUM, hosts, database monitoring (DBM), security signals, CI — or when changing Datadog resources such as downtimes and monitors.
---

# ddog

`ddog` runs the datadog-mcp tools from the shell. Output is TOON by default: an envelope with `status`, `summary`, optional `result_count` / `next_cursor`, and the Datadog payload under `data`. When the `datadog` MCP server is connected its tools are the same ones; use `ddog` for piping, scripting, and shells without MCP.

`ddog --help` lists the curated commands; `ddog <command> --help` shows their flags. Everything else is reachable by tool name:

```bash
ddog tools --toolset apm        # tool names, read/write, one-line summary
ddog tools retention --writes   # filter by text and permission
ddog schema search_spans        # full description and input schema
ddog tool search_spans -a query='service:web status:error' -a limit:=20
ddog tool search_audit_events - < args.json      # JSON arguments from stdin
```

`-a key=text` sends a string; `-a key:=json` sends a number, boolean, array, or object.

## Investigating

Work from wide to narrow, and keep every result small:

1. Size the problem with an aggregation before reading raw events: `logs-agg`, `spans-agg`, or `rum-agg` with `-b <facet>` and `-c count` / `-c pc95:@duration`.
2. Read samples from the worst group: `logs`, `spans`, or `rum` with that group in the query and `-n 10`.
3. Follow identifiers across products: a span's `trace_id` to `ddog trace <id>`, a service to `ddog errors 'service:<name>' --track trace`, a host to `ddog hosts <name>`.
4. Check alerting context: `monitor-groups 'status:alert'`, `monitor <id>`, `incidents`, `events 'source:deploy'`.

Each step is done when you have the group, sample, or identifier the next step needs; stop when the evidence answers the user's question.

## Keeping output small

- `-n` caps records; follow `next_cursor` with `--cursor <value>` for more.
- `-d` / `--data-only` drops the envelope; `--select <json-pointer>` prints one part, e.g. `--select /summary`, `--select /next_cursor`, `-d --select /0/attributes`.
- `--format json` produces JSON for `jq`.

## Time

`-f/--from` and `-t/--to` take `15m`, `2h`, `7d`, `1w`, `now-1h`, `now`, ISO-8601 (`2026-10-29T10:00:00Z`, `2026-10-29`), or Unix seconds. Defaults: 15m for logs, spans, RUM, and DBM samples; 1h for events, metrics, DBM ranking, and SQL; 1d for audit, signals, CI, errors, and deadlocks.

## Query syntax

Searches use Datadog search syntax: `service:web env:prod status:error @http.status_code:>=500 -@http.url_path:/health`. Facets start with `@`; quote values with spaces. `ddog metric` takes a full metric query with aggregator: `'avg:system.cpu.user{env:prod} by {host}'`. Find metric names with `ddog metrics <substring>` and their tags with `ddog metric-tags <name> --values`.

## Writes

Commands and tools that change Datadog need `--allow-write` (`ddog tools --writes` lists them). Ask the user before running any `--allow-write` command, state exactly what it changes, and read the current state first (`monitor <id>`, `downtimes`, the matching `get_`/`list_` tool) so updates start from the live definition. Without the flag, writes fail with exit code 1 and change nothing.

## Exit codes and errors

`0` success; `1` failure, with the reason on stderr: a Datadog error (403 means the key lacks a permission; DBM samples need an unscoped application key), a rejected argument, or a blocked write; `2` a command line that does not parse.

## Credentials

Credentials come from `DD_API_KEY` / `DD_APP_KEY` / `DD_SITE`, then the system keyring (`--profile <name>` or `DD_PROFILE`), then `~/.datadog-mcp/credentials.json`. On macOS the first call from a newly built `ddog` can raise a Keychain prompt; the user answers it with **Always Allow**. Installing with `scripts/install-macos.sh` signs the binary so the approval survives upgrades.
