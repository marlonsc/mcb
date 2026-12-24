//! Repository registry provider port (ADR-060).
//!
//! The host repository registry is owned by AI Hub. mcb reads it and asks for
//! a checkout to be registered only through this port; the adapter talks to
//! the owner's public interface and never reads the registry file.

use std::collections::BTreeMap;
use std::path::Path;

use async_trait::async_trait;
use mcb_utils::utils::vcs_context::parse_org_and_project_from_remote_url;

use crate::error::Result;

/// One repository the registry holds, with the stable fields mcb reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegisteredRepository {
    /// Declared canonical Git origin.
    pub canonical_remote: Option<String>,
    /// Mirror origins belonging to the same repository.
    pub mirror_remotes: Vec<String>,
}

impl RegisteredRepository {
    /// Every origin that identifies this repository.
    pub fn remotes(&self) -> impl Iterator<Item = &str> {
        self.canonical_remote
            .iter()
            .chain(self.mirror_remotes.iter())
            .map(String::as_str)
    }
}

/// Registry entries keyed by the registry's project id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RepositoryRegistrySnapshot {
    /// Registry entries keyed by project id.
    pub projects: BTreeMap<String, RegisteredRepository>,
}

impl RepositoryRegistrySnapshot {
    /// Project id of the entry one of whose origins names the same
    /// `owner/repo` as `remote`, compared without case.
    ///
    /// Why `owner/repo`: the same repository is reached through SSH, HTTPS
    /// and SSH-config host aliases, so the host part never identifies it.
    #[must_use]
    pub fn project_for_remote(&self, remote: &str) -> Option<&str> {
        let wanted = identity(remote)?;
        self.projects.iter().find_map(|(project_id, entry)| {
            entry
                .remotes()
                .filter_map(identity)
                .any(|candidate| candidate == wanted)
                .then_some(project_id.as_str())
        })
    }
}

/// `owner/repo` of a Git remote from the shared parser, lowercased because
/// forges compare repository paths without case.
fn identity(remote: &str) -> Option<String> {
    parse_org_and_project_from_remote_url(remote)
        .map(|(owner, repo)| format!("{owner}/{repo}").to_ascii_lowercase())
}

/// Read and register repositories through the registry owner.
#[async_trait]
pub trait RepositoryRegistryProvider: Send + Sync {
    /// Whether the registry owner is installed on this host.
    fn is_available(&self) -> bool;

    /// Read the registry, optionally one project only.
    async fn show(&self, project_id: Option<&str>) -> Result<RepositoryRegistrySnapshot>;

    /// Register one checkout and return the entry the registry now holds.
    async fn register(&self, checkout: &Path) -> Result<RepositoryRegistrySnapshot>;

    /// Get the unique name of this provider implementation.
    fn provider_name(&self) -> &str;
}
