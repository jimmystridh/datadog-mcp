use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SignalState {
    Open,
    UnderReview,
    Archived,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SignalArchiveReason {
    None,
    FalsePositive,
    TestingOrMaintenance,
    Remediated,
    InvestigatedCaseOpened,
    TruePositiveBenign,
    TruePositiveMalicious,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct TriageSecuritySignalsInput {
    #[schemars(description = "Signal IDs to update, 1–500")]
    pub signal_ids: Vec<String>,
    #[schemars(description = "New triage state")]
    pub state: Option<SignalState>,
    #[schemars(description = "Why the signals are archived; used with state archived")]
    pub archive_reason: Option<SignalArchiveReason>,
    #[schemars(description = "Archive comment; used with state archived")]
    pub archive_comment: Option<String>,
    #[schemars(description = "User UUID to assign; an empty string unassigns")]
    pub assignee_uuid: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ListSuppressionsInput {
    #[schemars(description = "Match suppressions by name or query text")]
    pub query: Option<String>,
    #[schemars(description = "Suppressions per page")]
    pub page_size: Option<u32>,
    #[schemars(description = "Zero-based page number")]
    pub page_number: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SearchSecurityFindingsInput {
    #[schemars(
        description = "Findings filter, e.g. @status:critical @workflow.triage.status:open @resource_type:aws_s3_bucket; defaults to *"
    )]
    pub filter: Option<String>,
    #[schemars(description = "Maximum findings to return, 1–1000; default 25")]
    pub limit: Option<u32>,
    #[schemars(description = "next_cursor from a previous response")]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FindingMuteReason {
    PendingFix,
    FalsePositive,
    Other,
    NoFix,
    Duplicate,
    RiskAccepted,
    NoPendingFix,
    HumanError,
    NoLongerAcceptedRisk,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct MuteSecurityFindingsInput {
    #[schemars(description = "Finding IDs to mute or unmute")]
    pub finding_ids: Vec<String>,
    #[schemars(description = "true to mute, false to unmute")]
    pub muted: bool,
    #[schemars(description = "Why the findings are muted or unmuted")]
    pub reason: FindingMuteReason,
    #[schemars(description = "Free-text justification")]
    pub description: Option<String>,
    #[schemars(description = "When the mute expires, in Unix milliseconds")]
    pub expire_at: Option<i64>,
}
