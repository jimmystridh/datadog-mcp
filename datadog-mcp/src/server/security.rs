use super::DatadogMcpServer;
use crate::tool_inputs::*;
use crate::tools;
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorData},
    tool, tool_router,
};

#[rustfmt::skip]
#[tool_router(router = security_router, vis = "pub(super)")]
impl DatadogMcpServer {
    #[tool(description = "Search Cloud SIEM and workload security signals, e.g. status:high @workflow.triage.state:open; defaults to the last day", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_security_signals(&self, Parameters(input): Parameters<EventSearchInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_security_signals(self.state.tool_context(), input))
    }

    #[tool(description = "Get one security signal with its rule, samples, and triage state", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_security_signal(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_security_signal(self.state.tool_context(), input))
    }

    #[tool(description = "Bulk-update up to 500 security signals' triage state (open, under_review, archived with reason) and/or assignee", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn triage_security_signals(&self, Parameters(input): Parameters<TriageSecuritySignalsInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::triage_security_signals(self.state.tool_context(), input))
    }

    #[tool(description = "Get one detection rule's full definition", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_security_detection_rule(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_security_detection_rule(self.state.tool_context(), input))
    }

    #[tool(description = "Create a detection rule, or replace a custom rule when id is given. definition: {name, type, isEnabled, queries, cases, options, message, tags}; check it with validate_security_detection_rule first", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = true))]
    pub async fn upsert_security_detection_rule(&self, Parameters(input): Parameters<UpsertDefinitionInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::upsert_security_detection_rule(self.state.tool_context(), input))
    }

    #[tool(description = "Delete a custom detection rule", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_security_detection_rule(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::delete_security_detection_rule(self.state.tool_context(), input))
    }

    #[tool(description = "Validate a detection rule definition without saving it", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn validate_security_detection_rule(&self, Parameters(input): Parameters<DefinitionInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::validate_security_detection_rule(self.state.tool_context(), input))
    }

    #[tool(description = "List detection rule suppressions", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn list_security_suppressions(&self, Parameters(input): Parameters<ListSuppressionsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::list_security_suppressions(self.state.tool_context(), input))
    }

    #[tool(description = "Get one detection rule suppression", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_security_suppression(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_security_suppression(self.state.tool_context(), input))
    }

    #[tool(description = "Create a suppression, or update one when id is given. attributes: {name, enabled, rule_query, suppression_query or data_exclusion_query, description, expiration_date}", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = true))]
    pub async fn upsert_security_suppression(&self, Parameters(input): Parameters<UpsertAttributesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::upsert_security_suppression(self.state.tool_context(), input))
    }

    #[tool(description = "Delete a detection rule suppression", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_security_suppression(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::delete_security_suppression(self.state.tool_context(), input))
    }

    #[tool(description = "Search security findings (misconfigurations, vulnerabilities, identity risks) across cloud resources and code", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn search_security_findings(&self, Parameters(input): Parameters<SearchSecurityFindingsInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::search_security_findings(self.state.tool_context(), input))
    }

    #[tool(description = "Mute or unmute security findings with a reason and optional expiry", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn mute_security_findings(&self, Parameters(input): Parameters<MuteSecurityFindingsInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::mute_security_findings(self.state.tool_context(), input))
    }

    #[tool(description = "List App and API Protection (WAF) custom rules, or get one by id", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_waf_custom_rules(&self, Parameters(input): Parameters<OptionalIdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_waf_custom_rules(self.state.tool_context(), input))
    }

    #[tool(description = "Create a WAF custom rule, or replace one when id is given. attributes: {name, enabled, blocking, conditions, scope, tags, action}", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = true))]
    pub async fn upsert_waf_custom_rule(&self, Parameters(input): Parameters<UpsertAttributesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::upsert_waf_custom_rule(self.state.tool_context(), input))
    }

    #[tool(description = "Delete a WAF custom rule", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_waf_custom_rule(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::delete_waf_custom_rule(self.state.tool_context(), input))
    }

    #[tool(description = "List WAF exclusion filters (passlist entries), or get one by id", annotations(read_only_hint = true, destructive_hint = false, idempotent_hint = true, open_world_hint = true))]
    pub async fn get_waf_exclusion_filters(&self, Parameters(input): Parameters<OptionalIdInput>) -> Result<CallToolResult, ErrorData> {
        tool_call!(self, tools::get_waf_exclusion_filters(self.state.tool_context(), input))
    }

    #[tool(description = "Create a WAF exclusion filter, or replace one when id is given. attributes: {description, enabled, path_glob, ip_list, rules_target, scope, parameters}", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = true))]
    pub async fn upsert_waf_exclusion_filter(&self, Parameters(input): Parameters<UpsertAttributesInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::upsert_waf_exclusion_filter(self.state.tool_context(), input))
    }

    #[tool(description = "Delete a WAF exclusion filter", annotations(read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = true))]
    pub async fn delete_waf_exclusion_filter(&self, Parameters(input): Parameters<IdInput>) -> Result<CallToolResult, ErrorData> {
        write_tool_call!(self, tools::delete_waf_exclusion_filter(self.state.tool_context(), input))
    }
}
