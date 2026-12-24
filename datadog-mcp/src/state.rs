//! Server state and tool context management
//!
//! Provides shared state for the MCP server including the Datadog client,
//! configuration, and output format. Also provides `ToolContext` which gives
//! tool functions convenient access to API clients.

use anyhow::Result;
use datadog_api::{
    apis::{
        AlertingApi, AnalyticsApi, ApmApi, CasesApi, DashboardsApi, DatabaseMonitoringApi,
        DowntimesApi, ErrorTrackingApi, EventsApi, ExperimentsApi, FeatureFlagsApi, IncidentsApi,
        InfrastructureApi, LogsApi, LogsConfigApi, MetricsApi, MetricsConfigApi, MonitorsApi,
        NetworkApi, NotebooksApi, ObservabilityPipelinesApi, PlatformApi, ReferenceTablesApi,
        RumApi, SLOsApi, SecurityApi, SlackApi, SoftwareDeliveryApi, SyntheticsApi, TeamsApi,
        UsersApi, WorkflowsApi,
    },
    DatadogClient, DatadogConfig,
};
use std::collections::BTreeSet;
use std::sync::Arc;
use tokio::sync::OnceCell;
use tracing::info;

use crate::browser_session::BrowserSessionService;
use crate::cache::CacheStore;
use crate::output::OutputFormat;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessMode {
    ReadOnly,
    ReadWrite,
}

impl AccessMode {
    pub const fn allows_writes(self) -> bool {
        matches!(self, Self::ReadWrite)
    }
}

/// Tool groups that can be enabled independently, named after Datadog's MCP toolsets.
pub const TOOLSETS: &[&str] = &[
    "core",
    "alerting",
    "analytics",
    "apm",
    "cases",
    "error-tracking",
    "experiments",
    "feature-flags",
    "logs",
    "metrics",
    "networks",
    "notebooks",
    "observability-pipelines",
    "reference-tables",
    "rum",
    "security",
    "software-delivery",
    "workflows",
];

/// The toolsets whose tools the server registers; every toolset by default.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Toolsets {
    enabled: Option<BTreeSet<String>>,
}

impl Toolsets {
    /// Parses `all` or a comma-separated list of names from [`TOOLSETS`].
    pub fn parse(list: &str) -> std::result::Result<Self, String> {
        let names: BTreeSet<String> = list
            .split(',')
            .map(|name| name.trim().to_lowercase())
            .filter(|name| !name.is_empty())
            .collect();
        if names.is_empty() || names.contains("all") {
            return Ok(Self::default());
        }
        if let Some(unknown) = names.iter().find(|name| !TOOLSETS.contains(&name.as_str())) {
            return Err(format!(
                "unknown toolset '{unknown}'; valid toolsets: all, {}",
                TOOLSETS.join(", ")
            ));
        }
        Ok(Self {
            enabled: Some(names),
        })
    }

    pub fn includes(&self, toolset: &str) -> bool {
        self.enabled
            .as_ref()
            .is_none_or(|enabled| enabled.contains(toolset))
    }
}

pub struct ServerState {
    context: OnceCell<ToolContext>,
    output_format: OutputFormat,
    cache: CacheStore,
    access_mode: AccessMode,
    toolsets: Toolsets,
}

#[derive(Debug, Clone)]
pub struct ServerOptions {
    pub access_mode: AccessMode,
    pub cache: CacheStore,
    pub toolsets: Toolsets,
}

impl Default for ServerOptions {
    fn default() -> Self {
        Self {
            access_mode: AccessMode::ReadOnly,
            cache: CacheStore::disabled(),
            toolsets: Toolsets::default(),
        }
    }
}

/// Context passed to tool functions containing client and output format
#[derive(Clone)]
pub struct ToolContext {
    pub client: Arc<DatadogClient>,
    pub browser_sessions: BrowserSessionService,
    pub output_format: OutputFormat,
    pub cache: CacheStore,
}

impl ToolContext {
    pub fn new(client: Arc<DatadogClient>, output_format: OutputFormat) -> Self {
        Self {
            client,
            browser_sessions: BrowserSessionService::default(),
            output_format,
            cache: CacheStore::disabled(),
        }
    }

    pub fn with_cache(
        client: Arc<DatadogClient>,
        output_format: OutputFormat,
        cache: CacheStore,
    ) -> Self {
        Self {
            client,
            browser_sessions: BrowserSessionService::default(),
            output_format,
            cache,
        }
    }

    pub fn metrics_api(&self) -> MetricsApi {
        MetricsApi::new((*self.client).clone())
    }

    pub fn database_monitoring_api(&self) -> DatabaseMonitoringApi {
        DatabaseMonitoringApi::new((*self.client).clone())
    }

    pub fn monitors_api(&self) -> MonitorsApi {
        MonitorsApi::new((*self.client).clone())
    }

    pub fn dashboards_api(&self) -> DashboardsApi {
        DashboardsApi::new((*self.client).clone())
    }

    pub fn logs_api(&self) -> LogsApi {
        LogsApi::new((*self.client).clone())
    }

    pub fn events_api(&self) -> EventsApi {
        EventsApi::new((*self.client).clone())
    }

    pub fn infrastructure_api(&self) -> InfrastructureApi {
        InfrastructureApi::new((*self.client).clone())
    }

    pub fn downtimes_api(&self) -> DowntimesApi {
        DowntimesApi::new((*self.client).clone())
    }

    pub fn synthetics_api(&self) -> SyntheticsApi {
        SyntheticsApi::new((*self.client).clone())
    }

    pub fn security_api(&self) -> SecurityApi {
        SecurityApi::new((*self.client).clone())
    }

    pub fn incidents_api(&self) -> IncidentsApi {
        IncidentsApi::new((*self.client).clone())
    }

    pub fn slos_api(&self) -> SLOsApi {
        SLOsApi::new((*self.client).clone())
    }

    pub fn notebooks_api(&self) -> NotebooksApi {
        NotebooksApi::new((*self.client).clone())
    }

    pub fn teams_api(&self) -> TeamsApi {
        TeamsApi::new((*self.client).clone())
    }

    pub fn users_api(&self) -> UsersApi {
        UsersApi::new((*self.client).clone())
    }

    pub fn slack_api(&self) -> SlackApi {
        SlackApi::new((*self.client).clone())
    }

    pub fn alerting_api(&self) -> AlertingApi {
        AlertingApi::new((*self.client).clone())
    }

    pub fn analytics_api(&self) -> AnalyticsApi {
        AnalyticsApi::new((*self.client).clone())
    }

    pub fn apm_api(&self) -> ApmApi {
        ApmApi::new((*self.client).clone())
    }

    pub fn cases_api(&self) -> CasesApi {
        CasesApi::new((*self.client).clone())
    }

    pub fn error_tracking_api(&self) -> ErrorTrackingApi {
        ErrorTrackingApi::new((*self.client).clone())
    }

    pub fn experiments_api(&self) -> ExperimentsApi {
        ExperimentsApi::new((*self.client).clone())
    }

    pub fn feature_flags_api(&self) -> FeatureFlagsApi {
        FeatureFlagsApi::new((*self.client).clone())
    }

    pub fn logs_config_api(&self) -> LogsConfigApi {
        LogsConfigApi::new((*self.client).clone())
    }

    pub fn metrics_config_api(&self) -> MetricsConfigApi {
        MetricsConfigApi::new((*self.client).clone())
    }

    pub fn network_api(&self) -> NetworkApi {
        NetworkApi::new((*self.client).clone())
    }

    pub fn observability_pipelines_api(&self) -> ObservabilityPipelinesApi {
        ObservabilityPipelinesApi::new((*self.client).clone())
    }

    pub fn platform_api(&self) -> PlatformApi {
        PlatformApi::new((*self.client).clone())
    }

    pub fn reference_tables_api(&self) -> ReferenceTablesApi {
        ReferenceTablesApi::new((*self.client).clone())
    }

    pub fn rum_api(&self) -> RumApi {
        RumApi::new((*self.client).clone())
    }

    pub fn software_delivery_api(&self) -> SoftwareDeliveryApi {
        SoftwareDeliveryApi::new((*self.client).clone())
    }

    pub fn workflows_api(&self) -> WorkflowsApi {
        WorkflowsApi::new((*self.client).clone())
    }
}

impl ServerState {
    pub fn new(config: DatadogConfig, output_format: OutputFormat) -> Result<Self> {
        Self::new_with_options(config, output_format, ServerOptions::default())
    }

    pub fn new_with_options(
        config: DatadogConfig,
        output_format: OutputFormat,
        options: ServerOptions,
    ) -> Result<Self> {
        let client = DatadogClient::new(config)?;
        let context = OnceCell::new();
        assert!(
            context
                .set(ToolContext::with_cache(
                    Arc::new(client),
                    output_format,
                    options.cache.clone(),
                ))
                .is_ok(),
            "a new context cell must be empty"
        );
        Ok(Self {
            context,
            output_format,
            cache: options.cache,
            access_mode: options.access_mode,
            toolsets: options.toolsets,
        })
    }

    /// Construct server state without accessing credentials.
    ///
    /// Credential loading is deferred until the first tool call so MCP initialization can
    /// complete without waiting for an OS keyring prompt or Datadog network access.
    pub fn deferred(output_format: OutputFormat, options: ServerOptions) -> Self {
        Self {
            context: OnceCell::new(),
            output_format,
            cache: options.cache,
            access_mode: options.access_mode,
            toolsets: options.toolsets,
        }
    }

    pub async fn initialize_tool_context(&self) -> Result<ToolContext> {
        let context = self
            .context
            .get_or_try_init(|| async {
                let config = tokio::task::spawn_blocking(DatadogConfig::from_env_or_file)
                    .await
                    .map_err(|error| anyhow::anyhow!("credential loader task failed: {error}"))??;
                info!(site = %config.site, "Loaded Datadog configuration");
                let client = DatadogClient::new(config)?;
                Ok::<_, anyhow::Error>(ToolContext::with_cache(
                    Arc::new(client),
                    self.output_format,
                    self.cache.clone(),
                ))
            })
            .await?;
        Ok(context.clone())
    }

    pub fn tool_context(&self) -> ToolContext {
        self.context
            .get()
            .expect("tool context must be initialized by the server tool wrapper")
            .clone()
    }

    pub const fn access_mode(&self) -> AccessMode {
        self.access_mode
    }

    pub const fn toolsets(&self) -> &Toolsets {
        &self.toolsets
    }

    pub const fn output_format(&self) -> OutputFormat {
        self.output_format
    }

    pub fn is_context_initialized(&self) -> bool {
        self.context.initialized()
    }

    pub async fn test_connection(&self) -> Result<()> {
        self.initialize_tool_context()
            .await?
            .client
            .validate_keys()
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> DatadogConfig {
        DatadogConfig::new("test_api_key".into(), "test_app_key".into())
    }

    #[test]
    fn test_server_state_creation() {
        let config = test_config();
        let state = ServerState::new(config, OutputFormat::Json).unwrap();
        assert_eq!(state.tool_context().output_format, OutputFormat::Json);
        assert_eq!(state.tool_context().client.config().site, "datadoghq.com");
        assert_eq!(state.access_mode(), AccessMode::ReadOnly);
    }

    #[test]
    fn deferred_state_does_not_load_credentials_during_construction() {
        let state = ServerState::deferred(OutputFormat::Json, ServerOptions::default());

        assert!(state.context.get().is_none());
        assert_eq!(state.output_format(), OutputFormat::Json);
        assert_eq!(state.access_mode(), AccessMode::ReadOnly);
    }

    #[test]
    fn test_server_state_tool_context() {
        let config = test_config();
        let state = ServerState::new(config, OutputFormat::Json).unwrap();
        let ctx = state.tool_context();
        assert_eq!(ctx.output_format, OutputFormat::Json);
    }

    #[test]
    fn test_tool_context_creation() {
        let config = test_config();
        let client = DatadogClient::new(config).unwrap();
        let ctx = ToolContext::new(Arc::new(client), OutputFormat::Json);
        assert_eq!(ctx.output_format, OutputFormat::Json);
    }

    #[test]
    fn test_tool_context_api_accessors() {
        let config = test_config();
        let client = DatadogClient::new(config).unwrap();
        let ctx = ToolContext::new(Arc::new(client), OutputFormat::Json);

        // Just verify all API accessors work without panicking
        let _ = ctx.metrics_api();
        let _ = ctx.monitors_api();
        let _ = ctx.dashboards_api();
        let _ = ctx.logs_api();
        let _ = ctx.events_api();
        let _ = ctx.infrastructure_api();
        let _ = ctx.downtimes_api();
        let _ = ctx.synthetics_api();
        let _ = ctx.security_api();
        let _ = ctx.incidents_api();
        let _ = ctx.slos_api();
        let _ = ctx.notebooks_api();
        let _ = ctx.teams_api();
        let _ = ctx.users_api();
    }

    #[test]
    fn toolsets_parse_names_and_reject_unknown_ones() {
        let all = Toolsets::parse("all").unwrap();
        assert!(all.includes("apm") && all.includes("core"));
        let selected = Toolsets::parse(" Core, apm ").unwrap();
        assert!(selected.includes("core") && selected.includes("apm"));
        assert!(!selected.includes("rum"));
        assert!(Toolsets::parse("core,unknown").is_err());
        assert_eq!(Toolsets::parse("").unwrap(), Toolsets::default());
    }

    #[test]
    fn test_tool_context_clone() {
        let config = test_config();
        let client = DatadogClient::new(config).unwrap();
        let ctx = ToolContext::new(Arc::new(client), OutputFormat::Json);
        let cloned = ctx.clone();
        assert_eq!(cloned.output_format, ctx.output_format);
    }
}
