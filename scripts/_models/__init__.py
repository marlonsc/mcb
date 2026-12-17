# AUTO-GENERATED FILE — Regenerate with: make check
"""Scripts. Models package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core.lazy import install_lazy_exports

if TYPE_CHECKING:
    from scripts._models.base import ScriptsMcbScriptsModelsBase


__all__: tuple[str, ...] = ("ScriptsMcbScriptsModelsBase",)

install_lazy_exports(
    __name__,
    globals(),
    {"ScriptsMcbScriptsModelsBase": ".base"},
    public_exports=__all__,
)
