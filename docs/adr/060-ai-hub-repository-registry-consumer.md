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
  - [D6: This checkout's data under legacy project ids moves to the resolved id](#d6-this-checkouts-data-under-legacy-project-ids-moves-to-the-resolved-id)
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
- `RepositoryRegistrySnapshot::project_for_remote` selects the entry whose canonical or
  mirror origin names the same repository path, without case. SSH, HTTPS and SSH-config
  host aliases reach the same repository, so the host part does not identify it.
- One parser owns remote identity:
  `mcb_utils::utils::vcs_context::parse_org_and_project_from_remote_url`.
  - It accepts SCP-style remotes, SSH-config aliases, and `ssh://`, `git://`, `http://`
    and `https://` URLs with an optional user and port.
  - It removes `.git` in any case and keeps the full namespace path, so GitLab subgroups
    give `("group", "sub/repo")`.
- Adapter: `mcb_providers::repository_registry::AiHubRepositoryRegistry`, registered in
  the linkme registry as `ai-hub` (`DEFAULT_REPOSITORY_REGISTRY_PROVIDER`).
  - Each call has a 30-second deadline (`AI_HUB_COMMAND_TIMEOUT`).
  - A child process that misses the deadline is stopped (`kill_on_drop`).
- The provider is injected: `McpBootstrapProviders::repository_registry`.
  - Production: the Loco initializer resolves the linkme `ai-hub` provider for the
    process home.
  - Tests:
    - Every in-process bootstrap injects
      `RepositoryRegistryProviderConfig::with_home(<empty temp dir>)`, so only that
      home's managed roots are searched. A guard test asserts that this adapter is
      unavailable.
    - Tests that spawn the `mcb` binary give it `HOME`, `XDG_DATA_HOME` and
      `XDG_CONFIG_HOME` under an empty directory beside their test database.
  - A test therefore never reaches the host's `ai-hub` or writes the operator's
    registry.
- The async composition root (`build_mcp_server_bootstrap`) awaits
  `RuntimeDefaults::discover` on the Tokio runtime that owns the child process.
  `McpServer::new` receives the discovered defaults; it no longer blocks on discovery.

### D3: The AI Hub executable comes from its managed roots

The adapter takes the first executable `ai-hub` file under the roots AI Hub installs into
(`host_runtime.user_bin.managed_roots`), in this order:

1. `$HOME/.local/bin`;
2. `$HOME/.local/share/mise/shims`;
3. `${XDG_DATA_HOME:-$HOME/.local/share}/ai-hub/host-tools/current/bin`.

The caller's `PATH` is never read. The relative roots live in
`mcb_utils::constants::vcs`.

### D4: Boot discovery reads, then registers

The workspace's origin is the URL `git remote get-url origin` prints. An empty answer, or
Git's `origin` placeholder for a remote without a URL, is not an origin.

When the origin parses, `RuntimeDefaults::discover_from_path` takes these steps:

1. **Resolve:** read the registry with `show`. If an entry names the origin, its project
   id becomes `project_id`.
2. **Register:** only when no entry names the origin, call `register` on the workspace
   root and use the project id of the entry AI Hub returns.

A workspace without an origin is never sent for registration, because AI Hub refuses it
with a typed error. `org_id` still comes from the origin's owner.

### D5: Without AI Hub, discovery continues with a warning

- If no managed root holds the executable, mcb logs a WARNING.
- If AI Hub fails or misses the deadline, mcb logs a WARNING with the exact error.
- In both cases `project_id` is `owner/repo` of the origin. This is the same key form the
  registry writes, so data does not split between hosts with and without AI Hub.
- Without a parseable origin, mcb logs a WARNING and discovers no project id.
- The server always boots.

### D6: This checkout's data under legacy project ids moves to the resolved id

Operator decision of 2026-12-24: "Migrar os dados". The decision covers this project's
data, not that of another repository that happens to share a legacy id.

`RuntimeDefaults::legacy_project_ids` lists the ids the checkout's data may carry, in
precedence order:

1. the repository path the SCP parser stored before this ADR (`repo`, or `sub/repo` for
   a nested group);
2. the first segment after the owner, which the former HTTPS parser stored for nested
   groups (`sub`);
3. the `owner/repo` form, when the registry key is different.

Before the server is built, the composition root calls
`ProjectKeyRepository::rekey_project` with those ids, the resolved id and the
checkout's identity: its repository id, workspace root and lowercased origin path.
`SeaOrmProjectKeyRepository`, the storage owner, does the work with the SeaORM query
builder. There is no raw SQL string.

- **Ownership first:** a legacy id is moved only when two conditions hold:
  - at least one of its rows names this checkout: `repo_id` in `session_summaries`,
    `tool_calls` or the observation metadata, a `repositories` origin or `local_path`, or
    a `worktrees` path;
  - none of its rows names another repository: a different `repo_id`, or a
    `repositories` origin of another repository.

  A legacy id that fails either condition is not moved. It may be a basename shared with
  another repository, or a key without evidence. The bootstrap logs one WARNING naming
  the key, its row count and the reason. mcb has no admin data command, so moving such a
  key stays an operator decision.

- **Atomic and complete:** one transaction moves the `project_id` of every table in
  `PROJECT_SCOPED_TABLES`:
  - the tables: `agent_sessions`, `branches`, `error_patterns`, `issue_labels`,
    `observations`, `plans`, `project_decisions`, `project_issues`, `project_phases`,
    `repositories`, `session_summaries`, `tool_calls`, `workflow_sessions` and
    `worktrees`;
  - a schema test keeps this list equal to every table that has a `project_id` column,
    minus `INDEX_NAMESPACE_TABLES`.

- **Index tables untouched:** `INDEX_NAMESPACE_TABLES` (`collections`, `file_hashes`)
  are keyed by the index namespace, not by this id.

- **Merge without loss:** no unique constraint of the moved tables includes
  `project_id`. When the canonical id already holds rows, the move is a merge that loses
  nothing, and the report says `merged`.

- **The auto-created `projects` row:**
  - When no canonical row exists, the row of the first owned legacy id, in the order
    above, takes the canonical id.
  - Every other owned legacy row stays, and so do all of them when a canonical row
    exists. Each kept row is reported.
  - Nothing that was not moved is deleted.

- **Idempotent:** a rerun moves nothing.

- **Logging:** a move logs one INFO line with the total, the count per table and the kept
  legacy rows.

- **Failures:** a storage error fails the bootstrap with the typed database error, and
  the transaction leaves the data unchanged.

## Consequences

- For a workspace with a Git origin, on a host with AI Hub, mcb resolves `project_id`
  through the registry. Only entries missing from the registry are registered through
  AI Hub.
- This checkout's data stored before this ADR, or under the other key form, is moved to
  the resolved id at boot. A legacy id whose ownership is not proven stays, with a
  WARNING.
- mcb depends on AI Hub only at runtime and only through its CLI. There is no library or
  file coupling.
- For a workspace with a Git origin and an available AI Hub executable, mcb spawns one
  AI Hub process to read the registry. It spawns a second one only when the workspace is
  new to the registry.

## References

- [AI Hub ADR-0054](https://github.com/datacosmos-br/ai-hub/blob/dev/docs/adr/0054-repository-registry-ssot-in-xdg-config.md)
  §F2b, item 5: the mcb consumer contract.
- [AI Hub ADR-0048](https://github.com/datacosmos-br/ai-hub/blob/dev/docs/adr/0048-agent-config-projector.md#amendment-2026-12-04-hook-binaries-resolve-under-the-managed-roots-only):
  executables resolve under the managed roots only.
- [ADR 053: Shared Provider Resolution](053-shared-provider-resolution.md).
- [ADR 054: mcb-utils Innermost Crate](054-mcb-utils-innermost-crate.md).
- [docs/MCP_TOOLS.md](../MCP_TOOLS.md#plugin-based-workspace-discovery).
