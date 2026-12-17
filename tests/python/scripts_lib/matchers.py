"""Test matchers for MCB Python tooling tests.

Copyright (c) 2025 MCB Contributors. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import TYPE_CHECKING

from flext_cli import m as cli_m, p as cli_p, u as flext_u

if TYPE_CHECKING:
    from flext_core import p


class TestMatchers:
    """Fluent assertions for common MCB test patterns."""

    @staticmethod
    def ok[T](result: p.Result[T], value: T | None = None) -> None:
        """Assert ``result`` is successful and optionally carries ``value``."""
        assert result.success, f"expected success, got failure: {result.error}"
        if value is not None:
            assert result.unwrap() == value, (
                f"expected {value!r}, got {result.unwrap()!r}"
            )

    @staticmethod
    def fail[T](result: p.Result[T], contains: str | None = None) -> None:
        """Assert ``result`` is a failure and optionally contains ``contains``."""
        assert result.failure, f"expected failure, got success: {result.unwrap()!r}"
        if contains is not None:
            error = result.error or ""
            assert contains in error, (
                f"expected error to contain {contains!r}, got {error!r}"
            )


def run_command(
    command: Sequence[str],
    *,
    cwd: Path | None = None,
    env: Mapping[str, str] | None = None,
    timeout: int | None = None,
    check: bool = False,
) -> cli_p.Cli.CommandOutput:
    """Run one project command through the FLEXT CLI process owner.

    Returns:
        The native command output with its exact process outcome.

    Raises:
        RuntimeError: If the process cannot start or a checked command fails.

    """
    options = cli_m.Cli.ProcessOptions(
        env=None if env is None else dict(env),
        remove_env_keys=("BASH_ENV", "ENV"),
    )
    result = flext_u.Cli.run_raw(
        command,
        cwd=cwd,
        timeout=timeout,
        options=options,
    )
    if result.failure:
        msg = result.error or "command failed to start"
        raise RuntimeError(msg)
    output = result.value
    if check and output.outcome.raw_return_code != 0:
        msg = f"command failed ({output.outcome.raw_return_code}): {output.stderr}"
        raise RuntimeError(msg)
    return output


tm = TestMatchers()

__all__ = ["TestMatchers", "run_command", "tm"]
