# AUTO-GENERATED FILE — Regenerate with: make check
"""Scripts package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from mcb_scripts import configure_logging, get_logger, r, s
    from scripts.base import ScriptsMcbScriptsService
    from scripts.constants import ScriptsMcbScriptsConstants, c
    from scripts.models import ScriptsMcbScriptsModels, m
    from scripts.protocols import ScriptsMcbScriptsProtocols, p
    from scripts.typings import ScriptsMcbScriptsTypes, t
    from scripts.utilities import ScriptsMcbScriptsUtilities, u


__all__: tuple[str, ...] = (
    "ScriptsMcbScriptsConstants",
    "ScriptsMcbScriptsModels",
    "ScriptsMcbScriptsProtocols",
    "ScriptsMcbScriptsService",
    "ScriptsMcbScriptsTypes",
    "ScriptsMcbScriptsUtilities",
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

install_lazy_exports(
    __name__,
    globals(),
    {
        "ScriptsMcbScriptsConstants": ".constants",
        "ScriptsMcbScriptsModels": ".models",
        "ScriptsMcbScriptsProtocols": ".protocols",
        "ScriptsMcbScriptsService": ".base",
        "ScriptsMcbScriptsTypes": ".typings",
        "ScriptsMcbScriptsUtilities": ".utilities",
        "c": ".constants",
        "configure_logging": "mcb_scripts",
        "get_logger": "mcb_scripts",
        "m": ".models",
        "p": ".protocols",
        "r": "mcb_scripts",
        "s": "mcb_scripts",
        "t": ".typings",
        "u": ".utilities",
    },
    public_exports=__all__,
)
