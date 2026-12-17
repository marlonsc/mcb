# AUTO-GENERATED FILE — Regenerate with: make check
"""Scripts. Typings package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from scripts._typings.base import ScriptsMcbScriptsTypesBase


__all__: tuple[str, ...] = ("ScriptsMcbScriptsTypesBase",)

install_lazy_exports(
    __name__,
    globals(),
    {"ScriptsMcbScriptsTypesBase": ".base"},
    public_exports=__all__,
)
