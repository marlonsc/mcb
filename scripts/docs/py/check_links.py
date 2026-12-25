#!/usr/bin/env python3
"""Docs Py Check Links.

Copyright (c) 2025 MCB Contributors. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

import os
from pathlib import Path

from flext_cli import cli, m
from flext_core import p

from mcb_scripts import McbScriptsBaseSettings, McbScriptsSettings, r
from mcb_scripts.docs import extract_links, find_md_files, get_project_root
from scripts import get_logger

logger = get_logger(__name__)


class CheckLinksSettings(McbScriptsBaseSettings):
    """Settings for the broken-link documentation check."""

    root: Path = m.Field(default=Path(), description="Project root directory")


def _process_links(
    links: list[tuple[str, str]],
    filepath: str,
    rel_filepath: str,
    project_root: Path,
) -> tuple[list[tuple[str, str, str, str]], int]:
    broken_in_file: list[tuple[str, str, str, str]] = []
    checked_in_file = 0

    for text, link in links:
        checked_in_file += 1
        if link.startswith(("http", "mailto:", "ftp:")):
            continue

        if link.startswith("/"):
            target = project_root / link.lstrip("/")
        else:
            target = Path(os.path.normpath(Path(filepath).parent / link))

        if not Path(target).exists():
            broken_in_file.append((
                rel_filepath,
                text,
                link,
                os.path.relpath(target, project_root),
            ))

    return broken_in_file, checked_in_file


def _check_files(
    docs_dir: Path,
    project_root: Path,
) -> tuple[list[tuple[str, str, str, str]], int, int, list[str]]:
    broken: list[tuple[str, str, str, str]] = []
    checked_files = 0
    checked_links = 0
    unreadable: list[str] = []

    md_files = find_md_files(str(docs_dir))

    for filepath in md_files:
        rel_filepath = os.path.relpath(filepath, project_root)
        checked_files += 1

        try:
            content = Path(filepath).read_text(encoding="utf-8")
        except OSError as e:
            # An unreadable doc must fail the check, never vanish from it.
            unreadable.append(f"{rel_filepath}: {e}")
            continue

        links = extract_links(content)
        file_broken, file_links = _process_links(
            links,
            filepath,
            rel_filepath,
            project_root,
        )

        broken.extend(file_broken)
        checked_links += file_links

    return broken, checked_files, checked_links, unreadable


def run(settings: CheckLinksSettings) -> p.Result[int]:
    """Check broken internal links in documentation.

    Returns:
        The resulting ``p.Result[int]``.

    """
    project_root = Path(settings.root).resolve()
    if settings.root == Path():
        project_root = get_project_root()

    docs_dir = project_root / str(McbScriptsSettings().docs_dir)

    if not Path(docs_dir).exists():
        return r[int].fail(f"docs directory not found at {docs_dir}")

    broken, checked_files, checked_links, unreadable = _check_files(
        docs_dir,
        project_root,
    )

    logger.info("Checked %s files, %s internal links.", checked_files, checked_links)

    if unreadable:
        for entry in sorted(unreadable):
            logger.error("Unreadable documentation file: %s", entry)
        return r[int].fail(f"{len(unreadable)} unreadable documentation file(s)")

    if broken:
        logger.info("Found %s broken internal links:", len(broken))
        for fp, text, link, target in sorted(broken):
            logger.info("  %s: [%s](%s) -> %s (missing)", fp, text, link, target)
        return r[int].fail(f"{len(broken)} broken internal link(s) found")

    logger.info("No broken internal links found.")
    return r[int].ok(checked_links)


def main() -> None:
    """Provide ``main``."""
    app = cli.create_app_with_common_params(
        name="check-links",
        help_text="Check broken internal links in docs.",
    )
    cli.register_result_command(
        app,
        route=m.Cli.ResultCommandRoute(
            name="run",
            help_text="Check broken internal links in documentation.",
            model_cls=CheckLinksSettings,
            handler=run,
        ),
    )
    cli.finalize_result(cli.execute_app(app, prog_name="check-links"))


if __name__ == "__main__":
    main()
