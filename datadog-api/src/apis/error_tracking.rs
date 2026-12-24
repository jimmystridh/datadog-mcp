//! Error Tracking issue search, details, state, and assignment.

use super::request::endpoint;
use crate::{DatadogClient, Error, Result};
use serde_json::{json, Value};

const ISSUES: &str = "/api/v2/error-tracking/issues";

/// Issue search filters; times are Unix milliseconds.
#[derive(Debug, Clone, Default)]
pub struct IssueSearch {
    pub query: String,
    pub from_ms: i64,
    pub to_ms: i64,
    pub track: Option<String>,
    pub persona: Option<String>,
    pub order_by: Option<String>,
}

#[derive(Clone)]
pub struct ErrorTrackingApi {
    client: DatadogClient,
}

impl ErrorTrackingApi {
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn search_issues(&self, search: &IssueSearch) -> Result<Value> {
        if search.to_ms <= search.from_ms {
            return Err(Error::ConfigError(
                "Error Tracking search requires from < to".into(),
            ));
        }
        let mut attributes = json!({
            "query": if search.query.trim().is_empty() { "*" } else { &search.query },
            "from": search.from_ms,
            "to": search.to_ms,
        });
        for (key, value) in [
            ("track", &search.track),
            ("persona", &search.persona),
            ("order_by", &search.order_by),
        ] {
            if let Some(value) = value {
                attributes[key] = json!(value);
            }
        }
        let body = json!({"data": {"type": "search_request", "attributes": attributes}});
        self.client
            .post_search_with_query(
                "/api/v2/error-tracking/issues/search",
                &[("include", "issue")],
                &body,
            )
            .await
    }

    pub async fn get_issue(&self, issue_id: &str) -> Result<Value> {
        self.client.get(&endpoint(ISSUES, &[issue_id])?).await
    }

    pub async fn update_state(&self, issue_id: &str, state: &str) -> Result<Value> {
        let body = json!({"data": {
            "id": issue_id, "type": "error_tracking_issue", "attributes": {"state": state}
        }});
        self.client
            .put(&format!("{}/state", endpoint(ISSUES, &[issue_id])?), &body)
            .await
    }

    pub async fn update_assignee(&self, issue_id: &str, assignee_id: &str) -> Result<Value> {
        let body = json!({"data": {"id": assignee_id, "type": "assignee"}});
        self.client
            .put(
                &format!("{}/assignee", endpoint(ISSUES, &[issue_id])?),
                &body,
            )
            .await
    }

    pub async fn remove_assignee(&self, issue_id: &str) -> Result<()> {
        self.client
            .delete(&format!("{}/assignee", endpoint(ISSUES, &[issue_id])?))
            .await
    }
}
