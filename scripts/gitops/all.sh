#!/usr/bin/env bash
# GitOps drift gate (old `make check WHAT=gitops` selector).
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
exec "$root/.venv/bin/python" "$root/scripts/check/gitops.py" run
