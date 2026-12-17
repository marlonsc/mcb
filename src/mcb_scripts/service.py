"""FLEXT-style service base for MCB Python tooling.

Copyright (c) 2025 MCB Contributors. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import Annotated

from flext_core import FlextService, m

from mcb_scripts.settings import McbScriptsBaseSettings


class McbScriptsService(FlextService):
    """Per-class singleton service base wired to MCB settings."""

    settings_type: Annotated[
        type[McbScriptsBaseSettings] | None,
        m.Field(
            exclude=True,
            description="Settings class used to initialize the service.",
        ),
    ] = McbScriptsBaseSettings


McbService = McbScriptsService
s = McbScriptsService

__all__ = ["McbScriptsService", "McbService", "s"]
