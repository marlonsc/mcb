# AUTO-GENERATED FILE — Regenerate with: make check
"""Scripts. Utilities package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from scripts._utilities.base import ScriptsMcbScriptsUtilitiesBase


_LAZY_IMPORTS: dict[str, str | tuple[str, str]] = {
    "ScriptsMcbScriptsUtilitiesBase": ".base",
}
__all__ = ("ScriptsMcbScriptsUtilitiesBase",)

install_lazy_exports(__name__, globals(), _LAZY_IMPORTS)
