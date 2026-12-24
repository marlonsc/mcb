# @flext-generated: full

# @flext-owner: flext-infra/config/codegen.yaml + flext-infra/src/flext_infra/templates/project/base/Makefile.j2
# @flext-adjust: edit the owner configuration or template; never this projection
# @flext-regenerate: make check
# mcb-scripts — generated project interface.
# Managed by flext-infra codegen conform for new and existing repositories.
# === SECTION: header (managed) ===
# Source: template (base/Makefile.j2)
# Free: no
# End SECTION: header

override SHELL := /bin/sh

# The verb detects its context natively before host admission or shell
# probes (ADR-037): GitHub Actions exports GITHUB_ACTIONS=true and prek
# exports PREK_HOOK_STAGE to every Git hook it runs. Callers pass no context
# parameter; a bare `make <verb>` verifies in CI, runs the commit-stage gates
# in the pre-commit hook and the local gate set in the pre-push hook, always
# in the primary check phase.
ifeq ($(GITHUB_ACTIONS),true)
override CI := Y
else ifeq ($(PREK_HOOK_STAGE),pre-commit)
override CI := C
else ifeq ($(PREK_HOOK_STAGE),pre-push)
override CI := N
endif
# The one CI predicate: nonempty only in the CI context. Deferred, so every
# consumer reads the context variable as it stands at its own expansion.
override IN_CI = $(filter Y,$(CI))
# A phase inherited from the caller's environment never selects the complete
# check in a natively detected CI or hook context; check-full passes its phase
# on the private submake's command line, which this does not touch.
ifneq ($(filter true,$(GITHUB_ACTIONS))$(filter pre-commit pre-push,$(PREK_HOOK_STAGE)),)
ifeq ($(origin CHECK_PHASE),environment)
override CHECK_PHASE := primary
endif
endif

# === SECTION: host admission (managed) ===
# Source: config:make.admission (ADR-032 host admission and run limits)
# On the shared host (never on a CI runner) PYTHON_CPU_COUNT sizes Python
# worker pools to max_processes CPUs. Operator order 2026-12-08: no verb,
# recipe or $(shell) is ever wrapped in a transient service or scope launcher;
# wrapping one is a grave offense, so this section owns no SHELL or .SHELLFLAGS override. No
# verb refuses on load: heavy routes wait in the per-host FIFO gate queue
# (ADR-032), pointed at the ADR-0044 host pressure snapshot when it exists, and
# every other verb always starts; a mod without RULES is the full form,
# named mod-full; check-full and a check without CHECK_PHASE=primary use the
# full check form outside the commit stage. Overrides apply when
# the invocation names exactly one verb.
# The default phase is assigned before admission reads it, so a bare
# `make check` is the primary form and never the gated check-full.
CHECK_PHASE ?= primary
# The per-user state home, derived exactly as the gate-admission owner does.
override FLEXT_STATE_HOME := $(or $(value XDG_STATE_HOME),$(value HOME)/.local/state)
ifeq ($(MAKELEVEL)$(IN_CI),0)
override ADMISSION_VERBS := $(or $(MAKECMDGOALS),$(.DEFAULT_GOAL),help)
override ADMISSION_VERBS := $(foreach verb,$(ADMISSION_VERBS),$(if $(filter mod,$(verb)),$(if $(strip $(RULES)),mod,mod-full),$(verb)))
override ADMISSION_VERBS := $(foreach verb,$(ADMISSION_VERBS),$(if $(filter check,$(verb)),$(if $(filter primary,$(CHECK_PHASE))$(filter C,$(CI)),check,check-full),$(verb)))
override ADMISSION_VERBS := $(foreach verb,$(ADMISSION_VERBS),$(if $(and $(filter check-full,$(verb)),$(filter C,$(CI))),check,$(verb)))
override ADMISSION_VERB := $(if $(word 2,$(ADMISSION_VERBS)),,$(ADMISSION_VERBS))
override ADMISSION_MAX_PROCESSES := 1
override ADMISSION_PRESSURE_FILE := $(FLEXT_STATE_HOME)/flext/host-pressure.json
ifneq ($(wildcard $(ADMISSION_PRESSURE_FILE)),)
export FLEXT_GATE_ADMISSION_PRESSURE_FILE := $(ADMISSION_PRESSURE_FILE)
endif
export PYTHON_CPU_COUNT := $(ADMISSION_MAX_PROCESSES)
endif
# Serialize workspace writers by physical root. Only shared Mise writes
# need the host lock. Recursive setup and upg inherit the workspace lock.
override export MISE_WRITER_LOCK := $(FLEXT_STATE_HOME)/flext/gate-admission/v1/provision.lock
override MISE_WRITE = flock "$$MISE_WRITER_LOCK"
# Native post-install scans every config tracked in the writer's state.
# Keep that inventory local. Trust and the shared tool store stay unchanged.
override MISE_INSTALL_WRITE = $(MISE_WRITE) env MISE_STATE_DIR="$${PROVISION_LOCK%/*}/mise"
override MISE_ENSURE = sh -ec '"$$@" --dry-run-code || { status=$$?; [ "$$status" -eq 1 ] || exit "$$status"; exec $(MISE_INSTALL_WRITE) "$$@"; }' mise-ensure
override export PROVISION_LOCK = $(FLEXT_STATE_HOME)/$(dir flext/gate-admission/v1/provision.lock)workspaces$(RUNTIME_ROOT)/$(notdir flext/gate-admission/v1/provision.lock)
override PROVISION_LOCK_HELD = $(and $(findstring $(PROVISION_LOCK),$(value FLEXT_PROVISION_LOCK_HELD)),$(findstring $(value FLEXT_PROVISION_LOCK_HELD),$(PROVISION_LOCK)))
override PROVISION_LOCKED = $(if $(PROVISION_LOCK_HELD),$(SELF_MAKE),lock="$$PROVISION_LOCK"; if [ "$${lock#/}" = "$$lock" ]; then printf 'ERROR: the provision lock needs an absolute XDG_STATE_HOME or HOME; got %s\n' "$$lock" >&2; exit 2; fi; if ! command -v flock >/dev/null 2>&1; then printf 'ERROR: setup and upg serialize on flock from util-linux or busybox; it is not installed\n' >&2; exit 2; fi; mkdir -p "$${lock%/*}" || exit 2; FLEXT_PROVISION_LOCK_HELD="$$lock" flock "$$lock" $(SELF_MAKE))
# Bound concurrency within each workspace.
override export UV_CONCURRENT_INSTALLS := 1
override export UV_CONCURRENT_DOWNLOADS := 1
override export UV_CONCURRENT_BUILDS := 1
override export MISE_JOBS := 1
# End SECTION: host admission
ifneq ($(strip $(MAKEFILES)),)
$(error MAKEFILES makes the selected project Makefile ambiguous; invoke one project Makefile directly)
endif
# Freeze the physical GNU Make before activating the toolchain. A bare name
# can resolve through a Mise shim that is not the GNU Make running this file.
# Only the identity probe discards inherited Make flags: -p prefixes its banner.
override SELF_MAKE_EXECUTABLE := $(shell \
	invoker="$(MAKE_COMMAND)"; \
	case "$$invoker" in (*/*) search= ;; (*) search="$$PATH:" ;; esac; \
	while :; do \
		candidate="$$invoker"; \
		if [ -n "$$search" ]; then \
			directory="$${search%%:*}"; search="$${search#*:}"; \
			candidate="$${directory:-.}/$$invoker"; \
		fi; \
		if [ -f "$$candidate" ] && [ -x "$$candidate" ]; then \
		physical="$$( set -eu; \
physical_file="$$candidate"; \
if [ -z "$${physical_file}" ]; then printf 'ERROR: physical file discovery requires one nonempty path\n' >&2; exit 2; fi; \
set --; \
while :; do \
	case "$${physical_file}" in (/*) ;; (*) physical_file="$$(pwd -P)/$${physical_file}" ;; esac; \
	physical_parent="$$(dirname "$${physical_file}")"; \
	physical_name="$${physical_file##*/}"; \
	physical_parent="$$(cd "$${physical_parent}" && pwd -P)"; \
	physical_file="$${physical_parent}/$${physical_name}"; \
	if [ ! -L "$${physical_file}" ]; then \
		if [ ! -f "$${physical_file}" ]; then printf 'ERROR: physical file is not an existing regular file: %s\n' "$${physical_file}" >&2; exit 2; fi; \
		printf '%s\n' "$${physical_file}"; exit 0; \
	fi; \
	for previous_file; do \
		if [ "$${previous_file}" = "$${physical_file}" ]; then printf 'ERROR: physical file link cycle: %s\n' "$${physical_file}" >&2; exit 2; fi; \
	done; \
	set -- "$$@" "$${physical_file}"; \
	link_target="$$(readlink "$${physical_file}")"; \
	case "$${link_target}" in (/*) physical_file="$${link_target}" ;; (*) physical_file="$${physical_parent}/$${link_target}" ;; esac; \
done )" || exit; \
		case "$$(unset MAKEFLAGS MFLAGS GNUMAKEFLAGS; LC_ALL=C "$$physical" --version 2>/dev/null)" in \
			('GNU Make '*) printf '%s\n' "$$physical"; exit 0 ;; \
		esac; \
		fi; \
		[ -n "$$search" ] || exit 1; \
	done)
ifneq ($(.SHELLSTATUS),0)
$(error Cannot resolve physical GNU Make executable: $(MAKE_COMMAND))
endif
ifeq ($(strip $(SELF_MAKE_EXECUTABLE)),)
$(error Current Make executable has no physical path: $(MAKE_COMMAND))
endif
.DEFAULT_GOAL := help

# Contract display never provisions or requires native workspace tools.
VERB_CONTRACT := $(filter 1 TRUE Y YES true y yes True Yes,$(OPTIONS) $(HELP))

# Capture the selected approval mode before any project-owned include.
ifeq ($(strip $(CI)),Y)
override APPROVAL_CONTEXT := Y
ifneq ($(filter $(if $(VERB_CONTRACT),,upg) _upg% _provision-upg,$(MAKECMDGOALS)),)
# Only the Release job that stamps a version may relock in CI. That mode never
# upgrades: it records the stamped version in the existing root UV lock, and
# the release refuses any other lock change.
ifneq ($(UPG_RELEASE_LOCK)/$(GITHUB_JOB)/$(GITHUB_WORKFLOW_REF),1/version/$(GITHUB_REPOSITORY)/.github/workflows/release.yml@$(GITHUB_REF))
$(error Resolution and member propagation are forbidden in CI)
endif
endif
endif

# The executed Mise is the pinned release inside Mise's own data directory
# (toolchain.mise_bootstrap); the shared ~/.local/bin/mise belongs to another
# owner and is never read or written here (flext-s2ugf.2.5).
ifeq ($(OS),Windows_NT)
override MISE_DATA_ROOT := $(shell cygpath --unix "$(or $(MISE_DATA_DIR),$(LOCALAPPDATA)/mise)")
override BOOTSTRAP_MISE := $(MISE_DATA_ROOT)/installs/github-jdx-mise/2026.12.1/bin/mise.exe
else
override MISE_DATA_ROOT := $(or $(MISE_DATA_DIR),$(or $(XDG_DATA_HOME),$(HOME)/.local/share)/mise)
override BOOTSTRAP_MISE := $(MISE_DATA_ROOT)/installs/github-jdx-mise/2026.12.1/bin/mise
endif

# Git 2.38+ refuses the local file protocol uv uses to materialize its cached
# git checkouts (`git clone --no-hardlinks <uv cache db> <checkout>`). Admit it
# for this process tree only; global Git configuration stays untouched. Append
# to any caller-declared GIT_CONFIG_COUNT so an inherited policy can never hide
# the uv cache transport.
GIT_CONFIG_ALLOW_INDEX := $(if $(strip $(GIT_CONFIG_COUNT)),$(strip $(GIT_CONFIG_COUNT)),0)
GIT_CONFIG_KEY_$(GIT_CONFIG_ALLOW_INDEX) := protocol.file.allow
GIT_CONFIG_VALUE_$(GIT_CONFIG_ALLOW_INDEX) := always
GIT_CONFIG_COUNT := $(shell expr $(GIT_CONFIG_ALLOW_INDEX) + 1)
export GIT_CONFIG_COUNT
$(eval export GIT_CONFIG_KEY_$(GIT_CONFIG_ALLOW_INDEX))
$(eval export GIT_CONFIG_VALUE_$(GIT_CONFIG_ALLOW_INDEX))

# === SECTION: project identity (managed) ===
# Source: config:make_profile
MAKE_PROFILE := standalone
# === SECTION: workspace subprojects (managed) ===
# Source: config:workspace_subprojects (list), config:workspace_repositories (list)
# Computed: traversal projects observed members; provisioning reads local .gitmodules.
WORKSPACE_SUBPROJECTS :=
# End SECTION: project identity

# === SECTION: public boundary (managed) ===
# The Makefile validates no caller input. Every verb
# always applies; a mistyped variable fails where the verb consumes it, and an
# unconsumed variable is ignored.
export CHECK_PHASE MARKER
PYTEST_REPORTS_DIR := .reports/tests
override export FLEXT_PYTEST_REPORTS_RAW := $(value PYTEST_REPORTS_DIR)
# End SECTION: public boundary

# === SECTION: derived paths (managed) ===
# Source: computed (git rev-parse, MAKEFILE_LIST, physical path readers)
# Rule: PROJECT_ROOT is the checkout that OWNS this Makefile, never the caller's
# CWD. Deriving it from `pwd -P` made a member validate whatever tree the
# caller happened to stand in: `make -f <member>/Makefile` invoked from the
# superproject resolved RUFF_PATHS to the SUPERPROJECT's src/tests, so the
# member linted files it does not even contain. With many shared worktrees that
# silently validates the wrong tree.
# Capture the one selected Makefile before any project include. GNU Make's
# filename-list functions split whitespace inside a legitimate physical path.
override SELF_MAKEFILE := $(shell set -eu; \
physical_file="$(MAKEFILE_LIST)"; \
if [ -z "$${physical_file}" ]; then printf 'ERROR: physical file discovery requires one nonempty path\n' >&2; exit 2; fi; \
set --; \
while :; do \
	case "$${physical_file}" in (/*) ;; (*) physical_file="$$(pwd -P)/$${physical_file}" ;; esac; \
	physical_parent="$$(dirname "$${physical_file}")"; \
	physical_name="$${physical_file##*/}"; \
	physical_parent="$$(cd "$${physical_parent}" && pwd -P)"; \
	physical_file="$${physical_parent}/$${physical_name}"; \
	if [ ! -L "$${physical_file}" ]; then \
		if [ ! -f "$${physical_file}" ]; then printf 'ERROR: physical file is not an existing regular file: %s\n' "$${physical_file}" >&2; exit 2; fi; \
		printf '%s\n' "$${physical_file}"; exit 0; \
	fi; \
	for previous_file; do \
		if [ "$${previous_file}" = "$${physical_file}" ]; then printf 'ERROR: physical file link cycle: %s\n' "$${physical_file}" >&2; exit 2; fi; \
	done; \
	set -- "$$@" "$${physical_file}"; \
	link_target="$$(readlink "$${physical_file}")"; \
	case "$${link_target}" in (/*) physical_file="$${link_target}" ;; (*) physical_file="$${physical_parent}/$${link_target}" ;; esac; \
done)
ifneq ($(.SHELLSTATUS),0)
$(error Cannot authenticate selected Makefile: $(MAKEFILE_LIST))
endif
override MAKEFILE_ROOT := $(shell dirname -- "$(SELF_MAKEFILE)")
ifneq ($(.SHELLSTATUS),0)
$(error Cannot resolve selected Makefile directory: $(SELF_MAKEFILE))
endif
override export PROJECT_ROOT := $(MAKEFILE_ROOT)
# Make-run Mise reads exactly this checkout's .mise.toml as trusted, never a
# whole tree. The shared trust store is written only by the selected readers'
# `mise trust` of this .mise.toml: setup's lock-pinned reader (reader-trust) and
# upg's declared reader; a newer PATH Mise rewrites entries the lock-pinned
# reader needs (flext-s2ugf.2.5). Set before any parse-time Mise read.
override MISE_PATH_LIST_SEPARATOR := $(if $(filter Windows_NT,$(OS)),;,:)
override export MISE_TRUSTED_CONFIG_PATHS := $(PROJECT_ROOT)/.mise.toml
# The common tests verb runs the complete configured target. Only the typed
# TESTS selection of `make tests` narrows it, through the CLI boundary that
# validates every entry; the target itself is never caller-selectable.
override export FLEXT_PYTEST_TARGET_RAW := tests
override export TESTS := $(value TESTS)
# === SECTION: REPOSITORY_ROOT isolation (managed) ===
# Source: authenticated physical Git boundary and governed native UV membership.
# Discovery clears repository selectors inherited from recursive Make before
# electing a new boundary. Git credential configuration remains unchanged.
override GIT_LOCAL_ENV_KEYS := $(shell unset GIT_CEILING_DIRECTORIES && git rev-parse --local-env-vars)
ifneq ($(.SHELLSTATUS),0)
$(error Cannot read Git repository-local environment variable names)
endif
override GIT_DISCOVERY_ROOT := $(shell set -eu; \
unset GIT_CEILING_DIRECTORIES; \
for git_local_key in $(GIT_LOCAL_ENV_KEYS); do \
	case "$${git_local_key}" in (GIT_CONFIG|GIT_CONFIG_PARAMETERS|GIT_CONFIG_COUNT) ;; (*) unset "$${git_local_key}" ;; esac; \
done; \
project_root="$(MAKEFILE_ROOT)"; \
case "$${project_root}" in (/*) ;; (*) printf 'ERROR: workspace discovery requires an absolute project directory: %s\n' "$${project_root}" >&2; exit 2 ;; esac; \
project_root="$$(cd "$${project_root}" && pwd -P)"; \
git_parent="$${project_root}"; \
case "$${git_parent}" in (/*) ;; (*) printf 'ERROR: Git marker discovery requires an absolute physical directory: %s\n' "$${git_parent}" >&2; exit 2 ;; esac; \
while [ "$${git_parent}" != / ] && [ ! -e "$${git_parent}/.git" ] && [ ! -L "$${git_parent}/.git" ]; do \
	next_git_parent="$$(dirname "$${git_parent}")"; \
	if [ "$${next_git_parent}" = "$${git_parent}" ]; then printf 'ERROR: Git marker discovery cannot advance from: %s\n' "$${git_parent}" >&2; exit 2; fi; \
	git_parent="$${next_git_parent}"; \
done; \
if [ -e "$${git_parent}/.git" ] || [ -L "$${git_parent}/.git" ]; then git -C "$${project_root}" rev-parse --resolve-git-dir "$${git_parent}/.git" >/dev/null; fi; \
git_root="$$(git -C "$${project_root}" rev-parse --show-toplevel)"; \
git_root="$$(cd "$${git_root}" && pwd -P)"; \
case "$${project_root}/" in ("$${git_root}/"*) ;; (*) printf 'ERROR: physical Git root does not contain this project: %s\n' "$${git_root}" >&2; exit 2 ;; esac; \
printf '%s\n' "$${git_root}")
ifneq ($(.SHELLSTATUS),0)
$(error Cannot authenticate the physical Git boundary for $(MAKEFILE_ROOT))
endif
override BOOTSTRAP_ROOT := $(shell set -eu; \
unset GIT_CEILING_DIRECTORIES; \
for git_local_key in $(GIT_LOCAL_ENV_KEYS); do \
	case "$${git_local_key}" in (GIT_CONFIG|GIT_CONFIG_PARAMETERS|GIT_CONFIG_COUNT) ;; (*) unset "$${git_local_key}" ;; esac; \
done; \
project_root="$(MAKEFILE_ROOT)"; \
git_root="$(GIT_DISCOVERY_ROOT)"; \
attached="$$(git -C "$${git_root}" rev-parse --show-superproject-working-tree)"; \
if [ -n "$${attached}" ] && [ -f "$${attached}/pyproject.toml" ]; then \
	attached="$$(cd "$${attached}" && pwd -P)"; \
	member_entries="$$(git -C "$${attached}" config --file .gitmodules --get-regexp '^submodule\..*\.path$$')"; \
	set -f; nl=$$(printf '\n_'); IFS=$${nl%_}; \
	member_keys=""; matched=""; \
	for entry in $${member_entries}; do \
		key=$${entry%%.path *}; member_path=$${entry#*.path }; \
		case "$${key}" in (submodule.*) ;; (*) printf 'ERROR: malformed submodule entry\n' >&2; exit 2 ;; esac; \
		case "$${IFS}$${member_keys}$${IFS}" in (*"$${IFS}$${key}$${IFS}"*) printf 'ERROR: duplicate submodule path key: %s\n' "$${key}" >&2; exit 2 ;; esac; \
		member_keys="$${member_keys}$${IFS}$${key}"; \
		if [ "$${attached}/$${member_path}" -ef "$${git_root}" ]; then \
			if [ -n "$${matched}" ]; then printf 'ERROR: ambiguous attached member: %s\n' "$${git_root}" >&2; exit 2; fi; \
			matched=$${attached}; \
		fi; \
	done; \
	if [ -n "$${matched}" ]; then printf '%s\n' "$${matched}"; exit 0; fi; \
	printf 'ERROR: attached runtime has no original member declaration: %s\n' "$${git_root}" >&2; exit 2; \
fi; \
printf '%s\n' "$${project_root}")
ifneq ($(.SHELLSTATUS),0)
$(error Cannot resolve the physical bootstrap scope for $(MAKEFILE_ROOT))
endif
# Setup, its _setup_provision rerun and upg provision the toolchain the native
# workspace reader needs, so they elect the bootstrap scope without that reader.
# When attached to a workspace (BOOTSTRAP_ROOT != PROJECT_ROOT), all verbs use
# the workspace root so they share the workspace's .venv. Standalone checkouts
# use the native uv workspace reader for non-setup/upg/help verbs.
override BOOTSTRAP_VERBS := setup _setup_locked _setup_provision upg _upg_locked

ifneq ($(strip $(VERB_CONTRACT) $(filter $(BOOTSTRAP_VERBS),$(MAKECMDGOALS))),)
override REPOSITORY_ROOT := $(BOOTSTRAP_ROOT)
else ifeq ($(strip $(filter-out help _builtin-help _setup_native_prepare pre-upg post-upg,$(MAKECMDGOALS))),)
override REPOSITORY_ROOT := $(BOOTSTRAP_ROOT)
else ifneq ($(BOOTSTRAP_ROOT),$(PROJECT_ROOT))
override REPOSITORY_ROOT := $(BOOTSTRAP_ROOT)
else
override REPOSITORY_ROOT := $(shell set -eu; \
unset GIT_CEILING_DIRECTORIES; \
for git_local_key in $(GIT_LOCAL_ENV_KEYS); do \
	case "$${git_local_key}" in (GIT_CONFIG|GIT_CONFIG_PARAMETERS|GIT_CONFIG_COUNT) ;; (*) unset "$${git_local_key}" ;; esac; \
done; \
project_root="$(MAKEFILE_ROOT)"; \
reader_root="$(BOOTSTRAP_ROOT)"; \
scope="$$(git -C "$${reader_root}" rev-parse --show-toplevel)"; \
scope="$$(cd "$${scope}" && pwd -P)"; \
unset MISE_SYSTEM_CONFIG_FILE MISE_ENV MISE_ENV_FILE MISE_PYTHON_UV_VENV_AUTO UV_PROJECT UV_WORKING_DIR UV_CONFIG_FILE UV_PROJECT_ENVIRONMENT UV_PYTHON UV_PYTHON_DOWNLOADS UV_NO_CONFIG UV_NO_SOURCES UV_NO_SOURCES_PACKAGE UV_NO_DEV UV_NO_GROUP UV_NO_DEFAULT_GROUPS UV_NO_EDITABLE UV_NO_INSTALL_PROJECT UV_NO_INSTALL_WORKSPACE UV_NO_INSTALL_LOCAL UV_FROZEN UV_LOCKED UV_NATIVE_TLS VIRTUAL_ENV PYTHONHOME PYTHONPATH PYTHONDONTWRITEBYTECODE; \
MISE_CONFIG_DIR="$${reader_root}/.mise"; \
MISE_SYSTEM_CONFIG_DIR="$${MISE_CONFIG_DIR}"; \
MISE_GLOBAL_CONFIG_FILE="$${MISE_CONFIG_DIR}/config.toml"; \
MISE_CEILING_PATHS="$$(dirname "$${reader_root}")"; \
MISE_AUTO_INSTALL=0; \
MISE_OVERRIDE_CONFIG_FILENAMES=".mise.toml"; \
export MISE_CONFIG_DIR MISE_SYSTEM_CONFIG_DIR MISE_GLOBAL_CONFIG_FILE MISE_CEILING_PATHS MISE_AUTO_INSTALL MISE_OVERRIDE_CONFIG_FILENAMES; \
reader_mise="$(BOOTSTRAP_MISE)"; \
reader_mise="$$(MISE_LOCKED=1 "$${reader_mise}" -C "$${reader_root}" which mise)"; \
if [ "$${OS:-}" = Windows_NT ]; then reader_mise="$$(cygpath --unix "$${reader_mise}")"; fi; \
if [ "$${reader_root}" != "$${project_root}" ]; then \
	owner="$${reader_root}"; \
else \
	uv_binary="$$(MISE_LOCKED=1 "$${reader_mise}" -C "$${reader_root}" which "uv")"; \
	if [ "$${OS:-}" = Windows_NT ]; then uv_binary="$$(cygpath --unix "$${uv_binary}")"; fi; \
	if [ ! -x "$${uv_binary}" ]; then printf 'ERROR: native workspace reader is not provisioned; run make setup\n' >&2; exit 2; fi; \
	owner="$$("$${uv_binary}" workspace dir --project "$${project_root}")"; \
	if [ "$${OS:-}" = Windows_NT ]; then owner="$$(cygpath --unix "$${owner}")"; fi; \
fi; \
case "$${owner}" in (/*) ;; (*) printf 'ERROR: native UV workspace owner is not absolute: %s\n' "$${owner}" >&2; exit 2 ;; esac; \
owner="$$(cd "$${owner}" && pwd -P)"; \
case "$${owner}/" in ("$${scope}/"*) ;; (*) printf 'ERROR: native UV workspace owner leaves its Git scope: %s\n' "$${owner}" >&2; exit 2 ;; esac; \
case "$${project_root}/" in ("$${owner}/"*) ;; (*) printf 'ERROR: native UV workspace owner does not contain this project: %s\n' "$${owner}" >&2; exit 2 ;; esac; \
printf '%s\n' "$${owner}")
ifneq ($(.SHELLSTATUS),0)
$(error Cannot resolve the physical workspace for $(MAKEFILE_ROOT))
endif
endif
# End SECTION: REPOSITORY_ROOT isolation
# === SECTION: verb dispatch (managed) ===
# Source: config:make.verbs and the canonical gate vocabulary. A verb exists
# only in the profiles it declares (make.verbs[].profiles).
override PUBLIC_VERBS := setup upg mod check check-full gen lints tests tests-full tests-harness verify-attestation help build clean rust validate guard gitops
SCRIPT_VERBS := rust validate guard gitops

override export WHAT := $(value WHAT)

CUSTOM_MAKEFILE := $(MAKEFILE_ROOT)/custom.mk
override FLEXT_MAKE_EMPTY :=
override FLEXT_MAKE_SPACE := $(FLEXT_MAKE_EMPTY) $(FLEXT_MAKE_EMPTY)
override CUSTOM_MAKEFILE_ESCAPED := $(subst $(FLEXT_MAKE_SPACE),\$(FLEXT_MAKE_SPACE),$(CUSTOM_MAKEFILE))
CUSTOM_DECLARED_TARGETS :=
ifneq ($(shell if [ -f "$(CUSTOM_MAKEFILE)" ]; then printf 'present'; fi),)
CUSTOM_DECLARED_TARGETS := $(shell awk '/^[a-z_][a-z0-9_-]*:/ { target=$$1; sub(/:.*/, "", target); if (!seen[target]++) printf "%s ", target }' "$(CUSTOM_MAKEFILE)")
ifneq ($(.SHELLSTATUS),0)
$(error Failed to inspect custom Make targets in $(CUSTOM_MAKEFILE))
endif
ifeq ($(APPROVAL_CONTEXT),Y)
ifneq ($(filter setup check tests check-full,$(CUSTOM_DECLARED_TARGETS)),)
$(error Approval stages cannot be replaced by custom targets)
endif
ifneq ($(filter _custom-setup,$(CUSTOM_DECLARED_TARGETS)),)
$(error Approval stage _custom-setup is never dispatched: setup has no replaceable handler; declare pre-setup or post-setup instead)
endif

ifneq ($(filter _custom-check,$(CUSTOM_DECLARED_TARGETS)),)
override CUSTOM_WRAPPER_REFERENCE_COUNT := $(shell awk -v reference="_builtin-check" 'index($$0, reference) { count++ } END { print count + 0 }' "$(CUSTOM_MAKEFILE)")
ifneq ($(.SHELLSTATUS),0)
$(error Failed to inspect custom approval reference in $(CUSTOM_MAKEFILE))
endif
ifeq ($(CUSTOM_WRAPPER_REFERENCE_COUNT),0)
$(error Approval stage _custom-check must chain _builtin-check (wrapper parity; replacements are forbidden))
endif
endif

ifneq ($(filter _custom-tests,$(CUSTOM_DECLARED_TARGETS)),)
override CUSTOM_WRAPPER_REFERENCE_COUNT := $(shell awk -v reference="_builtin-tests" 'index($$0, reference) { count++ } END { print count + 0 }' "$(CUSTOM_MAKEFILE)")
ifneq ($(.SHELLSTATUS),0)
$(error Failed to inspect custom approval reference in $(CUSTOM_MAKEFILE))
endif
ifeq ($(CUSTOM_WRAPPER_REFERENCE_COUNT),0)
$(error Approval stage _custom-tests must chain _builtin-tests (wrapper parity; replacements are forbidden))
endif
endif

ifneq ($(filter _custom-check-full,$(CUSTOM_DECLARED_TARGETS)),)
override CUSTOM_WRAPPER_REFERENCE_COUNT := $(shell awk -v reference="_builtin-check-full" 'index($$0, reference) { count++ } END { print count + 0 }' "$(CUSTOM_MAKEFILE)")
ifneq ($(.SHELLSTATUS),0)
$(error Failed to inspect custom approval reference in $(CUSTOM_MAKEFILE))
endif
ifeq ($(CUSTOM_WRAPPER_REFERENCE_COUNT),0)
$(error Approval stage _custom-check-full must chain _builtin-check-full (wrapper parity; replacements are forbidden))
endif
endif

endif
endif
 # End SECTION: verb dispatch

# === SECTION: lint/type paths (managed) ===
# Source: template + computed (script_dispatch conditional)
RUFF_PATHS = $(shell for directory in src tests examples scripts; do if [ -e "$(PROJECT_ROOT)/$$directory" ]; then printf '"%s" ' "$(PROJECT_ROOT)/$$directory"; fi; done)
# End SECTION: lint/type paths

# === SECTION: project tool owner (managed) ===
# Source: the repository's declared Mise toolchain, provisioned by make setup.
# Native Mise interprets the lock and resolves each declared executable. The
# owned acquisition binary, never host PATH, starts that read-only selection;
# activation and its authorization therefore never depend on a host direnv.
override MISE = "$$(set -eu; mise_path="$$("$(BOOTSTRAP_MISE)" -C "$(RUNTIME_ROOT)" which mise)"; if [ "$${OS:-}" = Windows_NT ]; then cygpath --unix "$$mise_path"; else printf '%s\n' "$$mise_path"; fi)"
override UV = "$$(set -eu; uv_mise=$(MISE); uv_path="$$("$$uv_mise" -C "$(RUNTIME_ROOT)" which "uv")"; if [ "$${OS:-}" = Windows_NT ]; then cygpath --unix "$$uv_path"; else printf '%s\n' "$$uv_path"; fi)"
override DIRENV = "$$(set -eu; direnv_mise=$(MISE); direnv_path="$$("$$direnv_mise" -C "$(RUNTIME_ROOT)" which "direnv")"; if [ "$${OS:-}" = Windows_NT ]; then cygpath --unix "$$direnv_path"; else printf '%s\n' "$$direnv_path"; fi)"
CALLER_PATH := $(PATH)
CALLER_VIRTUAL_ENV := $(patsubst %/,%,$(VIRTUAL_ENV))
# End SECTION: project tool owner

# === SECTION: profile routing (managed) ===
# Source: repository topology. workspace has .gitmodules; standalone does not.
# Native UV membership and Git attachment elect the physical runtime; only an
# explicit make command-line RUNTIME_ROOT (a test fixture's session runtime,
# D-VENV) replaces the election, never the environment or a parent make.
ifneq ($(origin RUNTIME_ROOT),command line)
override RUNTIME_ROOT := $(REPOSITORY_ROOT)
endif
override export MISE_TRUSTED_CONFIG_PATHS := $(PROJECT_ROOT)/.mise.toml$(MISE_PATH_LIST_SEPARATOR)$(RUNTIME_ROOT)/.mise.toml


unexport GITHUB_API_TOKEN
override HOST_MISE_SCOPE := env -u MISE_CONFIG_DIR -u MISE_OVERRIDE_CONFIG_FILENAMES -u MISE_GLOBAL_CONFIG_FILE -u MISE_SYSTEM_CONFIG_DIR -u MISE_CEILING_PATHS -u MISE_AUTO_INSTALL

# Git and Mise discovery share the runtime boundary: an attached member's
# verbs read workspace paths through the workspace runtime.
override export GIT_CEILING_DIRECTORIES := $(shell cd "$(RUNTIME_ROOT)/.." && pwd -P)
ifneq ($(.SHELLSTATUS),0)
$(error Cannot resolve the discovery ceiling for $(RUNTIME_ROOT))
endif
override export MISE_CEILING_PATHS := $(GIT_CEILING_DIRECTORIES)
# The locked install reads only the declared project config: a machine-local
# override (mise.local.toml and siblings) never selects a tool outside the lock.
override export MISE_OVERRIDE_CONFIG_FILENAMES := .mise.toml
override export MISE_CONFIG_DIR := $(RUNTIME_ROOT)/.mise
# Every Mise run here reshims the checkout's own farm: a reshim binds shims to
# the first non-shim `mise` on PATH (this checkout's pinned release), which must
# never rebind the shared host farm other checkouts resolve through.
override export MISE_SHIMS_DIR := $(PROJECT_ROOT)/.bin/shims
# The project manifest remains in native project scope. An optional global
# configuration has its own explicit runtime-scoped path; when absent, Mise
# reads no global file. Reusing .mise.toml here classifies every project tool
# as global and leaves the project lock scope empty.
override export MISE_GLOBAL_CONFIG_FILE := $(MISE_CONFIG_DIR)/config.toml
override export MISE_SYSTEM_CONFIG_DIR := $(MISE_CONFIG_DIR)
# A file override wins over the system directory in native Mise discovery.
unexport MISE_SYSTEM_CONFIG_FILE MISE_ENV MISE_ENV_FILE
# Setup installs the committed mise.lock with a locked install and never
# writes it; only `make upg` writes locks, and it resolves them through the
# declared self-managed release (`MISE_LOCKFILE=0` on bootstrap calls).
override export MISE_AUTO_INSTALL := 0
# Project provisioning must never install or resolve tools from host config.
# The physical runtime owns both its environment and frozen tool identities.
# Attached members retain their own lock inputs for standalone consumption;
# the pinned mise release is the [tools] entry the committed mise.lock pins.
# End SECTION: profile routing

# D-VENV: the environment is <RUNTIME_ROOT>/.venv only. A member inside a
# workspace uses the workspace environment; a standalone checkout or a linked
# worktree owns its own physical environment inside the checkout; a test
# fixture checkout receives its test session's runtime root on the make command
# line and owns none. No other input selects it, and it is never shared with
# another checkout.
override RUNTIME_VENV := $(RUNTIME_ROOT)/.venv
ifeq ($(OS),Windows_NT)
override RUNTIME_BIN := $(RUNTIME_VENV)/Scripts
override RUNTIME_PYTHON := $(RUNTIME_BIN)/python.exe
NORMALIZED_CALLER_PATH := $(shell cygpath --path "$(CALLER_PATH)")
ifneq ($(.SHELLSTATUS),0)
$(error cygpath failed to normalize PATH)
endif
ifneq ($(strip $(CALLER_VIRTUAL_ENV)),)
NORMALIZED_CALLER_VIRTUAL_ENV := $(shell cygpath --unix "$(CALLER_VIRTUAL_ENV)")
ifneq ($(.SHELLSTATUS),0)
$(error cygpath failed to normalize VIRTUAL_ENV)
endif
endif
CALLER_VIRTUAL_ENV_BIN := $(NORMALIZED_CALLER_VIRTUAL_ENV)/Scripts
else
override RUNTIME_BIN := $(RUNTIME_VENV)/bin
override RUNTIME_PYTHON := $(RUNTIME_BIN)/python
NORMALIZED_CALLER_PATH := $(CALLER_PATH)
NORMALIZED_CALLER_VIRTUAL_ENV := $(CALLER_VIRTUAL_ENV)
CALLER_VIRTUAL_ENV_BIN := $(NORMALIZED_CALLER_VIRTUAL_ENV)/bin
endif
SANITIZED_CALLER_PATH := $(NORMALIZED_CALLER_PATH)
ifneq ($(strip $(NORMALIZED_CALLER_VIRTUAL_ENV)),)
SANITIZED_CALLER_PATH := $(subst $(CALLER_VIRTUAL_ENV_BIN):,,$(SANITIZED_CALLER_PATH))
SANITIZED_CALLER_PATH := $(subst :$(CALLER_VIRTUAL_ENV_BIN),,$(SANITIZED_CALLER_PATH))
ifeq ($(SANITIZED_CALLER_PATH),$(CALLER_VIRTUAL_ENV_BIN))
SANITIZED_CALLER_PATH :=
endif
endif
override FLEXT_INFRA_PYTHON := $(RUNTIME_PYTHON)
override UV_PROJECT_ENVIRONMENT := $(RUNTIME_VENV)
override VIRTUAL_ENV := $(RUNTIME_VENV)
override MISE_BIN := $(MISE_DATA_ROOT)/installs/github-jdx-mise/2026.12.1/bin
override PATH := $(RUNTIME_BIN):$(MISE_BIN):$(SANITIZED_CALLER_PATH)
unexport UV MISE_PYTHON_UV_VENV_AUTO UV_PROJECT UV_WORKING_DIR UV_CONFIG_FILE UV_PROJECT_ENVIRONMENT UV_PYTHON UV_PYTHON_DOWNLOADS UV_NO_CONFIG UV_NO_SOURCES UV_NO_SOURCES_PACKAGE UV_NO_DEV UV_NO_GROUP UV_NO_DEFAULT_GROUPS UV_NO_EDITABLE UV_NO_INSTALL_PROJECT UV_NO_INSTALL_WORKSPACE UV_NO_INSTALL_LOCAL UV_FROZEN UV_LOCKED UV_NATIVE_TLS VIRTUAL_ENV PYTHONHOME PYTHONPATH PYTHONDONTWRITEBYTECODE
# Native tool invocations run without the same caller-owned variables.
override NATIVE_ENV_UNSET := env -u MISE_PYTHON_UV_VENV_AUTO -u UV_PROJECT -u UV_WORKING_DIR -u UV_CONFIG_FILE -u UV_PROJECT_ENVIRONMENT -u UV_PYTHON -u UV_PYTHON_DOWNLOADS -u UV_NO_CONFIG -u UV_NO_SOURCES -u UV_NO_SOURCES_PACKAGE -u UV_NO_DEV -u UV_NO_GROUP -u UV_NO_DEFAULT_GROUPS -u UV_NO_EDITABLE -u UV_NO_INSTALL_PROJECT -u UV_NO_INSTALL_WORKSPACE -u UV_NO_INSTALL_LOCAL -u UV_FROZEN -u UV_LOCKED -u UV_NATIVE_TLS -u VIRTUAL_ENV -u PYTHONHOME -u PYTHONPATH -u PYTHONDONTWRITEBYTECODE
export FLEXT_INFRA_PYTHON UV_PROJECT_ENVIRONMENT VIRTUAL_ENV PATH RUNTIME_ROOT

# Tool provisioning belongs to setup and upgrade, never to generation: upgrade
# always cures (tracker memory operator-ruling-2026-10-09-setup-always-upg-cures),
# so `make upg` acquires Mise, repairs and relocks the Mise locks, and installs
# the locked toolchain (_upg_toolchain) before any stage resolves through it.
TOOL_BOOTSTRAP_LIFECYCLE := _setup_native_prepare
# Shared native operations expand inside the caller's recipe and traps.
override define MISE_ACQUISITION
bootstrap_stage=acquisition; \
	mise_acquired=; \
	if [ -x "$(BOOTSTRAP_MISE)" ]; then mise_acquired="$$("$(BOOTSTRAP_MISE)" --version)"; mise_acquired="$${mise_acquired%% *}"; fi; \
	if [ -z "$${mise_acquired}" ] || [ "$$(printf '%s\n%s\n' "2026.12.1" "$${mise_acquired}" | sort -V | head -n 1)" != "2026.12.1" ]; then \
	export MISE_VERSION="2026.12.1"; \
	export MISE_INSTALL_FROM_GITHUB=1 MISE_INSTALL_HELP=0; \
	mise_dir="$$(dirname "$(BOOTSTRAP_MISE)")"; \
	case "$${OS:-}" in \
		(Windows_NT) \
			mkdir -p "$${mise_dir}"; \
			MISE_INSTALL_PATH="$$(cygpath -w "$(BOOTSTRAP_MISE)")" $(MISE_WRITE) powershell.exe -NoProfile -Command '$$ErrorActionPreference = "Stop"; Invoke-RestMethod https://mise.run/powershell | Invoke-Expression' ;; \
		(*) \
			mkdir -p "$${mise_dir}"; \
			mise_stage="$$(mktemp -d "$${mise_dir}/.mise-stage.XXXXXX")"; \
			curl --proto '=https' --tlsv1.2 -fsSL -o "$${mise_stage}/install.sh" https://mise.run; \
			MISE_INSTALL_PATH="$${mise_stage}/mise" sh "$${mise_stage}/install.sh"; \
			$(MISE_WRITE) mv -f "$${mise_stage}/mise" "$(BOOTSTRAP_MISE)" ;; \
	esac; \
	fi;
endef

override define MISE_STAGING_CLEANUP
if [ -n "$${mise_stage}" ]; then \
			if rm -rf "$${mise_stage}"; then :; else \
				mise_cleanup_status=$$?; \
				printf "ERROR: bootstrap staging cleanup failed (exit %s); original exit %s\n" "$${mise_cleanup_status}" "$${bootstrap_status}" >&2; \
				if [ "$${bootstrap_status}" -eq 0 ]; then bootstrap_status=$${mise_cleanup_status}; fi; \
			fi; \
		fi;
endef

override define MISE_NETWORK_ADMISSION
bootstrap_stage=network-auth; \
	if git config --global --get-regexp '^url\.https?://[^ /]+:[^ /]+@.*\.insteadof$$' >/dev/null; then \
		printf 'ERROR: Global Git URL rewrite configuration embeds credentials and shadows the fleet SSH route; correct that configuration at its owner\n' >&2; \
		exit 2; \
	else \
		rewrite_status=$$?; \
		if [ "$$rewrite_status" -ne 1 ]; then \
			printf 'ERROR: Cannot inspect the global Git URL rewrite configuration\n' >&2; \
			exit "$$rewrite_status"; \
		fi; \
	fi;
endef

override define MISE_INSTALL
export MISE_LOCKED=1; \
	bootstrap_stage=tool-install; \
	mise_shims_parent="$$(dirname "$(MISE_SHIMS_DIR)")"; \
	mkdir -p "$${mise_shims_parent}"; \
	printf 'Signature: 8a477f597d28d172789f06886806bc55\n# Mise shims regenerated by make setup.\n' > "$${mise_shims_parent}/CACHEDIR.TAG"; \
	$(MISE_ENSURE) "$$mise_reader" -C "$(PROJECT_ROOT)" install --yes "python" "github:jdx/mise" "uv" "github:direnv/direnv" "taplo" "gitleaks" "aqua:boyter/scc" "github:qltysh/qlty" "github:kucherenko/jscpd" "github:microsoft/waza" "aqua:j178/prek" "gh" "github:rtk-ai/rtk" "aqua:ast-grep/ast-grep" "github:marlon-costa-dc/beads";
endef

override define MISE_STAGED_TRAP
mise_stage=; bootstrap_status=0; \
	trap 'bootstrap_status=$$?; trap - EXIT; \
		$(MISE_STAGING_CLEANUP) \
		exit "$${bootstrap_status}"' EXIT; \
	trap 'exit 129' HUP; trap 'exit 130' INT; trap 'exit 143' TERM;
endef
override define TOML_LOCK_PREFLIGHT
if [ -f $(2) ]; then \
		"$(1)" fmt --stdin < /dev/null >/dev/null; \
		if "$(1)" fmt --stdin < $(2) >/dev/null; then :; else \
			lint_status=$$?; \
			if [ "$$lint_status" -ne 1 ]; then exit "$$lint_status"; fi; \
			printf 'upg: %s is not valid TOML; deleting it so its native writer regenerates it\n' $(2); \
			rm -f $(2); \
		fi; \
	fi;
endef

override define MISE_LOCK_CONVERGE
$(call TOML_LOCK_PREFLIGHT,$(1),$(2)/mise.lock) \
	"$(1)" -C $(2) lock --upgrade --bump;
endef
.PHONY: _bootstrap_setup_tools

# The lifecycle invokes recursive make through mise, so preserve jobserver FDs.
_bootstrap_setup_tools:
	+@set -eu; \
	bootstrap_stage=source-identity; bootstrap_completed=false; bootstrap_sha=null; bootstrap_git_status=null; mise_stage=; \
	bootstrap_report="$(PROJECT_ROOT)/.reports/setup-operations/tool-bootstrap.json"; \
	bootstrap_publish_report() { \
		mkdir -p "$$(dirname "$${bootstrap_report}")" || return $$?; \
		if printf '%s\n' '{"root":".","operation":"tool-bootstrap","scope":["."],"receipts":[{"native_tool_qualifications":[],"runtime_context":null,"root":".","executed":true,"outcome":null,"native_exit_code":@@EXIT@@,"stage":"@@STAGE@@","completed":@@COMPLETE@@,"applicability":"","files":[],"issues":[]}],"candidate_read_exit_code":@@GIT_EXIT@@,"candidate_sha":@@SHA@@}' | sed \
			-e "s/@@SHA@@/$${bootstrap_sha}/" \
			-e "s/@@GIT_EXIT@@/$${bootstrap_git_status}/" \
			-e "s/@@EXIT@@/$${bootstrap_status}/" \
			-e "s/@@STAGE@@/$${bootstrap_stage}/" \
			-e "s/@@COMPLETE@@/$${bootstrap_completed}/" > "$${bootstrap_report}.pending"; then :; else return $$?; fi; \
		mv "$${bootstrap_report}.pending" "$${bootstrap_report}"; \
	}; \
	trap 'bootstrap_status=$$?; trap - EXIT; \
		$(MISE_STAGING_CLEANUP) \
		if bootstrap_publish_report; then :; else \
			bootstrap_report_status=$$?; \
			printf "ERROR: bootstrap evidence publication failed (exit %s); original exit %s\n" "$${bootstrap_report_status}" "$${bootstrap_status}" >&2; \
			if [ "$${bootstrap_status}" -eq 0 ]; then bootstrap_status=$${bootstrap_report_status}; fi; \
		fi; \
		exit "$${bootstrap_status}"' EXIT; \
	trap 'exit 129' HUP; trap 'exit 130' INT; trap 'exit 143' TERM; \
	if bootstrap_candidate="$$(git -C "$(PROJECT_ROOT)" rev-parse --verify HEAD)"; then \
		bootstrap_git_status=0; \
		case "$${bootstrap_candidate}" in \
			*[!0-9a-f]*) printf 'ERROR: bootstrap candidate is not a Git object ID\n' >&2; exit 2 ;; \
		esac; \
		case "$${#bootstrap_candidate}" in \
			40|64) bootstrap_sha="\"$${bootstrap_candidate}\"" ;; \
			*) printf 'ERROR: bootstrap candidate has an invalid object ID length\n' >&2; exit 2 ;; \
		esac; \
	else bootstrap_git_status=$$?; fi; \
	$(MISE_NETWORK_ADMISSION) \
	bootstrap_stage=lock-pin; \
	if MISE_LOCKED=1 $(MISE_ENSURE) "$(BOOTSTRAP_MISE)" -C "$(PROJECT_ROOT)" install --yes "github:jdx/mise"; then :; else \
		printf 'ERROR: mise.lock pins no usable github:jdx/mise release for this tree; run make upg\n' >&2; \
		exit 2; \
	fi; \
	mise_pin="$$(MISE_LOCKED=1 "$(BOOTSTRAP_MISE)" -C "$(PROJECT_ROOT)" tool "github:jdx/mise" --active)"; \
	if [ -z "$$mise_pin" ]; then \
		printf 'ERROR: mise.lock pins no active github:jdx/mise release for this tree; run make upg\n' >&2; \
		exit 2; \
	fi; \
	mise_reader="$$(MISE_LOCKED=1 "$(BOOTSTRAP_MISE)" -C "$(PROJECT_ROOT)" which mise)"; \
	if [ "$${OS:-}" = Windows_NT ]; then mise_reader="$$(cygpath --unix "$$mise_reader")"; fi; \
	bootstrap_stage=release-verification; \
	case "$$(MISE_LOCKFILE=0 "$$mise_reader" --version)" in \
		"$$mise_pin "*) : ;; \
		*) printf 'setup: installed Mise %s does not report the locked %s; re-provisioning the pinned release\n' "$$mise_reader" "$$mise_pin"; \
			MISE_LOCKED=1 $(MISE_INSTALL_WRITE) "$(BOOTSTRAP_MISE)" -C "$(PROJECT_ROOT)" install --force --yes "github:jdx/mise"; \
			mise_reader="$$(MISE_LOCKED=1 "$(BOOTSTRAP_MISE)" -C "$(PROJECT_ROOT)" which mise)"; \
			if [ "$${OS:-}" = Windows_NT ]; then mise_reader="$$(cygpath --unix "$$mise_reader")"; fi; \
			case "$$(MISE_LOCKFILE=0 "$$mise_reader" --version)" in \
				"$$mise_pin "*) : ;; \
				*) printf 'ERROR: installed Mise %s still does not report the locked %s after the locked reinstall\n' "$$mise_reader" "$$mise_pin" >&2; exit 2 ;; \
			esac ;; \
	esac; \
	bootstrap_stage=reader-trust; \
	$(MISE_WRITE) "$$mise_reader" trust "$(PROJECT_ROOT)/.mise.toml"; \
	$(MISE_INSTALL) \
	mise_active="$$(MISE_LOCKED=1 "$${mise_reader}" -C "$(PROJECT_ROOT)" tool "github:jdx/mise" --active)"; \
	mise_binary="$${mise_reader}"; \
	bootstrap_stage=tool-paths; \
	if [ -n "$${GITHUB_PATH:-}" ]; then "$${mise_binary}" -C "$(PROJECT_ROOT)" bin-paths >> "$${GITHUB_PATH}"; fi; \
	printf 'setup: mise %s provisioning complete\n' "$${mise_active}"; \
	printf 'setup: entering lifecycle (submodules, environment, hooks) make=%s\n' "$(SELF_MAKE_EXECUTABLE)"; \
	bootstrap_stage=lifecycle; \
	MISE_AUTO_INSTALL=0 "$${mise_binary}" -C "$(PROJECT_ROOT)" exec -- env "CI=$(CI)" $(SELF_MAKE) $(TOOL_BOOTSTRAP_LIFECYCLE); \
	bootstrap_stage=complete; bootstrap_completed=true
_bootstrap_setup_tools: _builtin_require_workspace

# Local and CI consume the same native project/workspace declarations and lock.
# Setup always bootstraps: `uv sync --frozen` installs exactly the committed
# uv.lock without re-resolving or rewriting it, so manifest drift never blocks
# provisioning. Check reports drift through `uv lock --check`; only `make upg`
# writes the lock.
RESOLVE_DESIRED_PYTHON = desired_python="$$("$$mise_bin" -C "$(RUNTIME_ROOT)" which python)"; \
	if [ "$${OS:-}" = Windows_NT ]; then desired_python="$$(cygpath --unix "$$desired_python")"; fi; \
	if [ ! -x "$$desired_python" ]; then \
		printf 'ERROR[setup] Mise-resolved Python is not executable: %s\n' "$$desired_python" >&2; \
		exit 2; \
	fi
# uv owns the environment: `uv sync --frozen` creates or updates the physical
# environment in place from the shared uv cache. Unchanged inputs cannot prove
# that all locked distributions remain installed. Let uv reconcile them once.
TARGET_ENVIRONMENT = install_target="$(1)"; \
	install_state="$$(dirname "$$install_target")"; \
	if [ -L "$$install_target" ] || [ -L "$$install_state" ]; then \
		printf 'ERROR[setup] environment and its parent directory must be physical paths\n' >&2; exit 2; \
	fi; \
	mkdir -p "$$install_state"; \
	install_environment="$$install_target"; \
	install_python="$$install_environment/$(patsubst $(RUNTIME_VENV)/%,%,$(RUNTIME_PYTHON))"
# The environment's own flext-infra console script. Setup runs its workspace step
# through it, so one process does the work and proves the entry point.
INSTALL_FLEXT_INFRA = "$$install_environment/$(patsubst $(RUNTIME_VENV)/%,%,$(RUNTIME_BIN))/flext-infra$(if $(filter Windows_NT,$(OS)),.exe,)"
VERIFY_ENVIRONMENT = test -f "$$install_environment/pyvenv.cfg"; \
	"$$install_python" -I -c 'import pathlib, sys; sys.exit(0 if sys.prefix != sys.base_prefix and pathlib.Path(sys.prefix).resolve() == pathlib.Path(sys.argv[1]).resolve() else "environment interpreter leaves its environment")' "$$install_environment"
INSTALL_RUNTIME_RECIPE = set -eu; \
	$(REQUIRE_WORKSPACE_ENVIRONMENT); \
	mise_bin="$(MISE)"; \
	$(RESOLVE_DESIRED_PYTHON); \
	$(call TARGET_ENVIRONMENT,$(RUNTIME_VENV)); \
	$(NATIVE_ENV_UNSET) UV_PROJECT_ENVIRONMENT="$$install_environment" $(UV) sync --frozen --project "$(RUNTIME_ROOT)" --python "$$desired_python" --no-python-downloads $(SETUP_SYNC_ARGS); \
	if [ -n "$(strip $(FLEXT))" ]; then \
		if [ "$(CI)" = "Y" ]; then printf 'ERROR[setup] local editable sources are forbidden in CI\n' >&2; exit 2; fi; \
		(cd "$(FLEXT)"; $(UV) pip install --no-config --python "$$install_python" --no-deps --link-mode clone --requirement "requirements-infra.txt"); \
		$(UV) pip install --python "$$install_python" --no-deps --link-mode clone --editable "$(RUNTIME_ROOT)"; \
	fi; \
	PATH="$$(dirname "$$mise_bin"):$$PATH" $(NATIVE_ENV_UNSET) $(INSTALL_FLEXT_INFRA) workspace flext-editable --repository-root "$(RUNTIME_ROOT)" --candidate-environment "$$install_environment"$(if $(strip $(FLEXT)), --flext-root "$(FLEXT)"); \
	$(VERIFY_ENVIRONMENT); \
	printf 'setup: %s synchronized with uv.lock\n' "$$install_target"

# Read paths and Git-normalized booleans once per inventory. Both setup and
# upgrade reject ambiguous membership before acting on it. Callers use set -f.
override define GOVERNED_SUBMODULES
root="$(PROJECT_ROOT)"; \
managed=""; \
if [ -e "$${root}/.gitmodules" ]; then \
	[ -f "$${root}/.gitmodules" ] || { printf 'ERROR: .gitmodules must be a regular file\n' >&2; exit 2; }; \
	nl=$$(printf '\n_'); nl=$${nl%_}; \
	if paths=$$(git -C "$${root}" config -f .gitmodules --get-regexp '^submodule\..*\.path$$'); then :; else \
		status=$$?; [ "$${status}" -eq 1 ] || exit "$${status}"; paths=""; \
	fi; \
	if flags=$$(git -C "$${root}" config -f .gitmodules --type=bool --get-regexp '^submodule\..*\.flext-managed$$'); then :; else \
		status=$$?; [ "$${status}" -eq 1 ] || exit "$${status}"; flags=""; \
	fi; \
	unmanaged=""; flag_keys=""; path_keys=""; declared=""; \
	inventory_ifs=$$IFS; IFS="$${nl}"; \
	for line in $${flags}; do \
		key=$${line% *}; \
		case " $${flag_keys} " in \
			*" $${key} "*) printf 'ERROR: duplicate Git submodule key: %s\n' "$${key}" >&2; exit 2 ;; \
		esac; \
		flag_keys="$${flag_keys} $${key}"; \
		case "$${line}" in \
			*" true") ;; \
			*" false") unmanaged="$${unmanaged} $${key}" ;; \
			*) printf 'ERROR: Git returned an invalid management boolean: %s\n' "$${line}" >&2; exit 2 ;; \
		esac; \
	done; \
	for line in $${paths}; do \
		key=$${line%% *}; path=$${line#* }; \
		case "$${key}" in \
			submodule.*.path) ;; \
			*) printf 'ERROR: invalid Git submodule declaration: %s\n' "$${key}" >&2; exit 2 ;; \
		esac; \
		case " $${path_keys} " in \
			*" $${key} "*) printf 'ERROR: duplicate Git submodule key: %s\n' "$${key}" >&2; exit 2 ;; \
		esac; \
		path_keys="$${path_keys} $${key}"; \
		case "$${path}" in \
			""|"$$line"|/*|.|./*|*/./*|*/.|*/|*//*|..|../*|*/../*|*/..|*[[:space:]]*) \
				printf 'ERROR: governed gitlink path is not a safe relative Make path: %s\n' "$${path}" >&2; exit 2 ;; \
		esac; \
		case " $${declared} " in \
			*" $${path} "*) printf 'ERROR: governed gitlink path is duplicated: %s\n' "$${path}" >&2; exit 2 ;; \
		esac; \
		declared="$${declared} $${path}"; \
		case " $${unmanaged} " in *" $${key%.path}.flext-managed "*) continue ;; esac; \
		managed="$${managed} $${path}"; \
	done; \
	IFS=$$inventory_ifs; \
fi
endef

# Upgrade always processes the root, even with no governed members.
override GOVERNED_CHECKOUTS = $(GOVERNED_SUBMODULES); \
	for path in $$managed; do \
		if [ ! -e "$$root/$$path/.git" ]; then \
			printf 'ERROR[upg] governed gitlink is not initialized: %s\n' "$$path" >&2; exit 2; \
		fi; \
	done; \
	checkouts=".$$managed"

# Reject borrowed environments before bootstrap, activation or custom hooks.
# Members may use their containing workspace, never an unrelated checkout.
REQUIRE_WORKSPACE_ENVIRONMENT = case "$(PROJECT_ROOT)/" in \
	"$(RUNTIME_ROOT)/"*) ;; \
	*) printf 'ERROR: runtime workspace does not contain this project: %s\n' "$(RUNTIME_ROOT)" >&2; exit 2 ;; \
	esac; \
	for environment_path in "$$(dirname "$(RUNTIME_VENV)")" "$(RUNTIME_VENV)" "$(RUNTIME_BIN)" "$(PROJECT_ROOT)/.venv" "$(PROJECT_ROOT)/.venv/bin" "$(PROJECT_ROOT)/.venv/Scripts"; do \
		if [ -L "$$environment_path" ]; then \
			printf 'ERROR: workspace environment must be physical, not a symlink: %s\n' "$$environment_path" >&2; exit 2; \
		fi; \
	done

.PHONY: _builtin_require_workspace
_builtin_require_workspace:
	@$(REQUIRE_WORKSPACE_ENVIRONMENT)

# Execute the interpreter provisioned by setup without discovering a project
# workspace or creating a dependency-resolution file during a runtime command.
override UV_RUN = env -u VIRTUAL_ENV -u UV_PROJECT -u PROJECT_ROOT PATH="$(RUNTIME_BIN):$$PATH" PYTHONPATH="$(PROJECT_ROOT)/src" $(UV) run --directory "$(PROJECT_ROOT)" --no-project --python "$(RUNTIME_PYTHON)"
# Native locked workspace membership owns control imports, never caller overlays.
override PROJECT_INFRA_RUN = $(NATIVE_ENV_UNSET) "$(FLEXT_INFRA_PYTHON)"
override PROJECT_FLEXT_INFRA := $(PROJECT_INFRA_RUN) -m flext_infra
override UV_UPGRADE_ARGS = $(if $(strip $(UPG_PACKAGES)),$(foreach package,$(UPG_PACKAGES),--upgrade-package $(package)),--upgrade)

# Setup checks native lock freshness without writing the lock. Native uv selects
# every member's declared extras and groups, without copying dependency graphs.
# Python compiles bytecode on first import (operator decision 2026-12-12).


override SETUP_SYNC_ARGS := --all-extras --all-groups --link-mode clone$(if $(IN_CI), --no-editable)

# Custom hooks are declared in CI too; load their selected physical Makefile.
-include $(CUSTOM_MAKEFILE_ESCAPED)
ifeq ($(APPROVAL_CONTEXT),Y)
override CI := Y
export CI
override TOOL_BOOTSTRAP_LIFECYCLE := _setup_native_prepare
endif
override SELF_MAKE := "$(SELF_MAKE_EXECUTABLE)" --no-print-directory -f "$(SELF_MAKEFILE)"

define RUN_PUBLIC_POST
	$(if $(filter post-$(1),$(CUSTOM_DECLARED_TARGETS)),+@$(SELF_MAKE) post-$(1))
endef

# Every public operation invokes its declared hooks and handler once.
# Environment activation is an input prerequisite, never a second operation
# after a generator has published a new .envrc.
define RUN_PUBLIC_PRODUCE
	$(if $(filter pre-$(1),$(CUSTOM_DECLARED_TARGETS)),+@$(SELF_MAKE) pre-$(1))
	$(if $(filter _custom-$(1),$(CUSTOM_DECLARED_TARGETS)),+@$(SELF_MAKE) _custom-$(1),+@$(SELF_MAKE) _builtin-$(1))
endef

define RUN_PUBLIC
$(call RUN_PUBLIC_PRODUCE,$(1))
$(call RUN_PUBLIC_POST,$(1))
endef


# The declared dispatcher owns selector discovery and validation. WHAT travels
# only as environment data, never as generated shell source or a target name.
# It runs as a module from the project root, so its scripts package is importable.
define _dispatch
	@cd "$(PROJECT_ROOT)" && $(UV_RUN) python -m scripts.dispatch "$(1)"
endef


.PHONY: $(PUBLIC_VERBS) $(addprefix _builtin-,$(PUBLIC_VERBS))
.PHONY: _builtin_gen_all _builtin_build_artifacts _builtin_require_environment
.PHONY: _builtin_check_all _builtin_converge_all _builtin_fmt_all _builtin_fix_all
.PHONY: _builtin_tests_all _builtin_tests_full_all _builtin_tests_harness_all
.PHONY: _builtin_clean_generated _builtin_mod_apply


VERB_DESCRIPTION_setup := Install from the frozen locks, synchronize the physical environment and configure local integrations. For editable FLEXT distributions, set FLEXT to the workspace that provides them. This option is local only.
VERB_ARGUMENTS_setup := FLEXT

VERB_DESCRIPTION_upg := Resolve declared dependency and tool updates and publish their resolution metadata and locks. Set UPG_PACKAGES to space-separated distribution names to upgrade only those packages.
VERB_ARGUMENTS_upg := UPG_PACKAGES

VERB_DESCRIPTION_mod := Refactor declared source structure through the shared pipeline and publish the complete coherent change; RULES (rule ids) narrows the run to one concrete owner or declared text rules (ADR-028 Decision 18 item 2).
VERB_ARGUMENTS_mod := RULES

VERB_DESCRIPTION_check := Locally, converge generation, repairs and formatting to a fixed point; then run the selected validation phase (primary by default). Use check-full for complete validation on demand. CI and commit hooks converge nothing and fail on any stale projection or lock, naming the drifting paths (ADR-037, amended 2026-12-20).
VERB_ARGUMENTS_check := CHECK_PHASE

VERB_DESCRIPTION_check-full := On demand, run the existing check hooks and handler with the complete phase, including the context'"'"'s full gate partition, projection validation and, outside commit hooks, documentation validation. Local execution first converges generation, repairs and formatting; CI and commit hooks converge nothing.
VERB_ARGUMENTS_check-full :=

VERB_DESCRIPTION_gen := Regenerate managed files and lazy package exports after source changes. Run make lints next.
VERB_ARGUMENTS_gen :=

VERB_DESCRIPTION_lints := Read-only fast format, lint and type check of this repository (Ruff format check, Ruff lint and Pyrefly) without convergence, generation or tests.
VERB_ARGUMENTS_lints :=

VERB_DESCRIPTION_tests := Run the native incremental Testmon selection. Set TESTS to space-separated paths or pytest node IDs under the test root to run exactly those tests, including slow cases, with the same test and suite time limits.
VERB_ARGUMENTS_tests := TESTS

VERB_DESCRIPTION_tests-full := Run the complete selected inventory once and record it in Testmon.
VERB_ARGUMENTS_tests-full :=

VERB_DESCRIPTION_tests-harness := Run only harness gate tests with the harness that provides their inputs. Keep the persistent Testmon selection. Set MARKER to restrict the run to one harness gate.
VERB_ARGUMENTS_tests-harness := MARKER

VERB_DESCRIPTION_verify-attestation := Prove one tree, repository and commit from signed gate receipt documents before any gate runs. Set TREE and COMMIT to the proved revision, DOCUMENTS to space-separated signed document files and optionally ALLOWED_SIGNERS; an unproven tree fails.
VERB_ARGUMENTS_verify-attestation := TREE COMMIT DOCUMENTS ALLOWED_SIGNERS

VERB_DESCRIPTION_help := Discover the declared public interface without effects.
VERB_ARGUMENTS_help :=

VERB_DESCRIPTION_build := Build local distribution and documentation artifacts without publishing them.
VERB_ARGUMENTS_build :=

VERB_DESCRIPTION_clean := Remove only declared disposable resources owned by the selected target; CHECK=1 reports the selection without removing.
VERB_ARGUMENTS_clean := CHECK

VERB_DESCRIPTION_rust := Rust workspace commands (WHAT=all|lint|unit|integration|doc|golden|test)
VERB_ARGUMENTS_rust :=

VERB_DESCRIPTION_validate := Repository validation commands (WHAT=all|quick|full)
VERB_ARGUMENTS_validate :=

VERB_DESCRIPTION_guard := Repository guard checks (WHAT=all)
VERB_ARGUMENTS_guard :=

VERB_DESCRIPTION_gitops := GitOps drift gate (WHAT=all)
VERB_ARGUMENTS_gitops :=

VERB_HELP_LINE = printf '  %-16s %s\n' '$(1)' '$(VERB_DESCRIPTION_$(1))'$(if $(strip $(VERB_ARGUMENTS_$(1))),; printf '    Inputs: %s\n' '$(VERB_ARGUMENTS_$(1))')
# OPTIONS=Y (or HELP=Y) displays every public verb's catalog contract without
# running its prerequisites, hooks, handler or product dispatcher.
ifeq ($(VERB_CONTRACT),)
PROFILE_VERBS_PLAIN :=
PROFILE_VERBS_DISPATCH := help clean
ifeq ($(filter pre-help _custom-help post-help,$(CUSTOM_DECLARED_TARGETS)),)
# An unhooked catalog is already available in this Make process.
PROFILE_VERBS_DISPATCH := $(filter-out help,$(PROFILE_VERBS_DISPATCH))
help: _builtin-help
else
help: _builtin_require_workspace
endif
PROFILE_VERBS_ACTIVATED := mod check check-full gen lints tests tests-full tests-harness verify-attestation build
PROFILE_VERBS_HOOKED := $(foreach v,$(PROFILE_VERBS_ACTIVATED),$(if $(filter pre-$(v) _custom-$(v) post-$(v),$(CUSTOM_DECLARED_TARGETS)),$(v)))
PROFILE_VERBS_DIRECT := $(filter-out $(PROFILE_VERBS_HOOKED),$(PROFILE_VERBS_ACTIVATED))


$(PROFILE_VERBS_DISPATCH):
	$(call RUN_PUBLIC,$@)


$(PROFILE_VERBS_ACTIVATED): %: _builtin_require_provisioned
	@printf '==> %s | project=%s | profile=%s\n' '$@' "$(PROJECT_ROOT)" 'standalone'
	+@$(if $(IN_CI),$(MISE) -C "$(RUNTIME_ROOT)" exec -- $(SELF_MAKE) _activated-$@,$(DIRENV) exec "$(PROJECT_ROOT)" $(SELF_MAKE) _activated-$@)
.PHONY: $(addprefix _activated-,$(PROFILE_VERBS_ACTIVATED))
ifneq ($(strip $(PROFILE_VERBS_DIRECT)),)
$(addprefix _activated-,$(PROFILE_VERBS_DIRECT)): _activated-%: _builtin-%
$(addprefix _builtin-,$(PROFILE_VERBS_DIRECT)): _builtin_require_environment
endif
ifneq ($(strip $(PROFILE_VERBS_HOOKED)),)
$(addprefix _activated-,$(PROFILE_VERBS_HOOKED)): _activated-%: _builtin_require_environment
	$(call RUN_PUBLIC,$*)
endif


# A writer shares the runtime with its sibling goals. Preserve request order
# only for mixed provisioning invocations. Submakes retain their jobserver.
ifneq ($(and $(filter setup upg,$(MAKECMDGOALS)),$(word 2,$(MAKECMDGOALS))),)
.NOTPARALLEL:
endif

# GNU Make executes whole + recipes under -n, -q and -t. Select the public
# operation after Make has normalized its flags, before any recursive child.
ifeq ($(origin MAKEFLAGS),command line)
override PROVISION_FLAGS = $(filter-out --% -I% -O%,$(firstword $(MFLAGS)))
else
override PROVISION_FLAGS = $(firstword -$(MAKEFLAGS))
endif
override PROVISION_SIMULATED = $(strip $(foreach flag,n q t,$(findstring $(flag),$(PROVISION_FLAGS))))
.PHONY: _provision-setup _provision-upg
# `setup` keeps its own recipe (it must not require the environment it is about
# to build), but it still runs the pre-/post-setup lifecycle hooks so a project
# declaring them in the custom handler surface is actually honoured.
# A fresh checkout is trusted before provisioning uses its Mise configuration.
ifeq ($(PROJECT_ROOT),$(RUNTIME_ROOT))

.PHONY: _setup_locked _setup_trust _setup_provision
_provision-setup:
	+@$(PROVISION_LOCKED) _setup_locked
_setup_locked: _setup_trust
	+@$(HOST_MISE_SCOPE) $(SELF_MAKE) _setup_provision
_setup_trust: _builtin_require_workspace
	+@set -eu; \
	$(MISE_STAGED_TRAP) \
	$(MISE_ACQUISITION)
_setup_provision: _bootstrap_setup_tools

else
_provision-setup: _builtin_require_workspace
	+@"$(SELF_MAKE_EXECUTABLE)" --no-print-directory -C "$(RUNTIME_ROOT)" -f "$(RUNTIME_ROOT)/Makefile" FLEXT_INVOKING_CHECKOUT="$(PROJECT_ROOT)" setup
	@$(if $(IN_CI),:,$(DIRENV) allow "$(PROJECT_ROOT)")
endif

# Upgrade relocks Mise and provisions the locked toolchain, then resolves
# dependencies and writes the UV lock. The private generation phase of make
# check publishes projections. Attached members delegate the same upgrade
# operation to their physical workspace owner before resolving anything.
ifeq ($(PROJECT_ROOT),$(RUNTIME_ROOT))

.PHONY: _upg_locked _upg_release_supported
_upg_release_supported:
	@:
_provision-upg:
	+@$(PROVISION_LOCKED) _upg_locked
ifeq ($(UPG_RELEASE_LOCK),1)
_upg_locked: _builtin_require_workspace
	+@set -eu; \
	test -n "$(PROVISION_LOCK_HELD)"; \
	test -s "$(RUNTIME_ROOT)/uv.lock"; \
	mise_bin="$(MISE)"; \
	$(RESOLVE_DESIRED_PYTHON); \
	$(UV) lock --project "$(RUNTIME_ROOT)" --python "$$desired_python" --no-python-downloads; \
	$(INSTALL_RUNTIME_RECIPE)
else
_upg_locked: _builtin_require_workspace _upg_toolchain
	+@$(SELF_MAKE) _upg_lifecycle
endif

else
_provision-upg: _builtin_require_workspace
	@$(if $(filter 1,$(UPG_RELEASE_LOCK)),$(error Release relock requires the physical workspace owner),:)
	+@"$(SELF_MAKE_EXECUTABLE)" --no-print-directory -C "$(RUNTIME_ROOT)" -f "$(RUNTIME_ROOT)/Makefile" upg
endif

ifeq ($(origin MAKEFLAGS)/$(origin MFLAGS),command line/command line)
setup upg:
	$(error Cannot verify provisioning mode with both MAKEFLAGS and MFLAGS overridden)
else
.SECONDEXPANSION:
setup upg: $$(if $$(PROVISION_SIMULATED),_builtin_require_workspace,_provision-$$@)
	@$(if $(PROVISION_SIMULATED),$(call VERB_HELP_LINE,$@))
endif

# Attached members delegate the same operation to their physical workspace owner
# before resolving anything.
SCRIPT_VERBS_PLAIN :=
SCRIPT_VERBS_DISPATCH :=
SCRIPT_VERBS_ACTIVATED := rust validate guard gitops
SCRIPT_VERBS_HOOKED := $(foreach v,$(SCRIPT_VERBS_ACTIVATED),$(if $(filter pre-$(v) _custom-$(v) post-$(v),$(CUSTOM_DECLARED_TARGETS)),$(v)))
SCRIPT_VERBS_DIRECT := $(filter-out $(SCRIPT_VERBS_HOOKED),$(SCRIPT_VERBS_ACTIVATED))



$(SCRIPT_VERBS_ACTIVATED): %: _builtin_require_provisioned
	@printf '==> %s | project=%s | profile=%s\n' '$@' "$(PROJECT_ROOT)" 'standalone'
	+@$(if $(IN_CI),$(MISE) -C "$(RUNTIME_ROOT)" exec -- $(SELF_MAKE) _activated-$@,$(DIRENV) exec "$(PROJECT_ROOT)" $(SELF_MAKE) _activated-$@)
.PHONY: $(addprefix _activated-,$(SCRIPT_VERBS_ACTIVATED))
ifneq ($(strip $(SCRIPT_VERBS_DIRECT)),)
$(addprefix _activated-,$(SCRIPT_VERBS_DIRECT)): _activated-%: _builtin-%
$(addprefix _builtin-,$(SCRIPT_VERBS_DIRECT)): _builtin_require_environment
endif
ifneq ($(strip $(SCRIPT_VERBS_HOOKED)),)
$(addprefix _activated-,$(SCRIPT_VERBS_HOOKED)): _activated-%: _builtin_require_environment
	$(call RUN_PUBLIC,$*)
endif

else
$(PUBLIC_VERBS):
	@$(call VERB_HELP_LINE,$@)
	@printf '%s\n' 'OPTIONS=Y displays this contract without effects; run make $@ to execute it.'
endif

.PHONY: _setup_native_prepare _setup_lifecycle
# Native workspace discovery requires the shipped member manifests. Prepare
# absent gitlinks with the existing WIP-preserving owner before recursive parsing.
_setup_native_prepare: _builtin_setup_submodules
	+@$(SELF_MAKE) _setup_lifecycle

_setup_lifecycle: _builtin_require_workspace
	+@$(INSTALL_RUNTIME_RECIPE); \
	case "$(strip $(CI)): $(CUSTOM_DECLARED_TARGETS) " in \
		Y:*) ;; \
		*" pre-setup "*) $(SELF_MAKE) pre-setup ;; \
	esac; \
	$(if $(IN_CI),,$(PROJECT_FLEXT_INFRA) workspace authorize-environments --repository-root "$(PROJECT_ROOT)";) \
	$(if $(IN_CI),$(SELF_MAKE) _setup_activated,$(DIRENV) exec "$(PROJECT_ROOT)" $(SELF_MAKE) _setup_activated)

# Setup installs UV's frozen resolution; Mise completes missing native tool
# pins during provisioning. Required input and installation failures terminate
# immediately. Generation and upgrade own their respective repairs. Quality gates
# remain separate operations and no failure selects another producer or source.
.PHONY: _setup_activated
# Setup never generates or mutates project source: check owns source
# generation and quality verdicts after provisioning.
_setup_activated:
	+@set -eu; \
	case " $(CUSTOM_DECLARED_TARGETS) " in \
		*" post-setup "*) $(SELF_MAKE) post-setup ;; \
	esac
ifneq ($(CI),Y)
	@$(PROJECT_FLEXT_INFRA) workspace install-hooks --repository-root "$(PROJECT_ROOT)"
	@$(PROJECT_FLEXT_INFRA) workspace publish-shell-activation --repository-root "$(PROJECT_ROOT)"
endif

_builtin-help:
	@printf '%s\n' 'mcb-scripts [standalone]' ''
	@$(foreach verb,$(PUBLIC_VERBS),$(call VERB_HELP_LINE,$(verb));)

# A project owns the sources declared by its manifest. Generated setup
# initializes only uninitialized governed gitlinks and never touches an
# initialized checkout.
.PHONY: _builtin_setup_submodules

# === SECTION: submodule setup (managed) ===
# Source: template (submodule_setup_recipe.j2)
# Computed: every checkout discovers governed paths from its own .gitmodules.
#           An absent management flag participates; an explicit false does not.
# Rule: setup INITIALIZES the governed gitlinks that `git submodule status`
#       reports as uninitialized (leading `-`) and MOVES the clean ones it
#       reports at another commit (leading `+`) to the recorded gitlink, so a
#       new worktree or a merged tip needs no manual `git submodule update`.
#       A member with tracked or untracked changes, or a detached HEAD that no
#       ref contains, fails loud and is never touched: no work is discarded and
#       a branch keeps its commits. A linked lane never advances its members -
#       their WIP is the lane's own work - and a member with an in-progress
#       merge is kept, so the commit concluding it is never blocked by setup
#       (flext-juqqx). No recursion; nested gitlinks belong to
#       their own setup. Git fetches a recorded commit absent from the clone.
#       Checkout refuses to overwrite ignored files that collide with the gitlink.
# Free: no
# End SECTION: submodule setup
# Why: a no-op setup costs a constant number of Git processes: one read of
# the declared paths, one read of every management flag, and one native
# `git submodule status`, whatever the number of submodules.
# Runners expose umask 002 and `submodule update --init` materializes tracked
# files as 0664; canonical Mise artifact gates demand exact modes, so
# provisioning normalizes the umask before checkout.
# An uninitialized gitlink is cloned at depth 1, the same flag private
# submodule init uses: setup's contract is the recorded commit, and a full
# history cannot finish inside submodule_timeout_seconds when the object
# database is large. Gitlinks clone submodule_jobs at a time; the deadline is
# one submodule_timeout_seconds per wave of concurrent clones, so a fresh
# checkout of the whole fleet gets the same per-clone budget as one member.
_builtin_setup_submodules:
	@set -euf; \
	umask 022; \
	$(GOVERNED_SUBMODULES); \
	if [ -z "$${managed}" ]; then exit 0; fi; \
	if [ "$${GIT_INDEX_FILE+x}" = x ]; then \
		printf 'ERROR: submodule setup cannot authenticate a relocated Git index\n' >&2; \
		exit 2; \
	fi; \
	state=$$(git --literal-pathspecs -C "$${root}" submodule status -- $${managed}); \
	absent=""; moved=""; \
	IFS="$${nl}"; \
	for line in $${state}; do \
		rest=$${line#* }; path=$${rest%% (*}; \
		case "$${line}" in \
			-*) absent="$${absent} $${path}" ;; \
			+*) moved="$${moved} $${path}" ;; \
		esac; \
	done; \
	IFS=' '; \
	kept=""; \
	for path in $${moved}; do \
		member="$${root}/$${path}"; \
		if [ -n "$${FLEXT_INVOKING_CHECKOUT:-}" ]; then \
			printf 'note: a member commit never moves another checkout; keeping: %s\n' "$${path}" >&2; \
			continue; \
		fi; \
		if [ -f "$${root}/.git" ]; then \
			printf 'note: linked lane keeps its member WIP; not advancing it: %s\n' "$${path}" >&2; \
			continue; \
		fi; \
		if git -C "$${member}" rev-parse -q --verify MERGE_HEAD >/dev/null 2>&1; then \
			printf 'note: governed member keeps an in-progress merge; not advancing it: %s\n' "$${path}" >&2; \
			continue; \
		fi; \
		kept="$${kept} $${path}"; \
		member_state=$$(git -C "$${member}" status --porcelain --untracked-files=all); \
		if [ -n "$${member_state}" ]; then \
			printf 'ERROR: governed member has local changes; commit them or move it to its recorded gitlink yourself: %s\n' "$${path}" >&2; exit 2; \
		fi; \
		if ! git -C "$${member}" symbolic-ref -q HEAD >/dev/null && [ -z "$$(git -C "$${member}" for-each-ref --count=1 --contains HEAD)" ]; then \
			printf 'ERROR: governed member HEAD is on no ref; preserve it on a branch first: %s\n' "$${path}" >&2; exit 2; \
		fi; \
	done; \
	for path in $${kept}; do \
		member="$${root}/$${path}"; \
		target=$$(git -C "$${root}" rev-parse --verify ":$${path}"); \
		if ! git -C "$${member}" cat-file -e "$${target}^{commit}" 2>/dev/null; then \
			branch=$$(git -C "$${member}" symbolic-ref --quiet --short HEAD || :); \
			remote=$$(git -C "$${member}" config --default origin --get "branch.$${branch:-HEAD}.remote"); \
			GIT_TERMINAL_PROMPT=0 timeout --signal=TERM --kill-after=5s "120s" \
				git -C "$${member}" fetch --no-recurse-submodules -- "$${remote}"; \
			if ! git -C "$${member}" cat-file -e "$${target}^{commit}" 2>/dev/null; then \
				GIT_TERMINAL_PROMPT=0 timeout --signal=TERM --kill-after=5s "120s" \
					git -C "$${member}" fetch --no-recurse-submodules -- "$${remote}" "$${target}"; \
			fi; \
		fi; \
		GIT_TERMINAL_PROMPT=0 timeout --signal=TERM --kill-after=5s "120s" \
			git -C "$${member}" checkout --quiet --detach --no-recurse-submodules --no-overwrite-ignore "$${target}"; \
	done; \
	if [ -z "$${absent}" ]; then exit 0; fi; \
	set -- $${absent}; \
	clone_waves=$$(( ($$# + 1 - 1) / 1 )); \
	GIT_TERMINAL_PROMPT=0 timeout --signal=TERM --kill-after=5s "$$(( clone_waves * 120 ))s" \
		git --literal-pathspecs -C "$${root}" \
		submodule update --init --checkout --depth 1 --single-branch --jobs "1" -- "$$@"
_builtin_setup_submodules: _builtin_require_workspace

.PHONY: _builtin_require_interpreter
_builtin_require_interpreter: _builtin_require_workspace
# Documenting the interface (`make help`) must not require the interpreter it
# tells the user how to provision. Only `make help` with no other goal
# skips the check; any combined goal still demands the environment.
ifneq ($(MAKECMDGOALS),help)
	@if [ ! -x "$(RUNTIME_PYTHON)" ]; then \
		printf 'ERROR: missing environment interpreter %s; make setup creates it\n' "$(RUNTIME_PYTHON)" >&2; \
		exit 2; \
	fi
endif

# An activated verb in a checkout that was never provisioned (no physical
# interpreter, hence no environment authorization) runs this checkout's own
# setup first, so a fresh worktree's commit hook or first verb never stops on a
# blocked .envrc. The commit hook's setup row stays filtered by setup inputs
# (ADR-038 decision 7); a provisioned checkout skips this at once. CI always
# provisions before its verbs.
.PHONY: _builtin_require_provisioned
_builtin_require_provisioned: _builtin_require_workspace
	+@$(if $(IN_CI),:,if [ ! -x "$(RUNTIME_PYTHON)" ]; then $(SELF_MAKE) setup; fi)

# Operation prerequisites require only this checkout's physical interpreter.
# The check engine's runtime-integrity gate owns environment provenance.
_builtin_require_environment: _builtin_require_interpreter

# Upgrade always cures, even when the tree, environment or locks are broken
# (tracker memories operator-ruling-2026-10-02-repair-never-deadlocks and
# operator-ruling-2026-10-09-setup-always-upg-cures; design D1, operator
# approval 2026-10-31). Every stage is native and runs before any flext-infra
# import, each lock written by its own native writer. _upg_toolchain runs in
# the upg process itself, which elects the bootstrap scope without the native
# workspace reader, so neither a missing toolchain nor a corrupt lock can stop it:
#   1. acquire the pinned Mise through the official installer;
#   2. the acquired Mise's own TOML reader (`mise fmt --stdin`, which reads no
#      lock) classifies uv.lock and each governed mise.lock, and an invalid lock
#      is deleted so its native writer regenerates it;
#   3. mise lock --upgrade --bump migrates the format and resolves declared
#      versions with platform provenance in one invocation;
#   4. each governed member whose Mise manifest is byte-identical to the root's
#      receives that exact lock, so one resolution serves the fleet; a member
#      with a different manifest resolves natively on its own and is reported;
#   5. the locked toolchain is installed from that lock, so a missing, bumped
#      or newly declared tool (Python and uv included) is the one used next.
# _upg_lifecycle then runs, in a fresh Make, the flext_infra steps from the
# runtime environment <RUNTIME_ROOT>/.venv provisioned by the shared frozen
# installation recipe. The lock it reads is
# the committed uv.lock (a project without one forms it first through the same
# native writer). Before admission, the FLEXT framework distributions the lock
# already carries are re-resolved to their declared tips - uv export names them
# natively and they are the project's own internal dependencies, exempt from the
# cooldown - and the runtime is installed from that resolution, so the CLI that
# owns the next steps is the one this Makefile was generated from and an old
# lock under a newer Makefile cannot deadlock the upgrade (flext-k905x).
# Its cooldown
# admission (ADR-030 release eligibility) asks native uv which requirements
# the [tool.uv] exclude-newer window refuses, drops each refused
# [tool.flext.upg]-owned floor or pin and reports every other refusal at
# once, before the upgrading resolution. Then the
# native `uv lock --upgrade` runs with that Python once per project: each
# governed member in .gitmodules order forms its own uv.lock, then this
# project, whose lock is their composition. flext_infra writes the upg-owned
# bounds from those locks, the locks record them without upgrading, and the
# frozen installation follows. Over that installation the resolution-metadata
# repairs (`check run --gate-set upg`: the deps gate declaring direct imports
# and aligning internal references) publish the requirement lists, and the
# locks record them without upgrading before the final frozen installation:
# `make check` never changes a requirement (FLEXT ADR-030 amendment
# 2026-12-12). The lifecycle generates no other projection.
# A targeted UV update consumes the committed toolchain just like setup.
# Only a full upgrade resolves new Mise versions across the workspace.
.PHONY: _upg_toolchain _upg_lifecycle
_upg_toolchain: _builtin_require_workspace
ifneq ($(strip $(UPG_PACKAGES)),)
	@test -s "$(PROJECT_ROOT)/mise.lock" || { printf 'ERROR: targeted upgrade requires mise.lock; run make upg\n' >&2; exit 2; }
endif
	+@set -eu; \
	$(MISE_STAGED_TRAP) \
	$(MISE_NETWORK_ADMISSION) \
	case " $(CUSTOM_DECLARED_TARGETS) " in \
		*" pre-upg "*) $(SELF_MAKE) pre-upg ;; \
	esac; \
	$(MISE_ACQUISITION) \
	if $(if $(strip $(UPG_PACKAGES)),true,false); then \
		bootstrap_stage=lock-pin; \
	if MISE_LOCKED=1 $(MISE_ENSURE) "$(BOOTSTRAP_MISE)" -C "$(PROJECT_ROOT)" install --yes "github:jdx/mise"; then :; else \
		printf 'ERROR: mise.lock pins no usable github:jdx/mise release for this tree; run make upg\n' >&2; \
		exit 2; \
	fi; \
	mise_pin="$$(MISE_LOCKED=1 "$(BOOTSTRAP_MISE)" -C "$(PROJECT_ROOT)" tool "github:jdx/mise" --active)"; \
	if [ -z "$$mise_pin" ]; then \
		printf 'ERROR: mise.lock pins no active github:jdx/mise release for this tree; run make upg\n' >&2; \
		exit 2; \
	fi; \
	mise_reader="$$(MISE_LOCKED=1 "$(BOOTSTRAP_MISE)" -C "$(PROJECT_ROOT)" which mise)"; \
	if [ "$${OS:-}" = Windows_NT ]; then mise_reader="$$(cygpath --unix "$$mise_reader")"; fi; \
	bootstrap_stage=release-verification; \
	case "$$(MISE_LOCKFILE=0 "$$mise_reader" --version)" in \
		"$$mise_pin "*) : ;; \
		*) printf 'setup: installed Mise %s does not report the locked %s; re-provisioning the pinned release\n' "$$mise_reader" "$$mise_pin"; \
			MISE_LOCKED=1 $(MISE_INSTALL_WRITE) "$(BOOTSTRAP_MISE)" -C "$(PROJECT_ROOT)" install --force --yes "github:jdx/mise"; \
			mise_reader="$$(MISE_LOCKED=1 "$(BOOTSTRAP_MISE)" -C "$(PROJECT_ROOT)" which mise)"; \
			if [ "$${OS:-}" = Windows_NT ]; then mise_reader="$$(cygpath --unix "$$mise_reader")"; fi; \
			case "$$(MISE_LOCKFILE=0 "$$mise_reader" --version)" in \
				"$$mise_pin "*) : ;; \
				*) printf 'ERROR: installed Mise %s still does not report the locked %s after the locked reinstall\n' "$$mise_reader" "$$mise_pin" >&2; exit 2 ;; \
			esac ;; \
	esac; \
	bootstrap_stage=reader-trust; \
	$(MISE_WRITE) "$$mise_reader" trust "$(PROJECT_ROOT)/.mise.toml"; \
	else \
		MISE_LOCKFILE=0 $(MISE_ENSURE) "$(BOOTSTRAP_MISE)" -C "$(PROJECT_ROOT)" install --yes "github:jdx/mise"; \
	mise_reader="$$(MISE_LOCKFILE=0 "$(BOOTSTRAP_MISE)" -C "$(PROJECT_ROOT)" which mise)"; \
	if [ "$${OS:-}" = Windows_NT ]; then mise_reader="$$(cygpath --unix "$$mise_reader")"; fi; \
	case "$$(MISE_LOCKFILE=0 "$$mise_reader" --version)" in \
		"2026.12.1 "*) : ;; \
		*) printf 'ERROR: the resolved Mise reader %s does not report the declared 2026.12.1; run make upg\n' "$$mise_reader" >&2; exit 2 ;; \
	esac; \
	$(MISE_WRITE) "$$mise_reader" trust "$(PROJECT_ROOT)/.mise.toml"; \
		$(call MISE_LOCK_CONVERGE,$$mise_reader,"$(PROJECT_ROOT)") \
		set -f; \
	$(GOVERNED_CHECKOUTS); \
	resolved=.; \
	for checkout in $$checkouts; do \
		case "$$checkout" in .) continue ;; esac; \
		member="$$root/$$checkout"; \
		[ -f "$$member/.mise.toml" ] || continue; \
		owner=; \
		for candidate in $$resolved; do \
			[ -f "$(PROJECT_ROOT)/$$candidate/mise.lock" ] || continue; \
			if cmp -s "$(PROJECT_ROOT)/$$candidate/.mise.toml" "$$member/.mise.toml"; then owner="$$candidate"; break; fi; \
		done; \
		if [ -n "$$owner" ]; then \
			lock_source="$(PROJECT_ROOT)/$$owner/mise.lock"; \
			if ! cmp -s "$$lock_source" "$$member/mise.lock"; then \
				publish="$$member/.mise.lock.publish.$$$$"; \
				cp "$$lock_source" "$$publish"; \
				mv -f "$$publish" "$$member/mise.lock"; \
				printf 'upg: %s: published Mise lock from %s (identical manifest)\n' "$$member" "$$owner"; \
			fi; \
		else \
			printf 'upg: %s: resolving distinct Mise manifest\n' "$$member"; \
			$(MISE_WRITE) "$$mise_reader" trust "$$member/.mise.toml"; \
			$(call MISE_LOCK_CONVERGE,$$mise_reader,"$$member") \
			resolved="$$resolved $$checkout"; \
		fi; \
	done; \
	set +f; \
	fi; \
	uv_lock="$(RUNTIME_ROOT)/uv.lock"; \
	$(call TOML_LOCK_PREFLIGHT,$$mise_reader,"$$uv_lock") \
	$(MISE_INSTALL) \
	printf 'upg: locks classified, Mise locks current, locked toolchain provisioned\n'

# Upgrade composes the recorded workspace, never a drifted checkout: setup may
# have moved clean members to their gitlinks after an earlier resolution, so the
# same WIP-preserving alignment runs before any member lock is written (ADR-038
# decisions 4 and 6: the gitlink is the remote-commit authority).
_upg_lifecycle: _builtin_setup_submodules
	+@set -eu; \
	$(MISE_NETWORK_ADMISSION) \
	mise_bin="$(MISE)"; \
	$(RESOLVE_DESIRED_PYTHON); \
	set -f; \
	$(GOVERNED_CHECKOUTS); \
	for checkout in $$checkouts; do \
		member="$$root/$$checkout"; \
		if [ "$$checkout" = . ] || [ ! -f "$$member/pyproject.toml" ]; then continue; fi; \
		owner="$$( $(UV) workspace dir --project "$$member")"; \
		if [ "$${OS:-}" = Windows_NT ]; then owner="$$(cygpath --unix "$$owner")"; fi; \
		if [ ! "$$owner" -ef "$$member" ]; then \
			printf 'ERROR[upg] %s: uv resolves the member lock in %s\n' "$$member" "$$owner" >&2; exit 2; \
		fi; \
	done; \
	set +f; \
	[ -f "$(RUNTIME_ROOT)/uv.lock" ] || $(UV) lock --project "$(RUNTIME_ROOT)" --python "$$desired_python" --no-python-downloads; \
	uv_export="$$($(UV) export --frozen --project "$(RUNTIME_ROOT)" --format requirements-txt --no-hashes --no-emit-project)"; \
	upgrade_args=""; \
	for package in $$(printf '%s\n' "$$uv_export" | awk '/^flext-/{sub(/[^A-Za-z0-9._-].*/, ""); print}' | sort -u); do \
		upgrade_args="$$upgrade_args --upgrade-package $$package"; \
	done; \
	$(UV) lock $$upgrade_args --project "$(RUNTIME_ROOT)" --python "$$desired_python" --no-python-downloads; \
	$(INSTALL_RUNTIME_RECIPE); \
	PATH="$$(dirname "$$mise_bin"):$$PATH" $(PROJECT_FLEXT_INFRA) deps cooldown-admission --repository-root "$(RUNTIME_ROOT)"; \
	$(MISE_NETWORK_ADMISSION) \
	mise_bin="$(MISE)"; \
	$(RESOLVE_DESIRED_PYTHON); \
	set -f; \
	$(GOVERNED_CHECKOUTS); \
	for checkout in $$checkouts; do \
		case "$$checkout" in .) continue ;; esac; \
		[ ! -f "$$root/$$checkout/pyproject.toml" ] || \
			$(UV) lock $(UV_UPGRADE_ARGS) --project "$$root/$$checkout" --python "$$desired_python" --no-python-downloads; \
	done; \
	set +f; \
	$(UV) lock $(UV_UPGRADE_ARGS) --project "$(PROJECT_ROOT)" --python "$$desired_python" --no-python-downloads; \
	PATH="$$(dirname "$$mise_bin"):$$PATH" $(PROJECT_FLEXT_INFRA) deps upg-bounds --repository-root "$(RUNTIME_ROOT)"; \
	$(MISE_NETWORK_ADMISSION) \
	mise_bin="$(MISE)"; \
	$(RESOLVE_DESIRED_PYTHON); \
	set -f; \
	$(GOVERNED_CHECKOUTS); \
	for checkout in $$checkouts; do \
		case "$$checkout" in .) continue ;; esac; \
		[ ! -f "$$root/$$checkout/pyproject.toml" ] || \
			$(UV) lock --project "$$root/$$checkout" --python "$$desired_python" --no-python-downloads; \
	done; \
	set +f; \
	$(UV) lock --project "$(PROJECT_ROOT)" --python "$$desired_python" --no-python-downloads; \
	$(INSTALL_RUNTIME_RECIPE); \
	PATH="$$(dirname "$$mise_bin"):$$PATH" $(PROJECT_FLEXT_INFRA) check run --repository-root "$(PROJECT_ROOT)" --gate-set upg --scope self --apply; \
	$(MISE_NETWORK_ADMISSION) \
	mise_bin="$(MISE)"; \
	$(RESOLVE_DESIRED_PYTHON); \
	set -f; \
	$(GOVERNED_CHECKOUTS); \
	for checkout in $$checkouts; do \
		case "$$checkout" in .) continue ;; esac; \
		[ ! -f "$$root/$$checkout/pyproject.toml" ] || \
			$(UV) lock --project "$$root/$$checkout" --python "$$desired_python" --no-python-downloads; \
	done; \
	set +f; \
	$(UV) lock --project "$(PROJECT_ROOT)" --python "$$desired_python" --no-python-downloads; \
	$(INSTALL_RUNTIME_RECIPE); \
	PATH="$$(dirname "$$mise_bin"):$$PATH" $(PROJECT_FLEXT_INFRA) deps verify-pin-convergence --repository-root "$(RUNTIME_ROOT)"; \
	case " $(CUSTOM_DECLARED_TARGETS) " in \
		*" post-upg "*) $(SELF_MAKE) post-upg ;; \
	esac; \
	$(if $(IN_CI),:,PATH="$$(dirname "$$mise_bin"):$$PATH" $(PROJECT_FLEXT_INFRA) workspace authorize-environments --repository-root "$(PROJECT_ROOT)")

# Lock resolves a changed dependency declaration (a newly declared requirement)
# into the UV locks and keeps every pin they already hold; only upg moves a pin.
# Project checks, tests and builds run on this repository only, with one body per verb
# in every profile: a workspace root evaluates itself exactly as CI does.
_builtin_build_artifacts:

	@$(UV) build --project "$(PROJECT_ROOT)"


# Check verifies through gates without --apply. Local convergence first runs
# the private generation, repair and formatting phases; CI and hooks never do.
# Primary selects only make.check_prerequisite_gates. Complete checking uses
# each gate's declared stage to select its partition: CI=Y runs
# make.check_gates_ci, CI=C (the commit hook) runs
# make.pre_commit_check_gates, CI=N runs
# make.check_gates_local, and an absent CI token runs every active gate.
# Outside CI and the commit hook, the admitted check route first converges
# generation, repair and formatting inside its own queue ticket: passes repeat
# until Git trees for the root and declared members stop changing; a workspace
# still moving after
# CHECK_CONVERGE_MAX_PASSES passes fails. CI=Y converges
# nothing, so its read-only gates fail when any byte would change.
override CHECK_CONVERGE_MAX_PASSES := 5
# The workspace root validates ITSELF (operator order 2026-12-10: make check
# never runs against the whole workspace). Fleet-wide convergence is opt-in:
# CHECK_CONVERGE_PROJECTS=". $(WORKSPACE_SUBPROJECTS)".
CHECK_CONVERGE_PROJECTS ?= .
_builtin_check_all: _builtin_require_environment
	@$(if $(CHECK_PROFILE),FLEXT_INFRA_PROFILE=$(CHECK_PROFILE) ,)$(if $(filter C,$(CI)),CI=C )FLEXT_INFRA_PROFILE_OUTPUT="$(PROJECT_ROOT)/.reports/check/route.pstats" $(PROJECT_FLEXT_INFRA) workspace check --repository-root "$(PROJECT_ROOT)"$(if $(CHECK_PHASE), --phase "$$CHECK_PHASE")$(if $(filter Y C,$(CI)), --scope self)

_builtin_converge_all: _builtin_require_environment
	@snapshot() ( \
		cd "$(PROJECT_ROOT)/$$1" && prefix="$$(git rev-parse --show-prefix)" || exit; \
		if [ -n "$$prefix" ]; then printf '%s\n' "ERROR: check: $$1 is not a materialized Git checkout" >&2; exit 1; fi; \
		scratch="$$(mktemp -d)" || exit; trap 'rm -rf -- "$$scratch"' EXIT; \
		export GIT_INDEX_FILE="$$scratch/index"; git read-tree HEAD && git add -A && git write-tree \
	); \
	tree() { for project in $(CHECK_CONVERGE_PROJECTS); do snapshot "$$project" || return; done; }; \
	before="$$(tree)" || exit 1; pass=0; \
	while :; do \
		pass=$$((pass + 1)); \
		if [ "$$pass" -gt $(CHECK_CONVERGE_MAX_PASSES) ]; then printf '%s\n' "❌ check: convergence did not reach a fixed point in $(CHECK_CONVERGE_MAX_PASSES) passes" >&2; exit 1; fi; \
		FLEXT_INFRA_CHECK_CONVERGE=1 $(SELF_MAKE) _builtin_gen_all && $(SELF_MAKE) _builtin_fix_all && $(SELF_MAKE) _builtin_fmt_all || exit 1; \
		after="$$(tree)" || exit 1; \
		if [ "$$after" = "$$before" ]; then printf '%s\n' "INFO: check: fixed point after $$pass pass(es)"; break; fi; \
		before="$$after"; \
	done

# TESTS crosses the shell boundary as environment data: it is split on
# whitespace only, never globbed or parsed as shell, and each entry becomes one
# literal `--tests` argument validated by the typed CLI boundary.
_builtin_tests_all: _builtin_require_environment
	@set -eu; set -f; \
	set --; \
	for entry in $$TESTS; do set -- "$$@" --tests "$$entry"; done; \
	FLEXT_INFRA_PROFILE_OUTPUT="$(PROJECT_ROOT)/.reports/tests/route.pstats" $(PROJECT_FLEXT_INFRA) workspace tests --repository-root "$(PROJECT_ROOT)" --scope "self" "$$@"

_builtin_tests_full_all: _builtin_require_environment
	@$(if $(value TESTS),$(error TESTS selects only the tests verb, not tests-full)):
	@FLEXT_INFRA_PROFILE_OUTPUT="$(PROJECT_ROOT)/.reports/tests/route.pstats" $(PROJECT_FLEXT_INFRA) workspace tests-full --repository-root "$(PROJECT_ROOT)" --scope "self"

_builtin_tests_harness_all: _builtin_require_environment
	@$(if $(value TESTS),$(error TESTS selects only the tests verb, not tests-harness)):
	@FLEXT_INFRA_PROFILE_OUTPUT="$(PROJECT_ROOT)/.reports/tests/route.pstats" $(PROJECT_FLEXT_INFRA) workspace tests-harness --repository-root "$(PROJECT_ROOT)" --scope "self"$(if $(MARKER), --marker "$$MARKER")

# The private formatting phase is format-only: ruff formats Python, the
# fmt_gates formatters run once through the checker's apply mode, and every
# lint repair belongs to `make check`. Every repair requires read-only native
# verification; remaining findings and tool failures both fail the verb.
_builtin_fmt_all: _builtin_require_environment
	@$(PROJECT_FLEXT_INFRA) check run --repository-root "$(PROJECT_ROOT)" --gate-set fmt --scope self --apply

_builtin_fix_all: _builtin_require_environment
	@$(PROJECT_FLEXT_INFRA) check run --repository-root "$(PROJECT_ROOT)" --gate-set fix --scope self --apply
	@$(PROJECT_FLEXT_INFRA) docs fix --repository-root "$(PROJECT_ROOT)" --output-dir ".reports/docs" --projects . --apply

_builtin_clean_generated: _builtin_require_interpreter
	@$(PROJECT_FLEXT_INFRA) maintenance clean --repository-root "$(PROJECT_ROOT)" $(if $(filter 1,$(strip $(CHECK))),--check,--apply)

# Heavy verbs (check, check-full, tests without TESTS, tests-full, tests-harness, mod)
# admit themselves into the per-host FIFO queue and arm their wall-time budget only once
# admitted (FLEXT ADR-032, config Infra.gate_admission): queue time never
# counts against a budget. GEN_PROFILE=1 / MOD_PROFILE=1 capture cProfile.
GEN_PROFILE ?=
MOD_PROFILE ?=
# Check profiling is opt-in like generation (CHECK_PROFILE=1 make check).
CHECK_PROFILE ?=

# Generation rewrites .envrc projections, so on a host it re-authorizes direnv
# for every governed checkout exactly as setup and upg do.
_builtin_gen_all: _builtin_require_interpreter
	@set -eu; \
	root="$(abspath $(or $(strip $(ROOT)),$(PROJECT_ROOT)))"; \
	what="$(strip $(WHAT))"; \
	if [ -n "$$what" ] && [ "$$what" != "ALL" ]; then \
		scope="$(or $(strip $(SCOPE)),self)"; \
		module_args=""; \
		if [ -n "$(strip $(MODULE))" ]; then module_args=" --module $(strip $(MODULE))"; fi; \
		$(if $(GEN_PROFILE),FLEXT_INFRA_PROFILE=$(GEN_PROFILE) ,)FLEXT_INFRA_PROFILE_OUTPUT="$$root/.reports/codegen/gen-scope.pstats" $(PROJECT_FLEXT_INFRA) codegen generate --root "$$root" --what "$$what" --scope "$$scope"$$module_args; \
	else \
		scope=all; \
		if [ "$$root" != "$(PROJECT_ROOT)" ] || [ "$(strip $(CI))" = "Y" ] || [ -n "$${FLEXT_INFRA_CHECK_CONVERGE:-}" ]; then scope=self; fi; \
		$(if $(GEN_PROFILE),FLEXT_INFRA_PROFILE=$(GEN_PROFILE) ,)FLEXT_INFRA_PROFILE_OUTPUT="$$root/.reports/codegen/gen.pstats" $(PROJECT_FLEXT_INFRA) codegen generate --root "$$root" --scope "$$scope"; \
	fi; \
	$(if $(IN_CI),:,$(PROJECT_FLEXT_INFRA) workspace authorize-environments --repository-root "$(PROJECT_ROOT)")

# Structural rewrites run one focus at a time (ADR-028 Decision 18 item 2):
# one RULES id selects a concrete owner; multiple RULES ids select declared
# text rules. CONSUMER_ROOTS adds read-only checkouts.
_builtin_mod_apply: _builtin_require_environment
	@set -efu; set --; \
	rule_flag="$(if $(word 2,$(RULES)),--rule-ids,--rule)"; \
	for rule in $${RULES:-}; do set -- "$$@" "$$rule_flag" "$$rule"; done; \
	for root in $${CONSUMER_ROOTS:-}; do set -- "$$@" --consumer-roots "$$root"; done; \
	$(if $(MOD_PROFILE),FLEXT_INFRA_PROFILE=$(MOD_PROFILE) ,)FLEXT_INFRA_PROFILE_OUTPUT="$(PROJECT_ROOT)/.reports/refactor/mod.pstats" $(PROJECT_FLEXT_INFRA) refactor mod --repository-root "$(PROJECT_ROOT)" "$$@"

# Public operations invoke only their own canonical implementation.
_builtin-build: _builtin_build_artifacts
	@$(PROJECT_FLEXT_INFRA) docs build --repository-root "$(PROJECT_ROOT)" --output-dir ".reports/docs" --projects .

_builtin-check: _builtin_check_all

_builtin-check-full:
	+@$(SELF_MAKE) _activated-check CHECK_PHASE=complete

_builtin-gen: _builtin_gen_all

_builtin-lints: _builtin_require_environment
	@$(PROJECT_FLEXT_INFRA) check run --repository-root "$(PROJECT_ROOT)" --gate-set check --scope self --gates format,lint,pyrefly

_builtin-tests: _builtin_tests_all
_builtin-tests-full: _builtin_tests_full_all
_builtin-tests-harness: _builtin_tests_harness_all
_builtin-clean: _builtin_clean_generated
_builtin-verify-attestation: _builtin_verify_attestation_all

# Signed gate receipts prove one tree before any gate runs: TREE and COMMIT
# name the proved revision, DOCUMENTS lists the signed receipt files and
# ALLOWED_SIGNERS overrides the native Git setting. An unproven tree fails.
_builtin_verify_attestation_all: _builtin_require_environment
	@$(if $(value TREE),,$(error TREE names the tree to prove))
	@$(if $(value COMMIT),,$(error COMMIT names the commit to prove))
	@$(if $(value DOCUMENTS),,$(error DOCUMENTS lists the signed receipt documents))
	@set --; for document in $(DOCUMENTS); do set -- "$$@" --documents "$$document"; done; \
	$(PROJECT_FLEXT_INFRA) workspace verify-attestation \
		--repository-root "$(PROJECT_ROOT)" \
		--tree "$(TREE)" \
		--commit "$(COMMIT)" \
		"$$@" \
		$(if $(ALLOWED_SIGNERS),--allowed-signers "$(ALLOWED_SIGNERS)")
_builtin-mod: _builtin_mod_apply
# Repository-owned script verbs route through the promoted command framework:
# custom.mk handlers override via RUN_PUBLIC; otherwise the declared dispatcher
# resolves the verb and its literal WHAT input through its own command registry.
_builtin-rust: _builtin_require_environment
	$(call _dispatch,rust)
_builtin-validate: _builtin_require_environment
	$(call _dispatch,validate)
_builtin-guard: _builtin_require_environment
	$(call _dispatch,guard)
_builtin-gitops: _builtin_require_environment
	$(call _dispatch,gitops)
