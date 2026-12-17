# AUTO-GENERATED FILE — Regenerate with: make check
"""ScriptsMcbScriptsConstants.

Copyright (c) 2026 Marlon Costa. All rights reserved.
scripts/constants
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from flext_tests import c as test_c

from mcb_scripts import McbScriptsConstants
from scripts._constants import ScriptsMcbScriptsConstantsBase


class ScriptsMcbScriptsConstants(
    McbScriptsConstants,
    ScriptsMcbScriptsConstantsBase,
):
    """ScriptsMcbScriptsConstants."""

    class Tests(test_c.Tests):
        """Test namespace composed from shared and project contracts."""


c = ScriptsMcbScriptsConstants

__all__: list[str] = ["ScriptsMcbScriptsConstants", "c"]
