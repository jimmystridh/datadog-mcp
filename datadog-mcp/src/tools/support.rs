//! Helpers for tools that return Datadog JSON documents without reshaping them.

use crate::response::{simple_success, CachePolicy, ToolOutput};
use crate::tool_inputs::{EventAggregateInput, EventSearchInput, SearchOrder};
use datadog_api::apis::{EventAggregation, EventSearch};
use serde_json::{json, Value};

const DEFAULT_SEARCH_LIMIT: u32 = 25;
const CURSOR_POINTERS: [&str; 2] = ["/meta/page/after", "/meta/page/next_cursor"];

/// Collects the present query parameters, formatting each value with `Display`.
macro_rules! query_params {
    ($($key:literal => $value:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut params: datadog_api::apis::QueryParams = Vec::new();
        $(if let Some(value) = $value { params.push(($key, value.to_string())); })*
        params
    }};
}
pub(crate) use query_params;

/// Wraps a retrieved document, counting the records in its `data` array when there is one.
pub(crate) fn retrieved(
    result: datadog_api::Result<Value>,
    noun: &str,
) -> anyhow::Result<ToolOutput> {
    let data = result?;
    let count = data
        .get("data")
        .and_then(Value::as_array)
        .or_else(|| data.as_array())
        .map(Vec::len);
    let mut fields = json!({});
    if let Some(count) = count {
        fields["result_count"] = json!(count);
    }
    if let Some(cursor) = CURSOR_POINTERS
        .iter()
        .find_map(|pointer| data.pointer(pointer).and_then(Value::as_str))
    {
        fields["next_cursor"] = json!(cursor);
    }
    let summary = match count {
        Some(count) => format!("Retrieved {count} {noun}"),
        None => format!("Retrieved {noun}"),
    };
    ToolOutput::from_data(&data, summary, fields, CachePolicy::Never)
}

/// Wraps an aggregation response, counting buckets in either `data.buckets` or `data`.
pub(crate) fn aggregated(
    result: datadog_api::Result<Value>,
    noun: &str,
) -> anyhow::Result<ToolOutput> {
    let data = result?;
    let buckets = data
        .pointer("/data/buckets")
        .or_else(|| data.get("data"))
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    ToolOutput::from_data(
        &data,
        format!("Aggregated {noun} into {buckets} buckets"),
        json!({ "bucket_count": buckets }),
        CachePolicy::Never,
    )
}

pub(crate) fn changed(
    result: datadog_api::Result<Value>,
    summary: impl Into<String>,
) -> anyhow::Result<ToolOutput> {
    ToolOutput::from_data(&result?, summary, json!({}), CachePolicy::Never)
}

pub(crate) fn deleted(
    result: datadog_api::Result<()>,
    summary: impl Into<String>,
) -> anyhow::Result<ToolOutput> {
    result?;
    simple_success(summary)
}

pub(crate) fn event_search(
    input: EventSearchInput,
    default_from: &str,
) -> datadog_api::Result<EventSearch> {
    EventSearch::new(
        input.query.unwrap_or_default(),
        input.from.unwrap_or_else(|| default_from.to_string()),
        input.to.unwrap_or_else(|| "now".to_string()),
        input.limit.unwrap_or(DEFAULT_SEARCH_LIMIT),
        input.cursor,
        input.order.unwrap_or_default() == SearchOrder::NewestFirst,
    )
}

pub(crate) fn event_aggregation(
    input: EventAggregateInput,
    default_from: &str,
) -> datadog_api::Result<EventAggregation> {
    EventAggregation::new(
        input.query.unwrap_or_default(),
        input.from.unwrap_or_else(|| default_from.to_string()),
        input.to.unwrap_or_else(|| "now".to_string()),
        input.compute.unwrap_or_default(),
        input
            .group_by
            .unwrap_or_default()
            .into_iter()
            .map(with_measure_sort)
            .collect(),
    )
}

/// Datadog rejects a sort by aggregation that does not say `"type": "measure"`.
fn with_measure_sort(mut group: Value) -> Value {
    let sort = group.get_mut("sort").and_then(Value::as_object_mut);
    if let Some(sort) = sort.filter(|sort| sort.contains_key("aggregation")) {
        sort.entry("type").or_insert_with(|| json!("measure"));
    }
    group
}

pub(crate) fn unix_millis(from_timestamp: i64, to_timestamp: i64) -> anyhow::Result<(i64, i64)> {
    if from_timestamp < 0 || to_timestamp <= from_timestamp {
        anyhow::bail!(
            "timestamps must be nonnegative Unix seconds with from_timestamp < to_timestamp"
        );
    }
    match (
        from_timestamp.checked_mul(1000),
        to_timestamp.checked_mul(1000),
    ) {
        (Some(from), Some(to)) => Ok((from, to)),
        _ => anyhow::bail!("timestamp overflows milliseconds"),
    }
}

pub(crate) fn require_text(value: &str, field: &str) -> anyhow::Result<()> {
    if value.trim().is_empty() {
        anyhow::bail!("{field} must not be empty");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_by_aggregation_is_sent_as_a_measure_sort() {
        let input = EventAggregateInput {
            group_by: Some(vec![
                json!({"facet":"service","sort":{"aggregation":"count","order":"desc"}}),
                json!({"facet":"@t","sort":{"type":"alphabetical","order":"asc"}}),
                json!({"facet":"env"}),
            ]),
            ..Default::default()
        };
        assert_eq!(
            event_aggregation(input, "now-15m").unwrap().group_by,
            vec![
                json!({"facet":"service","sort":{"type":"measure","aggregation":"count","order":"desc"}}),
                json!({"facet":"@t","sort":{"type":"alphabetical","order":"asc"}}),
                json!({"facet":"env"}),
            ]
        );
    }

    #[test]
    fn retrieved_counts_records_and_finds_cursors() {
        let output = retrieved(
            Ok(json!({"data":[1,2],"meta":{"page":{"after":"next"}}})),
            "spans",
        )
        .unwrap();
        let rendered = format!("{output:?}");
        assert!(rendered.contains("Retrieved 2 spans"));
        assert!(rendered.contains("next"));
    }

    #[test]
    fn unix_millis_rejects_inverted_windows() {
        assert_eq!(unix_millis(1, 2).unwrap(), (1000, 2000));
        assert!(unix_millis(2, 1).is_err());
        assert!(unix_millis(-1, 1).is_err());
        assert!(unix_millis(0, i64::MAX).is_err());
    }

    #[test]
    fn query_params_skip_absent_values() {
        let page: Option<u32> = Some(2);
        let missing: Option<String> = None;
        let params = query_params!("page" => page, "query" => missing);
        assert_eq!(params, vec![("page", "2".to_string())]);
    }
}
