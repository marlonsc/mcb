# 08 — governance, docs and roadmap

<!-- TOC START -->

- [Objective and done criteria](#objective-and-done-criteria)
- [Queue](#queue)
- [Backlog](#backlog)
- [External dependencies and decisions](#external-dependencies-and-decisions)
- [History](#history)

<!-- TOC END -->

Owner epic: [mcb-buat] (label `plano`).

## Objective and done criteria

Keep one plan, an accurate roadmap and clean repository artifacts, and route
governance work to its owners. Done when the docs PR is merged, the reconciliation
dispositions are recorded, and the remaining external items have a named owner.

## Queue

- [mcb-xcgi] (P1) Docs: single plan and bead organization for mcb (this lane,
  `wip/mcb-xcgi`, draft PR #293).
- [mcb-xcgi.1] (P2) Reconcile old mcb plans (2026-12-12): inventory, sha256, verdict,
  summary per item.
- [mcb-mk5o] (P2, bug) ROADMAP defect: duplicate v0.4.0 sections conflate released
  scope with the future milestone.
- [mcb-rig-mcb] (P3, rig) mcb rig record.

## Backlog

- [mcb-buat] Automate rig cleanup (artifacts, worktrees, PRs, branches, general rig
  management) through gc + ai-hub + agents + flext-infra once the plans being
  adjusted in other sessions are ready; coordinate subagents and revalidate their
  work. Measured 2026-12-12: `gc status` reports partial liveness (supervisor
  starting); the pinned mise 2026.12.1 must precede the shell's 2026.10.3 on PATH.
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
- **Gas City config malformed (fixed 2026-12-12 20:53)**: `~/gc/city.toml:888`
  declared `rigs.imports` twice; `gc mail` and `ai-hub wip save` failed while loading
  it. Owner: Gas City config (operator); fixed by its owner. Never edited from this
  lane.
- **mise skew**: the shell default mise is 2026.10.3 while the workspace requires
  2026.12.1; `git push` inside `ai-hub wip save` fails unless
  `~/.local/share/mise/installs/github-jdx-mise/2026.12.1/bin` is prepended to PATH.
  Owner: workspace toolchain.
- **Forge token lacks PR permission**: `gh pr create` returns GraphQL
  `Resource not accessible by personal access token (createPullRequest)`. Owner:
  ai-hub / operator credential. The branch is pushed; the PR can be opened at
  `https://github.com/marlonsc/mcb/pull/new/wip/mcb-xcgi`.
- **`ai-hub wip retire-worktree` internal error**: `ValueError: Success result
  payload cannot be None` for the detached `gc-rig-maintenance` worktree; it is
  preserved by checkpoint `refs/wip/checkpoint/sweep/mcb-993aead0`. Owner: ai-hub wip.
- **mcb-lane-ops skill**: delivery defect owned by ai-hub.

## History

- 2026-12-12: draft PR #293 opened for `wip/mcb-xcgi` with the keyring credential;
  CI checks running on the PR head.
- 2026-12-12: lane committed as `5feff7100` and pushed to `origin/wip/mcb-xcgi`;
  PR creation blocked by the forge token. Sweep checkpoints:
  `refs/wip/checkpoint/sweep/mcb-2795e244` (primary) and
  `refs/wip/checkpoint/sweep/mcb-993aead0` (gc-rig-maintenance worktree).
- 2026-12-12: plan file created; docs lane `wip/mcb-xcgi` opened; epic `mcb-buat`
  created; `mcb-xcgi`, `mcb-mk5o` and `mcb-rig-mcb` reparented here.
