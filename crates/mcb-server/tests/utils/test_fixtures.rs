//! Test fixtures for mcb-server tests.
//!
//! Provides factory functions for creating test data and temporary directories.
//! MCP server and state are built via [`mcb_server::build_mcp_server_bootstrap`]
//! with pure registry DI through `mcb_domain::registry::*`.
//!
//! **Entity fixtures and constants live in `mcb_domain::test_utils`.**
//! This module provides mcb-server-specific test infrastructure (DI, MCP server).

use std::sync::Arc;

use mcb_domain::ports::{EmbeddingProvider, RepositoryRegistryProvider, VectorStoreProvider};
use mcb_domain::registry::ServiceResolutionContext;
use mcb_domain::registry::database::{DatabaseProviderConfig, resolve_database_provider};
use mcb_domain::registry::embedding::{EmbeddingProviderConfig, resolve_embedding_provider};
use mcb_domain::registry::events::{EventBusProviderConfig, resolve_event_bus_provider};
use mcb_domain::registry::hybrid_search::{
    HybridSearchProviderConfig, resolve_hybrid_search_provider,
};
use mcb_domain::registry::repository_registry::{
    RepositoryRegistryProviderConfig, resolve_repository_registry_provider,
};
use mcb_domain::registry::vector_store::{
    VectorStoreProviderConfig, resolve_vector_store_provider,
};
use mcb_domain::value_objects::Embedding;
use mcb_server::mcp_server::McpServer;
use mcb_server::state::McbState;
use mcb_server::tools::ExecutionFlow;
use mcb_server::{McpBootstrapProviders, build_mcp_server_bootstrap};
use tempfile::TempDir;

// linkme force-link only — DO NOT use for type/function imports (CA019 enforced)
extern crate mcb_providers;

// Import centralized fixtures from mcb-domain
use mcb_domain::utils::tests::utils::{create_temp_codebase, create_test_indexing_result};
// Import test constants from canonical source (mcb-utils)
use mcb_utils::constants::testing::{TEST_ORG_ID, TEST_REPO_NAME, TEST_SESSION_ID};

// -----------------------------------------------------------------------------
// Golden test helpers (shared by e2e and integration)
// -----------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Shared FastEmbed cache directory
// ---------------------------------------------------------------------------

/// Process-wide shared `FastEmbed` ONNX model cache directory.
#[must_use]
pub fn shared_fastembed_test_cache_dir() -> std::path::PathBuf {
    static DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let cache_dir = std::env::var_os("FASTEMBED_CACHE_DIR")
            .or_else(|| std::env::var_os("MCB_FASTEMBED_TEST_CACHE_DIR"))
            .map_or_else(
                || std::env::temp_dir().join("mcb-fastembed-test-cache"),
                std::path::PathBuf::from,
            );
        if let Err(err) = std::fs::create_dir_all(&cache_dir) {
            mcb_domain::warn!(
                "test_fixtures",
                "failed to create shared fastembed cache dir",
                &err.to_string()
            );
            return std::env::temp_dir().join("mcb-fastembed-test-cache");
        }
        cache_dir
    })
    .clone()
}

// ---------------------------------------------------------------------------
// Deterministic embedding provider for unit test composition
// ---------------------------------------------------------------------------

#[derive(Debug)]
struct DeterministicTestEmbeddingProvider {
    dimensions: usize,
}

impl DeterministicTestEmbeddingProvider {
    const MODEL_NAME: &'static str = "deterministic-test";

    const fn new(dimensions: usize) -> Self {
        Self { dimensions }
    }

    fn embed_text(&self, text: &str) -> Embedding {
        let mut vector = vec![0.0; self.dimensions];
        if self.dimensions == 0 {
            return Embedding {
                vector,
                model: Self::MODEL_NAME.to_owned(),
                dimensions: self.dimensions,
            };
        }

        for (index, byte) in text.bytes().enumerate() {
            let slot = index % self.dimensions;
            vector[slot] += (f32::from(byte) + 1.0) / 256.0;
        }

        let norm = vector.iter().map(|value| value * value).sum::<f32>().sqrt();
        if norm > 0.0 {
            for value in &mut vector {
                *value /= norm;
            }
        }

        Embedding {
            vector,
            model: Self::MODEL_NAME.to_owned(),
            dimensions: self.dimensions,
        }
    }
}

#[async_trait::async_trait]
impl EmbeddingProvider for DeterministicTestEmbeddingProvider {
    async fn embed_batch(&self, texts: &[String]) -> mcb_domain::Result<Vec<Embedding>> {
        Ok(texts.iter().map(|text| self.embed_text(text)).collect())
    }

    fn dimensions(&self) -> usize {
        self.dimensions
    }

    fn provider_name(&self) -> &str {
        Self::MODEL_NAME
    }
}

pub(super) fn create_test_embedding_provider(dimensions: usize) -> Arc<dyn EmbeddingProvider> {
    Arc::new(DeterministicTestEmbeddingProvider::new(dimensions))
}

// ---------------------------------------------------------------------------
// SharedTestContext — DI-resolved providers for integration tests
// ---------------------------------------------------------------------------

/// Shared test context with DI-resolved providers.
///
/// Resolves embedding and vector store providers through the same linkme registry
/// as production code. Process-wide shared to avoid re-loading ONNX models per test.
pub struct SharedTestContext {
    /// DI-resolved embedding provider.
    embedding: Arc<dyn EmbeddingProvider>,
    /// DI-resolved vector store provider.
    vector_store: Arc<dyn VectorStoreProvider>,
}

impl SharedTestContext {
    /// Get the DI-resolved embedding provider.
    #[must_use]
    pub fn embedding_provider(&self) -> Arc<dyn EmbeddingProvider> {
        Arc::clone(&self.embedding)
    }

    /// Get the DI-resolved vector store provider.
    #[must_use]
    pub fn vector_store_provider(&self) -> Arc<dyn VectorStoreProvider> {
        Arc::clone(&self.vector_store)
    }
}

fn create_shared_test_context() -> Result<SharedTestContext, String> {
    // Create a persistent multi-thread runtime for provider actor tasks.
    // FastEmbed and EdgeVec use `tokio::spawn` for actor loops that must outlive
    // individual `#[tokio::test]` runtimes (each test creates/drops its own runtime).
    // Intentionally leaked because SharedTestContext is process-wide via OnceLock.
    let persistent_rt = Box::leak(Box::new(
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|e| format!("persistent runtime build failed: {e}"))?,
    ));
    // Enter the persistent runtime so tokio::spawn calls (inside provider constructors)
    // target it instead of the calling test's short-lived runtime.
    let _guard = persistent_rt.enter();

    let cache_dir = shared_fastembed_test_cache_dir();

    // Resolve providers through domain registry (pure CA/DI/Linkme).
    // Errors are propagated verbatim — never swallowed — so CI shows the real cause
    // (model load, runtime nesting, cache miss) instead of a generic "init failed".
    let embedding_config = EmbeddingProviderConfig::new("fastembed")
        .with_cache_dir(cache_dir)
        .with_dimensions(384);
    let embedding = resolve_embedding_provider(&embedding_config)
        .map_err(|e| format!("resolve fastembed embedding provider failed: {e}"))?;

    let vs_config = VectorStoreProviderConfig::new("edgevec")
        .with_dimensions(384)
        .with_collection(mcb_utils::constants::DEFAULT_NAMESPACE);
    let vector_store = resolve_vector_store_provider(&vs_config)
        .map_err(|e| format!("resolve edgevec vector store provider failed: {e}"))?;

    Ok(SharedTestContext {
        embedding,
        vector_store,
    })
}

/// Process-wide shared test context. Builds once via linkme registry resolution.
///
/// # Errors
///
/// Returns the underlying provider-resolution error if the shared context could
/// not be built (propagated verbatim — no hidden failures).
pub fn shared_app_context() -> Result<&'static SharedTestContext, String> {
    static CTX: std::sync::OnceLock<Result<SharedTestContext, String>> = std::sync::OnceLock::new();
    CTX.get_or_init(create_shared_test_context)
        .as_ref()
        .map_err(Clone::clone)
}

// ---------------------------------------------------------------------------
// create_test_mcb_state — delegates to domain_services
// ---------------------------------------------------------------------------

/// Create an [`McbState`] with an isolated database via pure registry DI.
///
/// Thin wrapper around [`create_real_domain_services`](super::domain_services::create_real_domain_services).
/// Returns `Option` — `None` means a provider is unavailable and the test should skip.
pub async fn create_test_mcb_state() -> Option<(McbState, TempDir)> {
    super::domain_services::create_real_domain_services().await
}

// ---------------------------------------------------------------------------
// create_test_mcp_server
// ---------------------------------------------------------------------------

/// Create an MCP server with default local providers and an isolated DB.
///
/// Builds state via pure registry DI: resolve providers through `mcb_domain::registry::*`,
/// build [`ServiceResolutionContext`], then [`build_mcp_server_bootstrap`].
/// Each call gets its own [`TempDir`] and database.
///
/// Returns `(server, temp_dir)` — keep `temp_dir` alive for the test.
///
/// AI Hub repository registry confined to an empty home (ADR-060).
///
/// Resolved through the domain registry like production, but its managed
/// roots are those of a fresh empty directory, so a test never reaches the
/// host's `ai-hub` executable or writes the operator's registry.
///
/// # Errors
///
/// Returns an error if the temporary home or the provider cannot be created.
pub fn isolated_repository_registry()
-> mcb_domain::error::Result<Arc<dyn RepositoryRegistryProvider>> {
    let home = tempfile::tempdir()?;
    resolve_repository_registry_provider(
        &RepositoryRegistryProviderConfig::new(
            mcb_utils::constants::DEFAULT_REPOSITORY_REGISTRY_PROVIDER,
        )
        .with_home(home.path().to_string_lossy()),
    )
}

/// # Errors
///
/// Returns an error if the resolution context or MCP bootstrap could not be built.
pub async fn create_test_mcp_server() -> Result<(McpServer, TempDir), Box<dyn std::error::Error>> {
    let temp_dir = tempfile::tempdir()?;
    let db_path = temp_dir.path().join("test.db");

    // Resolve all providers through domain registry
    let db_config = DatabaseProviderConfig::new("sqlite").with_path(db_path);
    let db = resolve_database_provider(&db_config).await?;

    let event_bus = resolve_event_bus_provider(&EventBusProviderConfig::new("inprocess"))?;

    let embedding_provider = create_test_embedding_provider(384);

    let vs_config = VectorStoreProviderConfig::new("edgevec")
        .with_dimensions(384)
        .with_collection(mcb_utils::constants::DEFAULT_NAMESPACE);
    let vector_store_provider = resolve_vector_store_provider(&vs_config)?;

    let hybrid_search = resolve_hybrid_search_provider(&HybridSearchProviderConfig::new(
        mcb_utils::constants::DEFAULT_HYBRID_SEARCH_PROVIDER,
    ))?;

    // Real AppConfig loaded via CA/DI (ConfigProvider → load_config() → downcast)
    let config_provider = mcb_domain::registry::config::resolve_config_provider(
        &mcb_domain::registry::config::ConfigProviderConfig::new(
            mcb_utils::constants::DEFAULT_CONFIG_PROVIDER,
        ),
    )?;
    let app_config = *config_provider
        .load_config()?
        .downcast::<mcb_infrastructure::config::app::AppConfig>()
        .map_err(|_| {
            mcb_domain::error::Error::internal("ConfigProvider returned unexpected type")
        })?;

    let resolution_ctx = ServiceResolutionContext {
        db: Arc::clone(&db),
        config: Arc::new(app_config),
        event_bus,
        embedding_provider: Arc::clone(&embedding_provider),
        vector_store_provider: Arc::clone(&vector_store_provider),
    };

    let bootstrap = build_mcp_server_bootstrap(
        &resolution_ctx,
        db,
        McpBootstrapProviders {
            embedding: embedding_provider,
            vector_store: vector_store_provider,
            hybrid_search,
            execution_flow: ExecutionFlow::ServerHybrid,
            repository_registry: isolated_repository_registry()?,
        },
    )
    .await?;
    let server = Arc::unwrap_or_clone(bootstrap.mcp_server);

    Ok((server, temp_dir))
}

/// Process-wide shared [`McbState`] for unit tests. Builds once via
/// [`create_real_domain_services`](super::domain_services::create_real_domain_services).
#[must_use]
pub fn try_shared_mcb_state() -> Option<&'static McbState> {
    static STATE: std::sync::OnceLock<Option<(McbState, Box<TempDir>)>> =
        std::sync::OnceLock::new();
    STATE.get_or_init(|| {
        // Spawn a separate thread so the new runtime doesn't conflict with an
        // existing #[tokio::test] runtime on the calling thread.
        std::thread::spawn(|| {
            let rt = tokio::runtime::Runtime::new().ok()?;
            rt.block_on(async { super::domain_services::create_real_domain_services().await })
        })
        .join()
        .ok()?
        .map(|(s, t)| (s, Box::new(t)))
    });
    STATE.get().and_then(|o| o.as_ref()).map(|(s, _)| s as &_)
}

/// Returns the shared `McbState`, or an error if initialization failed.
///
/// # Errors
///
/// Returns an error if the shared state was not initialized.
pub fn shared_mcb_state() -> Result<&'static McbState, &'static str> {
    try_shared_mcb_state().ok_or("shared McbState init failed")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Smoke test so fixture helpers are not reported as dead code in the unit test target.
    #[test]
    fn test_fixture_helpers_used_in_unit_target() {
        let (_temp, path) = create_temp_codebase();
        assert!(path.join("lib.rs").exists());
        let r = create_test_indexing_result(2, 10, 0);
        assert_eq!(r.files_processed, 2);
        assert!(!TEST_SESSION_ID.is_empty());
        assert!(!TEST_REPO_NAME.is_empty());
        assert!(!TEST_ORG_ID.is_empty());
    }
}
