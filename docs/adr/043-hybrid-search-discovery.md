# Documentation

<!-- TOC START -->

- [Context](#context)
- [Decision](#decision)
  - [1. Hybrid Search Architecture: Compose Multiple Signals](#1-hybrid-search-architecture-compose-multiple-signals)
  - [2. Search Query & Result Models](#2-search-query-result-models)
  - [3. Implementation: RRF Fusion Algorithm](#3-implementation-rrf-fusion-algorithm)
  - [3.1 Port Traits (mcb-domain)](#31-port-traits-mcb-domain)
  - [4. Integration with Memory System](#4-integration-with-memory-system)
- [Architecture Corrections](#architecture-corrections)
  - [Correction 3 (mcb-ulf): Service Layer Placement](#correction-3-mcb-ulf-service-layer-placement)
  - [Correction 4 (mcb-jq3): Missing Port Trait Definition](#correction-4-mcb-jq3-missing-port-trait-definition)
- [Testing](#testing)
  - [Success Criteria](#success-criteria)

<!-- TOC END -->

<!-- markdownlint-disable MD013 MD024 MD025 MD030 MD040 MD003 MD022 MD031 MD032 MD036 MD041 MD060 -->

---

adr: 43 title: Hybrid Search & Discovery for Context status: PROPOSED created: updated:
2026-02-05 related: [] supersedes: [] superseded_by: [] implementation_status:
"Historical snapshot; see bd for live work"

---

<!-- markdownlint-disable MD013 MD024 MD025 MD060 -->

# ADR-043: Hybrid Search & Discovery for Context

> **v0.3.0 Note**: `mcb-application` crate was removed. Use cases moved to
> `mcb-infrastructure::di::modules::use_cases`.

**Status**: Proposed **Date**: 2026-02-05 **Deciders**: MCB Architecture Team
**Related**: ADR-041 (Context), ADR-042 (Knowledge Graph), ADR-046 (Policy gating)
**Predecessor**: ADR-042 (uses graph)

## Context

ADR-042 builds a knowledge graph of code relationships. ADR-043 specifies the**search
engine** that queries this graph alongside:

- Full-text search (tantivy BM25 on code content)
- Vector embeddings (semantic similarity via existing MCB vector stores)
- Graph traversal (related code discovery)
- Freshness weighting (prefer recent context)

into a unified**hybrid search** that returns ranked results with explicit provenance.

## Decision

### 1. Hybrid Search Architecture: Compose Multiple Signals

Bind the query to an authorized
[context snapshot](041-integrated-context-system-architecture.md#2-core-data-model).
Run BM25 and vector search in the organization, project, worktree, revision
and selection of that binding. The composition root supplies providers bound
to the same partition as the traversal instance. They must reject a request if
they cannot enforce the selection before ranking.

```text
Authorized snapshot and query
    ↓
Scoped BM25 and semantic search
    ↓
Authorized NodeIds → optional graph expansion
    ↓
Reciprocal rank fusion → freshness weighting → top-k
    ↓
Ranked results, graph revision and omissions
```

### 2. Search Query & Result Models

The application operation selects the mode after authorizing the snapshot.

```rust
pub enum SearchMode {
    Live,
    Historical,
}

pub struct ContextSearchQuery {
    pub text: String,                          // Natural language or code snippet
    pub embedding: Option<Vec<f32>>,           // Pre-computed if available
    pub graph_expansion: Option<GraphStrategy>, // How to explore graph
    pub scope_filter: ScopeFilter,             // Project, worktree and selection from ADR-041
    pub freshness_floor: ContextFreshness,    // Minimum acceptable freshness
    pub k: u32,                                // Top-k results (default 20)
}

pub enum GraphStrategy {
    None,
    Callers { depth: u32 },           // Find code that calls result
    Dependencies { depth: u32 },      // Find dependencies of result
    Related { radius: u32 },          // Find related code (BFS)
}

pub struct ContextSearchResult {
    pub node: CodeNode,
    pub score: f32,                    // Final normalized score (0.0-1.0)
    pub bm25_rank: f32,               // Rank from FTS (0.0-1.0)
    pub semantic_rank: f32,           // Rank from embeddings
    pub graph_rank: f32,              // Rank from graph expansion
    pub freshness: ContextFreshness,  // Stale/Fresh/etc
    pub freshness_penalty: f32,       // 0.7 for Stale, 1.0 for Fresh
    pub provenance: SearchProvenance, // Which signal(s) matched
}

pub struct ContextSearchResponse {
    pub revision: GraphId,
    pub omissions: Vec<Omission>,
    pub results: Vec<ContextSearchResult>,
}

pub struct SearchProvenance {
    pub matched_bm25: bool,
    pub matched_semantic: bool,
    pub matched_graph_expansion: bool,
    pub distance_in_graph: Option<u32>,
}
```

### 3. Implementation: RRF Fusion Algorithm

The application-layer `ContextSearchService` composes the full-text, embedding
and vector store ports with the [traversal port](042-knowledge-graph-code-context.md#4-traversal-api-graph-aware-context-reasoning).
The response always carries the snapshot's graph revision and uses
`Omission` from ADR-042.

1. Use the verified organization and partition supplied with the injected
   snapshot and provider binding. Before querying any provider, compare the
   requested project, worktree and selection against `snapshot.project_id()`,
   `snapshot.worktree_id()` and `snapshot.scope().selection`. Reject any mismatch
   or disagreement with the authorized partition.
   Enforce `ScopeSelection` and canonical worktree-relative containment as
   defined in ADR-041. `Project` covers that worktree, `File` matches exactly,
   and `Crate` and `Module` match whole path components. Apply the same scope
   at each candidate source before scoring, truncation or seed selection.
2. Use the supplied vector for semantic search or encode the query text
   with `EmbeddingProvider::embed`. Pass the vector to
   `VectorStoreProvider::search_similar` with the collection, selection
   filter and limit for the authorized snapshot. Propagate encoding failures.
   Both search providers must restrict candidate admission to documents bound
   to authorized nodes in the snapshot revision, before scoring or top-k.
   The binding must receive and verify each provider's index receipt before
   scoring or top-k. The receipt binds the revision, selection and index
   generation to outcomes for each selected manifest input. Query that same
   immutable generation through the verified binding. Reject any binding
   whose alias can select a different generation between verification and
   scoring. The index builder
   publishes the receipt and integrity evidence atomically with its own
   generation. The graph and other index builders retain their own publication
   boundaries. Returned hits alone do not establish coverage.
   Include `OmissionInput::Query` with reason `UnindexedFile` for a known missing
   indexed input without exposing its identifiers. Include these omissions
   even without graph expansion. Fail the query if the binding cannot verify
   coverage or report its omissions.
   Resolve the returned document IDs to authorized `NodeId` values before
   fusion and graph expansion. Exclude inaccessible candidates without
   disclosing them. Report unresolved references through the ADR-042 omission model.
   Use query-wide omissions when attribution would disclose a hidden identifier.
   Propagate provider failures.
3. For `Related`, pass the authorized FTS seed IDs to `related_code(&seeds, radius)`.
   For `Callers` and `Dependencies`, use the corresponding operations in ADR-042,
   following caller origins or dependency IDs up to the requested depth.
   Honor the traversal work and output bounds across the expansion.
   For every `Traversal`, reject a revision different from
   `snapshot.graph().origin().revision`, preserve its omissions and use its
   value for ranking.
   With no strategy or `GraphStrategy::None`, omit the graph signal and retain
   the bound revision.
   Resolve result nodes by authorized `NodeId` in the bound graph.
4. Fuse ranked signals by `NodeId`. Each node contributes once per signal at
   its best rank. The ranked node list carries signal provenance. The caller
   traversal retains each occurrence as a `Step` under ADR-042, including
   repetitions. Node ranking neither returns nor deduplicates those steps.
   For each contribution, add
   `weight / (rrf_k + rank)` using its zero-based rank. Use weights 1.0 for BM25,
   0.8 for semantic and 0.6 for graph, with `rrf_k` typically 60.
   Preserve each signal's provenance and graph distance when measured.
5. The invoking typed operation supplies the search mode, `Live` or
   `Historical`. Timeline and archive operations use `Historical`.
   The mode belongs to the operation. It is neither inferred from snapshot age
   or identity nor stored as part of the partition. For historical search, add the read-only
   `ContextSnapshot::freshness(&self) -> ContextFreshness` accessor when wiring
   this consumer. It returns the recorded field in the authorized snapshot.
   Apply the freshness floor and penalties to that value without copying it
   into the provider binding or recomputing it from current signals. For live
   search the service asks the injected ADR-045 freshness owner for its
   current `ContextFreshness` assessment on each call for the same verified snapshot.
   Apply the same floor and penalties and propagate assessment failures.
   Use penalties 1.0 for fresh, 0.9 for acceptable, 0.7 for stale and 0.5 for
   stale with risk. Sort by final score and return at most `k` results.
   Preserve revision and omissions even for an empty result. A partial result
   does not establish absence.

### 3.1 Port Traits (mcb-domain)

**FullTextSearchProvider** (`mcb-domain/src/ports/providers/full_text_search.rs`):

```rust
use async_trait::async_trait;
use thiserror::Error;
use linkme::distributed_slice;

#[derive(Debug, Clone)]
pub struct FtsOptions {
    pub k: u64,                    // Top-k results
    pub min_score: Option<f32>,    // Minimum score threshold
    pub field_weights: Option<Vec<(String, f32)>>, // Field-specific weights
}

#[derive(Debug, Clone)]
pub struct FtsResult {
    pub id: String,                // Provider document ID resolved in the bound snapshot
    pub score: f32,                // BM25 score
    pub matched_fields: Vec<String>, // Which fields matched
}

#[derive(Debug, Error)]
pub enum FtsError {
    #[error("FTS search failed: {0}")]
    SearchFailed(String),
    #[error("Index error: {0}")]
    IndexError(String),
}

pub type FtsResult<T> = Result<T, FtsError>;

/// Port trait for full-text search providers
/// Implementations: tantivy (default in mcb-providers), elasticsearch, meilisearch
#[async_trait]
pub trait FullTextSearchProvider: Send + Sync {
    /// Search code content using BM25 ranking in the bound snapshot selection.
    async fn search(&self, query: &str, options: FtsOptions) -> FtsResult<Vec<FtsResult>>;

    /// Index a document in the bound partition.
    async fn index(&self, id: &str, content: &str) -> FtsResult<()>;

    /// Clear indexed documents in the bound partition.
    async fn clear(&self) -> FtsResult<()>;
}

/// Linkme distributed slice for provider registration
#[distributed_slice]
pub static FULL_TEXT_SEARCH_PROVIDERS: [&'static dyn FullTextSearchProvider] = [..];
```

### 4. Integration with Memory System

MCB v0.2.0 already has memory system with FTS5 + hybrid search. v0.4.0 extends this:

`UnifiedSearchEngine::search_all` receives a typed `ContextSearchQuery` and the
operation's `SearchMode`. It uses the same authorized snapshot binding for both
signals and passes the query, mode and snapshot to `ContextSearchService`.
Before injection, the composition root
binds the `MemorySearcher` adapter to that snapshot ID and its verified
organization, project, worktree and scope partition. The adapter uses the
captured observation IDs and records verified by the storage adapter under
ADR-041, subject to its retention and deletion rules. It admits only retained,
authorized members of that captured set before scoring or applying the limit.
A missing or deleted captured record invalidates restoration under ADR-041.

The service calls `MemorySearcher::search_memories` through its existing
arguments, using the verified organization ID, query text, project constraint
in `MemoryFilter` and query limit. The snapshot binding does not travel in
those arguments. Reject a provider binding that cannot enforce the captured
set. For archives use that revision's captured records.

Use `merge_rankings` to compute `hybrid_rank` from the authorized code and memory
results. Return it with both signals, retaining the code result's revision
and omissions.

## Architecture Corrections

### Correction 3 (mcb-ulf): Service Layer Placement

**Issue**: HybridSearchEngine was incorrectly shown as a provider trait.

**Fix**: Renamed to `ContextSearchService` and clarified as an**application-layer
concrete service** (not a trait) that:

- Lives in the application-layer use cases in `mcb-infrastructure`
- Composes these port traits from `mcb-domain`:
- `FullTextSearchProvider` (BM25 full-text search)
- `EmbeddingProvider` (encode the query text)
- `VectorStoreProvider` (semantic similarity)
- `ContextGraphTraversal` (graph-based discovery)
- Implements the RRF fusion algorithm to combine signals

**Rationale**: Application services orchestrate port traits; they are not themselves
ports. This maintains Clean Architecture's dependency inversion principle.

### Correction 4 (mcb-jq3): Missing Port Trait Definition

**Issue**: `FullTextSearchProvider` port trait was referenced but not defined in the
ADR.

**Fix**: Added complete port trait definition in section 3.1:

- **Location**: `mcb-domain/src/ports/providers/full_text_search.rs`
- **Trait Methods**:
- `async fn search(&self, query: &str, options: FtsOptions) -> FtsResult<Vec<FtsResult>>`
- `async fn index(&self, id: &str, content: &str) -> FtsResult<()>`
- `async fn clear(&self) -> FtsResult<()>`
- **Registration**: Uses `#[linkme::distributed_slice(FULL_TEXT_SEARCH_PROVIDERS)]` for
  compile-time provider discovery
- **Default Implementation**: tantivy (BM25) in `mcb-providers`
- **Error Handling**: Custom `FtsError` enum with `thiserror`

**Rationale**: Port traits must be explicitly defined in the domain layer. Linkme
registration enables zero-runtime-overhead provider discovery.

## Testing

- **FTS tests** (5): tantivy indexing, query parsing, rank accuracy
- **Semantic tests** (5): Vector search, similarity computation
- **Graph traversal tests** (5): BFS/DFS, distance computation
- **RRF fusion tests** (8): Weight combinations, rank preservation
- **Freshness tests** (3): Penalty application, floor filtering
- **E2E search tests** (10): Real queries, result quality, scope before top-k, revision mismatch and omission propagation

**Target**: 36+ tests, 85%+ coverage on search engine

### Success Criteria

- ✅ Search completes in <500ms for 100k nodes
- ✅ RRF fusion balanced (no single signal dominates)
- ✅ Top-3 results highly relevant (manual review)
- ✅ Freshness penalties working (stale results demoted)
- ✅ Graph expansion discovering related code (validation query)

---

**Depends on**: ADR-041 (context), ADR-042 (graph) **Feeds**: ADR-041 (search service),
ADR-046 (policy gating)
