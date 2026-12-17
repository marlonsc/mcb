# AUTO-GENERATED FILE — Regenerate with: make check
"""Mcb Scripts. Utilities package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from mcb_scripts._utilities.base import McbScriptsUtilitiesBase
    from mcb_scripts._utilities.config import McbScriptsUtilitiesConfig
    from mcb_scripts._utilities.settings import McbScriptsUtilitiesSettings


__all__: tuple[str, ...] = (
    "McbScriptsUtilitiesBase",
    "McbScriptsUtilitiesConfig",
    "McbScriptsUtilitiesSettings",
)

install_lazy_exports(
    __name__,
    globals(),
    {
        "McbScriptsUtilitiesBase": ".base",
        "McbScriptsUtilitiesConfig": ".config",
        "McbScriptsUtilitiesSettings": ".settings",
    },
    public_exports=__all__,
)
