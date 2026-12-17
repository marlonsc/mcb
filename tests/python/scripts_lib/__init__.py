# AUTO-GENERATED FILE — Regenerate with: make check
"""Tests.python.scripts Lib package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from tests.python.scripts_lib.base import McbScriptsTestsServiceBase, s
    from tests.python.scripts_lib.constants import McbScriptsConstants, c
    from tests.python.scripts_lib.matchers import TestMatchers, run_command, tm
    from tests.python.scripts_lib.models import m
    from tests.python.scripts_lib.protocols import p
    from tests.python.scripts_lib.results import e, r
    from tests.python.scripts_lib.typings import t
    from tests.python.scripts_lib.utilities import u


__all__: tuple[str, ...] = (
    "McbScriptsConstants",
    "McbScriptsTestsServiceBase",
    "TestMatchers",
    "c",
    "e",
    "m",
    "p",
    "r",
    "run_command",
    "s",
    "t",
    "tm",
    "u",
)

install_lazy_exports(
    __name__,
    globals(),
    {
        "McbScriptsConstants": ".constants",
        "McbScriptsTestsServiceBase": ".base",
        "TestMatchers": ".matchers",
        "c": ".constants",
        "e": ".results",
        "m": ".models",
        "p": ".protocols",
        "r": ".results",
        "run_command": ".matchers",
        "s": ".base",
        "t": ".typings",
        "tm": ".matchers",
        "u": ".utilities",
    },
    public_exports=__all__,
)
