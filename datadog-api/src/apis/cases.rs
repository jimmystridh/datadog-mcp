//! Case Management (Work Management) cases, comments, projects, and links.

use super::request::{endpoint, json_api_document, QueryParams};
use crate::{DatadogClient, Result};
use serde_json::{json, Value};

const CASES: &str = "/api/v2/cases";
const PROJECTS: &str = "/api/v2/cases/projects";
const LINKS: &str = "/api/v2/cases/link";

/// One case attribute change; each maps to its own Datadog endpoint.
#[derive(Debug, Clone)]
pub enum CaseUpdate {
    Title(String),
    Description(String),
    Priority(String),
    Status(String),
    Assignee(String),
    Unassign,
}

#[derive(Clone)]
pub struct CasesApi {
    client: DatadogClient,
}

impl CasesApi {
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn search_cases(&self, params: &QueryParams) -> Result<Value> {
        self.client.get_with_query(CASES, params).await
    }

    pub async fn get_case(&self, case_id: &str) -> Result<Value> {
        self.client.get(&endpoint(CASES, &[case_id])?).await
    }

    /// Creates a case from attributes and optional JSON:API relationships (project, assignee).
    pub async fn create_case(
        &self,
        attributes: &Value,
        relationships: Option<&Value>,
    ) -> Result<Value> {
        let mut body = json_api_document("case", None, attributes)?;
        if let Some(relationships) = relationships {
            body["data"]["relationships"] = relationships.clone();
        }
        self.client.post(CASES, &body).await
    }

    pub async fn update_case(&self, case_id: &str, update: &CaseUpdate) -> Result<Value> {
        let (action, attributes) = match update {
            CaseUpdate::Title(title) => ("title", json!({ "title": title })),
            CaseUpdate::Description(text) => ("description", json!({ "description": text })),
            CaseUpdate::Priority(priority) => ("priority", json!({ "priority": priority })),
            CaseUpdate::Status(status) => ("status", json!({ "status": status })),
            CaseUpdate::Assignee(user_id) => ("assign", json!({ "assignee_id": user_id })),
            CaseUpdate::Unassign => ("unassign", Value::Null),
        };
        let body = if attributes.is_null() {
            json!({"data": {"type": "case"}})
        } else {
            json_api_document("case", None, &attributes)?
        };
        self.client
            .post(&format!("{}/{action}", endpoint(CASES, &[case_id])?), &body)
            .await
    }

    pub async fn add_comment(&self, case_id: &str, comment: &str) -> Result<Value> {
        let body = json_api_document("case", None, &json!({ "comment": comment }))?;
        self.client
            .post(&format!("{}/comment", endpoint(CASES, &[case_id])?), &body)
            .await
    }

    pub async fn list_projects(&self) -> Result<Value> {
        self.client.get(PROJECTS).await
    }

    pub async fn get_project(&self, project_id: &str) -> Result<Value> {
        self.client.get(&endpoint(PROJECTS, &[project_id])?).await
    }

    pub async fn create_project(&self, attributes: &Value) -> Result<Value> {
        let body = json_api_document("project", None, attributes)?;
        self.client.post(PROJECTS, &body).await
    }

    pub async fn list_links(&self, params: &QueryParams) -> Result<Value> {
        self.client.get_with_query(LINKS, params).await
    }

    pub async fn create_link(&self, attributes: &Value) -> Result<Value> {
        let body = json_api_document("link", None, attributes)?;
        self.client.post(LINKS, &body).await
    }

    pub async fn delete_link(&self, link_id: &str) -> Result<()> {
        self.client.delete(&endpoint(LINKS, &[link_id])?).await
    }
}
