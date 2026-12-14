# AUTO-GENERATED FILE — Regenerate with: make gen
"""Scripts package.

Copyright (c) 2026 Marlon Costa. All rights reserved.
SPDX-License-Identifier: MIT
"""

from __future__ import annotations

from typing import TYPE_CHECKING

from flext_core import install_lazy_exports

if TYPE_CHECKING:
    from mcb_scripts import s
    from scripts import docs


__all__: tuple[str, ...] = ("docs", "s")

_LAZY_IMPORTS: dict[str, str | tuple[str, str]] = {"docs": ".docs", "s": "mcb_scripts"}

install_lazy_exports(__name__, globals(), _LAZY_IMPORTS, public_exports=__all__)
