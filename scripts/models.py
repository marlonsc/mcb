# AUTO-GENERATED FILE — Regenerate with: make check
"""ScriptsMcbScriptsModels.

Copyright (c) 2026 Marlon Costa. All rights reserved.
scripts/models
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from flext_tests import m as test_m

from mcb_scripts import McbScriptsModels
from scripts._models import ScriptsMcbScriptsModelsBase


class ScriptsMcbScriptsModels(
    McbScriptsModels,
    ScriptsMcbScriptsModelsBase,
):
    """ScriptsMcbScriptsModels."""

    class Tests(test_m.Tests):
        """Test namespace composed from shared and project contracts."""


m = ScriptsMcbScriptsModels

__all__: list[str] = ["ScriptsMcbScriptsModels", "m"]
