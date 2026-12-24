//! Error Tracking issue search, details, and triage tools

use super::support::{retrieved, unix_millis};
use crate::response::{simple_success_with_fields, ToolOutput};
use crate::state::ToolContext;
use crate::tool_inputs::{
    ErrorTrackingOrder, ErrorTrackingPersona, ErrorTrackingState, ErrorTrackingTrack, IdInput,
    SearchErrorTrackingIssuesInput, UpdateErrorTrackingIssueInput,
};
use datadog_api::apis::error_tracking::IssueSearch;
use serde_json::json;

pub async fn search_error_tracking_issues(
    ctx: ToolContext,
    input: SearchErrorTrackingIssuesInput,
) -> anyhow::Result<ToolOutput> {
    let (from_ms, to_ms) = unix_millis(input.from_timestamp, input.to_timestamp)?;
    let search = IssueSearch {
        query: input.query.unwrap_or_default(),
        from_ms,
        to_ms,
        track: input.track.map(|track| {
            match track {
                ErrorTrackingTrack::Trace => "trace",
                ErrorTrackingTrack::Logs => "logs",
                ErrorTrackingTrack::Rum => "rum",
            }
            .to_string()
        }),
        persona: input.persona.map(|persona| {
            match persona {
                ErrorTrackingPersona::All => "ALL",
                ErrorTrackingPersona::Browser => "BROWSER",
                ErrorTrackingPersona::Mobile => "MOBILE",
                ErrorTrackingPersona::Backend => "BACKEND",
            }
            .to_string()
        }),
        order_by: input.order_by.map(|order| {
            match order {
                ErrorTrackingOrder::TotalCount => "TOTAL_COUNT",
                ErrorTrackingOrder::FirstSeen => "FIRST_SEEN",
                ErrorTrackingOrder::ImpactedSessions => "IMPACTED_SESSIONS",
                ErrorTrackingOrder::Priority => "PRIORITY",
            }
            .to_string()
        }),
    };
    if search.track.is_none() && search.persona.is_none() {
        anyhow::bail!("Error Tracking search needs either track or persona");
    }
    retrieved(
        ctx.error_tracking_api().search_issues(&search).await,
        "Error Tracking issues",
    )
}

pub async fn get_error_tracking_issue(
    ctx: ToolContext,
    input: IdInput,
) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.error_tracking_api().get_issue(&input.id).await,
        "Error Tracking issue",
    )
}

pub async fn update_error_tracking_issue(
    ctx: ToolContext,
    input: UpdateErrorTrackingIssueInput,
) -> anyhow::Result<ToolOutput> {
    let unassign = input.unassign.unwrap_or(false);
    if input.state.is_none() && input.assignee_id.is_none() && !unassign {
        anyhow::bail!("provide state, assignee_id, or unassign");
    }
    if unassign && input.assignee_id.is_some() {
        anyhow::bail!("assignee_id and unassign are mutually exclusive");
    }
    let api = ctx.error_tracking_api();
    let mut applied = Vec::new();
    if let Some(state) = input.state {
        let state = match state {
            ErrorTrackingState::Open => "OPEN",
            ErrorTrackingState::Acknowledged => "ACKNOWLEDGED",
            ErrorTrackingState::Resolved => "RESOLVED",
            ErrorTrackingState::Ignored => "IGNORED",
            ErrorTrackingState::Excluded => "EXCLUDED",
        };
        api.update_state(&input.issue_id, state).await?;
        applied.push(format!("state {state}"));
    }
    if let Some(assignee) = &input.assignee_id {
        api.update_assignee(&input.issue_id, assignee).await?;
        applied.push(format!("assignee {assignee}"));
    }
    if unassign {
        api.remove_assignee(&input.issue_id).await?;
        applied.push("removed assignee".to_string());
    }
    simple_success_with_fields(
        format!(
            "Updated Error Tracking issue {}: {}",
            input.issue_id,
            applied.join(", ")
        ),
        json!({ "issue_id": input.issue_id, "applied": applied }),
    )
}
