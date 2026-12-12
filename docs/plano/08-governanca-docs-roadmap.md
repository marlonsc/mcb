# 08 — governance, docs and roadmap

Owner epic: [mcb-buat] (label `plano`).

## Objective and done criteria

Keep one plan, an accurate roadmap and clean repository artifacts, and route
governance work to its owners. Done when the docs PR is merged, the reconciliation
dispositions are recorded, and the remaining external items have a named owner.

## Queue

- [mcb-xcgi] (P1) Docs: single plan and bead organization for mcb (this lane,
  `wip/mcb-xcgi`).
- [mcb-xcgi.1] (P2) Reconcile old mcb plans (2026-12-12): inventory, sha256, verdict,
  summary per item.
- [mcb-mk5o] (P2, bug) ROADMAP defect: duplicate v0.4.0 sections conflate released
  scope with the future milestone.
- [mcb-rig-mcb] (P3, rig) mcb rig record.

## Backlog

- No bead was moved to another tracker on 2026-12-12: every open mcb bead is
  mcb-owned; the cross-project items below are dependencies, not transfers.
- [mcb-xcgi.1] Purge of the quarantine `~/.local/share/mcb-quarentena-planos/`
  (0700): only after operator review, as its own step.

## External dependencies and decisions

- ADR-031 (documentation excellence), ADR-047 (project architecture), ADR-057
  (multi-agent coordination SSOT), ADR-058 (Gas Town workflow adoption).
- **Notion, GDrive, Jira, Gmail**: unavailable this round; operator decision
  (2026-12-12) to revisit in later rounds. No local substitute is created.
- **marlonsc/mcb forge credential without admin**: owned by ai-hub / operator
  (from the dcfinan c16 reconciliation); not fixable from this lane.
- **gc `prepare-worktree` defect** (docs/TODO.md T35 in gascity): it reads
  `origin/HEAD` instead of the rig `default_branch` and skips `gc worktree ensure`.
  Owner: gascity-packs upstream. mcb does not patch gc.
- **mcb-handoff pointer defect**: `~/agents/commands/inspection/mcb-handoff.md` and
  `docs/developer/AGENT-OPERATIONS.md` point to flat
  `~/.claude/plans/<date>-<topic>-handoff/` without `00-index.md`, which
  `plan-handoff` rejects. Owner: ai-hub / agents. This round's handoff uses
  `00-index.md` to comply.
- **CRG shared graph unreadable**: the `code-review-graph` binary
  (`/home/marlonsc/code-review-graph/.venv/bin/code-review-graph`) run as
  `status --json --repo /home/marlonsc/mcb-wip-mcb-xcgi` fails with
  `Unsupported CRG shared schema` on `~/.local/share/ai-hub/crg/working/shared.db`
  (engine 2.4.0+dc.15). Owner: ai-hub (CRG engine); `migrate-shared` is an owner
  decision, not an agent repair. Reported by `gc mail send human` (`gc-wisp-4b3c4z`).
- **mcb-lane-ops skill**: delivery defect owned by ai-hub.

## History

- 2026-12-12: plan file created; docs lane `wip/mcb-xcgi` opened; epic `mcb-buat`
  created; `mcb-xcgi`, `mcb-mk5o` and `mcb-rig-mcb` reparented here.
