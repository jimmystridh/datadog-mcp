use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetTraceInput {
    #[schemars(description = "Trace ID, decimal or 128-bit hexadecimal")]
    pub trace_id: String,
    #[schemars(description = "Start of the search window; defaults to now-24h")]
    pub from: Option<String>,
    #[schemars(description = "End of the search window; defaults to now")]
    pub to: Option<String>,
    #[schemars(description = "Maximum spans to return, 1–1000; default 1000")]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct GetApmServicesInput {
    #[schemars(
        description = "Environment to list services for, e.g. prod; * for every environment"
    )]
    pub environment: String,
}
