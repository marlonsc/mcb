//! Domain Port Interfaces
//!
//! **Documentation**: [`docs/modules/domain.md#port-interfaces-domain-boundaries`](../../../../docs/modules/domain.md#port-interfaces-domain-boundaries)
//!
//! Defines all boundary contracts between domain and external layers.
//! Ports are organized by their purpose and enable dependency injection
//! with clear separation of concerns.
//!
//! ## Architecture
//!
//! Ports define the contracts that external layers must implement.
//! This follows the Dependency Inversion Principle:
//! - High-level modules (domain) define interfaces
//! - Low-level modules (providers, infrastructure) implement them
//!
//! ## Organization
//!
//! - **admin** - Administrative interfaces for system management and monitoring
//! - **infrastructure/** - Infrastructure services (sync, snapshots, auth, events)
//! - **providers/** - External service provider ports (embeddings, vector stores, search)
//! - **repositories/** - Repository ports for data persistence
//! - **services** - Application service ports (validation, etc.)
//! - **validation** - Validation abstractions (Validator, Violation, Severity, etc.)

/// Administrative interfaces for system management and monitoring
pub mod admin;
/// Infrastructure service ports
pub mod infrastructure;
/// External service provider ports
pub mod providers;
/// Repository ports for data persistence
pub mod repositories;
/// Application service ports
pub mod services;
/// Validation abstractions (Validator, Violation, Severity, `LanguageId`, `ValidationConfig`)
pub mod validation;

// ============================================================================
// Canonical re-exports — the ONE import surface for all port traits/types.
// Consumers MUST use `use mcb_domain::ports::{...};` only.
// ============================================================================

// --- Admin ---
pub use admin::{
    AgentSessionStats, DailyCount, DashboardQueryPort, EmbeddingAdminInterface, IndexingOperation,
    IndexingOperationStatus, IndexingOperationsInterface, LanguageAdminInterface, MonthlyCount,
    ProviderInfo, ToolCallCount, ValidationOperation, ValidationOperationResult,
    ValidationOperationsInterface, ValidationStatus, ValidatorJobRunner, VectorStoreAdminInterface,
};

// --- Infrastructure ---
pub use infrastructure::{
    ConfigProvider, DependencyHealth, DependencyHealthCheck, DomainEventStream, EventBusProvider,
    ExtendedHealthResponse, GraphQLSchemaProvider, LifecycleManaged, LogLevel, MigrationProvider,
    OperationLogger, PortServiceState, ProviderContext, ProviderHealthStatus, ProviderRouter,
    SharedGraphQLSchemaProvider, SharedMigrationProvider, ShutdownCoordinator,
};

// --- Providers ---
pub use providers::{
    AnalysisFinding, CodeAnalyzer, CryptoProvider, EmbeddingProvider, EncryptedData,
    HttpClientConfig, HttpClientProvider, HybridSearchProvider, HybridSearchResult,
    LanguageChunkingProvider, MetricLabels, MetricsError, MetricsProvider, MetricsProviderExt,
    MetricsResult, ProjectDetector, ProviderConfigManagerInterface, RegisteredRepository,
    RepositoryRegistryProvider, RepositoryRegistrySnapshot, SemanticExtractorProvider, VcsProvider,
    VectorStoreAdmin, VectorStoreBrowser, VectorStoreProvider,
};

// --- Repositories ---
pub use repositories::{
    AgentAssignmentManager, AgentCheckpointRepository, AgentEventRepository, AgentRepository,
    AgentSessionQuery, AgentSessionRepository, ApiKeyInfo, ApiKeyRegistry, AuthRepositoryPort,
    CheckoutIdentity, FileHashRepository, FtsSearchResult, IndexRepository, IndexStats,
    IssueCommentRegistry, IssueEntityRepository, IssueLabelAssignmentManager, IssueLabelRegistry,
    IssueRegistry, MemoryRepository, OrgEntityRepository, OrgRegistry, PlanEntityRepository,
    PlanRegistry, PlanReviewRegistry, PlanVersionRegistry, ProjectCrudRepository,
    ProjectDecisionRepository, ProjectDependencyRepository, ProjectIssueRepository,
    ProjectKeyRepository, ProjectPhaseRepository, ProjectRekeyReport, ProjectRekeyRequest,
    ProjectRepository, TeamMemberManager, TeamRegistry, TimelineQuery, TransitionRepository,
    UnownedProjectKey, UserRegistry, UserWithApiKey, VcsBranchRegistry, VcsEntityRepository,
    VcsRepositoryRegistry, VcsWorktreeRegistry, WorkflowSessionRepository,
};

// --- Services ---
pub use services::{
    AgentSessionManager, AgentSessionServiceInterface, BatchIndexingServiceInterface, BrowseError,
    BrowseServiceInterface, CheckpointManager, ChunkingOptions, ChunkingOrchestratorInterface,
    ChunkingResult, CodeChunker, ComplexityReport, ContextServiceInterface,
    CreateSessionSummaryInput, DelegationTracker, ErrorPatternManager, FileHashService,
    FunctionComplexity, HighlightError, HighlightServiceInterface, IndexingResult,
    IndexingServiceInterface, IndexingStats, IndexingStatus, Job, JobCounts, JobId,
    JobManagerInterface, JobProgressUpdate, JobResult, JobStatus, JobType, MemorySearcher,
    MemoryServiceInterface, ObservationManager, ProjectDetectorService, RuleInfo, SearchFilters,
    SearchServiceInterface, SessionSummaryManager, StoreObservationInput, ValidationReport,
    ValidationServiceInterface, ViolationEntry,
};

// --- Validation abstractions ---
pub use validation::{
    CheckFn, LanguageId, NamedCheck, Severity, ValidationConfig, Validator, ValidatorError,
    ValidatorResult, Violation, ViolationCategory, run_checks,
};
