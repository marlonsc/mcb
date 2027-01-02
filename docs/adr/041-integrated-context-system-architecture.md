# Documentation

<!-- TOC START -->

- [Context](#context)
- [Decision](#decision)
  - [1. Five-Layer Architecture](#1-five-layer-architecture)
  - [2. Core Data Model](#2-core-data-model)
  - [3. Port Interfaces (mcb-domain/ports/)](#3-port-interfaces-mcb-domainports)
  - [4. Integration with ADR-034-037](#4-integration-with-adr-034-037)
- [Implementation](#implementation)
  - [Layer Breakdown](#layer-breakdown)
  - [Crate Structure](#crate-structure)
- [Alternatives Considered](#alternatives-considered)
- [Testing Strategy](#testing-strategy)
- [Risks & Mitigations](#risks-mitigations)
  - [Success Criteria](#success-criteria)
- [Architecture Corrections](#architecture-corrections)
  - [Correction 1: ContextService Layer Placement (2026-02-06)](#correction-1-contextservice-layer-placement-2026-02-06)
  - [Correction 2: ADR-035 Dependency Acknowledgment (2026-02-06)](#correction-2-adr-035-dependency-acknowledgment-2026-02-06)

<!-- TOC END -->

<!-- markdownlint-disable MD013 MD024 MD025 MD030 MD040 MD003 MD022 MD031 MD032 MD036 MD041 MD060 -->

---

adr: 41 title: Integrated Context System Architecture v0.4.0 status: PROPOSED created:
updated: 2026-02-05 related: [] supersedes: [] superseded_by: [] implementation_status:
"Historical snapshot; see bd for live work"

---

<!-- markdownlint-disable MD013 MD024 MD025 MD060 -->

# ADR-041: Integrated Context System Architecture v0.4.0

> **v0.3.0 Note**: `mcb-application` crate was removed. Use cases moved to
> `mcb-infrastructure::di::modules::use_cases`.

**Status**: Proposed **Date**: 2026-02-05 **Deciders**: MCB Architecture Team
**Related**: ADR-034, ADR-035, ADR-036, ADR-037 (Workflow series) **Series**: ADR-041 →
ADR-042 → ADR-043 → ADR-044 → ADR-045 → ADR-046

## Context

MCB v0.2.0 implements semantic code search with git awareness and persistent memory.
v0.3.0 rebuilds the platform on SeaQL + Loco.rs (ADR-049-052). v0.4.0 adds workflow
orchestration (ADR-034-037: FSM, context discovery, policies, compensation). v0.5.0 must
unify these into an**integrated context system** that combines:

- VCS data (git history, branches, commits)
- Code indexing (AST chunks, relationships)
- Session history (workflow state + transitions)
- Chat memories (observations + tags + session context)
- Project hierarchy (plans, tasks, scopes from Beads)
- Policies (context boundaries, access control)

into a**single queryable knowledge base** with explicit freshness tracking, versioning,
and search.

Problem Statement:

1. **No unified context**: Code search, git history, memory, and workflow state are
   separate systems. Queries cannot reason across all information sources.
2. **No freshness guarantees**: Caches expire, git state changes, but consumers don't
   know context age or staleness.
3. **No versioning**: Context snapshots lost between sessions. Cannot time-travel to
   "how did code look at 14:30?"
4. **No semantic relationships**: Code chunks are independent; no graph of dependencies,
   calls, data flows.
5. **Scope boundary enforcement**: No way to isolate context by task/scope/policy
   without manual filtering.

## Decision

### 1. Five-Layer Architecture

```text
┌─────────────────────────────────────────┐
│  Layer 5: Policies & FSM Gating        │  (ADR-034-036)
│  (FSM state gates freshness requirements)
├─────────────────────────────────────────┤
│  Layer 4: Hybrid Search & Discovery    │  (ADR-043)
│  (FTS + vectors + graph traversal + RRF fusion)
├─────────────────────────────────────────┤
│  Layer 3: Knowledge Graph              │  (ADR-042)
│  (Relationships, dependencies, call graphs)
├─────────────────────────────────────────┤
│  Layer 2: Versioned Context            │  (ADR-045)
│  (Immutable snapshots, temporal queries)
├─────────────────────────────────────────┤
│  Layer 1: Data Sources                 │  (VCS + Memory + Indexing)
│  (Git, observations, code chunks)
└─────────────────────────────────────────┘
```

Rationale:

- Clear separation of concerns (data → graph → search → policies)
- Each layer has well-defined ports/interfaces
- Can be implemented, tested, deployed independently
- Follows existing MCB Clean Architecture (ADR-013)

### 2. Core Data Model

The domain defines `ContextSnapshot` here. Each snapshot belongs to one project
and worktree. At capture and restore, require the snapshot's `project_id` to
equal both `scope.project_id` and `graph.origin().project_id`. Its `worktree_id`
must equal both `scope.worktree_id` and `graph.origin().worktree_id`.
The snapshot retains the graph revision through
`graph.origin().revision`, including when restored from an archive. At the
capture boundary, the composition root supplies the capture time from its
trusted clock. Reject a time later than the authoritative capture assessment
clock before deriving the identity. The domain rejects a capture that predates
the graph revision. Multiple snapshots may share a revision and have different
capture times.

For live capture, verify the graph revision against the complete manifest of
the fixed source view of the authorized worktree. Then apply `ScopeSelection`
to authorize nodes and occurrences. Use the same fixed source view for
verification and capture. Reject a mismatch or a changed view.
Historical restore verifies the archived revision against its captured inputs.
Include the capture time when deriving and rechecking `ContextId`, alongside
the revision, commit, manifest digest, scope and version.

Before capture or restore, the storage adapter validates the selection and
every source path against the authorized worktree root for that revision.
Reject empty paths, absolute paths, drive prefixes and parent traversal.
Resolve each component, including symlink chains, under that root. Reject
unresolved links and any escape, including links to external files or
directories. Use the verified target for access. For archives, resolve
against the [immutable tree stored with the revision](042-knowledge-graph-code-context.md#3-storage-and-persistence)
and its link metadata, never the live checkout.

Pass canonical worktree-relative paths to the domain. `Project` covers this
worktree only. `File` requires an exact match. `Crate` and `Module` require
a prefix of whole path components, so `src/api` excludes `src/api_v2`.
Reject access through links that leave the authorized selection even within
the worktree.

Before capture or restore, the adapter must obtain the revision's
[source manifest](042-knowledge-graph-code-context.md#3-storage-and-persistence)
from the authorized partition independently of the snapshot payload.
Validate the revision and digest against the complete worktree manifest.
Check every key and file path for canonical form and require each key to
equal its entry's path. Keep valid entries outside `scope.selection` in the
manifest without granting access to them.

For `File`, require the selected file in the manifest. For `Crate` or
`Module`, require at least one entry under the selected path. Files without
declarations count as evidence even when the graph is empty. Every graph
node and occurrence must reference a manifest entry inside the selection.
Reject missing or mismatched evidence before returning a snapshot.

Only the private `SnapshotData` record accepts direct deserialization.
Restore a snapshot through `ContextSnapshot::restore(input, source)`.
The adapter verifies the source manifest digest and resolves links before supplying
`SnapshotSource` with the independent origin, authorized scope and file
manifest. The domain checks the decoded record against that evidence and
recomputes its identity. `ContextId` identifies the capture and is not a
content digest. The adapter verifies the snapshot record, including its capture
time, against trusted evidence recorded at save time in the authorized
partition. It also verifies the referenced graph against the independent
[ordered graph record digest](042-knowledge-graph-code-context.md#3-storage-and-persistence).
When the snapshot envelope embeds the graph, the adapter must obtain the
exact graph field bytes emitted by the graph codec and verify them against
the revision digest before passing the envelope to `ContextSnapshot::restore`.
Use the verified bytes in restore without decoding and re-encoding the graph
for the comparison. Reject restore if the codec cannot expose those bytes,
even when a separate graph record verifies successfully.
The source manifest digest checks source inputs. Reject a changed or incomplete
record before exposing the result.
Require and verify the independent revision-bound extraction coverage in
ADR-042 before exposing the restored snapshot.
The adapter also verifies authorization and observations.

Consumers use `snapshot.id()`, `snapshot.project_id()`,
`snapshot.worktree_id()` and `snapshot.scope()` to identify the capture and
its selection. They read the revision through
`snapshot.graph().origin().revision`, the capture time through
`snapshot.timestamp()` and the VCS commit through `snapshot.commit_hash()`.
These accessors leave the underlying record private.
The search implementation adds the freshness accessor required by
[ADR-043](043-hybrid-search-discovery.md#3-implementation-rrf-fusion-algorithm).

Each `ObservationId` in `memory_state` identifies an immutable observation
captured with this snapshot. The adapter verifies each observation's
`org_id` and `project_id` against the authorized organization and snapshot
project. In the same transaction, save or archive the snapshot and its
observation records in that organization's project, worktree and scope
partition. Bind each record to the snapshot ID within that partition.

On restore, validate every ID and its partition against the captured records.
Never resolve historical IDs against live rows. Apply existing retention and
deletion rules to captured records. If any record is missing, mismatched or
no longer authorized, fail the restore without returning partial state.

`Arc` shares the decoded graph in memory and defines no persisted encoding.
The snapshot uses the
[graph serialization contract](042-knowledge-graph-code-context.md#3-storage-and-persistence)
for the enclosed `CodeGraph`.

```rust
// Proposed representation in crates/mcb-domain/src/entities/codebase/context_snapshot.rs

#[serde_as]
#[derive(Clone, Debug, Serialize, Deserialize)]
struct SnapshotData {
    id: ContextId,
    project_id: ProjectId,
    worktree_id: WorktreeId,
    timestamp: SystemTime,
    workflow_state: WorkflowState,  // From ADR-034
    freshness: ContextFreshness,    // From ADR-035
    #[serde_as(as = "Arc<_>")]
    graph: Arc<CodeGraph>,          // From ADR-042
    memory_state: Vec<ObservationId>,
    vcs_state: VcsSnapshot,         // Git state at this time
    scope: ScopeFilter,
    version: u64,                   // Monotonic for CAS operations
}

#[derive(Debug, Clone, Serialize)]
pub struct ContextSnapshot(SnapshotData);

#[derive(Clone, Debug, Copy, Serialize, Deserialize)]
pub enum ContextFreshness {
    Fresh,              // < 5s old
    Acceptable,         // 5-30s old
    Stale,             // > 30s old
    StaleWithRisk,     // Uncommitted changes or git hook stale
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopeFilter {
    pub project_id: ProjectId,
    pub worktree_id: WorktreeId,
    pub selection: ScopeSelection,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScopeSelection {
    Project,
    Crate(PathBuf),
    Module(PathBuf),
    File(PathBuf),
}
```

### 3. Port Interfaces (mcb-domain/ports/)

`Project.org_id` identifies the owning organization. Resolve the requested
project through `ProjectCrudRepository::get_by_id` with the authenticated
organization ID and project ID. Reject a missing project or a mismatch in
either ID. Bind `ContextRepository` to that verified organization and project
and the authorized worktree and scope before any snapshot operation.

Use `(org_id, project_id, worktree_id, scope)` as the logical storage partition.
Apply it to reads by ID, writes, lists, timeline queries, archival, restore,
invalidation and pruning. Resolve snapshot and revision IDs only within that
partition, never by global lookup followed by filtering. Reject writes outside
the binding. Keep the binding even when the snapshot has no observations.

```rust
// ContextRepository trait (source of truth for snapshots)
#[async_trait]
pub trait ContextRepository: Send + Sync {
    async fn snapshot(&self, id: ContextId) -> Result<ContextSnapshot>;
    async fn create(&self, snapshot: ContextSnapshot) -> Result<ContextId>;
    async fn list_snapshots(&self, limit: u32, offset: u32) -> Result<Vec<ContextSnapshot>>;
    async fn timeline(
        &self,
        session_id: SessionId,
        start: SystemTime,
        end: SystemTime,
    ) -> Result<Vec<ContextSnapshot>>;
    async fn invalidate(&self, id: ContextId, reason: &str) -> Result<()>;
    async fn prune(&self, older_than: SystemTime) -> Result<u32>;  // Cleanup old snapshots
}
```

[ADR-042 §4](042-knowledge-graph-code-context.md#4-traversal-api-graph-aware-context-reasoning)
defines the `ContextGraphTraversal` domain port. This infrastructure port
navigates the graph of one authorized snapshot. The separate extraction
provider builds the inputs for that graph.

**Note**: `ContextService` is NOT a port trait. It is a**concrete use case service**
defined in `mcb-application/src/use_cases/context_service.rs` that composes all layers
(repository, graph, search, policies). Per Clean Architecture, services are
application-layer concerns, not domain ports.

### 4. Integration with ADR-034-037

| ADR                         | Integration Point              | Interaction                                                                                  |
| --------------------------- | ------------------------------ | -------------------------------------------------------------------------------------------- |
| **ADR-034 (FSM)**           | ContextSnapshot.workflow_state | State determines freshness requirements: "Executing" requires Fresh, "Planning" allows Stale |
| **ADR-035 (Context Scout)** | ContextSnapshot.freshness      | Recorded value gates historical search. Live search uses the current assessment per ADR-043 and ADR-045. |
| **ADR-036 (Policies)**      | ContextValidationResult        | Policies define scope boundaries and access control for context                              |
| **ADR-037 (Orchestrator)**  | Event broadcasting             | Every snapshot creation emits WorkflowEvent; compensation triggers re-validation             |

## Implementation

### Layer Breakdown

Layer 1: Data Sources

- Existing: Memory system, VCS provider, code indexing
- Changes: Add session_id FK, freshness tracking, last_modified timestamps

Layer 2: Versioning (ADR-045)

- New: ContextRepository storing immutable snapshots
- Technology: SQLite (primary) + im::Vector (in-memory cache) + serde for serialization

Layer 3: Knowledge Graph (ADR-042)

- [ADR-042](042-knowledge-graph-code-context.md) defines the directed multigraph
  and how providers build it from source code.

Layer 4: Search (ADR-043)

- New: HybridSearcher composing tantivy + vecstore + graph
- Technology: tantivy (FTS) + vecstore (HNSW vectors) + RRF fusion

Layer 5: Policies (ADR-046)

- Integration: ContextValidationResult checks policies
- Technology: Policy trait (existing from ADR-036)

### Crate Structure

```text
mcb-domain/
├── ports/
│   ├── context_repository.rs        [NEW] (ContextRepository trait)
│   └── infrastructure/graph.rs      [NEW] (ContextGraphTraversal trait)
└── entities/
    └── codebase/context_snapshot.rs [NEW] (ContextSnapshot, ContextFreshness, etc.)

mcb-application/
├── use_cases/
│   └── context_service.rs           [NEW] (ContextService concrete service - composition of all layers)
└── ports/
    └── context_service_registry.rs  [NEW] (linkme slice for ContextService providers)

mcb-providers/
├── context/
│   ├── sqlite_context_repository.rs  [NEW]
│   ├── graph_builder.rs              [NEW] (tree-sitter-graph integration)
│   ├── hybrid_searcher.rs            [NEW] (tantivy + vecstore + graph)
│   └── freshness_tracker.rs          [NEW]
└── lib.rs
    └── linkme registration: CONTEXT_SERVICE_PROVIDERS

mcb-infrastructure/
├── context_handles.rs           [NEW] (ContextRepositoryHandle + ContextServiceHandle)
└── di/
    └── bootstrap.rs             [MODIFY] (add context providers)

mcb-server/
└── handlers/
    └── context/   [NEW] (MCP tools: context_search, context_snapshot, etc.)
```

## Alternatives Considered

| Alternative                               | Pros                              | Cons                                             | Decision                                         |
| ----------------------------------------- | --------------------------------- | ------------------------------------------------ | ------------------------------------------------ |
| **External Graph DB (Neo4j)**             | Powerful, mature, scalable        | Operational overhead, licensing, network latency | ❌ Rejected: Embedded-first (v0.5.0 optional)    |
| **Separate snapshot storage (S3/DuckDB)** | Scalable to 1M+ snapshots         | Added complexity, latency                        | ❌ Rejected: SQLite sufficient for MVP           |
| **ML-based context ranking (Candle)**     | High-quality relevance            | Training overhead, slow inference                | ❌ Rejected for v0.4.0 (v0.5.0)                  |
| **Embedded vector DB (vecstore)**         | Fast, no external services        | New crate (needs validation)                     | ✅ Selected: Lightweight, supports hybrid search |
| **RRF fusion (vs learning-to-rank)**      | Simple, no training, reproducible | May not reach max relevance                      | ✅ Selected for MVP: Good baseline               |

## Testing Strategy

- **Unit tests** (30): ContextSnapshot creation, versioning invariants, scope filtering
- **Integration tests** (15): FSM + context flow, policy gating, compensation
- **Graph tests** (10): Semantic extraction, traversal, cycle detection
- **Search tests** (10): RRF fusion, freshness ranking, hybrid queries
- **Temporal tests** (5): Time-travel queries, TTL invalidation

**Target**: 70+ tests, 85%+ coverage on domain layer

## Risks & Mitigations

| Risk                                       | Probability | Impact   | Mitigation                                              |
| ------------------------------------------ | ----------- | -------- | ------------------------------------------------------- |
| ADR-034-037 changes mid-Phase-9            | Low         | Critical | Lock ADR-034-037 before Phase 9 Week 1                  |
| Snapshot memory overhead (1000+ snapshots) | Low         | Medium   | Add TTL-based GC (keep 24h, archive older)              |
| Cross-layer dependency bugs                | Medium      | High     | Comprehensive integration tests; phase-based validation |
| Freshness staleness detection failure      | Medium      | High     | Multiple staleness signals (time + git hook + tracker)  |

### Success Criteria

- ✅ 5-layer architecture fully integrated

> **v0.3.0 Migration Note:** This ADR describes v0.4.0-v0.5.0 future work. The current
> v0.3.0 architecture uses 4 layers (domain → providers → infrastructure → server).

- ✅ 70+ tests with 85%+ coverage
- ✅ Time-travel queries working (get context at specific timestamp)
- ✅ Freshness propagating through search results
- ✅ Policies enforcing scope boundaries
- ✅ Compensation triggering context re-validation on failure

## Architecture Corrections

### Correction 1: ContextService Layer Placement (2026-02-06)

**Issue**: ContextService was initially shown as a port trait in `mcb-domain/ports/`,
violating Clean Architecture principles. Services are application-layer concerns, not
domain ports.

Resolution:

- **Removed**: `ContextService` trait from domain ports
- **Added**: `ContextGraphTraversal` trait to domain ports (graph navigation is a port
  concern)
- **Clarified**: `ContextService` is a concrete use case service in
  `mcb-application/src/use_cases/context_service.rs`
- **Kept**: `ContextRepository` and `ContextGraphTraversal` as domain port traits
  (correct per Clean Architecture)

**Rationale**: Per Clean Architecture, domain defines port traits (interfaces to
external systems). Application layer contains concrete services that orchestrate use
cases. ContextService composes multiple layers (repository, graph, search, policies) and
belongs in application, not domain.

### Correction 2: ADR-035 Dependency Acknowledgment (2026-02-06)

**Issue**: ADR-041 did not explicitly acknowledge its dependency on ADR-035 (Context
Scout) for freshness tracking.

Resolution:

- **Clarified**: Layer 2 (Versioned Context) embeds `ContextFreshness` enum from ADR-035
- **Documented**: ADR-045 (Context Versioning) extends ADR-035's freshness contract
- **Cross-reference**: See ADR-045 "ADR-035 Contract Assumptions" section for full
  dependency details

**Rationale**: Explicit dependency documentation prevents accidental modification of
ADR-035 (ACCEPTED/locked) during Phase 9 implementation. ADR-041-046 build on top of
ADR-035's freshness model; they do not replace it.

---

**Next**: ADR-042 (Knowledge Graph), ADR-043 (Hybrid Search), ADR-044 (Lightweight
Models), ADR-045 (Versioning), ADR-046 (Policy Integration)
