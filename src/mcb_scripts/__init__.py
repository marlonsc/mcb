# AUTO-GENERATED FILE — Regenerate with: make check
"""Mcb Scripts package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from mcb_scripts.constants import (
        McbScriptsConstants,
        McbScriptsQltyCategory,
        McbScriptsSeverity,
        c,
    )
    from mcb_scripts.core import McbService, r
    from mcb_scripts.external_services_check import (
        is_reachable,
        load_services,
        main,
        parse_url,
    )
    from mcb_scripts.gitops import (
        McbScriptsGitOpsSummary,
        McbScriptsGitOpsTarget,
        McbScriptsImageReference,
        McbScriptsRenderOutcome,
        analyze,
        cached_render,
        discover_targets,
        policy_issues,
        render_cache_key,
        rendered_issues,
        summarize,
    )
    from mcb_scripts.logger import configure_logging, get_logger
    from mcb_scripts.models import McbScriptsModels, m
    from mcb_scripts.protocols import McbScriptsProtocols, p
    from mcb_scripts.result import McbResult
    from mcb_scripts.service import McbScriptsService, s
    from mcb_scripts.settings import (
        McbScriptsBaseCommandSettings,
        McbScriptsBaseSettings,
        McbScriptsSettings,
    )
    from mcb_scripts.typings import McbScriptsTypes, t
    from mcb_scripts.utilities import McbScriptsUtilities, u


_LAZY_IMPORTS: dict[str, str | tuple[str, str]] = {
    "McbResult": ".result",
    "McbScriptsBaseCommandSettings": ".settings",
    "McbScriptsBaseSettings": ".settings",
    "McbScriptsConstants": ".constants",
    "McbScriptsGitOpsSummary": ".gitops",
    "McbScriptsGitOpsTarget": ".gitops",
    "McbScriptsImageReference": ".gitops",
    "McbScriptsModels": ".models",
    "McbScriptsProtocols": ".protocols",
    "McbScriptsQltyCategory": ".constants",
    "McbScriptsRenderOutcome": ".gitops",
    "McbScriptsService": ".service",
    "McbScriptsSettings": ".settings",
    "McbScriptsSeverity": ".constants",
    "McbScriptsTypes": ".typings",
    "McbScriptsUtilities": ".utilities",
    "McbService": ".core",
    "analyze": ".gitops",
    "c": ".constants",
    "cached_render": ".gitops",
    "configure_logging": ".logger",
    "discover_targets": ".gitops",
    "get_logger": ".logger",
    "is_reachable": ".external_services_check",
    "load_services": ".external_services_check",
    "m": ".models",
    "main": ".external_services_check",
    "p": ".protocols",
    "parse_url": ".external_services_check",
    "policy_issues": ".gitops",
    "r": ".core",
    "render_cache_key": ".gitops",
    "rendered_issues": ".gitops",
    "s": ".service",
    "summarize": ".gitops",
    "t": ".typings",
    "u": ".utilities",
}
__all__ = (
    "McbResult",
    "McbScriptsBaseCommandSettings",
    "McbScriptsBaseSettings",
    "McbScriptsConstants",
    "McbScriptsGitOpsSummary",
    "McbScriptsGitOpsTarget",
    "McbScriptsImageReference",
    "McbScriptsModels",
    "McbScriptsProtocols",
    "McbScriptsQltyCategory",
    "McbScriptsRenderOutcome",
    "McbScriptsService",
    "McbScriptsSettings",
    "McbScriptsSeverity",
    "McbScriptsTypes",
    "McbScriptsUtilities",
    "McbService",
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
