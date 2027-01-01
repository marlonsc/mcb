#!/usr/bin/env python3
"""Script-verb dispatcher for the generated Make surface.

The generator's `_dispatch` routes `<script-verb> WHAT=<what>` here with the
verb name as argv[1] and the selector in $WHAT. This dispatcher resolves the
handler as `<root>/<verb>/<what>.py|<what>.sh` across the declared
SCRIPT_ROOTS. Bare verbs execute `<root>/<verb>/all.sh`. Unsupported
selectors print the handler menu and fail.

Dispatch invariants: verb and selector are allowlisted to `[a-z0-9_-]+`, the
resolved handler must live inside the declared script roots, and the child
process runs argv-listed without a shell.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

import os
import re
import sys
from pathlib import Path

from flext_cli import c as flext_c, cli, m as flext_m, u as flext_u
from flext_core import t

_NAME: t.RegexPattern = re.compile(r"^[a-z0-9_-]+$")
_ARGUMENTS_WITH_PROGRAM = 2


def _repo_root() -> Path:
    # The dispatcher lives at <root>/scripts/dispatch.py: its own directory IS
    # the script root, so the roots declared for the generated Makefile and
    # this file cannot drift apart.
    return Path(__file__).resolve().parent


def _contained(handler: Path) -> bool:
    return handler.resolve().is_relative_to(_repo_root())


def _handlers_for(verb: str) -> list[Path]:
    verb_dir = _repo_root() / verb
    if verb_dir.is_dir():
        return sorted(verb_dir.glob("*"))
    return []


def _resolve(verb: str, what: str) -> Path | None:
    normalized = what.replace("-", "_")
    # `all` answers all.sh naturally through its stem; an unknown selector
    # must never fall back to the whole-surface handler.
    for handler in _handlers_for(verb):
        if handler.stem == normalized:
            return handler
    return None


def _print_help(verb: str) -> None:
    handlers = [p for p in _handlers_for(verb) if p.suffix in {".py", ".sh"}]
    cli.print(f"{verb} WHAT=<selector>")
    for handler in handlers:
        cli.print(f"  {handler.stem}")


def _parse_request(argv: list[str], selector: str) -> tuple[str, str] | None:
    """Validate the dispatcher verb and selector input.

    Returns:
        The validated verb and selector, or ``None`` after reporting the error.

    """
    if len(argv) != _ARGUMENTS_WITH_PROGRAM:
        cli.print("usage: dispatch.py <verb>", error=True)
        return None
    verb = argv[1]
    if not _NAME.fullmatch(verb):
        cli.print(f"ERROR: invalid verb {verb!r}", error=True)
        return None
    what = selector.strip() if selector else "all"
    if not _NAME.fullmatch(what):
        _print_help(verb)
        cli.print(f"ERROR: invalid WHAT {selector!r}", error=True)
        return None
    return verb, what


def main(argv: list[str], selector: str) -> int:
    """Dispatch the requested verb and WHAT selector.

    Returns:
        The resulting ``int``.

    """
    parsed = _parse_request(argv, selector)
    if parsed is None:
        return 2
    verb, what = parsed
    handler = _resolve(verb, what)
    if handler is None or not _contained(handler):
        _print_help(verb)
        cli.print(f"ERROR: unsupported {verb} WHAT={what}", error=True)
        return 2
    # Python handlers import through the `scripts` package, so they run as
    # modules from the project root, like this dispatcher itself.
    project_root = _repo_root().parent
    command = (
        [
            sys.executable,
            "-m",
            ".".join(handler.relative_to(project_root).with_suffix("").parts),
        ]
        if handler.suffix == ".py"
        else ["bash", str(handler)]
    )
    result = flext_u.Cli.run(
        command,
        flext_m.Cli.RunRequest(
            cwd=project_root,
            check=False,
            output=flext_c.Cli.ProcessOutputMode.INHERIT,
        ),
    )
    if result.failure:
        cli.print(result.error or "dispatcher command failed", error=True)
        return 1
    return result.value.outcome.raw_return_code


if __name__ == "__main__":
    raise SystemExit(main(sys.argv, os.environ.get("WHAT", "")))
