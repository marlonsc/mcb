# 04 — v0.5.0 integrated context system

<!-- TOC START -->

- [Objective and done criteria](#objective-and-done-criteria)
- [Queue](#queue)
- [Backlog](#backlog)
- [External dependencies and decisions](#external-dependencies-and-decisions)
- [History](#history)

<!-- TOC END -->

Owner epic: [mcb-zgn3] (label `plano`).

## Objective and done criteria

Deliver the integrated context system of ADR-041..046 (context repository,
knowledge graph, hybrid search, versioning/freshness, policies). Done when
`mcb-zgn3` and its open children are closed, `make validate` reports zero
Clean Architecture violations and the declared performance gates (graph < 1 ms,
search < 500 ms) pass on the merged revision.

## Queue

First ready pair (no blockers):

1. [mcb-bm2] (P1) mcb-domain: Create ContextRepository port (ADR-041).
2. [mcb-llfp] (P1) GAP-D3: Implement ContextSnapshot entity (ADR-045).

Then the dependency chain:

3. [mcb-v9o3] (P1) GAP-D2: Implement CodeGraph entity (ADR-042) — needs `mcb-llfp`.
4. [mcb-enu8] (P1) GAP-D5: Define SemanticExtractorProvider port.
5. [mcb-dsl] (P2) ContextGraphTraversal port (ADR-042) — needs `mcb-v9o3`.
6. [mcb-uxp] (P2) TantivyFullTextSearchProvider — needs `mcb-llfp`.
7. [mcb-w0p] (P2) SqliteContextRepository implementation — needs `mcb-llfp`, `mcb-bm2`.
8. [mcb-xrh] (P2) ContextSearchService (ADR-043) — needs `mcb-dsl`, `mcb-bm2`,
   `mcb-uxp`, `mcb-w0p`.
9. [mcb-zel] (P2) VersionedContextService wrapper — needs `mcb-w0p`, `mcb-bm2`,
   `mcb-llfp`.
10. [mcb-003] (P2) TaskRouterService (ADR-044) — needs `mcb-w0p`, `mcb-xrh`.
11. [mcb-d6r] (P2) CompensationHandler impl — needs `mcb-xrh`.
12. [mcb-4y1] (P2) Add [context] config section (Figment) — needs `mcb-xrh`.
13. [mcb-7ho] (P2) Manual composition root wiring — needs `mcb-4y1`, `mcb-003`,
    `mcb-zel`, `mcb-xrh`, `mcb-w0p`.
14. [mcb-07g] (P2) context_* MCP tools (timeline, validate, search, snapshot) —
    needs `mcb-7ho`.
15. [mcb-0yy] (P2) Week 1: 10+ integration tests (DI, services) — needs `mcb-7ho`.
16. [mcb-hvb] (P2) Week 1: 15+ unit tests (entities, repositories) — needs
    `mcb-v9o3`, `mcb-llfp`.
17. [mcb-ftvv] (P2) GAP-P2: Centralize TreeSitterExtractor service — needs `mcb-llfp`,
    `mcb-enu8`.
18. [mcb-d1v] (P2) v0.5.0 Week-1 validation gates: `make validate` (CA zero) +
    `make test` + perf.

## Backlog

- Everything not listed in the queue is P2/P3 and waits for its dependency edge;
  `bd blocked` is the live view.

## External dependencies and decisions

- ADR-041..046 are the authority; no new port or entity is created outside them
  (ADR-047 is the general project architecture).
- `mcb-k56f` (MCP tool QA) depends on `mcb-d1v` in this chain and is tracked in
  `05-hardening-release-ops.md`.

## History

- 2026-12-12: plan file created; `mcb-zgn3` promoted to plan owner (wrapper
  dissolved); dependency chain read from `bd blocked`.
