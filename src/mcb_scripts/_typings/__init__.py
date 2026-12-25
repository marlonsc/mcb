# AUTO-GENERATED FILE — Regenerate with: make check
"""Mcb Scripts. Typings package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from mcb_scripts._typings.base import McbScriptsTypesBase
    from mcb_scripts._typings.config import McbScriptsTypesConfig
    from mcb_scripts._typings.settings import McbScriptsTypesSettings


_LAZY_IMPORTS: dict[str, str | tuple[str, str]] = {
    "McbScriptsTypesBase": ".base",
    "McbScriptsTypesConfig": ".config",
    "McbScriptsTypesSettings": ".settings",
}
__all__ = ("McbScriptsTypesBase", "McbScriptsTypesConfig", "McbScriptsTypesSettings")

install_lazy_exports(__name__, globals(), _LAZY_IMPORTS)
