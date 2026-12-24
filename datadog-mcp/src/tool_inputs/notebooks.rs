use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct SearchNotebooksInput {
    #[schemars(description = "Match notebook names containing this text")]
    pub query: Option<String>,
    #[schemars(description = "Only notebooks by this author handle (email)")]
    pub author_handle: Option<String>,
    #[schemars(description = "Include each notebook's cells; default false keeps results small")]
    pub include_cells: Option<bool>,
    #[schemars(description = "Only templates (true) or only regular notebooks (false)")]
    pub is_template: Option<bool>,
    #[schemars(description = "Maximum notebooks to return")]
    pub count: Option<u32>,
    #[schemars(description = "Index of the first notebook to return")]
    pub start: Option<u32>,
}
