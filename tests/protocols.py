# AUTO-GENERATED FILE — Regenerate with: make check
"""TestsMcbScriptsProtocols.

Copyright (c) 2026 Marlon Costa. All rights reserved.
tests/protocols
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from flext_tests import p as test_p

from mcb_scripts import McbScriptsProtocols
from tests._protocols import TestsMcbScriptsProtocolsBase


class TestsMcbScriptsProtocols(
    McbScriptsProtocols,
    TestsMcbScriptsProtocolsBase,
):
    """TestsMcbScriptsProtocols."""

    class Tests(test_p.Tests):
        """Test namespace composed from shared and project contracts."""


p = TestsMcbScriptsProtocols

__all__: list[str] = ["TestsMcbScriptsProtocols", "p"]
