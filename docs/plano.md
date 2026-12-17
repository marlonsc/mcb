# MCB single plan

<!-- TOC START -->

- [Operator decisions in force](#operator-decisions-in-force)
- [Priority and type rule](#priority-and-type-rule)
- [Plan files](#plan-files)
- [Reused owners and assets](#reused-owners-and-assets)
- [Updating this plan](#updating-this-plan)

<!-- TOC END -->

Status: active. Owner bead: [mcb-xcgi] (docs lane `wip/mcb-xcgi`).
Last update: 2026-12-12.

This is the single versioned plan for mcb. Each component file is owned by its plan
epic(s) (label `plano`; existing epics are reused where they exist) and every item
cites the bead that owns it. The bead is the playbook; this file is the index.

## Operator decisions in force

- 2026-12-12: no cutoff for old plans; every plan is read one by one.
- 2026-12-12: the reorganization runs in a dedicated docs lane (worktree + physical
  `.venv`); the primary checkout is integration-only.
- 2026-12-12: Notion, GDrive, Jira and Gmail are unavailable this round and will be
  revisited and aligned in later rounds. Record: docs bead, local `MEMORY.md`,
  OpenViking.
- 2026-12-12: inter-session communication is `gc mail send human` (no `ccd`).
- 2026-12-12: no `--no-verify`, no `--admin`, no bypass of `ai-hub wip`; a wip failure
  is mailed with command, output and expectation.

## Priority and type rule

- P0 blocks the current critical milestone; P1 is the plan queue; P2 is an external
  dependency or a pending decision; P3 is backlog.
- `bug` = bugfix (worktree + bead); label `hotfix` = emergency correction on the tip;
  `feature` = new capability; `task` = a step of a plan.
- A plan epic is P1 while its stream is active and P2 when parked; its children keep
  their own priority. P0 is reserved for a bead that blocks the current critical
  milestone.

## Plan files

| Plan | File                                                                         | Epic                   |
| ---- | ---------------------------------------------------------------------------- | ---------------------- |
| 01   | [platform, architecture and technical debt](plano/01-plataforma-e-divida.md) | [mcb-c62o]             |
| 02   | [v0.4.0 workflow and context](plano/02-v040-workflow-contexto.md)            | [mcb-6pjx]             |
| 03   | [v0.4.1 AuthZ and AgentSession](plano/03-v041-authz-agentsession.md)         | [mcb-9cft]             |
| 04   | [v0.5.0 integrated context system](plano/04-v050-sistema-contexto.md)        | [mcb-zgn3]             |
| 05   | [hardening and release operations](plano/05-hardening-release-ops.md)        | [mcb-hf8q]             |
| 06   | [security remediation (SAST/Snyk)](plano/06-seguranca-sast-snyk.md)          | [mcb-g09f], [mcb-iboq] |
| 07   | [upstream dependencies](plano/07-dependencias-upstream.md)                   | [mcb-une4]             |
| 08   | [governance, docs and roadmap](plano/08-governanca-docs-roadmap.md)          | [mcb-buat]             |

## Reused owners and assets

Nothing here reimplements a declared owner:

- **flext-infra** owns the Make verbs, the docs pipeline (`make build` = docs build;
  markdown gates inside `make check`), the `.beads/config.yaml` projection and the
  worker-lane contract (`docs/ways-of-working/worker-lane-contract.md`). mcb consumes
  them; it does not fork them.
- **ai-hub** owns governance (`~/agents`), the `ai-hub wip` verbs (`_constants/wip.py`;
  docs `ai-hub/docs/worktrees.md` and `docs/guides/wip-session-workflow.md`) and the
  plan/bead skills used here: `plan-handoff`, `mcb-handoff`, `plan-reconciliation`
  (`/reconcile-plans`), `wip-beads` organization, `inter-session-mail` + `gc-mail`.
  mcb consumes them; it does not fork them.
- **gc / gascity** owns orchestration and mail: `gc mail send human` for
  session-to-owner communication, `gc sling`/formulas/orders for dispatch,
  `gc worktree` for managed lanes. `gc work` does not exist; work records go
  through `gc analyze work-record`.

## Updating this plan

Update on every step: edit the component file, keep each item attached to its bead,
and record the evidence on the bead (`bd note`). A plan item without a bead or an
operator order is not work (strict scope).
