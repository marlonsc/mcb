"""Lib Tests Test Make Surface.

Copyright (c) 2025 MCB Contributors. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

import os
import shutil
import sys
from pathlib import Path

import pytest
from flext_cli import cli, p as cli_p, t as flext_t

from tests.python.scripts_lib import run_command

ROOT = Path(__file__).resolve().parents[3]


def _venv_console_script(name: str) -> str:
    """Resolve a console script beside the running interpreter.

    The interpreter lives in the environment's platform script directory
    (``bin`` or ``Scripts``), where ``make setup`` installs console scripts.

    Returns:
        The absolute path of the installed console script.

    """
    found = shutil.which(name, path=str(Path(sys.executable).parent))
    assert found is not None, f"{name} is not installed beside {sys.executable}"
    return found


def _json_list(value: flext_t.JsonValue) -> list[flext_t.JsonValue]:
    """Return `value` as a list, or an empty list when it is anything else.

    cli.read_yaml_file yields a JsonValue union, so every nested lookup has to
    state which shape it expects before iterating.
    """
    return value if isinstance(value, list) else []


def _json_dict(value: flext_t.JsonValue) -> dict[str, flext_t.JsonValue]:
    """Return `value` as a mapping, or an empty mapping when it is anything else."""
    return value if isinstance(value, dict) else {}


def _run_make(*args: str) -> cli_p.Cli.CommandOutput:
    env = os.environ.copy()
    for name in ("MAKEFLAGS", "MFLAGS", "MAKELEVEL"):
        env.pop(name, None)
    return run_command(
        ["make", *args],
        cwd=ROOT,
        env=env,
    )


def test_help_lists_flext_public_verbs() -> None:
    """Test help lists flext public verbs."""
    result = _run_make("help", "WHAT=usage")
    combined = result.stdout + result.stderr

    assert result.outcome.raw_return_code == 0, combined
    # Why (gastown): the `work` lane-lifecycle verb was removed; lanes are
    # owned by Gas City (gc sling / bead+PR closure), not make.
    verbs = [line.split()[0] for line in result.stdout.splitlines() if line.split()]
    assert "work" not in verbs, f"`work` is still a public verb:\n{result.stdout}"

    # Script-discovered project verbs are public surface too (file SSOT:
    # scripts/<verb>/all.sh), and the full suite owns its own verb.
    for expected in ("rust", "validate", "guard", "gitops", "tests-full"):
        assert expected in verbs, f"`{expected}` missing from the public verbs"


@pytest.mark.slow
def test_gitops_check_executes_registered_run_command() -> None:
    # gitops is a project-owned script verb (scripts/gitops/all.sh); WHAT=all
    # answers the whole-surface selector.
    """Test gitops check executes registered run command."""
    result = _run_make("gitops", "WHAT=all")
    combined = result.stdout + result.stderr

    assert result.outcome.raw_return_code == 0, combined
    assert "status=SKIP" in combined


def test_default_check_runs_conflict_marker_guard() -> None:
    """Test default check runs conflict marker guard."""
    default_check = _run_make("-n", "check")
    pre_check = _run_make("-n", "pre-check")
    combined = (
        default_check.stdout
        + default_check.stderr
        + pre_check.stdout
        + pre_check.stderr
    )

    assert default_check.outcome.raw_return_code == 0, combined
    assert pre_check.outcome.raw_return_code == 0, combined
    # The regenerated surface re-enters make for the hook target; the hook
    # name appears unquoted in the recursive invocation line.
    assert "pre-check" in default_check.stdout
    assert "bash scripts/lib/mcb.sh conflict-markers" in pre_check.stdout


@pytest.mark.slow
def test_tree_is_at_generator_fixed_point() -> None:
    # The fixed-point contract: the locked flext-infra conform runs read-only
    # (its default check mode), failing when any managed projection drifts
    # from the canonical render. The Make surface no longer takes a `gen`
    # selector; running the full apply inside a test would pay the whole
    # generation cost for a property the check mode proves directly.
    """Test tree is at generator fixed point."""
    result = run_command(
        [
            _venv_console_script("flext-infra"),
            "codegen",
            "conform",
            "--root",
            str(ROOT),
            "--mode",
            "check",
        ],
        cwd=ROOT,
    )
    combined = result.stdout + result.stderr
    assert result.outcome.raw_return_code == 0, combined[-2000:]


def _assert_make_fails(command: list[str], *, expect_unsupported: bool) -> None:
    result = run_command(
        command,
        cwd=ROOT,
    )
    combined = result.stdout + result.stderr
    code = result.outcome.raw_return_code
    assert code != 0, f"{' '.join(command)}: expected failure, got {code}\n{combined}"
    if expect_unsupported:
        assert "unsupported" in combined, (
            f"{' '.join(command)}: missing dispatcher rejection marker"
            f"\n{combined[-1500:]}"
        )


# The full-make invalid-selector cases pay the direnv/mise/uv bootstrap per
# invocation (~20-25s each, worse under xdist contention) and cannot fit the
# 10s/60s item budgets; the dispatcher's rejection contract is unit-tested in
# test_dispatch.py, and this single fast make-level case locks the canonical
# split surface behavior.
@pytest.mark.slow
def test_invalid_release_selector_fails() -> None:
    """Test invalid release selector fails."""
    _assert_make_fails(
        ["make", "release", "WHAT=__invalid__"],
        expect_unsupported=False,
    )


def test_generated_gitignore_keeps_declared_project_exceptions() -> None:
    """Regeneration must not drop the project's own ignore rules.

    `.gitignore` is a generated projection, so the project's rules live in
    `ManagedArtifacts.Gitignore.patterns` of config/managed-artifacts.yaml, the
    generator's project-owned extension surface. Both sides are read from their
    real files here: if the declared patterns ever stop reaching the rendered
    artifact, the barrier that keeps machine config and tool output out of
    version control silently disappears.
    """
    loaded = cli.Yaml.safe_load_file(ROOT / "config" / "managed-artifacts.yaml")
    assert isinstance(loaded, dict), "managed-artifacts.yaml must parse to a mapping"
    manifest: dict[str, flext_t.JsonValue] = loaded
    declared: list[str] = [
        str(pattern)
        for pattern in _json_list(
            _json_dict(
                _json_dict(manifest.get("ManagedArtifacts")).get("Gitignore"),
            ).get("patterns"),
        )
    ]

    assert bool(declared), (
        "config/managed-artifacts.yaml declares no ManagedArtifacts.Gitignore."
        "patterns, so the project's ignore rules are not owned by the generator input"
    )

    rendered = {
        line.strip()
        for line in (ROOT / ".gitignore").read_text().splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    }
    missing = [pattern for pattern in declared if pattern not in rendered]
    assert not missing, (
        "declared ignore patterns absent from the generated .gitignore:\n"
        + "\n".join(missing)
    )


def test_git_hooks_have_exactly_one_owner() -> None:
    """The generated pre-commit config owns the commit gate rows."""
    config = (ROOT / ".pre-commit-config.yaml").read_text(encoding="utf-8")
    assert config.startswith("# @flext-generated:")
    for hook_id in (
        "flext-pre-commit-setup",
        "flext-pre-commit-check-primary",
        "flext-pre-commit-tests-primary",
    ):
        assert f"id: {hook_id}" in config
    validator = ROOT / ".github" / "scripts" / "validate-git-hook.sh"
    assert validator.is_file()
    assert os.access(validator, os.X_OK)
    assert "PREK" in validator.read_text(encoding="utf-8")


def test_generated_hook_entries_are_executable_argv() -> None:
    """Generated hook rows are tracked and invoke the canonical make verbs."""
    config = (ROOT / ".pre-commit-config.yaml").read_text(encoding="utf-8")
    for verb in ("make setup", "make check", "make tests"):
        assert verb in config
    tracked = run_command(
        ["git", "ls-files", "--error-unmatch", ".pre-commit-config.yaml"],
        cwd=ROOT,
    )
    assert tracked.outcome.raw_return_code == 0, (
        ".pre-commit-config.yaml is a generated, tracked managed artifact of "
        "flext_infra codegen conform; it must stay version-controlled"
    )


if __name__ == "__main__":
    pytest.main([__file__, "-v"])
