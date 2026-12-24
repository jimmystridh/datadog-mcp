use super::request::{endpoint, json_api_document, require_object, EventSearch, QueryParams};
use crate::{client::DatadogClient, models::SecurityRulesResponse, Error, Result};
use serde_json::{json, Value};

const RULES: &str = "/api/v2/security_monitoring/rules";
const SIGNALS: &str = "/api/v2/security_monitoring/signals";
const SUPPRESSIONS: &str = "/api/v2/security_monitoring/configuration/suppressions";
const WAF_CUSTOM_RULES: &str = "/api/v2/remote_config/products/asm/waf/custom_rules";
const WAF_EXCLUSION_FILTERS: &str = "/api/v2/remote_config/products/asm/waf/exclusion_filters";
const MAX_BULK_SIGNALS: usize = 500;

/// Signal triage change applied to every signal in a bulk request.
#[derive(Debug, Clone)]
pub enum SignalTriage {
    State {
        state: String,
        archive_reason: Option<String>,
        archive_comment: Option<String>,
    },
    Assignee(String),
}

/// API client for Datadog security endpoints.
pub struct SecurityApi {
    client: DatadogClient,
}

impl SecurityApi {
    /// Creates a new API client.
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn list_security_rules(&self) -> Result<SecurityRulesResponse> {
        self.client.get(RULES).await
    }

    pub async fn get_rule(&self, rule_id: &str) -> Result<Value> {
        self.client.get(&endpoint(RULES, &[rule_id])?).await
    }

    pub async fn create_rule(&self, rule: &Value) -> Result<Value> {
        require_object(rule, "detection rule")?;
        self.client.post(RULES, rule).await
    }

    pub async fn update_rule(&self, rule_id: &str, rule: &Value) -> Result<Value> {
        require_object(rule, "detection rule")?;
        self.client.put(&endpoint(RULES, &[rule_id])?, rule).await
    }

    pub async fn delete_rule(&self, rule_id: &str) -> Result<()> {
        self.client.delete(&endpoint(RULES, &[rule_id])?).await
    }

    pub async fn validate_rule(&self, rule: &Value) -> Result<Value> {
        require_object(rule, "detection rule")?;
        self.client
            .post_search("/api/v2/security_monitoring/rules/validation", rule)
            .await
    }

    pub async fn search_signals(&self, search: &EventSearch) -> Result<Value> {
        self.client
            .post_search("/api/v2/security_monitoring/signals/search", &search.body())
            .await
    }

    pub async fn get_signal(&self, signal_id: &str) -> Result<Value> {
        self.client.get(&endpoint(SIGNALS, &[signal_id])?).await
    }

    pub async fn triage_signals(
        &self,
        signal_ids: &[String],
        triage: &SignalTriage,
    ) -> Result<Value> {
        if signal_ids.is_empty() || signal_ids.len() > MAX_BULK_SIGNALS {
            return Err(Error::ConfigError(format!(
                "between 1 and {MAX_BULK_SIGNALS} signal IDs are required"
            )));
        }
        let (path, attributes) = match triage {
            SignalTriage::State {
                state,
                archive_reason,
                archive_comment,
            } => {
                let mut attributes = json!({ "state": state });
                if let Some(reason) = archive_reason {
                    attributes["archive_reason"] = json!(reason);
                }
                if let Some(comment) = archive_comment {
                    attributes["archive_comment"] = json!(comment);
                }
                ("bulk/state", attributes)
            }
            SignalTriage::Assignee(assignee) => ("bulk/assignee", json!({ "assignee": assignee })),
        };
        let data: Vec<Value> = signal_ids
            .iter()
            .map(|id| json!({ "id": id, "type": "signal", "attributes": attributes }))
            .collect();
        self.client
            .patch(&format!("{SIGNALS}/{path}"), &json!({ "data": data }))
            .await
    }

    pub async fn list_suppressions(&self, params: &QueryParams) -> Result<Value> {
        self.client.get_with_query(SUPPRESSIONS, params).await
    }

    pub async fn get_suppression(&self, suppression_id: &str) -> Result<Value> {
        self.client
            .get(&endpoint(SUPPRESSIONS, &[suppression_id])?)
            .await
    }

    pub async fn create_suppression(&self, attributes: &Value) -> Result<Value> {
        let body = json_api_document("suppressions", None, attributes)?;
        self.client.post(SUPPRESSIONS, &body).await
    }

    pub async fn update_suppression(
        &self,
        suppression_id: &str,
        attributes: &Value,
    ) -> Result<Value> {
        let body = json_api_document("suppressions", None, attributes)?;
        self.client
            .patch(&endpoint(SUPPRESSIONS, &[suppression_id])?, &body)
            .await
    }

    pub async fn delete_suppression(&self, suppression_id: &str) -> Result<()> {
        self.client
            .delete(&endpoint(SUPPRESSIONS, &[suppression_id])?)
            .await
    }

    pub async fn search_findings(
        &self,
        filter: &str,
        limit: u32,
        cursor: Option<&str>,
    ) -> Result<Value> {
        let mut page = json!({ "limit": limit });
        if let Some(cursor) = cursor {
            page["cursor"] = json!(cursor);
        }
        let filter = if filter.trim().is_empty() {
            "*"
        } else {
            filter
        };
        let body = json!({"data": {"attributes": {
            "filter": filter, "page": page, "sort": "-@detection_changed_at"
        }}});
        self.client
            .post_search("/api/v2/security/findings/search", &body)
            .await
    }

    pub async fn mute_findings(&self, finding_ids: &[String], mute: &Value) -> Result<Value> {
        require_object(mute, "mute settings")?;
        if finding_ids.is_empty() {
            return Err(Error::ConfigError(
                "at least one finding ID is required".into(),
            ));
        }
        let findings: Vec<Value> = finding_ids
            .iter()
            .map(|id| json!({ "id": id, "type": "findings" }))
            .collect();
        let body = json!({"data": {
            "type": "mute",
            "attributes": { "mute": mute },
            "relationships": { "findings": { "data": findings } },
        }});
        self.client
            .patch("/api/v2/security/findings/mute", &body)
            .await
    }

    pub async fn list_waf_custom_rules(&self) -> Result<Value> {
        self.client.get(WAF_CUSTOM_RULES).await
    }

    pub async fn get_waf_custom_rule(&self, rule_id: &str) -> Result<Value> {
        self.client
            .get(&endpoint(WAF_CUSTOM_RULES, &[rule_id])?)
            .await
    }

    pub async fn create_waf_custom_rule(&self, attributes: &Value) -> Result<Value> {
        let body = json_api_document("custom_rule", None, attributes)?;
        self.client.post(WAF_CUSTOM_RULES, &body).await
    }

    pub async fn update_waf_custom_rule(&self, rule_id: &str, attributes: &Value) -> Result<Value> {
        let body = json_api_document("custom_rule", None, attributes)?;
        self.client
            .put(&endpoint(WAF_CUSTOM_RULES, &[rule_id])?, &body)
            .await
    }

    pub async fn delete_waf_custom_rule(&self, rule_id: &str) -> Result<()> {
        self.client
            .delete(&endpoint(WAF_CUSTOM_RULES, &[rule_id])?)
            .await
    }

    pub async fn list_waf_exclusion_filters(&self) -> Result<Value> {
        self.client.get(WAF_EXCLUSION_FILTERS).await
    }

    pub async fn get_waf_exclusion_filter(&self, filter_id: &str) -> Result<Value> {
        self.client
            .get(&endpoint(WAF_EXCLUSION_FILTERS, &[filter_id])?)
            .await
    }

    pub async fn create_waf_exclusion_filter(&self, attributes: &Value) -> Result<Value> {
        let body = json_api_document("exclusion_filter", None, attributes)?;
        self.client.post(WAF_EXCLUSION_FILTERS, &body).await
    }

    pub async fn update_waf_exclusion_filter(
        &self,
        filter_id: &str,
        attributes: &Value,
    ) -> Result<Value> {
        let body = json_api_document("exclusion_filter", None, attributes)?;
        self.client
            .put(&endpoint(WAF_EXCLUSION_FILTERS, &[filter_id])?, &body)
            .await
    }

    pub async fn delete_waf_exclusion_filter(&self, filter_id: &str) -> Result<()> {
        self.client
            .delete(&endpoint(WAF_EXCLUSION_FILTERS, &[filter_id])?)
            .await
    }
}
