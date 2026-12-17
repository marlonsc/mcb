# AUTO-GENERATED FILE — Regenerate with: make check
"""ScriptsMcbScriptsTypes.

Copyright (c) 2026 Marlon Costa. All rights reserved.
scripts/typings
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from flext_tests import t as test_t

from mcb_scripts import McbScriptsTypes
from scripts._typings import ScriptsMcbScriptsTypesBase


class ScriptsMcbScriptsTypes(
    McbScriptsTypes,
    ScriptsMcbScriptsTypesBase,
):
    """ScriptsMcbScriptsTypes."""

    class Tests(test_t.Tests):
        """Test namespace composed from shared and project contracts."""


t = ScriptsMcbScriptsTypes

__all__: list[str] = ["ScriptsMcbScriptsTypes", "t"]
