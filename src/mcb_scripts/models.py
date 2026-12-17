# AUTO-GENERATED FILE — Regenerate with: make check
"""McbScripts Pydantic model facade.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from flext_cli import FlextCliModels

from mcb_scripts._models import (
    McbScriptsModelsBase,
    McbScriptsModelsConfig,
    McbScriptsModelsSettings,
)


class McbScriptsModels(FlextCliModels):
    """McbScripts models extending the CLI model facade."""

    class McbScripts(
        McbScriptsModelsConfig,
        McbScriptsModelsBase,
        McbScriptsModelsSettings,
    ):
        """Complete McbScripts model namespace."""


m = McbScriptsModels

__all__: list[str] = ["McbScriptsModels", "m"]
