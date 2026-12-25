# AUTO-GENERATED FILE — Regenerate with: make check
"""Scripts package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from mcb_scripts import (
        analyze,
        cached_render,
        configure_logging,
        discover_targets,
        get_logger,
        is_reachable,
        load_services,
        main,
        parse_url,
        policy_issues,
        r,
        render_cache_key,
        rendered_issues,
        s,
        summarize,
    )
    from scripts.base import ScriptsMcbScriptsService
    from scripts.constants import ScriptsMcbScriptsConstants, c
    from scripts.models import ScriptsMcbScriptsModels, m
    from scripts.protocols import ScriptsMcbScriptsProtocols, p
    from scripts.typings import ScriptsMcbScriptsTypes, t
    from scripts.utilities import ScriptsMcbScriptsUtilities, u


_LAZY_IMPORTS: dict[str, str | tuple[str, str]] = {
    "ScriptsMcbScriptsConstants": ".constants",
    "ScriptsMcbScriptsModels": ".models",
    "ScriptsMcbScriptsProtocols": ".protocols",
    "ScriptsMcbScriptsService": ".base",
    "ScriptsMcbScriptsTypes": ".typings",
    "ScriptsMcbScriptsUtilities": ".utilities",
    "analyze": "mcb_scripts",
    "c": ".constants",
    "cached_render": "mcb_scripts",
    "configure_logging": "mcb_scripts",
    "discover_targets": "mcb_scripts",
    "get_logger": "mcb_scripts",
    "is_reachable": "mcb_scripts",
    "load_services": "mcb_scripts",
    "m": ".models",
    "main": "mcb_scripts",
    "p": ".protocols",
    "parse_url": "mcb_scripts",
    "policy_issues": "mcb_scripts",
    "r": "mcb_scripts",
    "render_cache_key": "mcb_scripts",
    "rendered_issues": "mcb_scripts",
    "s": "mcb_scripts",
    "summarize": "mcb_scripts",
    "t": ".typings",
    "u": ".utilities",
}
__all__ = (
    "ScriptsMcbScriptsConstants",
    "ScriptsMcbScriptsModels",
    "ScriptsMcbScriptsProtocols",
    "ScriptsMcbScriptsService",
    "ScriptsMcbScriptsTypes",
    "ScriptsMcbScriptsUtilities",
    "analyze",
    "c",
    "cached_render",
    "configure_logging",
    "discover_targets",
    "get_logger",
    "is_reachable",
    "load_services",
    "m",
    "main",
    "p",
    "parse_url",
    "policy_issues",
    "r",
    "render_cache_key",
    "rendered_issues",
    "s",
    "summarize",
    "t",
    "u",
)

install_lazy_exports(__name__, globals(), _LAZY_IMPORTS)
