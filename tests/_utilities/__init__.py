# AUTO-GENERATED FILE — Regenerate with: make check
"""Tests. Utilities package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from tests._utilities.base import TestsMcbScriptsUtilitiesBase


_LAZY_IMPORTS: dict[str, str | tuple[str, str]] = {
    "TestsMcbScriptsUtilitiesBase": ".base",
}
__all__ = ("TestsMcbScriptsUtilitiesBase",)

install_lazy_exports(__name__, globals(), _LAZY_IMPORTS)
