//! Security monitoring tools

use super::support::{changed, deleted, event_search, query_params, retrieved};
use crate::response::{simple_success_with_fields, ToolOutput};
use crate::state::ToolContext;
use crate::tool_inputs::{
    DefinitionInput, EventSearchInput, IdInput, ListSuppressionsInput, MuteSecurityFindingsInput,
    OptionalIdInput, SearchSecurityFindingsInput, TriageSecuritySignalsInput,
    UpsertAttributesInput, UpsertDefinitionInput,
};
use datadog_api::apis::security::SignalTriage;
use serde_json::json;
use tracing::info;

pub async fn get_security_rules(ctx: ToolContext) -> anyhow::Result<ToolOutput> {
    info!("Getting security monitoring rules");

    let api = ctx.security_api();
    let result = api.list_security_rules().await;

    tool_response_with_fields!(
        result,
        no_cache,
        data,
        {
            let empty_vec = vec![];
            let rules = data.data.as_ref().unwrap_or(&empty_vec);
            let enabled_rules = rules
                .iter()
                .filter(|r| {
                    r.attributes
                        .as_ref()
                        .and_then(|a| a.is_enabled)
                        .unwrap_or(false)
                })
                .count();
            format!(
                "Found {} security rules ({} enabled)",
                rules.len(),
                enabled_rules
            )
        },
        {
            let empty_vec = vec![];
            let rules = data.data.as_ref().unwrap_or(&empty_vec);
            let enabled_rules = rules
                .iter()
                .filter(|r| {
                    r.attributes
                        .as_ref()
                        .and_then(|a| a.is_enabled)
                        .unwrap_or(false)
                })
                .count();
            json!({
                "total_rules": rules.len(),
                "enabled_rules": enabled_rules,
                "disabled_rules": rules.len().saturating_sub(enabled_rules),
            })
        }
    )
}

pub async fn search_security_signals(
    ctx: ToolContext,
    input: EventSearchInput,
) -> anyhow::Result<ToolOutput> {
    let search = event_search(input, "now-1d")?;
    retrieved(
        ctx.security_api().search_signals(&search).await,
        "security signals",
    )
}

pub async fn get_security_signal(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.security_api().get_signal(&input.id).await,
        "security signal",
    )
}

pub async fn triage_security_signals(
    ctx: ToolContext,
    input: TriageSecuritySignalsInput,
) -> anyhow::Result<ToolOutput> {
    if input.state.is_none() && input.assignee_uuid.is_none() {
        anyhow::bail!("provide state and/or assignee_uuid");
    }
    let api = ctx.security_api();
    let mut applied = Vec::new();
    if let Some(state) = input.state {
        let state = serde_json::to_value(state)?;
        let triage = SignalTriage::State {
            state: state.as_str().unwrap_or_default().to_string(),
            archive_reason: input
                .archive_reason
                .map(serde_json::to_value)
                .transpose()?
                .and_then(|reason| reason.as_str().map(String::from)),
            archive_comment: input.archive_comment.clone(),
        };
        api.triage_signals(&input.signal_ids, &triage).await?;
        applied.push(format!("state {}", state.as_str().unwrap_or_default()));
    }
    if let Some(assignee) = &input.assignee_uuid {
        api.triage_signals(&input.signal_ids, &SignalTriage::Assignee(assignee.clone()))
            .await?;
        applied.push(if assignee.is_empty() {
            "unassigned".to_string()
        } else {
            format!("assignee {assignee}")
        });
    }
    simple_success_with_fields(
        format!(
            "Updated {} security signals: {}",
            input.signal_ids.len(),
            applied.join(", ")
        ),
        json!({ "signal_count": input.signal_ids.len(), "applied": applied }),
    )
}

pub async fn get_security_detection_rule(
    ctx: ToolContext,
    input: IdInput,
) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.security_api().get_rule(&input.id).await,
        "detection rule",
    )
}

pub async fn upsert_security_detection_rule(
    ctx: ToolContext,
    input: UpsertDefinitionInput,
) -> anyhow::Result<ToolOutput> {
    let api = ctx.security_api();
    match input.id {
        Some(id) => changed(
            api.update_rule(&id, &input.definition).await,
            format!("Replaced detection rule {id}"),
        ),
        None => changed(
            api.create_rule(&input.definition).await,
            "Created detection rule",
        ),
    }
}

pub async fn delete_security_detection_rule(
    ctx: ToolContext,
    input: IdInput,
) -> anyhow::Result<ToolOutput> {
    deleted(
        ctx.security_api().delete_rule(&input.id).await,
        format!("Deleted detection rule {}", input.id),
    )
}

pub async fn validate_security_detection_rule(
    ctx: ToolContext,
    input: DefinitionInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.security_api().validate_rule(&input.definition).await,
        "Detection rule definition is valid",
    )
}

pub async fn list_security_suppressions(
    ctx: ToolContext,
    input: ListSuppressionsInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "query" => input.query,
        "page[size]" => input.page_size,
        "page[number]" => input.page_number,
    );
    retrieved(
        ctx.security_api().list_suppressions(&params).await,
        "suppressions",
    )
}

pub async fn get_security_suppression(
    ctx: ToolContext,
    input: IdInput,
) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.security_api().get_suppression(&input.id).await,
        "suppression",
    )
}

pub async fn upsert_security_suppression(
    ctx: ToolContext,
    input: UpsertAttributesInput,
) -> anyhow::Result<ToolOutput> {
    let api = ctx.security_api();
    match input.id {
        Some(id) => changed(
            api.update_suppression(&id, &input.attributes).await,
            format!("Updated suppression {id}"),
        ),
        None => changed(
            api.create_suppression(&input.attributes).await,
            "Created suppression",
        ),
    }
}

pub async fn delete_security_suppression(
    ctx: ToolContext,
    input: IdInput,
) -> anyhow::Result<ToolOutput> {
    deleted(
        ctx.security_api().delete_suppression(&input.id).await,
        format!("Deleted suppression {}", input.id),
    )
}

pub async fn search_security_findings(
    ctx: ToolContext,
    input: SearchSecurityFindingsInput,
) -> anyhow::Result<ToolOutput> {
    let limit = input.limit.unwrap_or(25);
    if !(1..=1000).contains(&limit) {
        anyhow::bail!("limit must be between 1 and 1000");
    }
    retrieved(
        ctx.security_api()
            .search_findings(
                input.filter.as_deref().unwrap_or("*"),
                limit,
                input.cursor.as_deref(),
            )
            .await,
        "security findings",
    )
}

pub async fn mute_security_findings(
    ctx: ToolContext,
    input: MuteSecurityFindingsInput,
) -> anyhow::Result<ToolOutput> {
    let mut mute = json!({ "is_muted": input.muted, "reason": input.reason });
    if let Some(description) = &input.description {
        mute["description"] = json!(description);
    }
    if let Some(expire_at) = input.expire_at {
        mute["expire_at"] = json!(expire_at);
    }
    let action = if input.muted { "Muted" } else { "Unmuted" };
    changed(
        ctx.security_api()
            .mute_findings(&input.finding_ids, &mute)
            .await,
        format!("{action} {} security findings", input.finding_ids.len()),
    )
}

pub async fn get_waf_custom_rules(
    ctx: ToolContext,
    input: OptionalIdInput,
) -> anyhow::Result<ToolOutput> {
    let api = ctx.security_api();
    match input.id {
        Some(id) => retrieved(api.get_waf_custom_rule(&id).await, "WAF custom rule"),
        None => retrieved(api.list_waf_custom_rules().await, "WAF custom rules"),
    }
}

pub async fn upsert_waf_custom_rule(
    ctx: ToolContext,
    input: UpsertAttributesInput,
) -> anyhow::Result<ToolOutput> {
    let api = ctx.security_api();
    match input.id {
        Some(id) => changed(
            api.update_waf_custom_rule(&id, &input.attributes).await,
            format!("Replaced WAF custom rule {id}"),
        ),
        None => changed(
            api.create_waf_custom_rule(&input.attributes).await,
            "Created WAF custom rule",
        ),
    }
}

pub async fn delete_waf_custom_rule(
    ctx: ToolContext,
    input: IdInput,
) -> anyhow::Result<ToolOutput> {
    deleted(
        ctx.security_api().delete_waf_custom_rule(&input.id).await,
        format!("Deleted WAF custom rule {}", input.id),
    )
}

pub async fn get_waf_exclusion_filters(
    ctx: ToolContext,
    input: OptionalIdInput,
) -> anyhow::Result<ToolOutput> {
    let api = ctx.security_api();
    match input.id {
        Some(id) => retrieved(
            api.get_waf_exclusion_filter(&id).await,
            "WAF exclusion filter",
        ),
        None => retrieved(
            api.list_waf_exclusion_filters().await,
            "WAF exclusion filters",
        ),
    }
}

pub async fn upsert_waf_exclusion_filter(
    ctx: ToolContext,
    input: UpsertAttributesInput,
) -> anyhow::Result<ToolOutput> {
    let api = ctx.security_api();
    match input.id {
        Some(id) => changed(
            api.update_waf_exclusion_filter(&id, &input.attributes)
                .await,
            format!("Replaced WAF exclusion filter {id}"),
        ),
        None => changed(
            api.create_waf_exclusion_filter(&input.attributes).await,
            "Created WAF exclusion filter",
        ),
    }
}

pub async fn delete_waf_exclusion_filter(
    ctx: ToolContext,
    input: IdInput,
) -> anyhow::Result<ToolOutput> {
    deleted(
        ctx.security_api()
            .delete_waf_exclusion_filter(&input.id)
            .await,
        format!("Deleted WAF exclusion filter {}", input.id),
    )
}
