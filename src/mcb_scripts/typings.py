# AUTO-GENERATED FILE — Regenerate with: make check
"""McbScripts typing facade.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from flext_cli import FlextCliTypes

from mcb_scripts._typings import (
    McbScriptsTypesBase,
    McbScriptsTypesConfig,
    McbScriptsTypesSettings,
)


class McbScriptsTypes(FlextCliTypes):
    """McbScripts types extending the upstream facade."""

    class McbScripts(
        McbScriptsTypesBase,
        McbScriptsTypesConfig,
        McbScriptsTypesSettings,
    ):
        """Complete McbScripts type-alias namespace."""


t = McbScriptsTypes

__all__: list[str] = ["McbScriptsTypes", "t"]
