# 03 — v0.4.1 AuthZ and AgentSession

<!-- TOC START -->

- [Objective and done criteria](#objective-and-done-criteria)
- [Queue](#queue)
- [Backlog](#backlog)
- [External dependencies and decisions](#external-dependencies-and-decisions)
- [History](#history)

<!-- TOC END -->

Owner epic: [mcb-9cft] (label `plano`).

## Objective and done criteria

Close the v0.4.1 release scope: AuthZ hardening, AgentSession schema and
webhook/OTEL ingress, under ADR-056 (multitenant isolation and OIDC boundary) and
ADR-057 (multi-agent coordination SSOT). Done when `mcb-9cft` and its open
children are closed, the AgentSession payload conforms to the cosmos
`agent-session.schema.json`, and the merged revision is green.

## Queue

1. [mcb-6pjx.1.2] (P1) A2: RequestPrincipal (reuse OrgContext) + Keycloak JWT
   validation + scope enforcement.
2. [mcb-6pjx.1.5] (P2) A4: AgentSession conforms to cosmos
   agent-session.schema.json (+migration) — blocked by `mcb-6pjx.1.2`.
3. [mcb-6pjx.1.6] (P3) A5: OTEL spans for session lifecycle
   (EvidenceBundle/ToolCallEvent shape) — blocked by `mcb-6pjx.1.5`.
4. [mcb-6pjx.1.7] (P3) A6: webhook ingress (cosmos-hook) -> create AgentSession —
   blocked by `mcb-6pjx.1.5`.

## Backlog

- The P3 items (`.1.6`, `.1.7`) wait for the queue above; no extra proposal is filed.

## External dependencies and decisions

- The AgentSession schema is owned by cosmos: a divergence is resolved against the
  published schema, never by a local fork.
- Keycloak/OIDC configuration is an external runtime dependency.
- AuthZ changes touch security: review follows ADR-059 triage when an advisory is
  involved.

## History

- 2026-12-12: plan file created; `mcb-9cft` promoted to plan owner (wrapper
  dissolved).
