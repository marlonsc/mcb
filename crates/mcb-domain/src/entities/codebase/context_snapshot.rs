//! A context generation bound to one immutable code graph.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use serde::{Deserialize, Deserializer, Serialize};
use serde_with::serde_as;

use super::code_graph::validate_path;
use super::{CodeGraph, FileSnapshot, GraphRevision};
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

impl ScopeSelection {
    fn contains(&self, path: &Path) -> bool {
        match self {
            Self::Project => true,
            Self::File(target) => path == target,
            Self::Crate(root) | Self::Module(root) => path.starts_with(root),
        }
    }

    fn validate(&self) -> Result<()> {
        match self {
            Self::Project => Ok(()),
            Self::Crate(path) | Self::Module(path) | Self::File(path) => validate_path(path),
        }
    }
}

/// Independent evidence supplied by the authorized storage adapter.
/// The adapter verifies the revision digest and resolves links before use.
#[derive(Debug, Clone, Copy)]
pub struct SnapshotSource<'a> {
    /// Revision retrieved from the authorized partition.
    pub origin: &'a GraphRevision,
    /// Selection authorized for this request.
    pub scope: &'a ScopeFilter,
    /// Borrowed codebase manifest, including files with no declarations.
    pub files: &'a HashMap<String, FileSnapshot>,
}

impl SnapshotSource<'_> {
    fn validate(self, graph: &CodeGraph) -> Result<()> {
        if self.origin != graph.origin()
            || self.scope.project_id != self.origin.project_id
            || self.scope.worktree_id != self.origin.worktree_id
        {
            return Err(Error::invalid_argument("graph outside authorized revision"));
        }
        let selection = &self.scope.selection;
        selection.validate()?;
        let mut represented = matches!(selection, ScopeSelection::Project);
        for (key, file) in self.files {
            let path = Path::new(key);
            validate_path(path)?;
            if key != &file.path {
                return Err(Error::invalid_argument("invalid manifest entry"));
            }
            represented |= selection.contains(path);
        }
        if !represented {
            return Err(Error::invalid_argument("missing scope evidence"));
        }
        for (path, span) in graph.source_spans() {
            let file = path
                .to_str()
                .filter(|_| selection.contains(path))
                .and_then(|key| self.files.get(key))
                .ok_or_else(|| Error::invalid_argument("graph file outside manifest scope"))?;
            if span.end.byte_offset as u64 > file.size {
                return Err(Error::invalid_argument(format!(
                    "source span exceeds the captured size of {path:?}"
                )));
            }
        }
        Ok(())
    }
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
#[derive(Debug, Clone, Serialize)]
pub struct ContextSnapshot(SnapshotData);

/// Metadata supplied for one capture of an immutable graph revision.
#[derive(Debug, Clone, Copy)]
pub struct SnapshotCapture {
    /// When the workflow and its observations were captured.
    pub timestamp: SystemTime,
    /// Generation used for compare-and-swap updates.
    pub version: u64,
}

impl ContextSnapshot {
    /// Bind a workflow and its observations to a particular graph generation.
    ///
    /// # Errors
    /// Rejects a capture before the graph revision, a missing commit, or an
    /// invalid or unencodable scope.
    pub fn capture(
        graph: Arc<CodeGraph>,
        workflow_state: WorkflowState,
        freshness: ContextFreshness,
        memory_state: Vec<ObservationId>,
        commit_hash: String,
        source: SnapshotSource<'_>,
        capture: SnapshotCapture,
    ) -> Result<Self> {
        let scope = source.scope;
        source.validate(&graph)?;
        Ok(Self(SnapshotData {
            id: Self::identity(&graph, &commit_hash, scope, capture)?,
            project_id: scope.project_id,
            worktree_id: scope.worktree_id,
            timestamp: capture.timestamp,
            workflow_state,
            freshness,
            graph,
            memory_state,
            vcs_state: VcsSnapshot { commit_hash },
            scope: scope.clone(),
            version: capture.version,
        }))
    }

    fn identity(
        graph: &CodeGraph,
        commit: &str,
        scope: &ScopeFilter,
        capture: SnapshotCapture,
    ) -> Result<ContextId> {
        if commit.trim().is_empty() {
            return Err(Error::invalid_argument("missing commit hash"));
        }
        let origin = graph.origin();
        if capture.timestamp < origin.timestamp {
            return Err(Error::invalid_argument(
                "snapshot capture precedes graph revision",
            ));
        }
        let key = serde_json::to_string(&(
            origin.revision,
            commit,
            &origin.file_hash,
            scope,
            capture.version,
            capture.timestamp,
        ))?;
        Ok(ContextId::from_name(&key))
    }

    /// Identifier for this exact revision, scope and generation.
    #[must_use]
    pub fn id(&self) -> ContextId {
        self.0.id
    }

    /// Capture time used for freshness and timeline ordering.
    #[must_use]
    pub fn timestamp(&self) -> SystemTime {
        self.0.timestamp
    }

    /// Commit at capture time, before applying local content changes.
    #[must_use]
    pub fn commit_hash(&self) -> &str {
        &self.0.vcs_state.commit_hash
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

    /// Restore a capture only against an independently authorized manifest.
    ///
    /// # Errors
    /// Rejects malformed data and any mismatch with the supplied evidence.
    pub fn restore<'de, D: Deserializer<'de>>(
        input: D,
        source: SnapshotSource<'_>,
    ) -> std::result::Result<Self, D::Error> {
        use serde::de::Error as _;

        let data = SnapshotData::deserialize(input)?;
        let graph = &data.graph;
        data.scope.selection.validate().map_err(D::Error::custom)?;
        source.validate(graph).map_err(D::Error::custom)?;
        if &data.scope != source.scope
            || data.project_id != data.scope.project_id
            || data.worktree_id != data.scope.worktree_id
            || data.id
                != Self::identity(
                    graph,
                    &data.vcs_state.commit_hash,
                    &data.scope,
                    SnapshotCapture {
                        timestamp: data.timestamp,
                        version: data.version,
                    },
                )
                .map_err(D::Error::custom)?
        {
            return Err(D::Error::custom("snapshot and graph identity mismatch"));
        }
        Ok(Self(data))
    }
}
