# AUTO-GENERATED FILE — Regenerate with: make check
"""Scripts. Constants package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from scripts._constants.base import ScriptsMcbScriptsConstantsBase


__all__: tuple[str, ...] = ("ScriptsMcbScriptsConstantsBase",)

install_lazy_exports(
    __name__,
    globals(),
    {"ScriptsMcbScriptsConstantsBase": ".base"},
    public_exports=__all__,
)
