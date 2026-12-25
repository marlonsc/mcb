#!/usr/bin/env bash
# @flext-generated: full
# Local make setup installs the Git hooks that run
# this validator and exports PREK, the provisioned prek runner.
set -euo pipefail
stage="${1:?Git hook stage is required}"
# A bare assignment carries the substitution's status, so errexit stops on a
# git failure; inside `cd "$(...)"` it would be lost and `cd ""` would succeed.
toplevel="$(git rev-parse --show-toplevel)"
cd "${toplevel}"
# pre-push receives "<local ref> <local sha> <remote ref> <remote sha>" per ref
# on stdin. A push whose every remote ref is inside a declared preservation
# namespace carries WIP and runs no gate matrix; any other ref, including a
# deletion outside those namespaces, selects the full matrix.
if [[ "${stage}" = pre-push ]]; then
  preservation_namespaces=('refs/heads/preserve/' 'refs/heads/wip/sweep-preserve/' 'refs/wip/checkpoint/' )
  preservation_only=0
  while read -r _local_ref _local_sha remote_ref _remote_sha; do
    in_namespace=0
    for namespace in "${preservation_namespaces[@]}"; do
      if [[ "${remote_ref}" == "${namespace}"* ]]; then
        in_namespace=1
      fi
    done
    if [[ "${in_namespace}" -eq 0 ]]; then
      preservation_only=0
      break
    fi
    preservation_only=1
  done
  if [[ "${preservation_only}" -eq 1 ]]; then
    printf 'pre-push: preservation refs only, gate matrix not selected\n' >&2
    exit 0
  fi
fi
# The shared-worktree contract forbids a clean-tree prerequisite, and the
# runner never removes unstaged work: --all-files validates the working tree
# as it is (a superset of the candidate) instead of hiding changes from it.
unset SKIP PRE_COMMIT_ALLOW_NO_CONFIG
# exec replaces this hook with the runner: the process that holds prek's
# shared cache lock is the hook itself, so hook termination reaches prek
# directly instead of leaving an orphaned runner holding the lock forever.
if [[ "${stage}" = pre-commit ]]; then
  # A commit validates exactly what it commits; pre-push keeps the full tree.
  exec "${PREK:?PREK must name the prek runner that make setup installed}" run --hook-stage "${stage}"
else
  exec "${PREK:?PREK must name the prek runner that make setup installed}" run --all-files --hook-stage "${stage}"
fi
