//!
//! **Documentation**: [docs/modules/domain.md](../../../../docs/modules/domain.md#value-objects)
//!
//! Domain Value Objects
//!
//! Immutable value objects that represent concepts in the domain
//! without identity. Value objects are defined by their attributes
//! and can be compared for equality.
//!
//! ## Value Objects
//!
//! | Value Object | Description |
//! | -------------- | ------------- |
//! | [`Embedding`] | Vector representation of text for semantic search |
//! | [`SearchResult`] | Ranked result from semantic search operation |
//! | [`Language`] | Programming language identifier |
//! | [`OperationType`] | Operation type for metrics and rate limiting |
//! | [`CollectionInfo`] | Metadata about an indexed collection |
//! | [`FileInfo`] | Metadata about an indexed file |

/// Browse-related value objects for code navigation
pub mod browse;
/// Configuration value objects
pub mod config;
/// Semantic embedding value objects
pub mod embedding;
pub mod ids;
/// Organization tenant context
pub mod org_context;
/// Project identity auto-resolved from git repository
pub mod project_context;
/// Project configuration overrides
pub mod project_settings;
/// Search-related value objects
pub mod search;
/// Source coordinates shared by parsers and semantic extractors.
pub mod source;
/// Type definitions for dynamic domain concepts
pub mod types;

// Re-export commonly used value objects
pub use browse::{
    CollectionInfo, FileInfo, FileNode, FileTreeNode, HighlightCategory, HighlightSpan,
    HighlightedCode,
};
pub use config::{CacheConfig, EmbeddingConfig, VectorStoreConfig};
pub use embedding::Embedding;
pub use ids::*;
pub use org_context::OrgContext;
pub use project_context::ProjectContext;
pub use project_settings::{
    ProjectEmbeddingConfig, ProjectProvidersSettings, ProjectSettings, ProjectVectorStoreConfig,
};
pub use search::SearchResult;
pub use source::{Position, Span};
pub use types::{Language, OperationType, SupportedLanguage};
