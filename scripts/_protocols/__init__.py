# AUTO-GENERATED FILE — Regenerate with: make check
"""Scripts. Protocols package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from scripts._protocols.base import ScriptsMcbScriptsProtocolsBase


_LAZY_IMPORTS: dict[str, str | tuple[str, str]] = {
    "ScriptsMcbScriptsProtocolsBase": ".base",
}
__all__ = ("ScriptsMcbScriptsProtocolsBase",)

install_lazy_exports(__name__, globals(), _LAZY_IMPORTS)
