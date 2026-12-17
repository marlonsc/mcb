# 05 — hardening and release operations

<!-- TOC START -->

- [Objective and done criteria](#objective-and-done-criteria)
- [Queue](#queue)
- [Backlog](#backlog)
- [External dependencies and decisions](#external-dependencies-and-decisions)
- [History](#history)

<!-- TOC END -->

Owner epic: [mcb-hf8q] (label `plano`).

## Objective and done criteria

Keep the release line trustworthy: gates remediated, duplication reduced, docs
automation, GitOps online, MCP tool QA. Done when `mcb-hf8q` and its open
children are closed or explicitly deferred with a named owner, and `make check`
is green on the merged revision.

## Queue

1. [mcb-o96i.9.1] (P0) MCB consumer workaround: validate public FLEXT RC1 and remove
   after public RC2.
2. [mcb-hsro] (P1) adopt flext-infra 0.12.0-dev @ 84478a207: remediate new gates
   (boundary 18, runtime-census 118, duplication 16).
3. [mcb-k56f] (P2) Revalidate MCB: make install + full MCP tool QA (bead title; the
   Makefile has no `install` verb, only `setup` — confirm the real verb before
   running).
4. [mcb-9l38] (P2) flext-cli gap: `cli.run` discards CommandOutput on exit != 0.
5. [mcb-lxk6] (P2) Mass dedup with jscpd.
6. [mcb-wv57] (P2) GitOps online: argocd/drift/secrets live + apiVersions snapshot.

## Backlog

- [mcb-o96i.9.1] is blocked by the external FLEXT beads `flext-p68a.40` and
  `mro-p68a.40` (public RC1/RC2); it is the top of the queue but cannot move
  before the upstream release.
- [mcb-k56f] is blocked by `mcb-d1v` (v0.5.0 validation, see
  `04-v050-sistema-contexto.md`).

## External dependencies and decisions

- FLEXT runtime/release: external project, owner `flext`. A failure is reported
  to the owner, never worked around locally.
- `mcb-9l38` is an upstream flext-cli defect that blocks a boundary conversion; it
  is fixed at the flext owner, not in mcb.
- GitOps (`mcb-wv57`) needs a live cluster/credentials.
- Emergency corrections on the tip carry the `hotfix` label; normal bugfixes are
  `bug` beads with their own worktree.

## History

- 2026-12-12: plan file created; `mcb-hf8q` promoted to plan owner (wrapper
  dissolved).
