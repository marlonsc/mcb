# AUTO-GENERATED FILE — Regenerate with: make check
"""TestsMcbScriptsModels.

Copyright (c) 2026 Marlon Costa. All rights reserved.
tests/models
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from flext_tests import m as test_m

from mcb_scripts import McbScriptsModels
from tests._models import TestsMcbScriptsModelsBase


class TestsMcbScriptsModels(
    McbScriptsModels,
    TestsMcbScriptsModelsBase,
):
    """TestsMcbScriptsModels."""

    class Tests(test_m.Tests):
        """Test namespace composed from shared and project contracts."""


m = TestsMcbScriptsModels

__all__: list[str] = ["TestsMcbScriptsModels", "m"]
