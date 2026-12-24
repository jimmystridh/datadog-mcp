use super::EventAggregateInput;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct AggregateLogsInput {
    #[serde(flatten)]
    pub aggregate: EventAggregateInput,
    #[schemars(description = "Log indexes to aggregate over; defaults to every index")]
    pub indexes: Option<Vec<String>>,
}
