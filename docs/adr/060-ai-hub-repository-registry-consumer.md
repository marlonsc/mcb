# ADR 060: AI Hub Repository Registry Consumer

<!-- TOC START -->

- [Status](#status)
- [Context](#context)
- [Decision](#decision)
  - [D1: The registry is reached only through AI Hub](#d1-the-registry-is-reached-only-through-ai-hub)
  - [D2: Port and adapter](#d2-port-and-adapter)
  - [D3: The AI Hub executable comes from its managed roots](#d3-the-ai-hub-executable-comes-from-its-managed-roots)
  - [D4: Boot discovery reads, then registers](#d4-boot-discovery-reads-then-registers)
  - [D5: Without AI Hub, discovery continues with a warning](#d5-without-ai-hub-discovery-continues-with-a-warning)
- [Consequences](#consequences)
- [References](#references)

<!-- TOC END -->

## Status

Proposed (2026-12-24)

## Context

AI Hub owns one repository registry per host: `$XDG_CONFIG_HOME/ai-hub/repositories.yaml`
([AI Hub ADR-0054](https://github.com/datacosmos-br/ai-hub/blob/dev/docs/adr/0054-repository-registry-ssot-in-xdg-config.md)).
Each entry is keyed by a project id and holds the repository's canonical and mirror
origins, among other facts. AI Hub is the registry's only writer.

The operator decided on 2026-12-17 that mcb plays both roles, "sim, mas via interface e
comunicação com o ai-hub". mcb reads repositories through AI Hub. When it finds a
workspace outside the registry, it asks AI Hub to register that workspace. It never reads
or writes the YAML file.

Before this ADR, mcb's boot discovery derived `project_id` only from the `origin` remote
of the workspace (`owner/repo` → `repo`). That value can differ from the project id the
registry and the other host components use.

## Decision

### D1: The registry is reached only through AI Hub

mcb uses the two public AI Hub verbs of ADR-0054 and nothing else:

- read: `ai-hub repositories show [--project ID] --as-json` prints the
  `RepositoriesShowReport` (`registry_file`, `projects`: project id → entry);
- register: `ai-hub repositories detect --apply --path CHECKOUT --as-json` prints the
  `RepositoriesApplyReport` (`registry_file`, `written`, `projects`: the entry AI Hub now
  holds for that checkout).

mcb reads only `canonical_remote` and `mirror_remotes` from each entry and ignores the
other fields. A new AI Hub field therefore never breaks mcb.

### D2: Port and adapter

- Domain port: `mcb_domain::ports::RepositoryRegistryProvider` (`is_available`, `show`,
  `register`), with the value types `RepositoryRegistrySnapshot` and
  `RegisteredRepository`.
- `RepositoryRegistrySnapshot::project_for_remote` selects the entry one of whose origins
  names the same `owner/repo`, without case. SSH, HTTPS and SSH-config host aliases reach
  the same repository, so the host part does not identify it. The shared parser is
  `mcb_utils::utils::vcs_context::parse_org_and_project_from_remote_url`.
- Adapter: `mcb_providers::repository_registry::AiHubRepositoryRegistry`, registered in
  the linkme registry as `ai-hub` (`DEFAULT_REPOSITORY_REGISTRY_PROVIDER`).
- The composition root resolves the provider and injects it into
  `RuntimeDefaults::discover`.

### D3: The AI Hub executable comes from its managed roots

The adapter takes the first executable `ai-hub` file under the roots AI Hub installs into
(`host_runtime.user_bin.managed_roots`), in this order:

1. `$HOME/.local/bin`;
2. `$HOME/.local/share/mise/shims`;
3. `${XDG_DATA_HOME:-$HOME/.local/share}/ai-hub/host-tools/current/bin`.

The caller's `PATH` is never read. The relative roots live in
`mcb_utils::constants::vcs`.

### D4: Boot discovery reads, then registers

When the workspace has a Git `origin`, `RuntimeDefaults::discover_from_path` takes these
steps:

1. Read the registry with `show`.
2. If an entry names the workspace's origin, use that entry's project id as `project_id`.
3. Otherwise, call `register` on the workspace root and use the project id of the entry
   AI Hub returns.

A workspace without an origin is never sent for registration, because AI Hub refuses it
with a typed error. `org_id` still comes from the origin's owner.

### D5: Without AI Hub, discovery continues with a warning

- If no managed root holds the executable, mcb logs a WARNING and keeps the previous
  discovery, where `project_id` is the repository name of the origin.
- If AI Hub runs but fails, for example with a typed refusal for disagreeing metadata,
  mcb logs the exact error at error level and keeps the same discovery.
- The server always boots.

## Consequences

- On a host with AI Hub, mcb's `project_id` is the registry's project id. Every
  workspace mcb opens is registered through AI Hub.
- mcb depends on AI Hub only at runtime and only through its CLI. There is no library or
  file coupling.
- On each boot, mcb spawns one AI Hub process to read the registry, and a second one only
  when the workspace is new to the registry.

## References

- [AI Hub ADR-0054](https://github.com/datacosmos-br/ai-hub/blob/dev/docs/adr/0054-repository-registry-ssot-in-xdg-config.md)
  §F2b, item 5: the mcb consumer contract.
- [AI Hub ADR-0048](https://github.com/datacosmos-br/ai-hub/blob/dev/docs/adr/0048-agent-config-projector.md#amendment-2026-12-04-hook-binaries-resolve-under-the-managed-roots-only):
  executables resolve under the managed roots only.
- [ADR 053: Shared Provider Resolution](053-shared-provider-resolution.md).
- [ADR 054: mcb-utils Innermost Crate](054-mcb-utils-innermost-crate.md).
- [docs/MCP_TOOLS.md](../MCP_TOOLS.md#plugin-based-workspace-discovery).
