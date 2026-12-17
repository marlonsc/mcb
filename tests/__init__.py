# AUTO-GENERATED FILE — Regenerate with: make check
"""Tests package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from flext_tests import d, e, h, td, tf, tk, tm, x

    from mcb_scripts import (
        McbResult,
        McbScriptsBaseCommandSettings,
        McbScriptsBaseSettings,
        McbScriptsConstants,
        McbScriptsModels,
        McbScriptsProtocols,
        McbScriptsQltyCategory,
        McbScriptsService,
        McbScriptsSettings,
        McbScriptsSeverity,
        McbScriptsTypes,
        McbScriptsUtilities,
        McbService,
        configure_logging,
        get_logger,
        r,
        s,
    )
    from tests.base import TestsMcbScriptsService
    from tests.constants import TestsMcbScriptsConstants, c
    from tests.models import TestsMcbScriptsModels, m
    from tests.protocols import TestsMcbScriptsProtocols, p
    from tests.typings import TestsMcbScriptsTypes, t
    from tests.utilities import TestsMcbScriptsUtilities, u


__all__: tuple[str, ...] = (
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
    "TestsMcbScriptsConstants",
    "TestsMcbScriptsModels",
    "TestsMcbScriptsProtocols",
    "TestsMcbScriptsService",
    "TestsMcbScriptsTypes",
    "TestsMcbScriptsUtilities",
    "c",
    "configure_logging",
    "d",
    "e",
    "get_logger",
    "h",
    "m",
    "p",
    "r",
    "s",
    "t",
    "td",
    "tf",
    "tk",
    "tm",
    "u",
    "x",
)

install_lazy_exports(
    __name__,
    globals(),
    {
        "McbResult": "mcb_scripts",
        "McbScriptsBaseCommandSettings": "mcb_scripts",
        "McbScriptsBaseSettings": "mcb_scripts",
        "McbScriptsConstants": "mcb_scripts",
        "McbScriptsModels": "mcb_scripts",
        "McbScriptsProtocols": "mcb_scripts",
        "McbScriptsQltyCategory": "mcb_scripts",
        "McbScriptsService": "mcb_scripts",
        "McbScriptsSettings": "mcb_scripts",
        "McbScriptsSeverity": "mcb_scripts",
        "McbScriptsTypes": "mcb_scripts",
        "McbScriptsUtilities": "mcb_scripts",
        "McbService": "mcb_scripts",
        "TestsMcbScriptsConstants": ".constants",
        "TestsMcbScriptsModels": ".models",
        "TestsMcbScriptsProtocols": ".protocols",
        "TestsMcbScriptsService": ".base",
        "TestsMcbScriptsTypes": ".typings",
        "TestsMcbScriptsUtilities": ".utilities",
        "c": ".constants",
        "configure_logging": "mcb_scripts",
        "d": "flext_tests",
        "e": "flext_tests",
        "get_logger": "mcb_scripts",
        "h": "flext_tests",
        "m": ".models",
        "p": ".protocols",
        "r": "mcb_scripts",
        "s": "mcb_scripts",
        "t": ".typings",
        "td": "flext_tests",
        "tf": "flext_tests",
        "tk": "flext_tests",
        "tm": "flext_tests",
        "u": ".utilities",
        "x": "flext_tests",
    },
    public_exports=__all__,
)
