# Documentation

<!-- TOC START -->

- [Context](#context)
- [Decision](#decision)
  - [1. Graph Structure: Multi-Graph with Multiple Edge Types](#1-graph-structure-multi-graph-with-multiple-edge-types)
  - [2. Extraction Strategy: tree-sitter-graph + Manual Walks](#2-extraction-strategy-tree-sitter-graph-manual-walks)
  - [2.5. SemanticExtractorProvider Port Trait](#25-semanticextractorprovider-port-trait)
  - [3. Storage and Persistence](#3-storage-and-persistence)
  - [4. Traversal API: Graph-Aware Context Reasoning](#4-traversal-api-graph-aware-context-reasoning)
- [Integration with ADR-041, ADR-043, & ADR-044](#integration-with-adr-041-adr-043-adr-044)
- [Incremental Updates (Optimization)](#incremental-updates-optimization)
- [Testing](#testing)
  - [Success Criteria](#success-criteria)
- [Architecture Corrections](#architecture-corrections)
  - [Correction 1: SemanticExtractorProvider Port Trait (2026-02-06)](#correction-1-semanticextractorprovider-port-trait-2026-02-06)

<!-- TOC END -->

<!-- markdownlint-disable MD013 MD024 MD025 MD030 MD040 MD003 MD022 MD031 MD032 MD036 MD041 MD060 -->

---

adr: 42 title: Knowledge Graph for Code Context and Relationships status: PROPOSED
created: updated: 2026-02-05 related: [] supersedes: [] superseded_by: []
implementation_status: "Historical snapshot; see bd for live work"

---

<!-- markdownlint-disable MD013 MD024 MD025 MD060 -->

# ADR-042: Knowledge Graph for Code Context and Relationships

**Status**: Proposed **Date**: 2026-02-05 **Deciders**: MCB Architecture Team
**Related**: ADR-041 (Context System), ADR-043 (Search) **Successor**: ADR-043 (Hybrid
Search uses this graph)

## Context

ADR-041 defines a 5-layer context system. Layer 3 is the **Knowledge Graph** that models
code structure, relationships, and dependencies. This ADR specifies:

> **v0.3.0 Migration Note:** This ADR describes v0.4.0-v0.5.0 future work. The current
> v0.3.0 architecture uses 4 layers (domain → providers → infrastructure → server).

1. What relationships to represent
2. How to extract them efficiently (tree-sitter-graph)
3. How to store them (petgraph and SQLite)
4. How to query them (graph traversal for context reasoning)

## Decision

### 1. Graph Structure: Multi-Graph with Multiple Edge Types

The `mcb-domain` entity `CodeGraph` owns one directed multigraph per graph
revision. The graph stores each node once. Its index maps stable node IDs to
internal positions for expected O(1) lookup.

The proposed `SemanticExtractorProvider` returns `Relationship` values.
Use `Relationship.kind` directly for `CodeEdge.kind`. The proposal places
`RelationshipKind`, `Relationship` and `Symbol` in
`crates/mcb-domain/src/entities/code.rs`. Each occurrence records its
source file and the span of the target reference.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphRevision {
    pub revision: GraphId,
    pub project_id: ProjectId,
    pub worktree_id: WorktreeId,
    pub timestamp: SystemTime,
    pub file_hash: String,
}

pub struct CodeGraph {
    origin: GraphRevision,
    graph: DiGraph<CodeNode, CodeEdge>,
    index: HashMap<NodeId, NodeIndex>,
}

pub struct EdgeId(usize);

#[derive(Debug, Serialize, Deserialize)]
pub struct CodeNode {
    pub id: NodeId,
    pub file: PathBuf,
    pub name: String,
    pub symbol: Symbol,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CodeEdge {
    pub kind: RelationshipKind,
    pub file: PathBuf,
    pub span: Span,
}
```

Each `Calls` edge retains the source file and the callee reference's span
(`relationship.target.span`) at the call site. Two calls from A to B on the
same line produce parallel edges with distinct spans. Direct recursion produces
a self-loop, and mutual recursion forms a cycle. Other relationships can
connect the same nodes.

Only algorithms that require a DAG derive an acyclic view. For example, collapse
strongly connected components into single vertices for topological ordering.
Keep the original nodes and edges intact for traversal and cycle detection.

### 2. Extraction Strategy: tree-sitter-graph + Manual Walks

The proposed graph builder in `mcb-providers` consumes the injected extraction port
below. It resolves symbols by ID, indexes their nodes and adds one typed edge
per relationship. Never merge edges by endpoint pair.

Use Moka to cache extraction results by file hash within a language. Bind
project, worktree and source locations when building the graph. Identical
content in different files must retain distinct symbol identities.

### 2.5. SemanticExtractorProvider Port Trait

Under this proposal, the composition root would inject an implementation of
`mcb_domain::ports::SemanticExtractorProvider` into the graph builder.
Both async methods take source text and a `SupportedLanguage` and return the
domain `Result` (ADR-002, ADR-013).

- `extract_symbols` returns symbols with locations and metadata. The proposed
  Tree-sitter provider would walk the AST for functions, structs, variables
  and other definitions.
- `extract_relationships` returns individual relationships. Language-specific
  tree-sitter-graph rules and manual walks identify calls, imports, type
  references and data flows.

The AST path requires no ML inference. The port allows custom rules or a future
ML backend without changing the graph builder.

### 3. Storage and Persistence

Assign each immutable graph revision one UUID (`GraphId`) at creation.
`CodeGraph::origin()` exposes its `GraphRevision` by shared reference.
The proposed `SqliteGraphStore` in `mcb-providers` implements `GraphPersistence`.

```rust
#[derive(Serialize, Deserialize)]
pub struct GraphData<N = CodeNode, E = CodeEdge> {
    #[serde(flatten)]
    pub origin: GraphRevision,
    pub nodes: Vec<N>,
    pub edges: Vec<(NodeId, NodeId, E)>,
}
```

In `crates/mcb-domain/src/entities/codebase/code_graph.rs`, the proposed
`impl Serialize for CodeGraph` serializes a `GraphData` view that borrows
node and edge weights. Derive `Deserialize` with `#[serde(try_from = "GraphData")]`
so `TryFrom<GraphData>` validates the records and rebuilds the graph and index.
Snapshots and standalone graph records use this same conversion.

Within the [authorized partition](041-integrated-context-system-architecture.md#3-port-interfaces-mcb-domainports),
use `origin.revision` as the record key in SQLite's `code_graphs` table.
Serde writes the five `GraphRevision` fields once at the JSON root alongside
`nodes` and `edges`. There is no nested `origin` object. Persist every
`CodeNode` with its `id: NodeId` in discovery order, including isolated nodes.
Store each edge as `(from, to, edge)` in insertion order. Omit the runtime
graph and lookup index.

`file_hash` is the deterministic aggregate digest of the revision's source
manifest. Include each canonical worktree-relative path and its content
digest from `FileHashService`, ordered by path. Cover uncommitted changes
and files without declarations. A rename or content change affects the
aggregate. Extraction order does not.

For each save or archival operation, the adapter commits the revision and
its immutable source tree in one transaction. Bind the captured file bytes,
complete manifest and [link metadata required by ADR-041 §2](041-integrated-context-system-architecture.md#2-core-data-model)
to `origin.revision` outside `GraphData`. If any write fails, abort the
entire transaction.

The graph repository computes the digest over the exact immutable bytes
produced by its persisted graph codec. Store it under the revision key outside
the payload in the same transaction. The stored bytes cover the ordered
nodes and edges, including each parallel edge occurrence.

Store extraction coverage in that transaction and bind it to the revision,
authorized selection and full source manifest. Record each selected manifest
input's extraction disposition, including indexed inputs with no symbols and
unindexed inputs. Retain unresolved targets associated with their source inputs
for incremental re-extraction. Verify coverage in the authorized partition
before exposing a snapshot or serving traversal. Missing coverage evidence
cannot imply that all inputs were indexed.

On `load`, retrieve the record and its separate manifest within that same
partition. Reconstruct one `GraphRevision` from the flattened fields.
Before exposing the graph, require `revision` to match both the requested ID
and the row key, and `project_id` and `worktree_id` to match the authorized
snapshot. Verify the revision time against its saved provenance and the
separate snapshot capture time against
[ADR-041 §2](041-integrated-context-system-architecture.md#2-core-data-model).
Check `file_hash` against the captured source manifest digest. Before decoding
the graph records, recalculate the repository's digest over the exact stored
bytes that the restore operation will consume and compare it with the
independent digest for the authorized revision. For an embedded graph, verify
the graph codec bytes from the snapshot envelope before invoking snapshot
restore, as required by
[ADR-041 §2](041-integrated-context-system-architecture.md#2-core-data-model).
Verify each node and occurrence path
against that manifest and the [snapshot scope](041-integrated-context-system-architecture.md#2-core-data-model).
For archived reads, resolve links within that revision's tree and verify the
resolved path and captured bytes against the manifest before returning them.
Reject missing evidence or mismatches.

An `EdgeId` is the zero-based ordinal of an occurrence in the revision's
persisted edge list. Preserve insertion order on every round trip so identical
parallel edges, including two `Imports` between the same nodes, retain distinct
IDs without a second ID field in storage. Rebuild the index from the node
list before resolving edge endpoints. Reject duplicate node IDs and missing
endpoints. Preserve every directed edge, including cycles. Internal graph
positions never serve as public IDs. Edits create a new revision with its
own ordinals.

### 4. Traversal API: Graph-Aware Context Reasoning

Bind the `mcb-domain` port to one authorized
[context snapshot](041-integrated-context-system-architecture.md#2-core-data-model).
Resolve every `NodeId` within its project, worktree, scope and immutable graph
revision. Return [`graph.origin().revision`](#3-storage-and-persistence) on
every query. Reject unknown or out-of-scope inputs. Never
traverse through hidden nodes or switch revisions during a query.

```rust
pub struct Traversal<T> {
    pub revision: GraphId,
    pub value: T,
    pub omissions: Vec<Omission>,
}

#[derive(Serialize, Deserialize)]
pub struct Omission {
    pub input: OmissionInput,
    pub reason: OmissionReason,
}

#[derive(Serialize, Deserialize)]
pub enum OmissionInput {
    Node(NodeId),
    Query,
}

#[derive(Serialize, Deserialize)]
pub enum OmissionReason {
    UnindexedFile,
    UnresolvedReference,
    WorkLimit,
    OutputLimit,
}

pub struct Step {
    pub edge_id: EdgeId,
    pub from: NodeId,
    pub to: NodeId,
    pub edge: CodeEdge,
}

#[async_trait]
pub trait ContextGraphTraversal: Send + Sync {
    async fn callers(&self, node: NodeId) -> Result<Traversal<Vec<Step>>>;
    async fn callees(&self, node: NodeId) -> Result<Traversal<Vec<Step>>>;
    async fn dependencies(&self, node: NodeId) -> Result<Traversal<Vec<NodeId>>>;
    async fn impact_analysis(&self, node: NodeId) -> Result<Traversal<Vec<(NodeId, u32)>>>;
    async fn reachable_from(&self, node: NodeId, max_depth: u32) -> Result<Traversal<Vec<NodeId>>>;
    async fn related_code(&self, seeds: &[NodeId], radius: u32) -> Result<Traversal<Vec<(NodeId, u32)>>>;
    async fn traverse_path(&self, from: NodeId, to: NodeId) -> Result<Traversal<Option<Vec<Step>>>>;
    async fn find_cycles(&self) -> Result<Traversal<Vec<Vec<Step>>>>;
}
```

Each `Step` preserves the original edge direction and occurrence, including
the file and span of every call in that revision. Report coverage relative to
the requested scope and bounds. An empty `omissions` list means complete
coverage. Use `Node` only for an authorized input node supplied by the caller.
Use `Query` for global omissions, including limits on `find_cycles`, or when
attribution would expose a hidden identifier. Never include hidden IDs, paths
or source text in a reason. Incomplete results cannot establish absence. Propagate query
failures through the domain `Result`.

- `callers` and `callees` return incoming and outgoing `Calls` occurrences
  respectively, including parallel calls and self-loops.
- `dependencies` returns distinct direct dependencies. `impact_analysis`
  follows the same relations in reverse and returns each affected node with
  its shortest positive hop count. Start from incoming edges so a self-loop
  returns the origin at distance one. Distance one selects all direct dependents.
- `reachable_from` follows outgoing edges up to `max_depth`. `related_code`
  explores both directions within `radius` of the nearest seed and returns
  nodes with their distances. The hybrid search consumer (ADR-043) must
  resolve search hits to authorized seed IDs before traversal and pass the
  returned graph revision and omissions to the ranking stage.
  Use breadth-first traversal with a visited set for distances and reachability.
  Target fewer than 100 search results at depth 2–3.
- `traverse_path` returns one simple directed path, an empty path for identical
  endpoints or `None` if no path was found. `find_cycles` reports each simple
  directed cycle once, including self-loops and mutual recursion. Rotations
  of the same `EdgeId` sequence describe the same cycle within a revision.
  Substituting a parallel edge produces a distinct cycle.
  Bound both searches by configured limits on work and output, counting
  every node and edge visit and each returned step. If a limit cuts the search
  short, report it in `omissions` and return only complete paths or cycles.

## Integration with ADR-041, ADR-043, & ADR-044

ADR-041 (Context System):

- ContextSnapshot.graph contains CodeGraph
- Freshness propagates: stale graph → demote search results from old code

ADR-043 (Hybrid Search):

- Graph traversal enables "find related code" queries
- Graph ranking signal: higher rank if reachable from search Result
- Example: "Search for auth handler" → find callers + data flows + tests

ADR-044 (Lightweight Discovery Models):

- AST-based routing (Stage 1) uses CodeGraph node types and structure
- Graph metrics (cyclomatic complexity, line count) inform task-specific scoring
- Example: Bug fix routing prioritizes error handling nodes extracted by
  SemanticExtractorProvider

## Incremental Updates (Optimization)

Start from the previous immutable graph. Extract changed files in parallel.
Replace their affected nodes and edges in the new revision, update the index
and recompute relationships and metrics for the changed nodes and their
one-hop neighbors. When definitions change, also revisit affected unresolved
references in unchanged files, including callers with no edge to the changed
file in the prior graph. Expand the affected set as needed to establish
coverage. Do not publish a generation with unfinished re-extraction or
unverified coverage. Compare the result with a full rebuild, including calls
removed from a pair that still shares other edges and calls newly resolved
after a definition is added.

## Testing

- **Unit tests** (8): Node indexing, parallel calls, self-loops and mutual recursion
- **Extraction tests** (12): Tree-sitter-graph on 5+ languages, symbol accuracy
- **Traversal tests** (10): Call sites, dependencies, impact distances, bounded
  reachability, search radius, paths, cycles, scope and revision isolation,
  and incomplete coverage
- **Incremental tests** (5): Delta computation, correctness vs full rebuild

**Target**: 35+ tests, 90%+ coverage on graph logic

### Success Criteria

- ✅ Extract relationships from code <1ms per file
- ✅ Support 14 languages (via tree-sitter-graph + manual rules)
- ✅ Traversal algorithms complete in <100ms for 10k-node graphs
- ✅ Incremental updates 10x faster than full rebuild
- ✅ The derived view enforces acyclicity by type and preserves the original graph

## Architecture Corrections

### Correction 1: SemanticExtractorProvider Port Trait (2026-02-06)

**Issue**: ADR-042 discussed semantic extraction but did not define the port trait
interface.

The [port proposal](#25-semanticextractorprovider-port-trait) places the trait
in `mcb-domain/src/ports/providers/semantic_extractor.rs`. The original design
proposed a Linkme distributed slice for compile-time discovery of a Tree-sitter
provider in `mcb-providers/src/context/tree_sitter_semantic_extractor.rs`.

**Rationale**: Port traits enable provider abstraction (ADR-013). Multiple extraction
backends can be swapped without changing consumer code.

---

**Depends on**: ADR-041 (context architecture) **Feeds**: ADR-043 (hybrid search uses
graph)
