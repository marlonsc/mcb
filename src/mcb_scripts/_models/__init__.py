# AUTO-GENERATED FILE — Regenerate with: make check
"""Mcb Scripts. Models package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from mcb_scripts._models.base import McbScriptsModelsBase
    from mcb_scripts._models.config import McbScriptsModelsConfig
    from mcb_scripts._models.settings import McbScriptsModelsSettings


_LAZY_IMPORTS: dict[str, str | tuple[str, str]] = {
    "McbScriptsModelsBase": ".base",
    "McbScriptsModelsConfig": ".config",
    "McbScriptsModelsSettings": ".settings",
}
__all__ = ("McbScriptsModelsBase", "McbScriptsModelsConfig", "McbScriptsModelsSettings")

install_lazy_exports(__name__, globals(), _LAZY_IMPORTS)
