# 02 — v0.4.0 workflow and context

<!-- TOC START -->

- [Objective and done criteria](#objective-and-done-criteria)
- [Queue](#queue)
- [Backlog](#backlog)
- [External dependencies and decisions](#external-dependencies-and-decisions)
- [History](#history)

<!-- TOC END -->

Owner epic: [mcb-6pjx] (label `plano`).

## Objective and done criteria

Deliver the v0.4.0 workflow/context backlog defined by ADR-034..038 and ADR-046:
workflow core FSM, context scout, enforcement policies, workflow orchestrator and
multi-tier execution. Done when `mcb-6pjx` and every open child are closed with
their acceptance criteria and the gates (lint, typecheck, tests) are green on the
merged revision.

## Queue

- [mcb-6pjx] (P2, epic) v0.4.0 Workflow/context implementation backlog (ADRs 034-037
  already authored).
  - The dotted children `mcb-6pjx.1.2`, `.1.5`, `.1.6`, `.1.7` are parented under
    `mcb-9cft` (v0.4.1) and are tracked in `03-v041-authz-agentsession.md`; they are
    not duplicated here.

## Backlog

- Nothing else is open under this plan. New items require a bead in this tracker or
  an operator order.

## External dependencies and decisions

- ADR-034..038 and ADR-046 are the architectural authority; a proposal that
  contradicts them is superseded, not adopted.
- Any item depending on a FLEXT runtime capability stays blocked until the public
  FLEXT release proves it (see `05-hardening-release-ops.md`).

## History

- 2026-12-12: plan file created; `mcb-6pjx` promoted to plan owner (operator
  decision: existing epics are the plan-file epics; wrapper dissolved).
