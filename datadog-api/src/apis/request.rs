//! Request builders shared by the JSON-returning API modules.

use crate::{Error, Result};
use serde_json::{json, Value};
use std::fmt::Write;

/// Optional query-string pairs; absent values are omitted from the request.
pub type QueryParams = Vec<(&'static str, String)>;

const MAX_EVENT_PAGE: u32 = 1000;

/// Filter, page, and sort shared by Datadog's event-platform search endpoints
/// (spans, RUM, CI, audit, events, security signals).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventSearch {
    pub query: String,
    pub from: String,
    pub to: String,
    pub limit: u32,
    pub cursor: Option<String>,
    pub newest_first: bool,
}

impl EventSearch {
    pub fn new(
        query: impl Into<String>,
        from: impl Into<String>,
        to: impl Into<String>,
        limit: u32,
        cursor: Option<String>,
        newest_first: bool,
    ) -> Result<Self> {
        if !(1..=MAX_EVENT_PAGE).contains(&limit) {
            return Err(Error::ConfigError(format!(
                "search limit must be between 1 and {MAX_EVENT_PAGE}"
            )));
        }
        Ok(Self {
            query: non_empty_or(query.into(), "*"),
            from: required_time(from.into(), "from")?,
            to: required_time(to.into(), "to")?,
            limit,
            cursor,
            newest_first,
        })
    }

    pub(crate) fn body(&self) -> Value {
        let mut page = json!({ "limit": self.limit });
        if let Some(cursor) = &self.cursor {
            page["cursor"] = json!(cursor);
        }
        json!({
            "filter": { "query": self.query, "from": self.from, "to": self.to },
            "page": page,
            "sort": if self.newest_first { "-timestamp" } else { "timestamp" },
        })
    }
}

/// Filter, compute, and group-by shared by Datadog's analytics aggregate endpoints.
#[derive(Debug, Clone, PartialEq)]
pub struct EventAggregation {
    pub query: String,
    pub from: String,
    pub to: String,
    pub compute: Vec<Value>,
    pub group_by: Vec<Value>,
}

impl EventAggregation {
    pub fn new(
        query: impl Into<String>,
        from: impl Into<String>,
        to: impl Into<String>,
        compute: Vec<Value>,
        group_by: Vec<Value>,
    ) -> Result<Self> {
        for item in compute.iter().chain(&group_by) {
            require_object(item, "compute and group_by entries")?;
        }
        Ok(Self {
            query: non_empty_or(query.into(), "*"),
            from: required_time(from.into(), "from")?,
            to: required_time(to.into(), "to")?,
            compute: if compute.is_empty() {
                vec![json!({ "aggregation": "count" })]
            } else {
                compute
            },
            group_by,
        })
    }

    pub(crate) fn body(&self) -> Value {
        json!({
            "filter": { "query": self.query, "from": self.from, "to": self.to },
            "compute": self.compute,
            "group_by": self.group_by,
        })
    }
}

fn non_empty_or(value: String, default: &str) -> String {
    if value.trim().is_empty() {
        default.to_string()
    } else {
        value
    }
}

fn required_time(value: String, field: &str) -> Result<String> {
    if value.trim().is_empty() {
        return Err(Error::ConfigError(format!(
            "{field} must be a date-math expression such as now-15m, an ISO-8601 time, or Unix milliseconds"
        )));
    }
    Ok(value)
}

pub(crate) fn require_object(value: &Value, field: &str) -> Result<()> {
    if value.is_object() {
        Ok(())
    } else {
        Err(Error::ConfigError(format!("{field} must be a JSON object")))
    }
}

/// `{"data": {"type", "id"?, "attributes"}}` for JSON:API create and update requests.
pub(crate) fn json_api_document(
    resource_type: &str,
    id: Option<&str>,
    attributes: &Value,
) -> Result<Value> {
    require_object(attributes, "attributes")?;
    let mut data = json!({ "type": resource_type, "attributes": attributes });
    if let Some(id) = id {
        data["id"] = json!(id);
    }
    Ok(json!({ "data": data }))
}

/// `{"data": [{"id", "type"}, ...]}` for JSON:API ordering and relationship requests.
pub(crate) fn json_api_references(resource_type: &str, ids: &[String]) -> Result<Value> {
    if ids.is_empty() {
        return Err(Error::ConfigError("at least one ID is required".into()));
    }
    Ok(json!({
        "data": ids.iter().map(|id| json!({ "id": id, "type": resource_type })).collect::<Vec<_>>()
    }))
}

pub(crate) fn encode_path_segment(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            write!(&mut encoded, "%{byte:02X}").expect("writing to a String cannot fail");
        }
    }
    encoded
}

/// Joins a resource path with percent-encoded IDs, e.g. `endpoint("/api/v2/cases", &[id])`.
pub(crate) fn endpoint(base: &str, segments: &[&str]) -> Result<String> {
    let mut path = base.to_string();
    for segment in segments {
        if segment.trim().is_empty() {
            return Err(Error::ConfigError(
                "resource IDs must not be empty".to_string(),
            ));
        }
        if matches!(*segment, "." | "..") {
            return Err(Error::ConfigError(format!(
                "'{segment}' is not a valid resource ID"
            )));
        }
        path.push('/');
        path.push_str(&encode_path_segment(segment));
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_search_defaults_and_validation() {
        let search = EventSearch::new("", "now-1h", "now", 10, Some("c".into()), true).unwrap();
        assert_eq!(
            search.body(),
            json!({"filter":{"query":"*","from":"now-1h","to":"now"},"page":{"limit":10,"cursor":"c"},"sort":"-timestamp"})
        );
        assert!(EventSearch::new("*", "now-1h", "now", 0, None, true).is_err());
        assert!(EventSearch::new("*", "now-1h", "now", 1001, None, true).is_err());
        assert!(EventSearch::new("*", " ", "now", 1, None, true).is_err());
    }

    #[test]
    fn event_aggregation_defaults_to_count() {
        let aggregation = EventAggregation::new("*", "now-1h", "now", vec![], vec![]).unwrap();
        assert_eq!(
            aggregation.body()["compute"],
            json!([{"aggregation":"count"}])
        );
        assert!(EventAggregation::new("*", "now-1h", "now", vec![json!(1)], vec![]).is_err());
    }

    #[test]
    fn json_api_helpers_shape_documents() {
        assert_eq!(
            json_api_document("case", Some("1"), &json!({"title":"t"})).unwrap(),
            json!({"data":{"type":"case","id":"1","attributes":{"title":"t"}}})
        );
        assert!(json_api_document("case", None, &json!([])).is_err());
        assert_eq!(
            json_api_references("signal", &["a".into()]).unwrap(),
            json!({"data":[{"id":"a","type":"signal"}]})
        );
        assert!(json_api_references("signal", &[]).is_err());
    }

    #[test]
    fn endpoints_encode_segments_and_reject_empty_ids() {
        assert_eq!(
            endpoint("/api/v2/cases", &["a/b c"]).unwrap(),
            "/api/v2/cases/a%2Fb%20c"
        );
        assert!(endpoint("/api/v2/cases", &[" "]).is_err());
    }

    #[test]
    fn endpoints_reject_dot_segments() {
        for id in [".", ".."] {
            assert!(endpoint("/api/v2/cases", &[id]).is_err());
        }
        assert_eq!(
            endpoint("/api/v2/cases", &["..."]).unwrap(),
            "/api/v2/cases/..."
        );
    }
}
