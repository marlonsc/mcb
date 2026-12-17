# 01 — platform, architecture and technical debt

<!-- TOC START -->

- [Objective and done criteria](#objective-and-done-criteria)
- [Queue](#queue)
- [Backlog](#backlog)
- [External dependencies and decisions](#external-dependencies-and-decisions)
- [History](#history)

<!-- TOC END -->

Owner epic: [mcb-c62o] (label `plano`).

## Objective and done criteria

Keep the platform coherent with its ADRs (Clean Architecture, SeaQL + Loco, manual
composition root, provider resolution) and give every absorbed refactor proposal a
verdict: adopted (with a bead), backlog (owned by this epic) or superseded. Done
when no item below is unverdictable and no mcb plan file remains outside this repo.

## Queue

- [mcb-08t4] (P1) Keep MCB Ruff exemptions in repository-owned managed artifacts.
- [mcb-c62o.1] (P2) Decide OperationLogger: implement debug/trace + sensitivity or
  remove the dead port.

## Backlog

Absorbed from 2026-06 Cursor plans (all mcb-specific, read on 2026-12-12 as
`mcb-xcgi.1`). No task bead exists for an item below without its own id: strict
scope requires an operator order before adoption.

- **Logging centralization** (8 files → 5 unique hashes → 4 proposals after review:
  minimal, complete, telemetry, debug/sensitivity). Measured 2026-12-12:
  `OperationLogger` exists in
  `crates/mcb-domain/src/ports/infrastructure/logging.rs`, `mcb-utils`
  sensitivity helpers exist, but no implementation exists in `crates/` and there is
  no `log_operation_debug`/`trace` or `LogDetailLevel`. Owner: [mcb-c62o], with the
  decision tracked in [mcb-c62o.1].
- **Loco Clean Architecture DI**: proposal to route framework/domain communication
  through ports and remove the `State<AppContext>` bypass. Measured 2026-12-12:
  `AppContext` still appears in `mcb-server` controllers (e.g.
  `controllers/admin.rs`, `controllers/graphql.rs`). Owner: [mcb-c62o]. No task bead.
- **Domain ports LOC reduction / entity CRUD single definition**: macros
  `define_aggregate_trait!`, `define_entity_registry!`, `impl_entity_crud!` do not
  exist in `crates/`. Owner: [mcb-c62o]. No task bead.
- **SeaQL / entity / schema pipeline**: SUPERSEDED by ADR-049..053. Evidence
  2026-12-12: the SQLite executor was replaced by
  `crates/mcb-providers/src/database/seaorm/` (repos, migrations, GraphQL); there is
  no `mcb-domain/src/schema/` and no `TableSchema`/`HasTableSchema`. Record:
  `mcb-xcgi.1`.

## External dependencies and decisions

- Authority: ADR-001/013/014/015 (structure), ADR-019 (errors), ADR-021 (dependencies),
  ADR-023/024/050 (linkme + manual composition root), ADR-030/003/053 (providers),
  ADR-049 (Axum/rmcp), ADR-051/052 (SeaQL + Loco, schema resolution),
  ADR-054/055 (mcb-utils innermost, constants SSOT).
- flext-infra owns the shared Make/CI gate implementation; a gate defect is reported
  there, not patched in mcb.
- A refactor proposal is adopted only with an operator order (strict scope).

## History

- 2026-12-12: plan file created; epic `mcb-c62o` created; 11 old Cursor plans
  absorbed as backlog, 7 recorded as superseded (`mcb-xcgi.1`).
