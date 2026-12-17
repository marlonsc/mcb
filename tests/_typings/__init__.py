# AUTO-GENERATED FILE — Regenerate with: make check
"""Tests. Typings package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from tests._typings.base import TestsMcbScriptsTypesBase


__all__: tuple[str, ...] = ("TestsMcbScriptsTypesBase",)

install_lazy_exports(
    __name__,
    globals(),
    {"TestsMcbScriptsTypesBase": ".base"},
    public_exports=__all__,
)
