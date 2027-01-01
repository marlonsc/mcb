"""Unit tests for the project script-verb dispatcher.

The dispatcher is the project-owned executor behind every script verb
(``make <verb> WHAT=<what>`` routes here through the generated Makefile).
Its dispatch contract is exercised directly — no make bootstrap — because
a single make invocation pays the direnv/mise/uv harness cost and cannot fit
the configured item budgets.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

import os
from pathlib import Path

import pytest
from flext_cli import p as cli_p

from scripts import dispatch
from tests.python.scripts_lib import run_command

ROOT = Path(__file__).resolve().parents[3]
DISPATCHER = ROOT / "scripts" / "dispatch.py"
USAGE_ERROR = 2


def _run(verb: str, what: str | None) -> cli_p.Cli.CommandOutput:
    env = os.environ.copy()
    if what is None:
        env.pop("WHAT", None)
    else:
        env["WHAT"] = what
    return run_command(
        [str(ROOT / ".venv" / "bin" / "python"), str(DISPATCHER), verb],
        cwd=ROOT,
        env=env,
    )


@pytest.mark.parametrize(
    ("verb", "what", "marker", "handlers"),
    [
        (
            "rust",
            "__invalid__",
            "unsupported",
            ("all", "lint", "unit", "integration", "doc", "golden", "test"),
        ),
        ("gitops", "__invalid__", "unsupported", ("all",)),
        ("rust", "bad;rm", "invalid WHAT", ("all", "lint")),
        ("gitops", "   ", "invalid WHAT", ("all",)),
    ],
)
def test_rejects_invalid_selectors(
    verb: str,
    what: str,
    marker: str,
    handlers: tuple[str, ...],
    capfd: pytest.CaptureFixture[str],
) -> None:
    """Reject invalid selectors without running a handler."""
    status = dispatch.main([str(DISPATCHER), verb], what)
    captured = capfd.readouterr()
    combined = captured.out + captured.err
    assert status == USAGE_ERROR, combined
    assert marker in combined, combined
    assert f"{verb} WHAT=<selector>" in combined, combined
    assert "GITOPS summary" not in combined, combined
    for selector in handlers:
        assert f"  {selector}" in combined, combined


@pytest.mark.slow
@pytest.mark.parametrize("what", [None, "", "all"])
def test_gitops_runs_the_all_handler(what: str | None) -> None:
    """Bare and explicit all requests must reach GitOps discovery."""
    result = _run("gitops", what)
    combined = result.stdout + result.stderr
    assert result.outcome.raw_return_code == 0, combined
    assert "GITOPS summary" in combined, combined
    assert "gitops WHAT=<selector>" not in combined, combined
