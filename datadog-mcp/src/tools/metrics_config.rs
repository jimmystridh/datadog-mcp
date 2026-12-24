//! Metric tag inventory, volume, cardinality, tag configuration, and derived metric tools

use super::support::{changed, deleted, query_params, retrieved};
use crate::response::ToolOutput;
use crate::state::ToolContext;
use crate::tool_inputs::{
    DerivedMetricInput, EstimateMetricCardinalityInput, ManageMetricTagsInput, MetricNameInput,
    MetricTagsInput, MetricVolumeInput, TagConfigurationAction,
};

pub async fn get_metric_tags(
    ctx: ToolContext,
    input: MetricTagsInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "window[seconds]" => input.window_seconds,
        "filter[include_tag_values]" => input.include_tag_values,
        "filter[tags]" => input.filter_tags,
        "page[limit]" => input.limit,
    );
    retrieved(
        ctx.metrics_config_api()
            .list_tags(&input.metric_name, &params)
            .await,
        &format!("tags for {}", input.metric_name),
    )
}

pub async fn get_metric_volume(
    ctx: ToolContext,
    input: MetricVolumeInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!("window[seconds]" => input.window_seconds);
    retrieved(
        ctx.metrics_config_api()
            .get_volumes(&input.metric_name, &params)
            .await,
        &format!("volumes for {}", input.metric_name),
    )
}

pub async fn get_metric_tag_cardinalities(
    ctx: ToolContext,
    input: MetricNameInput,
) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.metrics_config_api()
            .get_tag_cardinalities(&input.metric_name)
            .await,
        &format!("tag cardinalities for {}", input.metric_name),
    )
}

pub async fn estimate_metric_cardinality(
    ctx: ToolContext,
    input: EstimateMetricCardinalityInput,
) -> anyhow::Result<ToolOutput> {
    let params = query_params!(
        "filter[groups]" => input.groups.map(|groups| groups.join(",")),
        "filter[exclude_tags_mode]" => input.exclude_tags_mode,
        "filter[hours_ago]" => input.hours_ago,
        "filter[num_aggregations]" => input.num_aggregations,
        "filter[pct]" => input.pct,
        "filter[timespan_h]" => input.timespan_hours,
    );
    retrieved(
        ctx.metrics_config_api()
            .estimate_output_series(&input.metric_name, &params)
            .await,
        &format!("cardinality estimate for {}", input.metric_name),
    )
}

pub async fn get_metric_tag_configuration(
    ctx: ToolContext,
    input: MetricNameInput,
) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.metrics_config_api()
            .get_tag_configuration(&input.metric_name)
            .await,
        &format!("tag configuration for {}", input.metric_name),
    )
}

pub async fn manage_metric_tag_configuration(
    ctx: ToolContext,
    input: ManageMetricTagsInput,
) -> anyhow::Result<ToolOutput> {
    let api = ctx.metrics_config_api();
    let name = &input.metric_name;
    let attributes = || {
        input
            .attributes
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("attributes are required to create or update"))
    };
    match input.action {
        TagConfigurationAction::Create => changed(
            api.create_tag_configuration(name, attributes()?).await,
            format!("Created tag configuration for {name}"),
        ),
        TagConfigurationAction::Update => changed(
            api.update_tag_configuration(name, attributes()?).await,
            format!("Updated tag configuration for {name}"),
        ),
        TagConfigurationAction::Delete => deleted(
            api.delete_tag_configuration(name).await,
            format!("Deleted tag configuration for {name}; all tags are indexed again"),
        ),
    }
}

pub async fn get_derived_metric(
    ctx: ToolContext,
    input: MetricNameInput,
) -> anyhow::Result<ToolOutput> {
    retrieved(
        ctx.metrics_config_api()
            .get_derived_metric(&input.metric_name)
            .await,
        &format!("derived metric {}", input.metric_name),
    )
}

pub async fn create_derived_metric(
    ctx: ToolContext,
    input: DerivedMetricInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.metrics_config_api()
            .create_derived_metric(&input.metric_name, &input.attributes)
            .await,
        format!("Created derived metric {}", input.metric_name),
    )
}

pub async fn update_derived_metric(
    ctx: ToolContext,
    input: DerivedMetricInput,
) -> anyhow::Result<ToolOutput> {
    changed(
        ctx.metrics_config_api()
            .update_derived_metric(&input.metric_name, &input.attributes)
            .await,
        format!("Replaced derived metric {}", input.metric_name),
    )
}

pub async fn delete_derived_metric(
    ctx: ToolContext,
    input: MetricNameInput,
) -> anyhow::Result<ToolOutput> {
    deleted(
        ctx.metrics_config_api()
            .delete_derived_metric(&input.metric_name)
            .await,
        format!("Deleted derived metric {}", input.metric_name),
    )
}
