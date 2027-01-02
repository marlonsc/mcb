//! Semantic code extraction boundary.

use async_trait::async_trait;

use crate::entities::code::{Relationship, Symbol};
use crate::error::Result;
use crate::value_objects::SupportedLanguage;

/// Extract occurrences in source order. All spans refer to the supplied content.
#[async_trait]
pub trait SemanticExtractorProvider: Send + Sync {
    /// Return declared symbols with their identifier spans.
    ///
    /// # Errors
    /// Returns an error if the provider cannot analyze the source.
    async fn extract_symbols(
        &self,
        content: &str,
        language: SupportedLanguage,
    ) -> Result<Vec<Symbol>>;

    /// Return every relationship, including repeated calls on the same line.
    ///
    /// # Errors
    /// Returns an error if the provider cannot analyze the source.
    async fn extract_relationships(
        &self,
        content: &str,
        language: SupportedLanguage,
    ) -> Result<Vec<Relationship>>;
}
