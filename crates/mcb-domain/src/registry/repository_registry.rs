use std::collections::HashMap;

/// Configuration for repository registry provider resolution (ADR-060).
#[derive(Debug, Clone, Default)]
pub struct RepositoryRegistryProviderConfig {
    /// Provider name (e.g. "ai-hub").
    pub provider: String,
    /// Additional provider-specific configuration.
    pub extra: HashMap<String, String>,
}

crate::impl_config_builder!(RepositoryRegistryProviderConfig {});

crate::impl_registry!(
    provider_trait: crate::ports::providers::repository_registry::RepositoryRegistryProvider,
    config_type: RepositoryRegistryProviderConfig,
    entry_type: RepositoryRegistryProviderEntry,
    slice_name: REPOSITORY_REGISTRY_PROVIDERS,
    resolve_fn: resolve_repository_registry_provider,
    list_fn: list_repository_registry_providers,
    register_macro: register_repository_registry_provider,
    module: repository_registry
);
