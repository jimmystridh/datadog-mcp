//! Database Monitoring tools using API-key authentication.

use crate::response::ToolOutput;
use crate::state::ToolContext;
use crate::tool_inputs::{
    DatabaseQueryAggregator, DatabaseSampleType, GetDatabaseQueryMetricsInput,
    SearchDatabaseDeadlocksInput, SearchDatabaseQuerySamplesInput,
};
use datadog_api::apis::database_monitoring::{
    DatabaseSampleType as ApiSampleType, QueryAggregator,
};
use serde_json::json;

pub async fn search_database_query_samples(
    ctx: ToolContext,
    input: SearchDatabaseQuerySamplesInput,
) -> anyhow::Result<ToolOutput> {
    let sample_type = match input.sample_type.unwrap_or(DatabaseSampleType::Activity) {
        DatabaseSampleType::Activity => ApiSampleType::Activity,
        DatabaseSampleType::Plan => ApiSampleType::Plan,
        DatabaseSampleType::Deadlocks => ApiSampleType::Deadlocks,
    };
    search_database_records(
        ctx,
        &input.query,
        sample_type,
        input.from_timestamp,
        input.to_timestamp,
        input.limit.unwrap_or(100),
    )
    .await
}

pub async fn search_database_deadlocks(
    ctx: ToolContext,
    input: SearchDatabaseDeadlocksInput,
) -> anyhow::Result<ToolOutput> {
    search_database_records(
        ctx,
        &input.query,
        ApiSampleType::Deadlocks,
        input.from_timestamp,
        input.to_timestamp,
        input.limit.unwrap_or(100),
    )
    .await
}

async fn search_database_records(
    ctx: ToolContext,
    query: &str,
    sample_type: ApiSampleType,
    from_timestamp: i64,
    to_timestamp: i64,
    limit: u32,
) -> anyhow::Result<ToolOutput> {
    let count_field = match sample_type {
        ApiSampleType::Deadlocks => "deadlock_count",
        _ => "sample_count",
    };
    let result = ctx
        .database_monitoring_api()
        .search_samples(query, sample_type, from_timestamp, to_timestamp, limit)
        .await;
    tool_response_with_fields!(
        result,
        no_cache,
        data,
        format!(
            "Retrieved {} database {} records",
            data["result"]["events"].as_array().map_or(0, Vec::len),
            sample_type.as_str()
        ),
        {
            json!({
                (count_field): data["result"]["events"].as_array().map_or(0, Vec::len),
                "sample_type": sample_type.as_str(),
                "limit": limit,
                "possibly_truncated": data["result"]["events"].as_array().is_some_and(|events| events.len() >= limit as usize),
                "pagination": "One bounded page, newest first. Narrow query or time range for additional records; raw result metadata is preserved.",
            })
        }
    )
}

pub async fn get_database_query_metrics(
    ctx: ToolContext,
    input: GetDatabaseQueryMetricsInput,
) -> anyhow::Result<ToolOutput> {
    let aggregator = match input.aggregator.unwrap_or(DatabaseQueryAggregator::Sum) {
        DatabaseQueryAggregator::Sum => QueryAggregator::Sum,
        DatabaseQueryAggregator::Avg => QueryAggregator::Avg,
        DatabaseQueryAggregator::Min => QueryAggregator::Min,
        DatabaseQueryAggregator::Max => QueryAggregator::Max,
        DatabaseQueryAggregator::Last => QueryAggregator::Last,
    };
    let result = ctx
        .database_monitoring_api()
        .query_metrics(
            &input.query,
            aggregator,
            input.from_timestamp,
            input.to_timestamp,
            input.limit.unwrap_or(100),
        )
        .await;
    tool_response_with_fields!(
        result,
        no_cache,
        data,
        "Retrieved database query metrics ranked by descending value".to_string(),
        {
            json!({"query": input.query, "aggregator": aggregator, "order": "desc", "limit": input.limit.unwrap_or(100)})
        }
    )
}
