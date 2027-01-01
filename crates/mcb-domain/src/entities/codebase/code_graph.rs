//! Immutable directed multigraph for one worktree revision.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::visit::EdgeRef;
use serde::{Deserialize, Serialize, Serializer};

use crate::entities::code::{RelationshipKind, Symbol};
use crate::value_objects::{GraphId, NodeId, ProjectId, Span, WorktreeId};
use crate::{Error, Result};

/// A declaration bound to its source file.
#[derive(Debug, Serialize, Deserialize)]
pub struct CodeNode {
    /// Stable identity assigned during resolution.
    pub id: NodeId,
    /// Project-relative source path.
    pub file: PathBuf,
    /// Declaration name.
    pub name: String,
    /// Declaration kind and location.
    pub symbol: Symbol,
}

/// Zero-based occurrence ordinal, meaningful only within one graph revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EdgeId(usize);

impl EdgeId {
    /// Position in the persisted edge list for this revision.
    #[must_use]
    pub fn ordinal(self) -> usize {
        self.0
    }
}

/// One resolved occurrence, including its use site.
#[derive(Debug, Serialize, Deserialize)]
pub struct CodeEdge {
    /// Directional semantics supplied by the extractor.
    pub kind: RelationshipKind,
    /// Project-relative source path.
    pub file: PathBuf,
    /// Target reference within the source file.
    pub span: Span,
}

/// Which endpoint of an occurrence is known.
#[derive(Debug, Clone, Copy)]
pub enum Direction {
    /// Find occurrences targeting this declaration.
    Incoming,
    /// Find occurrences originating at this declaration.
    Outgoing,
}

/// Provenance shared by all nodes and occurrences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphRevision {
    /// Immutable revision identifier.
    pub revision: GraphId,
    /// Owning project.
    pub project_id: ProjectId,
    /// Worktree where the inputs were read.
    pub worktree_id: WorktreeId,
    /// Capture time.
    pub timestamp: SystemTime,
    /// Content digest including local changes.
    pub file_hash: String,
}

/// Portable graph records. Borrowed weights avoid cloning the graph on export.
#[derive(Debug, Serialize, Deserialize)]
pub struct GraphData<N = CodeNode, E = CodeEdge> {
    /// Identity and content of the captured worktree.
    #[serde(flatten)]
    pub origin: GraphRevision,
    /// Declarations in discovery order.
    pub nodes: Vec<N>,
    /// Directed occurrences in insertion order. Each position defines its edge ID.
    pub edges: Vec<(NodeId, NodeId, E)>,
}

/// Validated graph with a revision-local lookup index.
#[derive(Debug, Deserialize)]
#[serde(try_from = "GraphData")]
pub struct CodeGraph {
    origin: GraphRevision,
    graph: DiGraph<CodeNode, CodeEdge>,
    index: HashMap<NodeId, NodeIndex>,
}

impl CodeGraph {
    /// Borrow the immutable revision and its capture metadata.
    #[must_use]
    pub fn origin(&self) -> &GraphRevision {
        &self.origin
    }

    pub(super) fn source_spans(&self) -> impl Iterator<Item = (&Path, Span)> {
        let declarations = self
            .graph
            .node_weights()
            .map(|node| (node.file.as_path(), node.symbol.span));
        let occurrences = self
            .graph
            .edge_weights()
            .map(|edge| (edge.file.as_path(), edge.span));
        declarations.chain(occurrences)
    }

    fn position(&self, id: NodeId) -> Result<NodeIndex> {
        self.index
            .get(&id)
            .copied()
            .ok_or_else(|| Error::not_found(format!("graph node {id}")))
    }

    /// Return each occurrence's revision-local ID, opposite endpoint and use site.
    ///
    /// # Errors
    /// Returns an error for a node outside this revision.
    pub fn occurrences(
        &self,
        id: NodeId,
        direction: Direction,
    ) -> Result<impl Iterator<Item = (EdgeId, NodeId, &CodeEdge)>> {
        let traversal = match direction {
            Direction::Incoming => petgraph::Incoming,
            Direction::Outgoing => petgraph::Outgoing,
        };
        Ok(self
            .graph
            .edges_directed(self.position(id)?, traversal)
            .map(move |edge| {
                let other = match direction {
                    Direction::Incoming => edge.source(),
                    Direction::Outgoing => edge.target(),
                };
                // Edges are inserted in persisted order and never removed.
                let id = EdgeId(edge.id().index());
                (id, self.graph[other].id, edge.weight())
            }))
    }
}

pub(super) fn validate_path(path: &Path) -> Result<()> {
    // Repository paths use slash separators even when the host uses backslashes.
    let canonical = path.to_str().is_some_and(|raw| {
        !raw.contains(['\\', '\0'])
            && !matches!(raw.as_bytes(), [drive, b':', ..] if drive.is_ascii_alphabetic())
            && raw.split('/').all(|part| !matches!(part, "" | "." | ".."))
    });
    if !canonical {
        return Err(Error::invalid_argument(format!(
            "invalid project path {path:?}"
        )));
    }
    Ok(())
}

impl TryFrom<GraphData> for CodeGraph {
    type Error = Error;

    fn try_from(data: GraphData) -> Result<Self> {
        if data.origin.timestamp < SystemTime::UNIX_EPOCH {
            return Err(Error::invalid_argument(
                "graph timestamp predates Unix epoch",
            ));
        }
        if data.origin.file_hash.trim().is_empty()
            || data.origin.revision.inner().is_nil()
            || data.origin.project_id.inner().is_nil()
            || data.origin.worktree_id.inner().is_nil()
        {
            return Err(Error::invalid_argument("incomplete graph origin"));
        }
        let mut result = Self {
            origin: data.origin,
            graph: DiGraph::with_capacity(data.nodes.len(), data.edges.len()),
            index: HashMap::with_capacity(data.nodes.len()),
        };
        for node in data.nodes {
            validate_path(&node.file)?;
            node.symbol
                .span
                .validate()
                .map_err(Error::invalid_argument)?;
            let id = node.id;
            if id.inner().is_nil() || node.name.trim().is_empty() {
                return Err(Error::invalid_argument("missing declaration identity"));
            }
            if result
                .index
                .insert(id, result.graph.add_node(node))
                .is_some()
            {
                return Err(Error::invalid_argument(format!(
                    "duplicate graph node {id}"
                )));
            }
        }
        for (from, to, edge) in data.edges {
            edge.span.validate().map_err(Error::invalid_argument)?;
            let source = result.position(from)?;
            let target = result.position(to)?;
            if edge.file.as_os_str() != result.graph[source].file.as_os_str() {
                return Err(Error::invalid_argument("occurrence outside source file"));
            }
            result.graph.add_edge(source, target, edge);
        }
        Ok(result)
    }
}

impl Serialize for CodeGraph {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        GraphData {
            origin: self.origin().clone(),
            nodes: self.graph.node_weights().collect(),
            edges: self
                .graph
                .edge_references()
                .map(|edge| {
                    let from = self.graph[edge.source()].id;
                    let to = self.graph[edge.target()].id;
                    (from, to, edge.weight())
                })
                .collect(),
        }
        .serialize(serializer)
    }
}
