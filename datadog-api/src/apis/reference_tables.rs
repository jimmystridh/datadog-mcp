//! Reference tables and their rows.

use super::request::{endpoint, json_api_document, require_object, QueryParams};
use crate::{DatadogClient, Error, Result};
use serde_json::{json, Value};

const TABLES: &str = "/api/v2/reference-tables/tables";

#[derive(Clone)]
pub struct ReferenceTablesApi {
    client: DatadogClient,
}

impl ReferenceTablesApi {
    #[must_use]
    pub const fn new(client: DatadogClient) -> Self {
        Self { client }
    }

    pub async fn list_tables(&self, params: &QueryParams) -> Result<Value> {
        self.client.get_with_query(TABLES, params).await
    }

    pub async fn get_table(&self, table_id: &str) -> Result<Value> {
        self.client.get(&endpoint(TABLES, &[table_id])?).await
    }

    pub async fn create_table(&self, attributes: &Value) -> Result<Value> {
        let body = json_api_document("reference_table", None, attributes)?;
        self.client.post(TABLES, &body).await
    }

    pub async fn list_rows(&self, table_id: &str, params: &QueryParams) -> Result<Value> {
        self.client
            .get_with_query(
                &format!("{}/rows/list", endpoint(TABLES, &[table_id])?),
                params,
            )
            .await
    }

    pub async fn get_rows(&self, table_id: &str, row_ids: &[String]) -> Result<Value> {
        if row_ids.is_empty() {
            return Err(Error::ConfigError("at least one row ID is required".into()));
        }
        let params: Vec<(&str, &str)> = row_ids.iter().map(|id| ("row_id", id.as_str())).collect();
        self.client.get_with_query(&rows(table_id)?, &params).await
    }

    /// Inserts or replaces rows keyed by primary key; each row is `{"id", "values"}`.
    pub async fn upsert_rows(&self, table_id: &str, rows_to_write: &[Value]) -> Result<Value> {
        if rows_to_write.is_empty() {
            return Err(Error::ConfigError("at least one row is required".into()));
        }
        let mut data = Vec::with_capacity(rows_to_write.len());
        for row in rows_to_write {
            require_object(row, "row")?;
            let id = row["id"]
                .as_str()
                .ok_or_else(|| Error::ConfigError("each row needs a string id".into()))?;
            require_object(&row["values"], "row values")?;
            data.push(json!({
                "id": id, "type": "row", "attributes": { "values": row["values"] }
            }));
        }
        self.client
            .post(&rows(table_id)?, &json!({ "data": data }))
            .await
    }
}

fn rows(table_id: &str) -> Result<String> {
    Ok(format!("{}/rows", endpoint(TABLES, &[table_id])?))
}
