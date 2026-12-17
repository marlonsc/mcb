# AUTO-GENERATED FILE — Regenerate with: make check
"""McbScripts protocol facade.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from flext_cli import FlextCliProtocols

from mcb_scripts._protocols import (
    McbScriptsProtocolsBase,
    McbScriptsProtocolsConfig,
    McbScriptsProtocolsSettings,
)


class McbScriptsProtocols(FlextCliProtocols):
    """McbScripts protocols extending the upstream facade."""

    class McbScripts(
        McbScriptsProtocolsConfig,
        McbScriptsProtocolsSettings,
        McbScriptsProtocolsBase,
    ):
        """Complete McbScripts protocol namespace."""


p = McbScriptsProtocols

__all__: list[str] = ["McbScriptsProtocols", "p"]
