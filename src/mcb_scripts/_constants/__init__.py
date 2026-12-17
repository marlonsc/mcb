# AUTO-GENERATED FILE — Regenerate with: make check
"""Mcb Scripts. Constants package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from mcb_scripts._constants.base import McbScriptsConstantsBase
    from mcb_scripts._constants.config import McbScriptsConstantsConfig
    from mcb_scripts._constants.settings import McbScriptsConstantsSettings


__all__: tuple[str, ...] = (
    "McbScriptsConstantsBase",
    "McbScriptsConstantsConfig",
    "McbScriptsConstantsSettings",
)

install_lazy_exports(
    __name__,
    globals(),
    {
        "McbScriptsConstantsBase": ".base",
        "McbScriptsConstantsConfig": ".config",
        "McbScriptsConstantsSettings": ".settings",
    },
    public_exports=__all__,
)
