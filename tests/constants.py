# AUTO-GENERATED FILE — Regenerate with: make check
"""TestsMcbScriptsConstants.

Copyright (c) 2026 Marlon Costa. All rights reserved.
tests/constants
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from flext_tests import c as test_c

from mcb_scripts import McbScriptsConstants
from tests._constants import TestsMcbScriptsConstantsBase


class TestsMcbScriptsConstants(
    McbScriptsConstants,
    TestsMcbScriptsConstantsBase,
):
    """TestsMcbScriptsConstants."""

    class Tests(test_c.Tests):
        """Test namespace composed from shared and project contracts."""


c = TestsMcbScriptsConstants

__all__: list[str] = ["TestsMcbScriptsConstants", "c"]
