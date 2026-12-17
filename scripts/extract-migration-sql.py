#!/usr/bin/env python3
"""Extract SQL statements from SeaORM migration Rust file.

Parses execute_unprepared("...") calls and outputs each SQL statement
terminated with a semicolon, suitable for piping into sqlite3.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

import pathlib
import re
import sys

from flext_cli import cli

_ARGV_WITH_PROGRAM = 2


def extract_sql(migration_file: str) -> list[str]:
    """Provide ``extract_sql``.

    Returns:
        The resulting ``list[str]``.

    """
    content = pathlib.Path(migration_file).read_text(encoding="utf-8")

    pattern = r'execute_unprepared\(\s*"((?:[^"\\]|\\.)*)"'
    return re.findall(pattern, content, re.DOTALL)


def main() -> None:
    """Provide ``main``."""
    if len(sys.argv) < _ARGV_WITH_PROGRAM:
        cli.print("Usage: extract-migration-sql.py <migration.rs>", error=True)
        sys.exit(1)

    sqls = extract_sql(sys.argv[1])
    if not sqls:
        cli.print("No SQL statements found", error=True)
        sys.exit(1)

    for sql in sqls:
        cli.print(sql.strip() + ";")


if __name__ == "__main__":
    main()
