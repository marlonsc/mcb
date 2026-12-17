# mcb-scripts

<!-- TOC START -->

- [Purpose](#purpose)
- [Module Map](#module-map)
- [Collection Rules](#collection-rules)
- [Operation Flow](#operation-flow)
- [Integration Points](#integration-points)
- [Quality Gates](#quality-gates)
- [Governance Pointer](#governance-pointer)

<!-- TOC END -->

<!-- AUTO-GENERATED — DO NOT EDIT MANUALLY -->

**Version**: `0.4.0` | **Python**: see `pyproject.toml` `requires-python` | **Project
class**: `domain`

> **Alpha (0.12.0).** This package is alpha quality. Every package in the workspace must
> be re-checked and re-validated at 0.12.0 before any promotion beyond alpha; treat
> interfaces as unstable.

## Purpose

Repository-local automation helpers for MCB

## Module Map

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

## Operation Flow

- Public surface: see [`docs/index.md`](docs/index.md) and
  [`docs/api-reference/README.md`](docs/api-reference/README.md).
- Generated module overview:
  [`docs/api-reference/generated/overview.md`](docs/api-reference/generated/overview.md).
- Settings env prefix: see project `pyproject.toml` `[tool.flext]` and `FlextSettings`
  ConfigDict.

## Integration Points

- Parent FLEXT chain: read this project's `pyproject.toml` `dependencies` array filtered
  by `flext-*`. The FLEXT cascade is encoded in the inheritance lists of the facade
  classes listed under Module Map above.
- Public extensions exposed by this project: `McbScriptsBaseCommandSettings`,
  `McbScriptsBaseSettings`, `McbScriptsConstants`, `McbScriptsModels`,
  `McbScriptsProtocols`, `McbScriptsQltyCategory` (+5 more).
- Library abstraction boundaries: see the project `AGENTS.md` and the referenced parent
  architecture rules.

## Quality Gates

Consult `make help` for the current command surface. Each verb performs its declared
operation. `make setup` installs the committed frozen locks; only `make upg` resolves
updates and writes locks. Ordinary validation uses `make check` (primary by default) and
incremental `make tests`. Request `make check-full` and `make tests-full` on demand or
when the active acceptance requires complete evidence. Both check forms converge
generation, repairs and formatting locally before verifying their selected phase. In CI
and commit hooks, checking runs without repairs or publication. Outside commit hooks,
complete checking adds projection and documentation validation. Environment setup
delegates tool provisioning to Mise and project/workspace installation to native uv
declarations and locks. Python runs the installed project; no custom Python bootstrap or
lock parser precedes installation.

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
- Full project portal: [`docs/index.md`](docs/index.md).
