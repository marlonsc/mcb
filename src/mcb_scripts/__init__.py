# AUTO-GENERATED FILE — Regenerate with: make gen
"""Mcb Scripts package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core import install_lazy_exports

if TYPE_CHECKING:
    from mcb_scripts import docs, qlty
    from mcb_scripts.constants import (
        McbScriptsConstants,
        McbScriptsQltyCategory,
        McbScriptsSeverity,
        c,
    )
    from mcb_scripts.core import (
        McbScriptsBaseCommandSettings,
        McbScriptsBaseSettings,
        McbService,
        configure_logging,
        get_logger,
        r,
    )
    from mcb_scripts.result import McbResult
    from mcb_scripts.service import McbScriptsService, s
    from mcb_scripts.settings import McbScriptsSettings


__all__: tuple[str, ...] = (
    "McbResult",
    "McbScriptsBaseCommandSettings",
    "McbScriptsBaseSettings",
    "McbScriptsConstants",
    "McbScriptsQltyCategory",
    "McbScriptsService",
    "McbScriptsSettings",
    "McbScriptsSeverity",
    "McbService",
    "c",
    "configure_logging",
    "docs",
    "get_logger",
    "qlty",
    "r",
    "s",
)

_LAZY_IMPORTS: dict[str, str | tuple[str, str]] = {
    "McbResult": ".result",
    "McbScriptsBaseCommandSettings": ".core",
    "McbScriptsBaseSettings": ".core",
    "McbScriptsConstants": ".constants",
    "McbScriptsQltyCategory": ".constants",
    "McbScriptsService": ".service",
    "McbScriptsSettings": ".settings",
    "McbScriptsSeverity": ".constants",
    "McbService": ".core",
    "c": ".constants",
    "configure_logging": ".core",
    "docs": ".docs",
    "get_logger": ".core",
    "qlty": ".qlty",
    "r": ".core",
    "s": ".service",
}

install_lazy_exports(__name__, globals(), _LAZY_IMPORTS, public_exports=__all__)
