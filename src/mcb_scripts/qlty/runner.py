"""Qlty Runner.

Copyright (c) 2025 MCB Contributors. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

import shutil
from pathlib import Path
from typing import TYPE_CHECKING

from flext_cli import m as cli_m, u

from mcb_scripts import McbScriptsSettings, r
from mcb_scripts.core import get_logger
from mcb_scripts.qlty import McbScriptsQltyCategory
from mcb_scripts.qlty.model import McbScriptsSarifIssue
from mcb_scripts.qlty.parser import parse_sarif_file

if TYPE_CHECKING:
    from flext_core import p

logger = get_logger(__name__)


def _resolve_qlty() -> str | None:
    """Resolve the qlty executable to an absolute path.

    Passing a bare name lets PATH order decide which binary runs; resolving
    it here pins the decision and turns a missing tool into a typed failure
    instead of an OSError raised from deep inside subprocess.

    Returns:
        The resulting ``str | None``.

    """
    return shutil.which("qlty")


def run_qlty_check(
    output_file: Path | None = None,
) -> p.Result[list[McbScriptsSarifIssue]]:
    """Run qlty check --all --sarif, save to file, and parse SARIF output.

    Returns:
        The resulting ``p.Result[list[McbScriptsSarifIssue]]``.

    """
    output_file = output_file or McbScriptsSettings().qlty_check_sarif
    logger.info("Running qlty check --all --sarif...")

    executable = _resolve_qlty()
    if executable is None:
        return r[list[McbScriptsSarifIssue]].fail("qlty executable not found on PATH")

    result = u.Cli.run(
        [executable, "check", "--all", "--sarif"],
        cli_m.Cli.RunRequest(check=False, timeout=300),
    )
    if result.failure:
        return r[list[McbScriptsSarifIssue]].fail(
            f"error running qlty check: {result.error}",
        )
    output = result.value
    if output.outcome.timed_out:
        return r[list[McbScriptsSarifIssue]].fail("qlty check timed out after 300s")
    if not output.stdout.strip():
        logger.info("No issues found (clean)")
        issues: list[McbScriptsSarifIssue] = []
        return r[list[McbScriptsSarifIssue]].ok(issues)

    output_file.write_text(output.stdout, encoding="utf-8")
    logger.info("Saved SARIF to %s", output_file)

    parsed = parse_sarif_file(output_file)
    if parsed.failure:
        return parsed
    issues = parsed.unwrap()
    logger.info("Found %s issues", len(issues))
    return r[list[McbScriptsSarifIssue]].ok(issues)


def run_qlty_smells(
    output_file: Path | None = None,
) -> p.Result[list[McbScriptsSarifIssue]]:
    """Run qlty smells --all --sarif, save to file, and parse SARIF output.

    Returns:
        The resulting ``p.Result[list[McbScriptsSarifIssue]]``.

    """
    output_file = output_file or McbScriptsSettings().qlty_smells_sarif
    logger.info("Running qlty smells --all --sarif...")

    executable = _resolve_qlty()
    if executable is None:
        return r[list[McbScriptsSarifIssue]].fail("qlty executable not found on PATH")

    result = u.Cli.run(
        [executable, "smells", "--all", "--sarif"],
        cli_m.Cli.RunRequest(check=False, timeout=300),
    )
    if result.failure:
        return r[list[McbScriptsSarifIssue]].fail(
            f"error running qlty smells: {result.error}",
        )
    output = result.value
    if output.outcome.timed_out:
        return r[list[McbScriptsSarifIssue]].fail("qlty smells timed out after 300s")
    if not output.stdout.strip():
        logger.info("No smells found (clean)")
        issues: list[McbScriptsSarifIssue] = []
        return r[list[McbScriptsSarifIssue]].ok(issues)

    output_file.write_text(output.stdout, encoding="utf-8")
    logger.info("Saved SARIF to %s", output_file)

    parsed = parse_sarif_file(output_file)
    if parsed.failure:
        return parsed
    issues = parsed.unwrap()
    # Mark issues as 'smell' category if not present
    for issue in issues:
        if not issue.category:
            issue.category = McbScriptsQltyCategory.SMELL

    logger.info("Found %s smells", len(issues))
    return r[list[McbScriptsSarifIssue]].ok(issues)
