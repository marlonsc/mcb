"""Docs Py Utils.

Copyright (c) 2025 MCB Contributors. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

import os
import pathlib
import re

__all__ = ["extract_links", "find_md_files", "get_project_root"]


def get_project_root() -> pathlib.Path:
    """Return the absolute path to the project root.

    Editable source layouts expose the repository root three levels above this
    module. A non-editable installation lives under site-packages, so the
    invocation directory is the project root there.
    """
    source_root = pathlib.Path(__file__).resolve().parents[3]
    if (source_root / "pyproject.toml").is_file():
        return source_root
    return pathlib.Path.cwd()


def find_md_files(root_dir: str, exclude_dirs: set[str] | None = None) -> list[str]:
    """Recursively finds all .md files in root_dir, skipping excluded directories.

    Returns:
        The resulting ``list[str]``.

    """
    if exclude_dirs is None:
        exclude_dirs = {".git", "fixtures", "node_modules", "target", "generated"}

    md_files: list[str] = []
    for root, dirs, files in os.walk(root_dir):
        # Filter excludes in-place to prevent traversing them
        # We start iterating from a copy of the list to safely modify it
        dirs[:] = [
            d
            for d in dirs
            if d not in exclude_dirs
            and not d.startswith(".")
            and not d.endswith((".bak", ".bkp"))
        ]

        md_files.extend(str(pathlib.Path(root) / f) for f in files if f.endswith(".md"))
    return md_files


def extract_links(content: str) -> list[tuple[str, str]]:
    """Extract links from markdown content.

    Returns a list of (text, url) tuples.

    Returns:
        The resulting ``list[tuple[str, str]]``.

    """
    # Strip HTML comments to avoid false positives in templates
    content = re.sub(r"<!--.*?-->", "", content, flags=re.DOTALL)

    # Find links [text](url)
    # Regex captures: 1=text, 2=url (without anchor)
    return re.findall(r"\[([^\]]*)\]\(([^)#\s]+)(?:#[^)]*)?\)", content)
