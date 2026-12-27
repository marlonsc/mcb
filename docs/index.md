# mcb-scripts Documentation

<!-- TOC START -->

- [Start Here](#start-here)
- [Public Surface Summary](#public-surface-summary)
- [Collection Rules](#collection-rules)
- [Quality Gates](#quality-gates)
- [Governance Pointer](#governance-pointer)

<!-- TOC END -->

<!-- AUTO-GENERATED — DO NOT EDIT MANUALLY -->

- Version: `0.4.0`
- Project class: `domain`
- Package: `mcb_scripts`
- Description: Repository-local automation helpers for MCB

This project portal is generated from `pyproject.toml`, package exports, and real
docstrings.

## Start Here

- [Guides](guides/README.md)
- [API Reference](api-reference/README.md)
- [Generated API Overview](api-reference/generated/overview.md)
- [Generated Module Index](api-reference/generated/modules/index.md)

## Public Surface Summary

::: mcb_scripts

    options:
      members: false
      show_root_heading: false
      show_root_toc_entry: false
      show_source: false

## Collection Rules

Read [`/flext/AGENTS.md`](https://github.com/flext-sh/flext/blob/0.12.0-dev/AGENTS.md)
and this project's `AGENTS.md` for the current authority chain, execution boundaries and
required validation.

## Quality Gates

Consult `make help` for the current command surface. Local agents use `ai-hub run --
COMMAND`, for example `ai-hub run -- make lints`. Keep bootstrap, internal recipes,
hooks and CI direct. `make setup` installs the committed frozen locks; only `make upg`
resolves updates and writes locks. After source changes, run `make gen` to regenerate
managed files and lazy exports, then `make lints` and incremental `make tests`. Commit
hooks and CI own `make check`. Run `make check-full` and `make tests-full` only on
explicit operator request. Both check forms converge generation, repairs and formatting
locally before verifying their selected phase. In CI and commit hooks, checking runs
without repairs or publication. Outside commit hooks, complete checking adds projection
and documentation validation. Environment setup delegates tool provisioning to Mise and
project/workspace installation to native uv declarations and locks. Python runs the
installed project; no custom Python bootstrap or lock parser precedes installation.

See [`/flext/AGENTS.md`](https://github.com/flext-sh/flext/blob/0.12.0-dev/AGENTS.md)
for the build, test, and Python quality gates.

## Governance Pointer

- Engineering law:
  [`/flext/AGENTS.md`](https://github.com/flext-sh/flext/blob/0.12.0-dev/AGENTS.md)
- Governance + ADRs:
  [`/flext/docs/GOVERNANCE.md`](https://github.com/flext-sh/flext/blob/0.12.0-dev/docs/GOVERNANCE.md)
- Skills index:
  [`/flext/.agents/skills/`](https://github.com/flext-sh/flext/tree/0.12.0-dev/.agents/skills/)
- Onboarding:
  [`/flext/docs/guides/onboarding.md`](https://github.com/flext-sh/flext/blob/0.12.0-dev/docs/guides/onboarding.md)
