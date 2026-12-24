# ddog

Datadog from the terminal. `ddog` hosts the [`datadog-mcp`](../datadog-mcp) server in-process, so every command uses the same tools, input validation, read-only default, and response shapes as the MCP server, printed as [TOON](https://github.com/toon-format/toon) (or JSON).

## Install

```bash
cargo install --path datadog-cli --locked          # installs `ddog`
./scripts/install-macos.sh "Apple Development: …"  # macOS: install and sign both binaries
```

Credentials are shared with the server: `DD_API_KEY` / `DD_APP_KEY` / `DD_SITE`, then the system keyring (`--profile` or `DD_PROFILE`), then `~/.datadog-mcp/credentials.json`. Run `ddog validate` to check them.

## Usage

```bash
ddog logs 'service:web status:error' -f 1h -n 20
ddog logs-agg 'env:prod status:error' -b service -f 4h
ddog spans-agg 'env:prod' -c pc95:@duration -b resource_name --interval 5m
ddog trace 6f2a91c03b5e44d1
ddog metric 'avg:system.cpu.user{env:prod} by {host}' -f 3h
ddog monitor-groups 'status:alert'
ddog errors 'service:checkout' --track rum
ddog dbm-top 'sum:sqlserver.queries.time{env:prod} by {query_signature}' -n 10
ddog sql "SELECT service, count(*) FROM spans GROUP BY service"
```

`ddog --help` lists every curated command. The other tools are reachable by name:

```bash
ddog tools --toolset security          # names, read/write, summaries
ddog schema search_security_findings   # description and input schema
ddog tool search_security_findings -a filter='@status:critical' -a limit:=10
echo '{"query":"@evt.name:Monitor"}' | ddog tool search_audit_events -
```

`-a key=text` sends a string and `-a key:=json` a number, boolean, array, or object.

## Output

| Flag | Effect |
|------|--------|
| `--format toon` (default) / `json` | Output format; `DDOG_FORMAT` sets the default |
| `-d`, `--data-only` | Print only the Datadog payload |
| `--select <json-pointer>` | Print one value, e.g. `/summary`, `/next_cursor`, `/data/0/attributes` |

Times (`-f/--from`, `-t/--to`) accept `15m`, `2h`, `7d`, `now-1h`, `now`, ISO-8601, or Unix seconds.

## Writes

Commands that change Datadog (`downtime-create`, `downtime-cancel`, `monitor-resolve`, and every write tool) need `--allow-write`; `ddog tools --writes` lists them.

Exit codes: `0` success, `1` failure (reason on stderr), `2` invalid command line.

## Agent skill

[`skills/ddog/SKILL.md`](../skills/ddog/SKILL.md) teaches coding agents to use `ddog`. For Claude Code, link it into your skills directory:

```bash
ln -s "$PWD/skills/ddog" ~/.claude/skills/ddog
```
