# AUTO-GENERATED FILE — Regenerate with: make check
"""TestsMcbScriptsTypes.

Copyright (c) 2026 Marlon Costa. All rights reserved.
tests/typings
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from flext_tests import t as test_t

from mcb_scripts import McbScriptsTypes
from tests._typings import TestsMcbScriptsTypesBase


class TestsMcbScriptsTypes(
    McbScriptsTypes,
    TestsMcbScriptsTypesBase,
):
    """TestsMcbScriptsTypes."""

    class Tests(test_t.Tests):
        """Test namespace composed from shared and project contracts."""


t = TestsMcbScriptsTypes

__all__: list[str] = ["TestsMcbScriptsTypes", "t"]
