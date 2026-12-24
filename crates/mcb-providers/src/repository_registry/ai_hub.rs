//! AI Hub repository registry adapter (ADR-060).
//!
//! Calls the two public AI Hub verbs of ADR-0054 F2b and parses their typed
//! JSON reports. The registry file is never read: AI Hub is its only reader
//! and writer.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use serde::Deserialize;
use tokio::process::Command;

use mcb_domain::error::{Error, Result};
use mcb_domain::ports::{
    RegisteredRepository, RepositoryRegistryProvider, RepositoryRegistrySnapshot,
};
use mcb_utils::constants::vcs::{
    AI_HUB_COMMAND, AI_HUB_COMMAND_TIMEOUT, AI_HUB_MANAGED_DATA_ROOT, AI_HUB_MANAGED_HOME_ROOTS,
    XDG_DATA_HOME_DEFAULT,
};

/// Entry fields of the AI Hub `RepositoryEntry` schema mcb reads; the other
/// fields of the entry are ignored.
#[derive(Debug, Deserialize)]
struct EntryReport {
    canonical_remote: Option<String>,
    #[serde(default)]
    mirror_remotes: Vec<String>,
}

/// The `projects` mapping shared by `RepositoriesShowReport` and
/// `RepositoriesApplyReport`.
#[derive(Debug, Deserialize)]
struct ProjectsReport {
    projects: BTreeMap<String, EntryReport>,
}

/// Repository registry served by the installed AI Hub executable.
pub struct AiHubRepositoryRegistry {
    executable: Option<PathBuf>,
}

impl AiHubRepositoryRegistry {
    /// Adapter over the AI Hub executable found under the managed roots of
    /// this process's home and XDG data home.
    #[must_use]
    pub fn from_environment() -> Self {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let data_home = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
        Self::under_managed_roots(&managed_roots(home.as_deref(), data_home.as_deref()))
    }

    /// Adapter over the first executable AI Hub file under `roots`.
    #[must_use]
    pub fn under_managed_roots(roots: &[PathBuf]) -> Self {
        Self {
            executable: roots
                .iter()
                .map(|root| root.join(AI_HUB_COMMAND))
                .find(|candidate| is_executable(candidate)),
        }
    }

    async fn run(&self, args: &[&OsStr]) -> Result<RepositoryRegistrySnapshot> {
        let executable = self.executable.as_deref().ok_or_else(|| {
            Error::not_found(format!(
                "{AI_HUB_COMMAND} executable under the AI Hub managed roots"
            ))
        })?;
        // Why kill_on_drop: when the deadline elapses the output future is
        // dropped, and the child must not outlive it.
        let running = Command::new(executable)
            .args(args)
            .kill_on_drop(true)
            .output();
        let output = tokio::time::timeout(AI_HUB_COMMAND_TIMEOUT, running)
            .await
            .map_err(|_| {
                Error::infrastructure(format!(
                    "{} did not answer within {}s and was stopped",
                    executable.display(),
                    AI_HUB_COMMAND_TIMEOUT.as_secs(),
                ))
            })?
            .map_err(|error| {
                Error::infrastructure_with_source(
                    format!("{} could not be started", executable.display()),
                    error,
                )
            })?;
        if !output.status.success() {
            return Err(Error::infrastructure(format!(
                "{} {} exited with {}: {}",
                executable.display(),
                args.iter()
                    .map(|arg| arg.to_string_lossy())
                    .collect::<Vec<_>>()
                    .join(" "),
                output.status,
                String::from_utf8_lossy(&output.stderr).trim(),
            )));
        }
        let report: ProjectsReport = serde_json::from_slice(&output.stdout)?;
        Ok(RepositoryRegistrySnapshot {
            projects: report
                .projects
                .into_iter()
                .map(|(project_id, entry)| {
                    (
                        project_id,
                        RegisteredRepository {
                            canonical_remote: entry.canonical_remote,
                            mirror_remotes: entry.mirror_remotes,
                        },
                    )
                })
                .collect(),
        })
    }
}

#[async_trait]
impl RepositoryRegistryProvider for AiHubRepositoryRegistry {
    fn is_available(&self) -> bool {
        self.executable.is_some()
    }

    async fn show(&self, project_id: Option<&str>) -> Result<RepositoryRegistrySnapshot> {
        let mut args = vec![OsStr::new("repositories"), OsStr::new("show")];
        if let Some(project_id) = project_id {
            args.extend([OsStr::new("--project"), OsStr::new(project_id)]);
        }
        args.push(OsStr::new("--as-json"));
        self.run(&args).await
    }

    async fn register(&self, checkout: &Path) -> Result<RepositoryRegistrySnapshot> {
        self.run(&[
            OsStr::new("repositories"),
            OsStr::new("detect"),
            OsStr::new("--apply"),
            OsStr::new("--path"),
            checkout.as_os_str(),
            OsStr::new("--as-json"),
        ])
        .await
    }

    fn provider_name(&self) -> &str {
        AI_HUB_COMMAND
    }
}

/// AI Hub managed roots for a home and an optional XDG data home, in lookup
/// order. Without a home only an explicit XDG data home contributes.
#[must_use]
pub fn managed_roots(home: Option<&Path>, data_home: Option<&Path>) -> Vec<PathBuf> {
    let data_home = data_home
        .map(Path::to_path_buf)
        .or_else(|| home.map(|home| home.join(XDG_DATA_HOME_DEFAULT)));
    home.into_iter()
        .flat_map(|home| AI_HUB_MANAGED_HOME_ROOTS.iter().map(|root| home.join(root)))
        .chain(data_home.map(|data| data.join(AI_HUB_MANAGED_DATA_ROOT)))
        .collect()
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}

mcb_domain::register_repository_registry_provider!(
    mcb_utils::constants::DEFAULT_REPOSITORY_REGISTRY_PROVIDER,
    "AI Hub repository registry through its public CLI",
    |config| Ok(std::sync::Arc::new(match config.home.as_deref() {
        // Why no XDG_DATA_HOME here: an explicit home must isolate the lookup
        // completely from the process environment.
        Some(home) => AiHubRepositoryRegistry::under_managed_roots(&managed_roots(
            Some(Path::new(home)),
            None,
        )),
        None => AiHubRepositoryRegistry::from_environment(),
    }))
);
