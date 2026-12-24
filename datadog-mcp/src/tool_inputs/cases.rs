use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CaseSortField {
    CreatedAt,
    Priority,
    Status,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CasePriority {
    NotDefined,
    P1,
    P2,
    P3,
    P4,
    P5,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CaseStatus {
    Open,
    InProgress,
    Closed,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CaseLinkRelationship {
    RelatesTo,
    Causes,
    Blocks,
    Duplicates,
    ParentOf,
    SuccessorOf,
    EscalatesTo,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SearchCasesInput {
    #[schemars(
        description = "Case search filter, e.g. status:open priority:P1 project:SEC or free text"
    )]
    pub filter: Option<String>,
    pub sort_field: Option<CaseSortField>,
    #[schemars(description = "Sort ascending instead of descending")]
    pub ascending: Option<bool>,
    #[schemars(description = "Cases per page; default 10")]
    pub page_size: Option<u32>,
    #[schemars(description = "Zero-based page number")]
    pub page_number: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CreateCaseInput {
    #[schemars(description = "Case title")]
    pub title: String,
    #[schemars(description = "Case type UUID")]
    pub type_id: String,
    #[schemars(description = "Project UUID (from list_case_projects)")]
    pub project_id: String,
    #[schemars(description = "Markdown description")]
    pub description: Option<String>,
    pub priority: Option<CasePriority>,
    #[schemars(description = "User UUID to assign")]
    pub assignee_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UpdateCaseInput {
    #[schemars(description = "Case UUID or key, e.g. SEC-12")]
    pub case_id: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub priority: Option<CasePriority>,
    pub status: Option<CaseStatus>,
    #[schemars(description = "User UUID to assign")]
    pub assignee_id: Option<String>,
    #[schemars(description = "Remove the current assignee")]
    pub unassign: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AddCaseCommentInput {
    #[schemars(description = "Case UUID or key")]
    pub case_id: String,
    #[schemars(description = "Markdown comment")]
    pub comment: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CreateCaseProjectInput {
    #[schemars(description = "Project name")]
    pub name: String,
    #[schemars(description = "Short uppercase key used in case keys, e.g. SEC")]
    pub key: String,
    #[schemars(description = "Owning team UUID")]
    pub team_uuid: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetCaseLinksInput {
    #[schemars(description = "Entity type: CASE, INCIDENT, PAGE, or AGENT_CONVERSATION")]
    pub entity_type: String,
    #[schemars(description = "Entity UUID")]
    pub entity_id: String,
    #[schemars(description = "Only links of this relationship type")]
    pub relationship: Option<CaseLinkRelationship>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct LinkCasesInput {
    #[schemars(description = "Parent (source) case UUID")]
    pub parent_case_id: String,
    #[schemars(description = "Child (target) entity UUID")]
    pub child_entity_id: String,
    #[schemars(
        description = "Child entity type: CASE (default), INCIDENT, PAGE, or AGENT_CONVERSATION"
    )]
    pub child_entity_type: Option<String>,
    pub relationship: CaseLinkRelationship,
}
