# AUTO-GENERATED FILE — Regenerate with: make check
"""ScriptsMcbScriptsProtocols.

Copyright (c) 2026 Marlon Costa. All rights reserved.
scripts/protocols
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from flext_tests import p as test_p

from mcb_scripts import McbScriptsProtocols
from scripts._protocols import ScriptsMcbScriptsProtocolsBase


class ScriptsMcbScriptsProtocols(
    McbScriptsProtocols,
    ScriptsMcbScriptsProtocolsBase,
):
    """ScriptsMcbScriptsProtocols."""

    class Tests(test_p.Tests):
        """Test namespace composed from shared and project contracts."""


p = ScriptsMcbScriptsProtocols

__all__: list[str] = ["ScriptsMcbScriptsProtocols", "p"]
