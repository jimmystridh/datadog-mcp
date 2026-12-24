//! Turns tool results into terminal output.

use anyhow::{Context, Result};
use clap::ValueEnum;
use datadog_mcp::output::OutputFormat;
use rmcp::model::CallToolResult;
use serde_json::Value;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// Token-Oriented Object Notation: compact, tabular arrays
    #[default]
    Toon,
    /// Pretty-printed JSON, for jq and other tools
    Json,
}

/// Which part of a tool response to print, and how.
#[derive(Debug, Clone, Default)]
pub struct View {
    pub format: Format,
    pub data_only: bool,
    pub select: Option<String>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Rendered {
    pub stdout: String,
    pub stderr: Option<String>,
    pub exit_code: i32,
}

pub fn render_value(value: &Value, format: Format) -> Result<String> {
    if let Value::String(text) = value {
        return Ok(text.clone());
    }
    match format {
        Format::Toon => OutputFormat::Toon.format(value),
        Format::Json => OutputFormat::Json.format(value),
    }
}

pub fn render_result(result: &CallToolResult, view: &View) -> Result<Rendered> {
    let envelope = result
        .structured_content
        .clone()
        .context("the tool returned no structured content")?;
    if result.is_error.unwrap_or(false) {
        return Ok(Rendered {
            stdout: String::new(),
            stderr: Some(render_value(&envelope, view.format)?),
            exit_code: 1,
        });
    }
    let mut selected = if view.data_only {
        envelope.get("data").cloned().unwrap_or(envelope)
    } else {
        envelope
    };
    if let Some(pointer) = &view.select {
        selected = selected
            .pointer(pointer)
            .cloned()
            .with_context(|| format!("--select {pointer} matched nothing in the response"))?;
    }
    Ok(Rendered {
        stdout: render_value(&selected, view.format)?,
        stderr: None,
        exit_code: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn success(value: Value) -> CallToolResult {
        CallToolResult::structured(value)
    }

    #[test]
    fn data_only_and_select_narrow_the_output() {
        let result =
            success(json!({"status": "success", "summary": "ok", "data": {"items": [{"id": 1}]}}));
        let view = View {
            format: Format::Json,
            data_only: true,
            select: Some("/items/0/id".into()),
        };
        assert_eq!(render_result(&result, &view).unwrap().stdout, "1");

        let summary = View {
            select: Some("/summary".into()),
            ..View::default()
        };
        assert_eq!(render_result(&result, &summary).unwrap().stdout, "ok");

        let missing = View {
            select: Some("/nope".into()),
            ..View::default()
        };
        assert!(render_result(&result, &missing).is_err());
    }

    #[test]
    fn tool_errors_go_to_stderr_with_exit_code_one() {
        let result =
            CallToolResult::structured_error(json!({"status": "error", "error": "denied"}));
        let rendered = render_result(&result, &View::default()).unwrap();
        assert_eq!(rendered.exit_code, 1);
        assert!(rendered.stdout.is_empty());
        assert!(rendered.stderr.unwrap().contains("denied"));
    }
}
