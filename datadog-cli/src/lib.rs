//! `ddog`: a Datadog command-line client built on the datadog-mcp tools.
//!
//! Every command runs through an in-process MCP session, so the CLI shares the server's
//! input validation, read-only default, and response shapes. Curated commands map flags
//! onto one tool each; `ddog tool` reaches any of them by name.

pub mod commands;
pub mod render;
pub mod session;
pub mod time;

use anyhow::{bail, Context, Result};
use clap::{Args, Parser, Subcommand};
use datadog_mcp::state::{AccessMode, ServerOptions, ServerState, Toolsets};
use render::{render_result, render_value, Format, Rendered, View};
use serde_json::{json, Map, Value};
use session::Session;
use std::io::Read;

const EXAMPLES: &str = "\
Examples:
  ddog logs 'service:web status:error' -f 1h -n 20
  ddog logs-agg 'env:prod status:error' -b service -f 4h
  ddog spans-agg 'env:prod' -c pc95:@duration -b resource_name
  ddog trace 6f2a91c03b5e44d1
  ddog monitors 'status:alert'
  ddog metric 'avg:system.cpu.user{env:prod} by {host}' -f 3h
  ddog errors 'service:checkout' --track rum
  ddog tools --toolset apm
  ddog tool search_rum_events -a query='@type:error' -a limit:=5
  ddog --select /data/0 -d spans 'service:web'";

#[derive(Parser, Debug)]
#[command(
    name = "ddog",
    version,
    about = "Datadog from the terminal, in token-efficient TOON"
)]
#[command(after_help = EXAMPLES)]
pub struct Cli {
    /// Output format
    #[arg(
        long,
        global = true,
        value_enum,
        default_value = "toon",
        env = "DDOG_FORMAT"
    )]
    pub format: Format,

    /// Print only the Datadog payload (the response's `data` field)
    #[arg(short = 'd', long, global = true)]
    pub data_only: bool,

    /// Print only the value at this JSON pointer, e.g. /summary or /data/0/attributes
    #[arg(long, global = true)]
    pub select: Option<String>,

    /// Allow commands that create, change, or delete Datadog resources
    #[arg(long, global = true)]
    pub allow_write: bool,

    /// Credential profile stored in the system keyring
    #[arg(long, global = true, env = "DD_PROFILE")]
    pub profile: Option<String>,

    #[command(subcommand)]
    pub command: TopCommand,
}

#[derive(Subcommand, Debug)]
pub enum TopCommand {
    /// List tools, optionally for one toolset or matching some text
    Tools(ToolsArgs),
    /// Show one tool's full description and input schema
    Schema {
        /// Tool name, e.g. search_spans
        tool: String,
    },
    /// Call any tool by name with JSON or key=value arguments
    Tool(ToolArgs),
    #[command(flatten)]
    Curated(commands::Command),
}

#[derive(Args, Debug)]
pub struct ToolsArgs {
    /// Only tools whose name or description contains this text
    pub search: Option<String>,
    /// Only tools of this toolset, e.g. apm, logs, security
    #[arg(long)]
    pub toolset: Option<String>,
    /// Only tools that change Datadog
    #[arg(long, conflicts_with = "reads")]
    pub writes: bool,
    /// Only read-only tools
    #[arg(long)]
    pub reads: bool,
}

#[derive(Args, Debug)]
pub struct ToolArgs {
    /// Tool name, e.g. search_spans
    pub name: String,
    /// Arguments as a JSON object, or - to read it from stdin
    pub json: Option<String>,
    /// One argument: key=text for strings, key:=json for numbers, booleans, arrays, objects
    #[arg(short = 'a', long = "arg")]
    pub args: Vec<String>,
}

impl ToolArgs {
    fn arguments(&self) -> Result<Map<String, Value>> {
        let mut arguments = match self.json.as_deref() {
            None => Map::new(),
            Some(text) => {
                let text = if text == "-" {
                    let mut stdin = String::new();
                    std::io::stdin().read_to_string(&mut stdin)?;
                    stdin
                } else {
                    text.to_string()
                };
                match serde_json::from_str(&text).context("arguments are not valid JSON")? {
                    Value::Object(map) => map,
                    _ => bail!("arguments must be a JSON object"),
                }
            }
        };
        for pair in &self.args {
            let (key, value) = parse_pair(pair)?;
            arguments.insert(key, value);
        }
        Ok(arguments)
    }
}

fn parse_pair(pair: &str) -> Result<(String, Value)> {
    if let Some((key, raw)) = pair.split_once(":=") {
        if !key.contains('=') {
            let value = serde_json::from_str(raw)
                .with_context(|| format!("{key}:= expects JSON, got {raw}"))?;
            return Ok((key.to_string(), value));
        }
    }
    match pair.split_once('=') {
        Some((key, value)) if !key.is_empty() => Ok((key.to_string(), json!(value))),
        _ => bail!("-a expects key=text or key:=json, got {pair}"),
    }
}

/// Runs one command, building server state from the options the command needs.
pub async fn run(
    cli: Cli,
    state: impl FnOnce(ServerOptions) -> Result<ServerState>,
) -> Result<Rendered> {
    let toolsets = match &cli.command {
        TopCommand::Tools(ToolsArgs {
            toolset: Some(toolset),
            ..
        }) => Toolsets::parse(toolset).map_err(anyhow::Error::msg)?,
        _ => Toolsets::default(),
    };
    let options = ServerOptions {
        access_mode: if cli.allow_write {
            AccessMode::ReadWrite
        } else {
            AccessMode::ReadOnly
        },
        toolsets,
        ..ServerOptions::default()
    };
    let session = Session::start(state(options)?).await?;
    let view = View {
        format: cli.format,
        data_only: cli.data_only,
        select: cli.select.clone(),
    };
    let rendered = dispatch(cli.command, &session, &view).await;
    session.close().await;
    rendered
}

async fn dispatch(command: TopCommand, session: &Session, view: &View) -> Result<Rendered> {
    match command {
        TopCommand::Tools(args) => list_tools(session, &args, view.format).await,
        TopCommand::Schema { tool } => describe_tool(session, &tool, view.format).await,
        TopCommand::Tool(args) => {
            let result = session.call(&args.name, args.arguments()?).await?;
            render_result(&result, view)
        }
        TopCommand::Curated(command) => {
            let call = command.into_call(time::now())?;
            let result = session.call(call.tool, call.arguments).await?;
            render_result(&result, view)
        }
    }
}

async fn list_tools(session: &Session, args: &ToolsArgs, format: Format) -> Result<Rendered> {
    let needle = args.search.as_deref().map(str::to_lowercase);
    let mut rows: Vec<Value> = session
        .tools()
        .await?
        .into_iter()
        .filter_map(|tool| {
            let read_only = tool
                .annotations
                .as_ref()
                .and_then(|annotations| annotations.read_only_hint)
                .unwrap_or(false);
            let description = tool.description.as_deref().unwrap_or_default();
            let matches = needle.as_ref().is_none_or(|needle| {
                tool.name.to_lowercase().contains(needle)
                    || description.to_lowercase().contains(needle)
            });
            let access_matches = (!args.writes || !read_only) && (!args.reads || read_only);
            (matches && access_matches).then(|| {
                // TOON tables order columns alphabetically: name, permission, summary.
                json!({
                    "name": tool.name,
                    "permission": if read_only { "read" } else { "write" },
                    "summary": first_sentence(description),
                })
            })
        })
        .collect();
    rows.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    let listing = json!({ "tool_count": rows.len(), "tools": rows });
    Ok(Rendered {
        stdout: render_value(&listing, format)?,
        ..Rendered::default()
    })
}

async fn describe_tool(session: &Session, name: &str, format: Format) -> Result<Rendered> {
    let tool = session
        .tools()
        .await?
        .into_iter()
        .find(|tool| tool.name == name)
        .with_context(|| format!("no tool named {name}; see `ddog tools`"))?;
    let read_only = tool
        .annotations
        .as_ref()
        .and_then(|annotations| annotations.read_only_hint)
        .unwrap_or(false);
    let schema = json!({
        "name": tool.name,
        "permission": if read_only { "read" } else { "write (needs --allow-write)" },
        "description": tool.description,
        "input_schema": serde_json::to_value(&*tool.input_schema)?,
    });
    Ok(Rendered {
        stdout: render_value(&schema, format)?,
        ..Rendered::default()
    })
}

fn first_sentence(description: &str) -> String {
    let sentence_end = description
        .match_indices(". ")
        .find(|(index, _)| {
            description[index + 2..]
                .chars()
                .next()
                .is_some_and(char::is_uppercase)
        })
        .map(|(index, _)| index);
    let sentence = sentence_end.map_or(description, |end| &description[..end]);
    const MAX_CHARS: usize = 140;
    if sentence.chars().count() > MAX_CHARS {
        let truncated: String = sentence.chars().take(MAX_CHARS - 1).collect();
        format!("{truncated}…")
    } else {
        sentence.trim_end_matches('.').to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_value_pairs_distinguish_text_from_json() {
        assert_eq!(
            parse_pair("query=env:prod").unwrap(),
            ("query".into(), json!("env:prod"))
        );
        assert_eq!(parse_pair("limit:=5").unwrap(), ("limit".into(), json!(5)));
        assert_eq!(
            parse_pair("ids:=[\"a\"]").unwrap(),
            ("ids".into(), json!(["a"]))
        );
        assert_eq!(parse_pair("q=a:=b").unwrap(), ("q".into(), json!("a:=b")));
        assert!(parse_pair("limit:=five").is_err());
        assert!(parse_pair("novalue").is_err());
    }

    #[test]
    fn first_sentence_trims_long_descriptions() {
        assert_eq!(
            first_sentence("Search spans. Returns more."),
            "Search spans"
        );
        assert_eq!(first_sentence("Get users"), "Get users");
        assert_eq!(
            first_sentence("Group by facets (e.g. p95 by service). Then more."),
            "Group by facets (e.g. p95 by service)"
        );
        assert!(first_sentence(&"x".repeat(300)).ends_with('…'));
    }
}
