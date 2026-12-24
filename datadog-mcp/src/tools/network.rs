//! Network monitoring, Observability Pipelines, DDSQL, Product Analytics, and cost tools

use super::support::{changed, deleted, query_params, require_text, retrieved, unix_millis};
use crate::response::ToolOutput;
use crate::state::ToolContext;
use crate::tool_inputs::{
    AttributesInput, FetchDdsqlQueryInput, IdInput, NetworkAggregateInput, NumberedPageInput,
    ProductAnalyticsShape, QueryProductAnalyticsInput, RunDdsqlQueryInput,
    SearchCostRecommendationsInput, SearchNdmDevicesInput, SearchNdmInterfacesInput,
    UpdateAttributesInput,
};
use datadog_api::apis::analytics::AnalyticsShape;
use datadog_api::apis::network::NetworkAggregate;

pub async fn search_ndm_devices(
    ctx: ToolContext,
    input: SearchNdmDevicesInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "filter[tag]" => input.tag,
        "sort" => input.sort,
        "page[size]" => input.page_size,
        "page[number]" => input.page_number,
    );
    retrieved(
        ctx.network_api().list_devices(&params).await,
        "network devices",
    )
}

pub async fn get_ndm_device(ctx: ToolContext, input: IdInput) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.network_api().get_device(&input.id).await,
        "network device",
    )
}

pub async fn search_ndm_interfaces(
    ctx: ToolContext,
    input: SearchNdmInterfacesInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "device_id" => Some(input.device_id),
        "get_ip_addresses" => input.include_ip_addresses,
    );
    retrieved(
        ctx.network_api().list_interfaces(&params).await,
        "network interfaces",
    )
}

async fn network_aggregate(
    ctx: ToolContext,
    kind: NetworkAggregate,
    input: NetworkAggregateInput,
    noun: &str,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "from" => input.from,
        "to" => input.to,
        "group_by" => input.group_by,
        "tags" => input.tags,
        "query" => input.query,
        "limit" => input.limit,
    );
    retrieved(ctx.network_api().aggregate(kind, &params).await, noun)
}

pub async fn get_network_connections(
    ctx: ToolContext,
    input: NetworkAggregateInput,
) -> anyhow::Result<ToolOutput> {
    network_aggregate(
        ctx,
        NetworkAggregate::Connections,
        input,
        "aggregated network connections",
    )
    .await
}

pub async fn get_network_dns(
    ctx: ToolContext,
    input: NetworkAggregateInput,
) -> anyhow::Result<ToolOutput> {
    network_aggregate(ctx, NetworkAggregate::Dns, input, "aggregated DNS traffic").await
}

pub async fn list_observability_pipelines(
    ctx: ToolContext,
    input: NumberedPageInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "page[size]" => input.page_size,
        "page[number]" => input.page_number,
    );
    retrieved(
        ctx.observability_pipelines_api()
            .list_pipelines(&params)
            .await,
        "Observability Pipelines",
    )
}

pub async fn get_observability_pipeline(
    ctx: ToolContext,
    input: IdInput,
) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.observability_pipelines_api()
            .get_pipeline(&input.id)
            .await,
        "Observability Pipeline",
    )
}

pub async fn validate_observability_pipeline(
    ctx: ToolContext,
    input: AttributesInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.observability_pipelines_api()
            .validate_pipeline(&input.attributes)
            .await,
        "Validated Observability Pipeline configuration",
    )
}

pub async fn create_observability_pipeline(
    ctx: ToolContext,
    input: AttributesInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.observability_pipelines_api()
            .create_pipeline(&input.attributes)
            .await,
        "Created Observability Pipeline",
    )
}

pub async fn update_observability_pipeline(
    ctx: ToolContext,
    input: UpdateAttributesInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.observability_pipelines_api()
            .update_pipeline(&input.id, &input.attributes)
            .await,
        format!("Replaced Observability Pipeline {}", input.id),
    )
}

pub async fn delete_observability_pipeline(
    ctx: ToolContext,
    input: IdInput,
) -> anyhow::Result<ToolOutput> {
    deleted(
        ctx.observability_pipelines_api()
            .delete_pipeline(&input.id)
            .await,
        format!("Deleted Observability Pipeline {}", input.id),
    )
}

pub async fn run_ddsql_query(
    ctx: ToolContext,
    input: RunDdsqlQueryInput,
) -> anyhow::Result<ToolOutput> {
    require_text(&input.query, "query")?;
    let (from_ms, to_ms) = unix_millis(input.from_timestamp, input.to_timestamp)?;
    retrieved(
        ctx.analytics_api()
            .run_ddsql(&input.query, from_ms, to_ms, input.row_limit)
            .await,
        "DDSQL query result",
    )
}

pub async fn fetch_ddsql_query(
    ctx: ToolContext,
    input: FetchDdsqlQueryInput,
) -> anyhow::Result<ToolOutput> {
    require_text(&input.query_id, "query_id")?;
    retrieved(
        ctx.analytics_api().fetch_ddsql(&input.query_id).await,
        "DDSQL query result",
    )
}

pub async fn query_product_analytics(
    ctx: ToolContext,
    input: QueryProductAnalyticsInput,
) -> anyhow::Result<ToolOutput> {
    let (from_ms, to_ms) = unix_millis(input.from_timestamp, input.to_timestamp)?;
    let shape = match input.shape {
        ProductAnalyticsShape::Scalar => AnalyticsShape::Scalar,
        ProductAnalyticsShape::Timeseries => AnalyticsShape::Timeseries,
    };
    retrieved(
        ctx.analytics_api()
            .query_product_analytics(shape, &input.query, from_ms, to_ms)
            .await,
        "Product Analytics query result",
    )
}

pub async fn search_cost_recommendations(
    ctx: ToolContext,
    input: SearchCostRecommendationsInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "page[size]" => input.page_size,
        "page[token]" => input.page_token,
    );
    retrieved(
        ctx.analytics_api()
            .search_cost_recommendations(input.filter.as_deref(), &params)
            .await,
        "cost recommendations",
    )
}
