# AUTO-GENERATED FILE — Regenerate with: make check
"""Mcb Scripts.docs package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from mcb_scripts.docs.adr import create_adr
    from mcb_scripts.docs.metrics import (
        McbScriptsMetricsCategory,
        McbScriptsMetricsConfig,
        generate_metrics,
        render_metrics,
    )
    from mcb_scripts.docs.utils import extract_links, find_md_files, get_project_root


_LAZY_IMPORTS: dict[str, str | tuple[str, str]] = {
    "McbScriptsMetricsCategory": ".metrics",
    "McbScriptsMetricsConfig": ".metrics",
    "create_adr": ".adr",
    "extract_links": ".utils",
    "find_md_files": ".utils",
    "generate_metrics": ".metrics",
    "get_project_root": ".utils",
    "render_metrics": ".metrics",
}
__all__ = (
    "McbScriptsMetricsCategory",
    "McbScriptsMetricsConfig",
    "create_adr",
    "extract_links",
    "find_md_files",
    "generate_metrics",
    "get_project_root",
    "render_metrics",
)

install_lazy_exports(__name__, globals(), _LAZY_IMPORTS)
