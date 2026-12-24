//! Log pipelines, indexes, archives, and their evaluation order.

use super::request::{endpoint, require_object};
use crate::{DatadogClient, Error, Result};
use serde_json::{json, Value};

const PIPELINES: &str = "/api/v1/logs/config/pipelines";
const PIPELINE_ORDER: &str = "/api/v1/logs/config/pipeline-order";
const INDEXES: &str = "/api/v1/logs/config/indexes";
const INDEX_ORDER: &str = "/api/v1/logs/config/index-order";
const ARCHIVES: &str = "/api/v2/logs/config/archives";
const ARCHIVE_ORDER: &str = "/api/v2/logs/config/archive-order";

#[derive(Clone)]
pub struct LogsConfigApi {
    client: DatadogClient,
}

impl LogsConfigApi {
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn list_pipelines(&self) -> Result<Value> {
        self.client.get(PIPELINES).await
    }

    pub async fn get_pipeline(&self, pipeline_id: &str) -> Result<Value> {
        self.client.get(&endpoint(PIPELINES, &[pipeline_id])?).await
    }

    pub async fn create_pipeline(&self, pipeline: &Value) -> Result<Value> {
        require_object(pipeline, "pipeline definition")?;
        self.client.post(PIPELINES, pipeline).await
    }

    pub async fn update_pipeline(&self, pipeline_id: &str, pipeline: &Value) -> Result<Value> {
        require_object(pipeline, "pipeline definition")?;
        self.client
            .put(&endpoint(PIPELINES, &[pipeline_id])?, pipeline)
            .await
    }

    pub async fn delete_pipeline(&self, pipeline_id: &str) -> Result<()> {
        self.client
            .delete(&endpoint(PIPELINES, &[pipeline_id])?)
            .await
    }

    /// Moves one pipeline to a zero-based position in the evaluation order.
    pub async fn move_pipeline(&self, pipeline_id: &str, position: usize) -> Result<Value> {
        let order: Value = self.client.get(PIPELINE_ORDER).await?;
        let ids = reposition(&order["pipeline_ids"], pipeline_id, position, "pipeline")?;
        self.client
            .put(PIPELINE_ORDER, &json!({ "pipeline_ids": ids }))
            .await
    }

    pub async fn list_indexes(&self) -> Result<Value> {
        self.client.get(INDEXES).await
    }

    pub async fn get_index(&self, name: &str) -> Result<Value> {
        self.client.get(&endpoint(INDEXES, &[name])?).await
    }

    pub async fn create_index(&self, index: &Value) -> Result<Value> {
        require_object(index, "index definition")?;
        self.client.post(INDEXES, index).await
    }

    pub async fn update_index(&self, name: &str, index: &Value) -> Result<Value> {
        require_object(index, "index definition")?;
        self.client.put(&endpoint(INDEXES, &[name])?, index).await
    }

    pub async fn delete_index(&self, name: &str) -> Result<()> {
        self.client.delete(&endpoint(INDEXES, &[name])?).await
    }

    pub async fn move_index(&self, name: &str, position: usize) -> Result<Value> {
        let order: Value = self.client.get(INDEX_ORDER).await?;
        let names = reposition(&order["index_names"], name, position, "index")?;
        self.client
            .put(INDEX_ORDER, &json!({ "index_names": names }))
            .await
    }

    pub async fn list_archives(&self) -> Result<Value> {
        self.client.get(ARCHIVES).await
    }

    pub async fn get_archive(&self, archive_id: &str) -> Result<Value> {
        self.client.get(&endpoint(ARCHIVES, &[archive_id])?).await
    }

    pub async fn create_archive(&self, attributes: &Value) -> Result<Value> {
        self.client
            .post(ARCHIVES, &archive_document(attributes)?)
            .await
    }

    pub async fn update_archive(&self, archive_id: &str, attributes: &Value) -> Result<Value> {
        self.client
            .put(
                &endpoint(ARCHIVES, &[archive_id])?,
                &archive_document(attributes)?,
            )
            .await
    }

    pub async fn delete_archive(&self, archive_id: &str) -> Result<()> {
        self.client
            .delete(&endpoint(ARCHIVES, &[archive_id])?)
            .await
    }

    pub async fn move_archive(&self, archive_id: &str, position: usize) -> Result<Value> {
        let order: Value = self.client.get(ARCHIVE_ORDER).await?;
        let ids = reposition(
            &order["data"]["attributes"]["archive_ids"],
            archive_id,
            position,
            "archive",
        )?;
        let body = json!({"data": {"type": "archive_order", "attributes": {"archive_ids": ids}}});
        self.client.put(ARCHIVE_ORDER, &body).await
    }
}

fn archive_document(attributes: &Value) -> Result<Value> {
    require_object(attributes, "archive attributes")?;
    Ok(json!({"data": {"type": "archives", "attributes": attributes}}))
}

fn reposition(order: &Value, id: &str, position: usize, kind: &str) -> Result<Vec<String>> {
    let mut ids: Vec<String> = order
        .as_array()
        .ok_or_else(|| Error::InvalidResponse(format!("{kind} order response is missing IDs")))?
        .iter()
        .map(|value| value.as_str().map(String::from))
        .collect::<Option<_>>()
        .ok_or_else(|| {
            Error::InvalidResponse(format!(
                "{kind} order response has an ID that is not a string"
            ))
        })?;
    let current = ids
        .iter()
        .position(|candidate| candidate == id)
        .ok_or_else(|| Error::ConfigError(format!("{kind} '{id}' is not in the current order")))?;
    if position >= ids.len() {
        return Err(Error::ConfigError(format!(
            "position must be between 0 and {}",
            ids.len() - 1
        )));
    }
    let moved = ids.remove(current);
    ids.insert(position, moved);
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reposition_moves_within_bounds() {
        let order = json!(["a", "b", "c"]);
        assert_eq!(
            reposition(&order, "c", 0, "pipeline").unwrap(),
            ["c", "a", "b"]
        );
        assert_eq!(
            reposition(&order, "a", 2, "pipeline").unwrap(),
            ["b", "c", "a"]
        );
        assert!(reposition(&order, "a", 3, "pipeline").is_err());
        assert!(reposition(&order, "z", 0, "pipeline").is_err());
        assert!(reposition(&json!({}), "a", 0, "pipeline").is_err());
    }

    #[test]
    fn reposition_refuses_an_order_it_cannot_write_back() {
        let error = reposition(&json!(["a", 7, "b"]), "b", 0, "pipeline").unwrap_err();
        assert!(matches!(error, Error::InvalidResponse(_)));
    }
}
