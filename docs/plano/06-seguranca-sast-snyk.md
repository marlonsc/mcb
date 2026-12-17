# 06 — security remediation (SAST/Snyk)

<!-- TOC START -->

- [Objective and done criteria](#objective-and-done-criteria)
- [Queue](#queue)
- [Backlog](#backlog)
- [External dependencies and decisions](#external-dependencies-and-decisions)
- [History](#history)

<!-- TOC END -->

Owner epics: [mcb-g09f] (Snyk) and [mcb-iboq] (Semgrep), both labeled `plano`.

## Objective and done criteria

Reach zero untriaged High/Critical findings: Snyk (87 issues) and Semgrep
(28 findings) resolved, accepted or dismissed with a reason under ADR-059
(Mimosa advisory triage, rules D1–D5). Done when both component epics are closed
or each remaining finding has a recorded decision.

## Queue

1. [mcb-g09f] (P0, epic) Snyk: marlonsc/mcb — 87 issues (C1/H0/M5/L81).
2. [mcb-iboq] (P1, epic) Semgrep: remediation SAST — 1 repo, 28 findings.
3. [mcb-iboq.1] (P1) Semgrep: marlonsc/mcb — 28 findings (H26/M2/L0).

## Backlog

- Low-severity findings stay under their epics; they are triaged by ADR-059, not
  silently closed.

## External dependencies and decisions

- ADR-059 D1–D5 govern triage; a dismissal needs its recorded rule and reason.
- Scanner availability and reports are owned by the security tooling; a missing
  report is RED, not "clean".
- Dependency-driven findings route to `07-dependencias-upstream.md` when the fix is a
  tree-sitter grammar bump; any other dependency finding opens a bead under `mcb-6fdi`.

## History

- 2026-12-12: plan file created; `mcb-g09f` and `mcb-iboq` are the co-owner epics
  (wrapper `mcb-lkrv` dissolved).
