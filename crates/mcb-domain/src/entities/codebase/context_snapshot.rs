//! A context generation bound to one immutable code graph.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use serde_with::serde_as;

use super::CodeGraph;
use crate::entities::WorkflowState;
use crate::value_objects::{ContextId, ObservationId, ProjectId, WorktreeId};
use crate::{Error, Result};

/// Freshness at capture time.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ContextFreshness {
    /// Recently updated.
    Fresh,
    /// Within the tolerated age.
    Acceptable,
    /// Older than the tolerated age.
    Stale,
    /// Local changes or missing updates may invalidate the context.
    StaleWithRisk,
}

/// Boundary requested by the caller, independent of the supplied graph.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopeFilter {
    /// Expected project.
    pub project_id: ProjectId,
    /// Expected worktree within the project.
    pub worktree_id: WorktreeId,
    /// Visible portion of this worktree.
    pub selection: ScopeSelection,
}

/// Portion of the owning project visible in this context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScopeSelection {
    /// The entire project.
    Project,
    /// One crate.
    Crate(PathBuf),
    /// One module.
    Module(PathBuf),
    /// One file.
    File(PathBuf),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct VcsSnapshot {
    commit_hash: String,
}

#[serde_as]
#[derive(Debug, Clone, Serialize, Deserialize)]
struct SnapshotData {
    id: ContextId,
    project_id: ProjectId,
    worktree_id: WorktreeId,
    timestamp: SystemTime,
    workflow_state: WorkflowState,
    freshness: ContextFreshness,
    #[serde_as(as = "Arc<_>")]
    graph: Arc<CodeGraph>,
    memory_state: Vec<ObservationId>,
    vcs_state: VcsSnapshot,
    scope: ScopeFilter,
    version: u64,
}

/// A read-only capture. Cloning shares the immutable graph.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "SnapshotData")]
pub struct ContextSnapshot(SnapshotData);

impl ContextSnapshot {
    /// Bind a workflow and its observations to a particular graph generation.
    ///
    /// # Errors
    /// Rejects a missing commit or an invalid or unencodable scope.
    pub fn capture(
        graph: Arc<CodeGraph>,
        workflow_state: WorkflowState,
        freshness: ContextFreshness,
        memory_state: Vec<ObservationId>,
        commit_hash: String,
        scope: ScopeFilter,
        version: u64,
    ) -> Result<Self> {
        Ok(Self(SnapshotData {
            id: Self::identity(&graph, &commit_hash, &scope, version)?,
            project_id: scope.project_id,
            worktree_id: scope.worktree_id,
            timestamp: graph.origin().timestamp,
            workflow_state,
            freshness,
            graph,
            memory_state,
            vcs_state: VcsSnapshot { commit_hash },
            scope,
            version,
        }))
    }

    fn identity(
        graph: &CodeGraph,
        commit: &str,
        scope: &ScopeFilter,
        version: u64,
    ) -> Result<ContextId> {
        if commit.trim().is_empty() {
            return Err(Error::invalid_argument("missing commit hash"));
        }
        let origin = graph.origin();
        if scope.project_id != origin.project_id || scope.worktree_id != origin.worktree_id {
            return Err(Error::invalid_argument("graph outside requested worktree"));
        }
        match &scope.selection {
            ScopeSelection::Project => {}
            ScopeSelection::Crate(path)
            | ScopeSelection::Module(path)
            | ScopeSelection::File(path) => {
                super::code_graph::validate_path(path)?;
                let single_file = matches!(&scope.selection, ScopeSelection::File(_));
                if !graph.files().all(|file| {
                    if single_file {
                        file == path.as_path()
                    } else {
                        file.starts_with(path)
                    }
                }) {
                    return Err(Error::invalid_argument("graph contains out-of-scope files"));
                }
            }
        }
        let key =
            serde_json::to_string(&(origin.revision, commit, &origin.file_hash, scope, version))?;
        Ok(ContextId::from_name(&key))
    }

    /// Identifier for this exact revision, scope and generation.
    #[must_use]
    pub fn id(&self) -> ContextId {
        self.0.id
    }

    /// Generation used for compare-and-swap updates.
    #[must_use]
    pub fn version(&self) -> u64 {
        self.0.version
    }

    /// Project validated against the graph and the requested scope.
    #[must_use]
    pub fn project_id(&self) -> ProjectId {
        self.0.project_id
    }

    /// Worktree validated against the graph and the requested scope.
    #[must_use]
    pub fn worktree_id(&self) -> WorktreeId {
        self.0.worktree_id
    }

    /// Borrow the validated scope before selecting a generation.
    #[must_use]
    pub fn scope(&self) -> &ScopeFilter {
        &self.0.scope
    }

    /// Borrow the immutable graph for this generation.
    #[must_use]
    pub fn graph(&self) -> &CodeGraph {
        &self.0.graph
    }
}

impl TryFrom<SnapshotData> for ContextSnapshot {
    type Error = Error;

    fn try_from(data: SnapshotData) -> Result<Self> {
        let graph = &data.graph;
        if data.project_id != data.scope.project_id
            || data.worktree_id != data.scope.worktree_id
            || data.timestamp != graph.origin().timestamp
            || data.id
                != Self::identity(
                    graph,
                    &data.vcs_state.commit_hash,
                    &data.scope,
                    data.version,
                )?
        {
            return Err(Error::invalid_argument(
                "snapshot and graph identity mismatch",
            ));
        }
        Ok(Self(data))
    }
}
