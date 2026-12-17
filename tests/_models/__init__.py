# AUTO-GENERATED FILE — Regenerate with: make check
"""Tests. Models package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from tests._models.base import TestsMcbScriptsModelsBase


__all__: tuple[str, ...] = ("TestsMcbScriptsModelsBase",)

install_lazy_exports(
    __name__,
    globals(),
    {"TestsMcbScriptsModelsBase": ".base"},
    public_exports=__all__,
)
