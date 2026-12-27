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
    "McbScriptsModels": ".models",
    "McbScriptsProtocols": ".protocols",
    "McbScriptsQltyCategory": ".constants",
    "McbScriptsService": ".service",
    "McbScriptsSettings": ".settings",
    "McbScriptsSeverity": ".constants",
    "McbScriptsTypes": ".typings",
    "McbScriptsUtilities": ".utilities",
    "McbService": ".core",
    "c": ".constants",
    "configure_logging": ".logger",
    "get_logger": ".logger",
    "m": ".models",
    "p": ".protocols",
    "r": ".core",
    "s": ".service",
    "t": ".typings",
    "u": ".utilities",
}
__all__ = (
    "McbResult",
    "McbScriptsBaseCommandSettings",
    "McbScriptsBaseSettings",
    "McbScriptsConstants",
    "McbScriptsModels",
    "McbScriptsProtocols",
    "McbScriptsQltyCategory",
    "McbScriptsService",
    "McbScriptsSettings",
    "McbScriptsSeverity",
    "McbScriptsTypes",
    "McbScriptsUtilities",
    "McbService",
    "c",
    "configure_logging",
    "get_logger",
    "m",
    "p",
    "r",
    "s",
    "t",
    "u",
)

install_lazy_exports(__name__, globals(), _LAZY_IMPORTS)
