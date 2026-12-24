#!/usr/bin/env bash
# GitOps drift gate (old `make check WHAT=gitops` selector).
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
exec "$root/.venv/bin/python" -m scripts.check.gitops run
