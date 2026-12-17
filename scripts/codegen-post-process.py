#!/usr/bin/env python3
"""Post-process generated mod.rs to add singular module aliases.

sea-orm-cli generates plural module names (matching table names).
Existing code uses singular names. This script appends `pub use X as Y;`
aliases so both forms resolve.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

import pathlib
import re
import sys

from flext_cli import cli

_ARGV_WITH_PROGRAM = 2
IRREGULAR_PLURALS = {
    "branches": "branch",
    "repositories": "repository",
    "worktrees": "worktree",
    "entries": "entry",
    "indices": "index",
}


def singularize(plural: str) -> str:
    """Provide ``singularize``.

    Returns:
        The resulting ``str``.

    """
    if plural in IRREGULAR_PLURALS:
        return IRREGULAR_PLURALS[plural]
    if plural.endswith(("sses", "shes", "ches")):
        return plural[:-2]
    if plural.endswith("ies"):
        return plural[:-3] + "y"
    if plural.endswith("s") and not plural.endswith("ss"):
        return plural[:-1]
    return plural


def main() -> None:
    """Provide ``main``."""
    if len(sys.argv) < _ARGV_WITH_PROGRAM:
        cli.print("Usage: codegen-post-process.py <mod.rs>", error=True)
        sys.exit(1)

    mod_path = sys.argv[1]
    content = pathlib.Path(mod_path).read_text(encoding="utf-8")

    modules = re.findall(r"pub mod (\w+);", content)
    modules = [m for m in modules if m != "prelude"]

    aliases = []
    for mod_name in modules:
        singular = singularize(mod_name)
        if singular != mod_name:
            aliases.append(f"pub use {mod_name} as {singular};")

    if aliases:
        content = content.rstrip() + "\n\n" + "\n".join(aliases) + "\n"

    pathlib.Path(mod_path).write_text(content, encoding="utf-8")


if __name__ == "__main__":
    main()
