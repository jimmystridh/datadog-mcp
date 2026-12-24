//! Case Management tools

use super::support::{changed, deleted, query_params, require_text, retrieved};
use crate::response::{simple_success_with_fields, ToolOutput};
use crate::state::ToolContext;
use crate::tool_inputs::{
    AddCaseCommentInput, CaseSortField, CreateCaseInput, CreateCaseProjectInput, GetCaseLinksInput,
    IdInput, LinkCasesInput, SearchCasesInput, UpdateCaseInput,
};
use datadog_api::apis::cases::CaseUpdate;
use serde::Serialize;
use serde_json::json;

fn wire_name(value: impl Serialize) -> anyhow::Result<String> {
    Ok(serde_json::to_value(value)?
        .as_str()
        .unwrap_or_default()
        .to_string())
}

pub async fn search_cases(ctx: ToolContext, input: SearchCasesInput) -> anyhow::Result<ToolOutput> {
    let sort_field = input.sort_field.map(|field| match field {
        CaseSortField::CreatedAt => "created_at",
        CaseSortField::Priority => "priority",
        CaseSortField::Status => "status",
    });
    let params = query_params!(
        "filter" => input.filter,
        "sort[field]" => sort_field,
        "sort[asc]" => input.ascending,
        "page[size]" => input.page_size,
        "page[number]" => input.page_number,
    );
    retrieved(ctx.cases_api().search_cases(&params).await, "cases")
}

pub async fn get_case(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    retrieved(ctx.cases_api().get_case(&input.id).await, "case")
}

pub async fn create_case(ctx: ToolContext, input: CreateCaseInput) -> anyhow::Result<ToolOutput> {
    require_text(&input.title, "title")?;
    let mut attributes = json!({ "title": input.title, "type_id": input.type_id });
    if let Some(description) = input.description {
        attributes["description"] = json!(description);
    }
    if let Some(priority) = input.priority {
        attributes["priority"] = json!(wire_name(priority)?);
    }
    let mut relationships = json!({
        "project": { "data": { "id": input.project_id, "type": "project" } }
    });
    if let Some(assignee) = input.assignee_id {
        relationships["assignee"] = json!({ "data": { "id": assignee, "type": "user" } });
    }
    changed(
        ctx.cases_api()
            .create_case(&attributes, Some(&relationships))
            .await,
        "Created case",
    )
}

pub async fn update_case(ctx: ToolContext, input: UpdateCaseInput) -> anyhow::Result<ToolOutput> {
    let mut updates = Vec::new();
    if let Some(title) = input.title {
        updates.push(CaseUpdate::Title(title));
    }
    if let Some(description) = input.description {
        updates.push(CaseUpdate::Description(description));
    }
    if let Some(priority) = input.priority {
        updates.push(CaseUpdate::Priority(wire_name(priority)?));
    }
    if let Some(status) = input.status {
        updates.push(CaseUpdate::Status(wire_name(status)?));
    }
    match (input.assignee_id, input.unassign.unwrap_or(false)) {
        (Some(_), true) => anyhow::bail!("assignee_id and unassign are mutually exclusive"),
        (Some(assignee), false) => updates.push(CaseUpdate::Assignee(assignee)),
        (None, true) => updates.push(CaseUpdate::Unassign),
        (None, false) => {}
    }
    if updates.is_empty() {
        anyhow::bail!("provide at least one field to update");
    }
    let api = ctx.cases_api();
    for update in &updates {
        api.update_case(&input.case_id, update).await?;
    }
    simple_success_with_fields(
        format!(
            "Applied {} updates to case {}",
            updates.len(),
            input.case_id
        ),
        json!({ "case_id": input.case_id, "updates": updates.len() }),
    )
}

pub async fn add_case_comment(
    ctx: ToolContext,
    input: AddCaseCommentInput,
) -> anyhow::Result<ToolOutput> {
    require_text(&input.comment, "comment")?;
    changed(
        ctx.cases_api()
            .add_comment(&input.case_id, &input.comment)
            .await,
        format!("Commented on case {}", input.case_id),
    )
}

pub async fn list_case_projects(ctx: ToolContext) -> anyhow::Result<ToolOutput> {
    retrieved(ctx.cases_api().list_projects().await, "case projects")
}

pub async fn get_case_project(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    retrieved(ctx.cases_api().get_project(&input.id).await, "case project")
}

pub async fn create_case_project(
    ctx: ToolContext,
    input: CreateCaseProjectInput,
) -> anyhow::Result<ToolOutput> {
    let mut attributes = json!({ "name": input.name, "key": input.key });
    if let Some(team) = input.team_uuid {
        attributes["team_uuid"] = json!(team);
    }
    changed(
        ctx.cases_api().create_project(&attributes).await,
        "Created case project",
    )
}

pub async fn get_case_links(
    ctx: ToolContext,
    input: GetCaseLinksInput,
) -> anyhow::Result<ToolOutput> {
    let relationship = input.relationship.map(wire_name).transpose()?;
    let params = query_params!(
        "entity_type" => Some(input.entity_type),
        "entity_id" => Some(input.entity_id),
        "relationship" => relationship,
    );
    retrieved(ctx.cases_api().list_links(&params).await, "case links")
}

pub async fn link_cases(ctx: ToolContext, input: LinkCasesInput) -> anyhow::Result<ToolOutput> {
    let attributes = json!({
        "parent_entity_id": input.parent_case_id,
        "parent_entity_type": "CASE",
        "child_entity_id": input.child_entity_id,
        "child_entity_type": input.child_entity_type.unwrap_or_else(|| "CASE".to_string()),
        "relationship": wire_name(input.relationship)?,
    });
    changed(
        ctx.cases_api().create_link(&attributes).await,
        "Linked case",
    )
}

pub async fn unlink_cases(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    deleted(
        ctx.cases_api().delete_link(&input.id).await,
        format!("Removed case link {}", input.id),
    )
}
