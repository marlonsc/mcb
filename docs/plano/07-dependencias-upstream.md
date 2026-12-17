# 07 — upstream dependencies

<!-- TOC START -->

- [Objective and done criteria](#objective-and-done-criteria)
- [Queue](#queue)
- [Backlog](#backlog)
- [External dependencies and decisions](#external-dependencies-and-decisions)
- [History](#history)

<!-- TOC END -->

Owner epic: [mcb-une4] (label `plano`).

## Objective and done criteria

Keep the dependency tree current and owned by the upstream projects: tree-sitter
grammars and their PRs. Done when `mcb-une4` and its open children are closed and
the workspace builds with the locked versions.

## Queue

1. [mcb-une4] (P1, epic) v0.4.0 dependencies: upstream tree-sitter PRs and grammar
   updates.
2. [mcb-57f] (P2) DEPS-02: Update all grammar dependencies.
3. [mcb-14s] (P2) DEPS-03: Switch Kotlin grammar to tree-sitter-kotlin-codanna.

## Backlog

- No other proposal is filed. A new dependency needs a bead here or an operator order.

## External dependencies and decisions

- Upstream tree-sitter grammars are external owners; a needed change is a PR to
  them, not a local patch (ADR-021 dependency management, ADR-030 multi-provider).
- Version bumps go through the single lock writer (`make upg` in a FLEXT consumer);
  never hand-edit the lock.

## History

- 2026-12-12: plan file created; `mcb-une4` promoted to plan owner (wrapper
  dissolved).
